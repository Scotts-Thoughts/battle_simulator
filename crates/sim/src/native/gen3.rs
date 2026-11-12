//! Emerald and FireRed battles on the native engine (`gen3_native`) instead of the emulator
//! (PLAN-native-gen1-4.md, Generation 3). The battle starts from the snapshot's RAM and its
//! battle-logic `Random()` calls draw from the parity stream the emulator's parity mode gives the
//! same run (`emu::gba::HookKind::Parity`), so the two play the same battle.
//!
//! [`check`] plays runs both ways and compares the `Random` callers call by call, the battle's
//! memory at every turn start (the battle globals, the battle's heap blocks and both parties,
//! byte for byte, display state and timing noise masked), and the turn logs.

use super::{Checked, Divergence, Host, Recorder, Shared, Unsupported, stream_seed};
use crate::backend::BattleState;
use crate::driver::{Driver, Outcome, RngMode, RunRecord, TurnLog};
use crate::game::{Game, GameKind};
use crate::gen3::Gen3;
use crate::rng::Rng;
use anyhow::{Context, Result, anyhow, bail};
use emu::gba::{Gba, GbaMem};
use gen3::addrs::*;
use gen3_native::{Battle, Engine, Stop};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// The engine and the Generation 3 backend (for reading the battle the strategy sees).
pub struct Native {
    pub engine: Engine,
    pub gen3: Gen3,
    /// The battle memory the checks compare (name, address, length), apart from the heap blocks.
    pub regions: Vec<(String, u32, u32)>,
}

/// Globals that are display, sound, input, link or timing state (not compared).
const DISPLAY: &[&str] = &[
    "gBattle_BG", "gBattle_WIN", "gBattlerSpriteIds", "gHealthboxSpriteIds", "gBattleSpritesDataPtr", "gBattleControllerData",
    "gBattlerControllerFuncs", "gBattleTextBuff", "gDisplayedStringBattle", "gDoingBattleAnim", "gBattlerStatusSummaryTaskId",
    "gBattlerInMenuId", "gMultiUsePlayerCursor", "gActionSelectionCursor", "gMoveSelectionCursor", "gPlayerDpadHoldFrames",
    "gBattleAnim", "gMonSpritesGfxPtr", "gLinkBattle", "gPreBattleCallback1", "gUnusedBattleMainVar", "sFlickerArray",
    "gBattleMsgDataPtr", "sBattleMsgDataPtr", "gRngValue", "sRandCount", "gRng2Value", "gMain", "gMultiuseSpriteTemplate",
    "sMonSpritesGfxManager", "sLinkSendTaskId", "sLinkReceiveTaskId", "sUnused", "gUnusedControllerStruct", "gBattleControllerOpponent",
    "sUnknownDebugSpriteDataBuffer", "sMultiPartnerPartyBuffer", "gMultiPartnerParty", "gBattleTerrain", "gIntroSlideFlags",
    "gBattleBufferA", "gBattleBufferB", "sBattleBuffersTransferData", "gSaveBlock", "gTrainerBattleOpponent",
];

fn is_display(name: &str) -> bool {
    DISPLAY.iter().any(|p| name.starts_with(p))
}

impl Native {
    pub fn load(game: &Game) -> Result<Native> {
        if game.generation() != 3 {
            bail!("this native engine is Generation 3's; this is {}", game.kind.title());
        }
        let gen3 = Gen3::load(game.kind, &game.rom, &game.paths)?;
        let syms_text = std::fs::read_to_string(&game.paths.sym).with_context(|| format!("reading {}", game.paths.sym.display()))?;
        let which = if game.kind == GameKind::Emerald { gen3_native::Game::Emerald } else { gen3_native::Game::FireRed };
        let engine = Engine::new(which, &game.rom, &syms_text, gen3.addrs.mon_codec.encrypted).map_err(|e| anyhow!(e))?;
        // The battle files' variables in RAM, and the parties.
        let mut regions = Vec::new();
        let files = gen3_native::callers::FILES;
        for (name, v) in &engine.syms {
            for s in v {
                let ram = matches!(s.addr >> 24, 0x02 | 0x03);
                let ours = s.file.as_deref().is_some_and(|f| files.contains(&f) || f == "random.o" || f == "recorded_battle.o")
                    || gen3_native::layout::GLOBALS.iter().any(|(_, c)| c.contains(&name.as_str()));
                if ram && ours && !s.function && s.size > 0 && !is_display(name) {
                    regions.push((name.clone(), s.addr, s.size));
                }
            }
        }
        regions.sort_by_key(|r| r.1);
        regions.dedup_by_key(|r| r.1);
        Ok(Native { engine, gen3, regions })
    }
}

/// The snapshot's RAM, which every native run of a driver starts from, and where its heap blocks
/// are.
pub struct Start {
    pub ewram: Arc<Vec<u8>>,
    pub iwram: Arc<Vec<u8>>,
    /// `gBattleStruct` and the blocks `gBattleResources` points at: (name, address, length).
    pub heap: Vec<(String, u32, u32)>,
}

impl Start {
    pub fn of(native: &Native, driver: &Driver) -> Result<Start> {
        let mut m = driver.game.machine(driver.machine)?;
        m.restore(driver.snapshot);
        let g = m.as_any().downcast_ref::<Gba>().ok_or_else(|| anyhow!("not a Game Boy Advance machine"))?;
        let t = g.read_u32(native.gen3.addrs.gBattleTypeFlags);
        if t & BATTLE_TYPE_DOUBLE != 0 {
            bail!("double battles are not ported to the native engine");
        }
        let l = native.engine.l;
        let gl = &native.engine.g;
        let mut heap = vec![("gBattleStruct".to_string(), g.read_u32(gl.battle_struct), l.battle_struct.sizeof)];
        let res = g.read_u32(gl.battle_resources);
        let r = &l.battle_resources;
        for (name, off, size) in [
            ("gBattleResources->flags", r.flags, l.resource_flags.sizeof),
            ("gBattleResources->battleScriptsStack", r.battle_scripts_stack, l.battle_scripts_stack.sizeof),
            ("gBattleResources->battleCallbackStack", r.battle_callback_stack, l.battle_callbacks_stack.sizeof),
            ("gBattleResources->beforeLvlUp", r.before_lvl_up, l.stats_array.sizeof),
            ("gBattleResources->ai", r.ai, l.ai_thinking_struct.sizeof),
            ("gBattleResources->battleHistory", r.battle_history, l.battle_history.sizeof),
            ("gBattleResources->AI_ScriptsStack", r.ai_scripts_stack, l.battle_scripts_stack.sizeof),
        ] {
            heap.push((name.to_string(), g.read_u32(res + off), size));
        }
        heap.push(("*gBattleResources".to_string(), res, l.battle_resources.sizeof));
        heap.retain(|(_, a, n)| matches!(a >> 24, 0x02 | 0x03) && *n != gen3_native::mem::NONE);
        Ok(Start { ewram: Arc::new(g.ewram().to_vec()), iwram: Arc::new(g.iwram().to_vec()), heap })
    }
}

/// A native battle's memory as the backend's readers see it.
struct NativeMem<'a, 'e>(&'a Battle<'e>);

impl GbaMem for NativeMem<'_, '_> {
    fn read_u8(&self, addr: u32) -> u8 {
        let m = &self.0.mem;
        let off = (addr & 0x00FF_FFFF) as usize;
        match addr >> 24 {
            0x02 => m.ewram.get(off & 0x3_FFFF).copied().unwrap_or(0),
            0x03 => m.iwram.get(off & 0x7FFF).copied().unwrap_or(0),
            0x08..=0x0D => m.rom.get((addr & 0x01FF_FFFF) as usize).copied().unwrap_or(0),
            _ => 0,
        }
    }
}

impl<'e> Host<Battle<'e>> for Native {
    fn state(&self, b: &Battle<'e>) -> BattleState {
        self.gen3.state_at(&NativeMem(b))
    }

    fn my_hp(&self, b: &Battle<'e>) -> u16 {
        b.get(b.battle_mons(0).hp())
    }

    fn foes_left(&self, b: &Battle<'e>) -> u8 {
        gen3::state::foes_left(&NativeMem(b), &self.gen3.addrs)
    }

    fn ended(&self, b: &Battle<'e>) -> Option<Outcome> {
        match b.get(b.battle_outcome()) {
            0 => None,
            B_OUTCOME_WON => Some(Outcome::Win),
            B_OUTCOME_DREW => Some(Outcome::Draw),
            _ => Some(Outcome::Loss),
        }
    }

    fn foe_move(&self, b: &Battle<'e>) -> u16 {
        let mv = b.get(b.chosen_move_by_battler(1));
        let moves: [u16; 4] = std::array::from_fn(|i| b.get(b.battle_mons(1).moves(i)));
        if mv != 0 && moves.contains(&mv) { mv } else { 0 }
    }

    fn party_moves(&self, b: &Battle<'e>) -> [u16; 4] {
        let slot = b.get(b.battler_party_indexes(0)) as u32;
        let mem = NativeMem(b);
        let m = gen3::mon::Mon::read(&mem.read_bytes(self.gen3.addrs.gPlayerParty + slot * gen3::mon::MON_SIZE as u32, gen3::mon::MON_SIZE), self.gen3.addrs.mon_codec);
        m.moves
    }

    fn turns(&self, b: &Battle<'e>) -> u32 {
        b.turns
    }

    fn max_turns(&self, b: &Battle<'e>) -> u32 {
        b.max_turns
    }
}

/// Boundary values for test streams: half the `Random()` values become one of these (the
/// thresholds `% 100`, `& 0xFF`, `% 16`... compare with land on or next to them), the other half
/// stay as drawn.
pub const BOUNDARY_EDGES: &[u16] = &[
    0, 1, 2, 3, 0xFFFF, 0xFFFE, 0x00FF, 0x0100, 0x7FFF, 0x8000, 99, 100, 101, 199, 200, 299, 300, 9, 10, 11, 19, 20, 29, 30, 49, 50, 51,
    0xFF00, 0xFFFC, 15, 16, 17, 31, 32, 63, 64, 127, 128, 0x7F, 0x80, 25, 24, 26, 33, 34, 66, 67, 69, 70, 71,
];

/// The battle of run `index` at the snapshot, with the stream and the turn-1 Quick Claw roll the
/// emulator's parity mode gives it (`Gen3::seed`).
pub fn new_battle<'e>(native: &'e Native, start: &Start, driver: &Driver, index: u64) -> Battle<'e> {
    let mut rng = Rng::for_run(driver.master_seed, index);
    let seed = rng.next_u64();
    debug_assert_eq!(seed, stream_seed(driver.master_seed, index));
    let mut b = Battle::new(&native.engine, &start.ewram, &start.iwram, seed);
    let rtn = (rng.next_u64() >> 48) as u16;
    b.set(b.random_turn_number(), rtn);
    b.max_turns = driver.config.max_turns;
    b
}

/// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
pub fn run(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
    run_with(native, driver, start, index, false, |_| {}).map(|(r, _)| r)
}

/// [`run`], with a hook at the top of every turn, returning the battle's `Random` callers.
pub fn run_with(
    native: &Native,
    driver: &Driver,
    start: &Start,
    index: u64,
    edges: bool,
    mut on_turn: impl FnMut(&Battle) + 'static,
) -> Result<(RunRecord, Vec<&'static str>), Unsupported> {
    let mut battle = new_battle(native, start, driver, index);
    if edges {
        battle.edges = BOUNDARY_EDGES.to_vec();
    }
    battle.log_random();
    battle.on_turn = Some(Box::new(move |b: &Battle| on_turn(b)));
    let recorder = Rc::new(RefCell::new(Recorder::new(native, driver, index)));
    let stop = battle.run(Box::new(Shared(recorder.clone())));
    let log = battle.random_log.take().unwrap_or_default();
    battle.controller = None;
    if let Stop::Unsupported(why) = &stop {
        return Err(Unsupported(why.clone(), log));
    }
    let recorder = Rc::try_unwrap(recorder).ok().expect("the battle gave the controller back").into_inner();
    Ok((recorder.finish(&battle, stop), log))
}

// --- native-check -----------------------------------------------------------------------------

/// The compared memory at one turn start: each region's bytes, in [`regions`]'s order.
#[derive(Clone)]
pub struct TurnMemory {
    pub bytes: Vec<Vec<u8>>,
    /// `Random` draws so far (native only).
    pub draws: u64,
}

/// Every compared region: the battle variables, the heap blocks, the parties.
pub fn regions(native: &Native, start: &Start) -> Vec<(String, u32, u32)> {
    let mut r = native.regions.clone();
    r.extend(start.heap.iter().cloned());
    r
}

fn capture(mem: &impl GbaMem, regions: &[(String, u32, u32)], draws: u64) -> TurnMemory {
    TurnMemory { bytes: regions.iter().map(|(_, a, n)| mem.read_bytes(*a, *n as usize)).collect(), draws }
}

/// Bytes that depend on timing: (region, offset) pairs that differ between plays of the same
/// parity runs with different waits at the menus.
pub fn timing_noise(native: &Native, driver: &Driver, start: &Start, runs: &[u64]) -> Result<Vec<Vec<bool>>> {
    let regs = regions(native, start);
    let mut noise: Vec<Vec<bool>> = regs.iter().map(|(_, _, n)| vec![false; *n as usize]).collect();
    for &i in runs {
        let mut plays = Vec::new();
        for delay in [None, Some(120u16), Some(37)] {
            let d = Driver { config: crate::driver::RunConfig { max_delay: delay, keep_log: false, ..driver.config.clone() }, ..*driver };
            plays.push(emulator_run(native, &d, start, i, false)?.1);
        }
        for other in &plays[1..] {
            for (a, b) in plays[0].iter().zip(other.iter()) {
                for (k, (x, y)) in a.bytes.iter().zip(b.bytes.iter()).enumerate() {
                    for (j, (p, q)) in x.iter().zip(y.iter()).enumerate() {
                        if p != q {
                            noise[k][j] = true;
                        }
                    }
                }
            }
        }
    }
    Ok(noise)
}

/// The emulator's run in parity mode: the record, the memory at each turn start, and the
/// battle-logic `Random` callers (by function).
pub fn emulator_run(native: &Native, driver: &Driver, start: &Start, index: u64, edges: bool) -> Result<(RunRecord, Vec<TurnMemory>, Vec<String>)> {
    if driver.config.rng != RngMode::Parity {
        bail!("the comparison needs a parity-mode driver");
    }
    let regs = regions(native, start);
    let mut m = driver.emulator();
    {
        let g = m.as_any_mut().downcast_mut::<Gba>().expect("a Game Boy Advance machine");
        g.set_parity_log(true);
        if edges {
            g.set_parity_edges(BOUNDARY_EDGES);
        }
    }
    let a = native.gen3.addrs.clone();
    let htass = native.engine.addr("HandleTurnActionSelectionState") & !1;
    let turns = RefCell::new(Vec::<TurnMemory>::new());
    let last = RefCell::new(None::<u8>);
    let take = |g: &Gba| {
        let main = g.read_u32(a.gBattleMainFunc) & !1;
        let t = g.read_u8(a.gBattleResults + RESULTS_TURN_COUNTER);
        if main == htass && *last.borrow() != Some(t) {
            *last.borrow_mut() = Some(t);
            turns.borrow_mut().push(capture(&g.view(), &regs, 0));
        }
    };
    driver.begin(m.as_mut(), index);
    take(m.as_any().downcast_ref::<Gba>().expect("a Game Boy Advance machine"));
    let mut hook = |mm: &dyn emu::Machine, _: &crate::driver::RunProgress| {
        take(mm.as_any().downcast_ref::<Gba>().expect("a Game Boy Advance machine"));
        true
    };
    let rec = driver.run(m.as_mut(), index, Some(&mut hook));
    let g = m.as_any_mut().downcast_mut::<Gba>().expect("a Game Boy Advance machine");
    let calls = g
        .take_parity_calls()
        .into_iter()
        .filter(|c| c.taken)
        .map(|c| {
            let n = native.gen3.function_at(c.lr);
            let n = n.split('+').next().unwrap_or(&n);
            // The port's tags are the stp builds' names.
            gen3_native::rom::RENAMES.iter().find(|(_, theirs)| *theirs == n).map_or(n, |(ours, _)| ours).to_string()
        })
        .collect();
    Ok((rec, turns.into_inner(), calls))
}

/// Bytes the game fills from uninitialised stack memory: a switch-in's `BattlePokemon` is built
/// in a local of the controller (`CopyPlayerMonData`), whose `unknown` byte and the nickname's
/// bytes after its terminator are whatever the stack held.
fn stack_garbage(region: &str, off: usize) -> bool {
    region == "gBattleMons" && matches!(off % 0x58, 0x23 | 0x30..=0x3A)
}

fn name_of(regs: &[(String, u32, u32)], k: usize, off: usize) -> String {
    format!("{}+{off:#x}", regs[k].0)
}

/// Compare run `index` played both ways (`edges`: with boundary-heavy streams on both sides).
pub fn check_with(native: &Native, driver: &Driver, start: &Start, noise: &[Vec<bool>], index: u64, edges: bool) -> Result<Checked> {
    let (emu_rec, emu_turns, emu_calls) = emulator_run(native, driver, start, index, edges)?;
    let regs = Arc::new(regions(native, start));
    let native_turns = Arc::new(Mutex::new(Vec::<TurnMemory>::new()));
    let (sink, r2) = (native_turns.clone(), regs.clone());
    let hook = move |b: &Battle| {
        sink.lock().unwrap().push(capture(&NativeMem(b), &r2, b.draws));
    };
    let (nat_rec, nat_calls, unsupported) = match run_with(native, driver, start, index, edges, hook) {
        Ok((rec, calls)) => (Some(rec), calls, None),
        Err(Unsupported(why, calls)) => (None, calls, Some(why)),
    };
    let nat_turns = native_turns.lock().unwrap().clone();
    let differ = |turn: u32, what: String| Ok(Checked::Differs(Divergence { run: index, turn, what }));

    for (t, (a, b)) in emu_turns.iter().zip(nat_turns.iter()).enumerate() {
        let mut d = Vec::new();
        'regions: for (k, (x, y)) in a.bytes.iter().zip(b.bytes.iter()).enumerate() {
            for (j, (p, q)) in x.iter().zip(y.iter()).enumerate() {
                if p != q && !noise.get(k).and_then(|n| n.get(j)).copied().unwrap_or(false) && !stack_garbage(&regs[k].0, j) {
                    d.push(format!("{} ({p:02x}/{q:02x})", name_of(&regs, k, j)));
                    if d.len() >= 12 {
                        break 'regions;
                    }
                }
            }
        }
        if !d.is_empty() {
            let before = nat_turns.get(t.wrapping_sub(1)).map_or(0, |x| x.draws) as usize;
            let calls = nat_calls.get(before..b.draws as usize).map(|c| c.join(", ")).unwrap_or_default();
            return differ(t as u32 + 1, format!("memory at the top of turn {} (game/native): {}; native draws in the turn before: [{calls}]", t + 1, d.join(", ")));
        }
    }
    for (i, (a, b)) in emu_calls.iter().zip(nat_calls.iter()).enumerate() {
        if a != b {
            return differ(0, format!("Random call {} came from {a} in the game, {b} natively (calls before: {})", i + 1, nat_calls[i.saturating_sub(6)..i].join(", ")));
        }
    }
    if nat_calls.len() > emu_calls.len() {
        return differ(0, format!("{} Random calls natively, {} in the game", nat_calls.len(), emu_calls.len()));
    }
    let Some(nat_rec) = nat_rec else {
        let why = unsupported.unwrap_or_default();
        return Ok(Checked::Unsupported(format!("{why} (after {} matching Random calls)", nat_calls.len())));
    };
    for (a, b) in emu_rec.log.iter().zip(nat_rec.log.iter()) {
        let hits = |l: &TurnLog| l.hits.iter().map(|h| (h.on_me, h.damage, h.crit, h.move_id)).collect::<Vec<_>>();
        if (a.my_move, a.foe_move) != (b.my_move, b.foe_move) || hits(a) != hits(b) {
            return differ(a.turn, format!("turn {}: game {}/{} hits {:?}, native {}/{} hits {:?}", a.turn, a.my_move, a.foe_move, hits(a), b.my_move, b.foe_move, hits(b)));
        }
    }
    let key = |r: &RunRecord| (r.outcome, r.turns, r.my_hp, r.foe_slot, r.foes_left);
    if key(&emu_rec) != key(&nat_rec) {
        return differ(
            nat_rec.turns,
            format!(
                "result: game {:?} in {} turns ({} HP left, foe #{} out, {} left), native {:?} in {} turns ({} HP, foe #{}, {} left)",
                emu_rec.outcome, emu_rec.turns, emu_rec.my_hp, emu_rec.foe_slot + 1, emu_rec.foes_left,
                nat_rec.outcome, nat_rec.turns, nat_rec.my_hp, nat_rec.foe_slot + 1, nat_rec.foes_left
            ),
        );
    }
    if nat_calls.len() != emu_calls.len() {
        return differ(nat_rec.turns, format!("{} Random calls natively, {} in the game", nat_calls.len(), emu_calls.len()));
    }
    Ok(Checked::Same { turns: nat_rec.turns, calls: nat_calls.len() })
}

/// [`check_with`] on runs `range`, `threads` at a time, in run order (boundary-heavy streams with
/// `BATTLESIM_SWEEP_EDGES=1`).
pub fn check_many(native: &Native, driver: &Driver, start: &Start, range: std::ops::Range<u64>, threads: usize) -> Result<Vec<(u64, Checked)>> {
    use rayon::prelude::*;
    let edges = std::env::var_os("BATTLESIM_SWEEP_EDGES").is_some();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    let noise = timing_noise(native, driver, start, &[range.start])?;
    Ok(pool.install(|| {
        range
            .into_par_iter()
            .map(|i| (i, check_with(native, driver, start, &noise, i, edges).unwrap_or_else(|e| Checked::Unsupported(format!("error: {e:#}")))))
            .collect()
    }))
}
