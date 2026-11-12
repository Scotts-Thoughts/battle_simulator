//! The battle: the game's memory (EWRAM, IWRAM, ROM by bus address), the parity stream, the main
//! loop (`BattleMainCB1`: `gBattleMainFunc` then each battler's controller), and the helpers every
//! ported file uses.
//!
//! # Conventions for the ported code
//!
//! - A C function `FooBar(a, b)` is `self.foo_bar(a, b)` on [`Battle`] (snake case; see the stub's
//!   doc comment for the C signature). Pointer parameters are bus addresses (`u32`); `NULL` is 0.
//! - Globals: `gFoo` is `self.foo()` (`gBattleMons[b]` is `self.battle_mons(b)`), a handle. Read a
//!   scalar field with `self.get(h)`, write with `self.set(h, v)`; a struct handle's fields are
//!   methods (`self.get(self.battle_mons(b).hp())`, `self.set(self.battle_mons(b).status2(), x)`),
//!   arrays take indices (`self.battle_mons(b).stat_stages(STAT_ATK as usize)`), bitfields are
//!   [`Bf`] handles (same `get`/`set`, a `u32`). Pointer globals give the struct they point at
//!   (`self.battle_struct().dynamic_move_type()`; `self.battle_resources()` then
//!   `self.deref::<BattleHistory>(r.battle_history())`).
//! - Memory by address: `self.r8/r16/r32(addr)`, `self.w8/w16/w32(addr, v)` (scripts' operands,
//!   `T1_READ_*` and `T2_READ_*` on `gBattlescriptCurrInstr`, ROM tables). The script pointer is
//!   `self.instr()` / `self.set_instr(a)` / `self.adv(n)`.
//! - A C local whose address is taken (`&value` passed to `SetMonData`, an emitter's data) goes
//!   in scratch memory: `let p = self.tmp_u16(v)` (also `tmp_u8`, `tmp_u32`, `tmp_bytes`,
//!   `tmp(n)`), then pass `p`.
//! - `Random()` is `self.random("<the C function it is called from>")`: every draw is tagged.
//! - ROM data: `gBattleMoves[m]` is `self.battle_moves(m)`, `gSpeciesInfo[s]` `self.species_info(s)`
//!   (read with `get` like RAM); a static table is `self.e.addr("sCriticalHitChance")` plus
//!   `self.r8(...)`.
//! - Calls through function pointers: `self.call_fn(addr)` (`gBattleMainFunc()` and the
//!   `s*FuncsTable[i]()` tables); a function's address is `self.fn_addr("Name")`.
//! - Constants keep their C names (`crate::consts`); a value the games disagree on is in
//!   `consts::emerald` / `consts::firered` and needs `self.emerald()` to pick.
//! - Anything not ported, or a case the native engine does not cover (link, Frontier, double
//!   battles, the player's party menu), is `self.unsupported("what")`: the battle is handed to the
//!   emulator, which plays it from the same stream. Never guess.
//! - Display, sound and animation work is left out with a `// display` comment, unless it writes
//!   memory the battle logic reads later.

use crate::layout::Globals;
use crate::layout::Layout;
use crate::mem::{F, Loc, Mem, NONE};
use crate::rom::{Engine, Game};
use native_core::{Choice, Controller, Event, Stop};

/// The payload of the panic [`Battle::unsupported`] raises.
#[derive(Clone, Debug)]
pub struct UnsupportedPanic(pub String);

/// How many main-loop steps one turn may take before the battle is taken as stuck.
const STEPS_PER_TURN: u32 = 400_000;

/// The state a parity hook writes for the hooks' RNG output `z` (the same arithmetic as
/// `emu::gba::parity_state` and the shim's).
#[inline]
pub fn parity_state(z: u64, edges: &[u16]) -> u32 {
    if !edges.is_empty() && z & 1 == 0 {
        let r = edges[((z >> 1) as u32 as usize) % edges.len()] as u32;
        let x = (r << 16) | ((z >> 16) as u32 & 0xFFFF);
        return x.wrapping_sub(24_691).wrapping_mul(0xEEB9_EB65);
    }
    (z >> 32) as u32
}

/// A battle in progress.
pub struct Battle<'e> {
    pub e: &'e Engine,
    pub l: &'static Layout,
    pub g: &'e Globals,
    pub mem: Mem<'e>,
    /// The parity stream (SplitMix64 state).
    pub stream: u64,
    /// Boundary values for test streams (empty: the plain stream).
    pub edges: Vec<u16>,
    /// Every `Random` draw's caller, when logging.
    pub random_log: Option<Vec<&'static str>>,
    pub draws: u64,
    /// Turns begun (1 during the first turn).
    pub turns: u32,
    pub max_turns: u32,
    pub controller: Option<Box<dyn Controller<Battle<'e>> + 'e>>,
    /// Called at the top of every turn, before anything of it happens.
    pub on_turn: Option<Box<dyn FnMut(&Battle) + 'e>>,
    pub stop: Option<Stop>,
    /// The player's move for the turn, chosen at the action menu and given at the move menu.
    pub player_choice: Option<Choice>,
    /// Main-loop steps so far.
    pub steps: u64,
    seen: Option<(u16, u16, u16, u32)>,
    seen_foe_move: u16,
    verdict_seen: bool,
    /// `GEN3_NATIVE_TRACE` is set: log every step, command and draw.
    pub trace: bool,
    /// Main-loop steps the player's action menu has waited for the AI (see `run_controllers`).
    pub player_wait: u8,
}

impl<'e> Battle<'e> {
    /// The battle at the snapshot (the top of turn 1): its RAM, and the parity stream's seed.
    pub fn new(engine: &'e Engine, ewram: &[u8], iwram: &[u8], seed: u64) -> Battle<'e> {
        Battle {
            e: engine,
            l: engine.l,
            g: &engine.g,
            mem: Mem::new(ewram, iwram, &engine.rom),
            stream: seed,
            edges: Vec::new(),
            random_log: None,
            draws: 0,
            turns: 0,
            max_turns: 300,
            controller: None,
            on_turn: None,
            stop: None,
            player_choice: None,
            steps: 0,
            seen: None,
            seen_foe_move: 0,
            verdict_seen: false,
            trace: std::env::var_os("GEN3_NATIVE_TRACE").is_some(),
            player_wait: 0,
        }
    }

    pub fn game(&self) -> Game {
        self.e.game
    }

    pub fn emerald(&self) -> bool {
        self.e.game == Game::Emerald
    }

    pub fn firered(&self) -> bool {
        self.e.game == Game::FireRed
    }

    /// Log every `Random` draw's caller from now on.
    pub fn log_random(&mut self) {
        self.random_log = Some(Vec::new());
    }

    // --- Memory ----------------------------------------------------------------------------------

    #[inline]
    pub fn get<L: Loc>(&self, at: L) -> L::T {
        at.load(&self.mem)
    }

    #[inline]
    pub fn set<L: Loc>(&mut self, at: L, v: L::T) {
        at.store(&mut self.mem, v)
    }

    /// `x = f(x)`.
    #[inline]
    pub fn update<L: Loc>(&mut self, at: L, f: impl FnOnce(L::T) -> L::T) {
        let v = f(at.load(&self.mem));
        at.store(&mut self.mem, v)
    }

    /// The struct a pointer field or global points at.
    #[inline]
    pub fn deref<S: crate::layout::Handle>(&self, ptr: F<u32>) -> S {
        S::at(self.get(ptr), self.l)
    }

    #[inline]
    pub fn r8(&self, addr: u32) -> u8 {
        self.mem.r8(addr)
    }

    #[inline]
    pub fn r16(&self, addr: u32) -> u16 {
        self.mem.r16(addr)
    }

    #[inline]
    pub fn r32(&self, addr: u32) -> u32 {
        self.mem.r32(addr)
    }

    #[inline]
    pub fn w8(&mut self, addr: u32, v: u8) {
        self.mem.w8(addr, v)
    }

    #[inline]
    pub fn w16(&mut self, addr: u32, v: u16) {
        self.mem.w16(addr, v)
    }

    #[inline]
    pub fn w32(&mut self, addr: u32, v: u32) {
        self.mem.w32(addr, v)
    }

    /// `memcpy`.
    pub fn memcpy(&mut self, dst: u32, src: u32, n: usize) {
        self.mem.copy(dst, src, n)
    }

    /// `memset`.
    pub fn memset(&mut self, dst: u32, v: u8, n: usize) {
        self.mem.fill(dst, v, n)
    }

    /// Scratch memory for a C local whose address is taken: `n` zero bytes.
    pub fn tmp(&mut self, n: usize) -> u32 {
        self.mem.tmp(n)
    }

    pub fn tmp_bytes(&mut self, bytes: &[u8]) -> u32 {
        let a = self.mem.tmp(bytes.len().max(1));
        self.mem.write(a, bytes);
        a
    }

    pub fn tmp_u8(&mut self, v: u8) -> u32 {
        self.tmp_bytes(&[v])
    }

    pub fn tmp_u16(&mut self, v: u16) -> u32 {
        self.tmp_bytes(&v.to_le_bytes())
    }

    pub fn tmp_u32(&mut self, v: u32) -> u32 {
        self.tmp_bytes(&v.to_le_bytes())
    }

    /// A variable the layout's globals do not list (a file's `static` such as `sBattler_AI`), by
    /// name: `self.var::<u8>("sBattler_AI")`.
    pub fn var<T: crate::mem::Scalar>(&self, name: &str) -> F<T> {
        F::new(self.sym_addr(name))
    }

    /// The address of a symbol (a battle script such as `BattleScript_MoveEnd`, a ROM table such
    /// as `sCriticalHitChance`, a static variable); a function's keeps its Thumb bit.
    pub fn sym_addr(&self, name: &str) -> u32 {
        let a = self.e.addr(name);
        if a == NONE {
            self.unsupported(format!("{name} is not in this build's symbols"));
        }
        a
    }

    /// A static symbol of one object file (when several files have one of that name).
    pub fn sym_addr_in(&self, name: &str, file: &str) -> u32 {
        match self.e.sym_in(name, Some(file)) {
            Some(s) => s.addr,
            None => self.unsupported(format!("{name} of {file} is not in this build's symbols")),
        }
    }

    /// `GetMonData(mon, field)` (Emerald's two-argument form, `GetMonData2`; a `data` pointer is
    /// [`Battle::get_mon_data3`]).
    pub fn get_mon_data(&mut self, mon: u32, field: u32) -> u32 {
        self.get_mon_data3(mon, field as i32, 0)
    }

    /// `GetBoxMonData(boxMon, field)`.
    pub fn get_box_mon_data(&mut self, box_mon: u32, field: u32) -> u32 {
        self.get_box_mon_data3(box_mon, field as i32, 0)
    }

    /// `SetMonData(mon, field, &value)` for a scalar field (the value goes in scratch memory).
    pub fn set_mon_data_u32(&mut self, mon: u32, field: u32, value: u32) {
        let p = self.tmp_u32(value);
        self.set_mon_data(mon, field as i32, p)
    }

    // --- The battle script pointer ---------------------------------------------------------------

    /// `gBattlescriptCurrInstr`.
    #[inline]
    pub fn instr(&self) -> u32 {
        self.mem.r32(self.g.battlescript_curr_instr)
    }

    #[inline]
    pub fn set_instr(&mut self, a: u32) {
        self.mem.w32(self.g.battlescript_curr_instr, a)
    }

    /// `gBattlescriptCurrInstr += n`.
    #[inline]
    pub fn adv(&mut self, n: u32) {
        let a = self.instr();
        self.set_instr(a.wrapping_add(n))
    }

    /// `gBattlescriptCurrInstr[i]`.
    #[inline]
    pub fn ib(&self, i: u32) -> u8 {
        self.mem.r8(self.instr() + i)
    }

    /// `T1_READ_16(gBattlescriptCurrInstr + i)` (little-endian, unaligned).
    #[inline]
    pub fn ih(&self, i: u32) -> u16 {
        let a = self.instr() + i;
        u16::from_le_bytes([self.mem.r8(a), self.mem.r8(a + 1)])
    }

    /// `T1_READ_32` / `T1_READ_PTR(gBattlescriptCurrInstr + i)`.
    #[inline]
    pub fn iw(&self, i: u32) -> u32 {
        let a = self.instr() + i;
        u32::from_le_bytes([self.mem.r8(a), self.mem.r8(a + 1), self.mem.r8(a + 2), self.mem.r8(a + 3)])
    }

    /// Run the battle script command at `gBattlescriptCurrInstr` (`gBattleScriptingCommandsTable
    /// [*gBattlescriptCurrInstr]()`).
    pub fn exec_script_cmd(&mut self) {
        let c = self.ib(0) as usize;
        let Some((f, name)) = self.e.cmds.get(c) else { self.unsupported(format!("battle script command {c:#x} is not in the table")) };
        crate::COVERAGE[c].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self.trace {
            eprintln!("[native]   {} at {:08X}", name, self.instr());
        }
        match f {
            Some(f) => f(self),
            None => self.unsupported(format!("{name} is not ported")),
        }
    }

    /// Run the AI script command at `ptr` (`sBattleAICmdTable[*gAIScriptPtr]()`).
    pub fn exec_ai_cmd(&mut self, ptr: u32) {
        let c = self.r8(ptr) as usize;
        let Some((f, name)) = self.e.ai_cmds.get(c) else { self.unsupported(format!("AI command {c:#x} is not in the table")) };
        crate::AI_COVERAGE[c].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        match f {
            Some(f) => f(self),
            None => self.unsupported(format!("AI {name} is not ported")),
        }
    }

    // --- Function pointers -----------------------------------------------------------------------

    /// Call the `void f(void)` function at `addr` (a function pointer's value).
    pub fn call_fn(&mut self, addr: u32) {
        match self.e.funcs.get(&(addr & !1)) {
            Some(f) => f(self),
            None => {
                let name = self.e.fn_name(addr).map_or_else(|| format!("{addr:08X}"), |s| s.to_string());
                self.unsupported(format!("{name} is not ported (called through a pointer)"))
            }
        }
    }

    /// A function's address, as a C function pointer holds it (with the Thumb bit).
    pub fn fn_addr(&self, name: &str) -> u32 {
        let a = self.e.addr(name);
        if a == NONE {
            self.unsupported(format!("{name} is not in this build"));
        }
        a
    }

    /// `gBattleMainFunc = name`.
    pub fn set_main_func(&mut self, name: &str) {
        let a = self.fn_addr(name);
        self.mem.w32(self.g.battle_main_func, a);
    }

    /// Whether `gBattleMainFunc` is `name`.
    pub fn main_func_is(&self, name: &str) -> bool {
        self.mem.r32(self.g.battle_main_func) & !1 == self.e.addr(name) & !1
    }

    // --- Random ----------------------------------------------------------------------------------

    /// `Random()`, from the parity stream: `caller` is the C function the call is in.
    #[inline]
    pub fn random(&mut self, caller: &'static str) -> u16 {
        let z = native_core::splitmix64(&mut self.stream);
        let v = parity_state(z, &self.edges);
        let s = v.wrapping_mul(1_103_515_245).wrapping_add(24_691);
        self.mem.w32(self.g.rng_value, s);
        self.draws += 1;
        if self.trace {
            eprintln!("[native]   Random() = {:#06x} in {caller}", s >> 16);
        }
        if let Some(log) = &mut self.random_log {
            log.push(caller);
        }
        (s >> 16) as u16
    }

    // --- Stopping --------------------------------------------------------------------------------

    /// Something the port does not cover: stop the battle here (the emulator plays it instead).
    #[cold]
    #[track_caller]
    pub fn unsupported(&self, why: impl Into<String>) -> ! {
        std::panic::panic_any(UnsupportedPanic(why.into()))
    }

    // --- The controller (the simulator's side) ---------------------------------------------------

    pub(crate) fn with_controller<R>(&mut self, f: impl FnOnce(&mut dyn Controller<Battle<'e>>, &Battle<'e>) -> R) -> R {
        let mut c = self.controller.take().expect("a controller");
        let r = f(c.as_mut(), self);
        self.controller = Some(c);
        r
    }

    /// Tell the controller something happened; it may stop the battle.
    pub fn emit(&mut self, event: Event) {
        if std::env::var_os("GEN3_NATIVE_TRACE").is_some() {
            eprintln!("[native] event {event:?}");
        }
        let go_on = self.with_controller(|c, b| c.event(b, &event));
        if !go_on && self.stop.is_none() {
            self.stop = Some(Stop::Controller);
        }
    }

    /// The player's move for the turn (`None`: stop the battle).
    pub fn choose_move(&mut self) -> Option<Choice> {
        self.with_controller(|c, b| c.choose_move(b))
    }

    /// A level-up offers `new_move` with every slot full: the slot to forget, or `None`.
    pub fn controller_learn_move(&mut self, new_move: u16) -> Option<u8> {
        self.with_controller(|c, b| c.learn_move(b, new_move))
    }

    /// Stop the battle (the controller said so) once the current step returns.
    pub fn request_stop(&mut self) {
        if self.stop.is_none() {
            self.stop = Some(Stop::Controller);
        }
    }

    // --- The main loop ---------------------------------------------------------------------------

    /// The battle's turn counter (`gBattleResults.battleTurnCounter`).
    pub fn turn_counter(&self) -> u8 {
        self.get(self.battle_results().battle_turn_counter())
    }

    /// Damage and healing events from HP changes since the last step, read as the emulator's
    /// driver reads them (`Gen3::frame`: the attacker, `gCurrentMove`, `gBattleMoveDamage`,
    /// `gCritMultiplier`).
    fn watch(&mut self) {
        let my_hp = self.get(self.battle_mons(0).hp());
        let foe_hp = self.get(self.battle_mons(1).hp());
        let foe_slot = self.get(self.battler_party_indexes(1));
        // A switch-in changes the slot first and the Pokémon's data a step later: HP is compared
        // for the same Pokémon only (the emulator's driver waits for a steady reading).
        let foe_pid = self.get(self.battle_mons(1).personality());
        if let Some((pm, ps, pf, pp)) = self.seen {
            let ps = if pp == foe_pid { ps } else { u16::MAX - 1 };
            let by_me = self.get(self.battler_attacker()) == 0;
            let mv = self.get(self.current_move());
            let damage = (self.get(self.battle_move_damage()) as i32).clamp(0, u16::MAX as i32) as u16;
            let crit = self.get(self.crit_multiplier()) == 2;
            if my_hp < pm {
                let dmg = pm - my_hp;
                let attack = !by_me && damage > 0 && dmg == damage.min(pm);
                self.emit(Event::Damage { on_player: true, amount: dmg, hp_after: my_hp, by_move: if attack { mv } else { 0 }, crit: attack && crit });
            } else if my_hp > pm {
                self.emit(Event::Heal { on_player: true, hp_after: my_hp });
            }
            if ps == foe_slot && foe_hp < pf {
                let dmg = pf - foe_hp;
                let attack = by_me && damage > 0 && dmg == damage.min(pf);
                self.emit(Event::Damage { on_player: false, amount: dmg, hp_after: foe_hp, by_move: if attack { mv } else { 0 }, crit: attack && crit });
            } else if ps == foe_slot && foe_hp > pf {
                self.emit(Event::Heal { on_player: false, hp_after: foe_hp });
            } else if ps != foe_slot && ps != u16::MAX - 1 {
                self.emit(Event::FoeSentOut { slot: foe_slot as u8 });
            }
        }
        self.seen = Some((my_hp, foe_slot, foe_hp, foe_pid));
        // The enemy's move once its choice is taken in (`Gen3::foe_choice`).
        let fm = self.get(self.chosen_move_by_battler(1));
        if fm != self.seen_foe_move {
            self.seen_foe_move = fm;
            if fm != 0 {
                self.emit(Event::FoeChose { move_id: fm });
            }
        }
        if self.get(self.battle_outcome()) != 0 && !self.verdict_seen {
            self.verdict_seen = true;
            self.emit(Event::Changed);
        }
    }

    /// Play the battle from the snapshot until it ends, the controller stops it, the turn cap, or
    /// something the port does not cover.
    pub fn run(&mut self, controller: Box<dyn Controller<Battle<'e>> + 'e>) -> Stop {
        self.controller = Some(controller);
        quiet_unsupported_panics();
        IN_NATIVE.with(|f| f.set(true));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run_inner()));
        IN_NATIVE.with(|f| f.set(false));
        match r {
            Ok(stop) => stop,
            Err(payload) => Stop::Unsupported(match payload.downcast::<UnsupportedPanic>() {
                Ok(u) => u.0,
                Err(p) => match p.downcast::<String>() {
                    Ok(s) => format!("panic: {s}"),
                    Err(p) => match p.downcast::<&'static str>() {
                        Ok(s) => format!("panic: {s}"),
                        Err(_) => "panic".into(),
                    },
                },
            }),
        }
    }

    fn run_inner(&mut self) -> Stop {
        let trace = std::env::var_os("GEN3_NATIVE_TRACE").is_some();
        let htass = self.fn_addr("HandleTurnActionSelectionState") & !1;
        let ends: Vec<u32> = ["HandleEndTurn_FinishBattle", "FreeResetData_ReturnToOvOrDoEvolutions", "ReturnFromBattleToOverworld"]
            .iter()
            .map(|n| self.e.addr(n) & !1)
            .collect();
        let mut last_turn: Option<u8> = None;
        let mut steps_this_turn = 0u32;
        self.watch();
        loop {
            if let Some(s) = self.stop.take() {
                return s;
            }
            let main = self.mem.r32(self.g.battle_main_func);
            if main & !1 == htass {
                let t = self.turn_counter();
                if last_turn != Some(t) {
                    last_turn = Some(t);
                    steps_this_turn = 0;
                    self.turns = t as u32 + 1;
                    if self.turns > self.max_turns {
                        return Stop::TurnCap;
                    }
                    if let Some(mut hook) = self.on_turn.take() {
                        hook(self);
                        self.on_turn = Some(hook);
                    }
                    if trace {
                        eprintln!("[native] turn {} starts (draws {})", self.turns, self.draws);
                    }
                    self.emit(Event::TurnStart);
                    if let Some(s) = self.stop.take() {
                        return s;
                    }
                }
            }
            if ends.contains(&(main & !1)) {
                return Stop::Ended;
            }
            if trace {
                eprintln!("[native] step {}: {}", self.steps, self.e.fn_name(main).unwrap_or("?"));
            }
            self.call_fn(main);
            self.run_controllers();
            self.watch();
            self.steps += 1;
            steps_this_turn += 1;
            if steps_this_turn > STEPS_PER_TURN {
                let name = self.e.fn_name(self.mem.r32(self.g.battle_main_func)).unwrap_or("?").to_string();
                self.unsupported(format!("the battle is stuck in {name}"));
            }
        }
    }
}

thread_local! {
    /// This thread is inside [`Battle::run`].
    static IN_NATIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Keep the panic hook quiet about panics inside [`Battle::run`] (they hand the battle over; set
/// `GEN3_NATIVE_PANICS` to see the ones that are port bugs); other panics are reported as before.
pub fn quiet_unsupported_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if IN_NATIVE.with(|f| f.get())
                && (info.payload().downcast_ref::<UnsupportedPanic>().is_some() || std::env::var_os("GEN3_NATIVE_PANICS").is_none())
            {
                return;
            }
            prev(info)
        }));
    });
}
