//! Platinum battles on the native engine (`gen4_native`) instead of the emulator
//! (PLAN-native-gen1-4.md, Generation 4). Generation 4's battle has its own LCG, seeded at the
//! snapshot with the run's seed and Quick Claw rolls (`Gen4::seed`), and moved only by battle
//! logic: the native battle starts from the snapshot's memory with the same values, so it is the
//! emulator's battle of the same (seed, index) draw for draw, in authentic mode (and parity mode,
//! which is authentic mode on Generation 4).
//!
//! [`check`] plays runs both ways and compares the battle context, the battle's `BattleSystem`
//! fields and the parties at every turn start (the LCG state among them), and the turn logs.

use super::{Checked, Divergence, Host, Recorder, Shared, Unsupported};
use crate::backend::BattleState;
use crate::driver::{Driver, Outcome, RngMode, RunRecord, TurnLog};
use crate::game::Game;
use crate::gen4::Gen4;
use crate::rng::Rng;
use anyhow::{Context, Result, anyhow, bail};
use emu::nds::{NdsMem, main_ram_of};
use gen4::addrs::*;
use gen4::nitro::{NdsRom, narc};
use gen4::state::BattlePtrs;
use gen4_native::battle::{BS_TAIL, Bs, BsTail, Trainer, TrainerInfo};
use gen4_native::ctx::{BATTLE_CONTEXT_SIZE, BattleContext, MoveTable};
use gen4_native::pokemon::{MON_SIZE, Party, Pokemon};
use gen4_native::{Battle, Engine, Rom, Stop};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// The engine and the Platinum backend (for reading the battle the strategy sees).
pub struct Native {
    pub engine: Engine,
    pub gen4: Gen4,
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// The first of `paths` the ROM has.
fn file<'a>(rom: &NdsRom<'a>, paths: &[&str]) -> Result<&'a [u8]> {
    for p in paths {
        if rom.has_file(p) {
            return rom.file(p);
        }
    }
    bail!("the ROM has none of {paths:?}")
}

/// The ROM data the engine reads, through the `gen4` crate.
pub fn read_rom(g: &Gen4) -> Result<Rom> {
    let version = g.data.version.ok_or_else(|| anyhow!("not a Generation 4 ROM"))?;
    let hgss = version.hgss();
    // (Platinum path, HeartGold/SoulSilver path)
    let pick = |pt: &'static str, hg: &'static str| if hgss { hg } else { pt };
    let rom = NdsRom::parse(&g.rom)?;
    let code = gen4::rom::Code::load(&rom, version.battle_overlay())?;

    let moves = narc(file(&rom, &[pick("poketool/waza/pl_waza_tbl.narc", "a/0/1/1")])?)?
        .iter()
        .map(|m| {
            let b = |i: usize| m.get(i).copied().unwrap_or(0);
            MoveTable {
                effect: u16::from_le_bytes([b(0), b(1)]),
                class: b(2),
                power: b(3),
                type_: b(4),
                accuracy: b(5),
                pp: b(6),
                effect_chance: b(7),
                range: u16::from_le_bytes([b(8), b(9)]),
                priority: b(10) as i8,
                flags: b(11),
                contest: [b(12), b(13), b(14), b(15)],
            }
        })
        .collect();
    let item_records: Vec<Vec<u8>> = narc(file(&rom, &[pick("itemtool/itemdata/pl_item_data.narc", "a/0/1/7")])?)?.iter().map(|r| r.to_vec()).collect();
    let item_record_of = code.bytes(g.syms.require(pick("sItemArchiveIDs", "sItemNarcIds"))?)?.chunks_exact(8).map(|e| le16(e, 0)).collect();
    let personal = narc(file(&rom, &[pick("poketool/personal/pl_personal.narc", "a/0/0/2")])?)?.iter().map(|r| r.to_vec()).collect();
    let exp_tables = g.data.exp_tables.clone();
    let learnsets = narc(file(&rom, &[pick("poketool/personal/wotbl.narc", "a/0/3/3")])?)?
        .iter()
        .map(|t| t.chunks_exact(2).map(|v| le16(v, 0)).take_while(|&e| e != 0xFFFF).collect())
        .collect();
    let type_chart = code.bytes(g.syms.require(pick("sTypeMatchupMultipliers", "sTypeEffectiveness"))?)?.chunks_exact(3).map(|r| [r[0], r[1], r[2]]).collect();
    let words = |f: &[u8]| f.chunks_exact(4).map(|w| le32(w, 0) as i32).collect::<Vec<i32>>();
    let mut scripts = HashMap::new();
    for (id, path) in [
        // The same NARC ids in both games.
        (gen4_native::consts::NARC_INDEX_BATTLE__SKILL__WAZA_SEQ, pick("battle/skill/waza_seq.narc", "a/0/0/0")),
        (gen4_native::consts::NARC_INDEX_BATTLE__SKILL__SUB_SEQ, pick("battle/skill/sub_seq.narc", "a/0/0/1")),
        (gen4_native::consts::NARC_INDEX_BATTLE__SKILL__BE_SEQ, pick("battle/skill/be_seq.narc", "a/0/3/0")),
    ] {
        scripts.insert(id, narc(file(&rom, &[path])?)?.iter().map(|f| words(f)).collect());
    }
    // The AI script: gTrainerAITable to the end of its overlay.
    let ai = g.syms.require(pick("gTrainerAITable", "ov10_02220AAC"))?;
    let ai_overlay = ai.overlay.ok_or_else(|| anyhow!("gTrainerAITable is not in an overlay"))? as u32;
    let (ovl, data) = rom.overlay(ai_overlay)?;
    let off = (ai.start() - ovl.ram_address) as usize;
    let ai_script = data.get(off..).ok_or_else(|| anyhow!("gTrainerAITable lies outside its overlay"))?.chunks_exact(4).map(|w| le32(w, 0)).collect();
    let trainer_messages = narc(file(&rom, &[pick("poketool/trmsg/trtbl.narc", "a/0/5/7")])?)?
        .first()
        .map(|t| t.chunks_exact(4).map(|e| (le16(e, 0), le16(e, 2))).collect())
        .unwrap_or_default();
    let weights = |p: &str| -> Result<Vec<i32>> {
        let files = narc(file(&rom, &[p])?)?;
        Ok(files.get(1).map(|w| w.chunks_exact(4).map(|v| le32(v, 0) as i32).collect()).unwrap_or_default())
    };
    let names = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    Ok(Rom {
        game: match g.kind {
            crate::game::GameKind::HeartGold => gen4_native::Game::HeartGold,
            crate::game::GameKind::SoulSilver => gen4_native::Game::SoulSilver,
            _ => gen4_native::Game::Platinum,
        },
        moves,
        item_records,
        item_record_of,
        personal,
        exp_tables,
        learnsets,
        type_chart,
        scripts,
        battle_command_names: if hgss { gen4_native::script::hgss_command_names() } else { names(gen4_native::script::table::PLATINUM) },
        ai_script,
        ai_script_base: ai.start(),
        ai_command_names: names(gen4_native::ai_table::PLATINUM),
        trainer_messages,
        weights: [
            weights(pick("application/zukanlist/zkn_data/zukan_data.narc", "a/0/7/4"))?,
            weights(pick("application/zukanlist/zkn_data/zukan_data_gira.narc", "a/2/1/4"))?,
        ],
        encrypted_mons: g.addrs.mon_codec == gen4::mon::Codec::Encrypted,
    })
}

impl Native {
    pub fn load(game: &Game) -> Result<Native> {
        if game.generation() != 4 {
            bail!("this native engine is Generation 4's; this is {}", game.kind.title());
        }
        let gen4 = Gen4::load(game.kind, &game.rom, &game.paths)?;
        let rom = read_rom(&gen4).context("reading the ROM for the native engine")?;
        let engine = Engine::new(rom).map_err(|e| anyhow!(e))?;
        Ok(Native { engine, gen4 })
    }
}

/// The snapshot's battle, as the engine's structures, plus the main RAM it came from.
pub struct Start {
    pub ptrs: BattlePtrs,
    pub ctx: Box<BattleContext>,
    pub bs: Bs,
    pub parties: [Party; 4],
    /// Where each party is in RAM.
    pub party_addrs: [u32; 4],
    /// The snapshot's main RAM (4 MB).
    pub ram: Arc<Vec<u8>>,
}

/// HeartGold/SoulSilver insert a server state at 21 (the Bug-Catching Contest's ball throw): their
/// states from 22 on are Platinum's minus one. The engine runs on Platinum's numbers; the
/// context's state fields are converted on the way in (`to_pt`) and out.
fn renumber_states(ctx: &mut BattleContext, to_pt: bool) {
    let f = |v: i32| -> i32 {
        if to_pt {
            if v > 21 { v - 1 } else { v }
        } else if v >= 21 {
            v + 1
        } else {
            v
        }
    };
    ctx.command = f(ctx.command);
    ctx.command_next = f(ctx.command_next);
    for b in 0..4 {
        ctx.battler_actions[b][0] = f(ctx.battler_actions[b][0] as i32) as u32;
    }
}

/// The engine's structures from main RAM `n` (the battle at `p`).
pub fn read_battle(n: &impl NdsMem, p: BattlePtrs, encrypted: bool, hgss: bool) -> (Box<BattleContext>, Bs, [Party; 4], [u32; 4]) {
    let mut ctx = BattleContext::from_bytes(&n.read_bytes(p.ctx, BATTLE_CONTEXT_SIZE));
    if hgss {
        renumber_states(&mut ctx, true);
    }
    let mut bs = Bs {
        battle_type: n.read_u32(p.bs + BS_BATTLE_TYPE),
        max_battlers: n.read_u32(p.bs + BS_MAX_BATTLERS) as i32,
        ..Bs::default()
    };
    for i in 0..4 {
        bs.trainer_ids[i] = n.read_u16(p.bs + BS_TRAINER_IDS + 2 * i as u32);
        bs.trainers[i] = pod::<Trainer>(&n.read_bytes(p.bs + BS_TRAINERS + TRAINER_SIZE * i as u32, TRAINER_SIZE as usize));
        let info = n.read_u32(p.bs + 0x48 + 4 * i as u32);
        if n.is_ram(info) {
            bs.trainer_info[i] = pod::<TrainerInfo>(&n.read_bytes(info, 0x20));
        }
    }
    // Single battles: the player's battler and the AI's.
    bs.battler_types = [0, 1, 2, 3];
    bs.boot_states = [
        gen4_native::consts::BATTLER_BOOT_STATE_NORMAL as u8,
        gen4_native::consts::BATTLER_BOOT_STATE_AI as u8,
        gen4_native::consts::BATTLER_BOOT_STATE_NORMAL as u8,
        gen4_native::consts::BATTLER_BOOT_STATE_AI as u8,
    ];
    let opt = n.read_u32(p.bs + BS_OPTIONS);
    if n.is_ram(opt) {
        bs.options = n.read_u16(opt);
    }
    bs.tail = pod::<BsTail>(&n.read_bytes(p.bs + BS_TAIL, std::mem::size_of::<BsTail>()));
    let mut addrs = [0u32; 4];
    let parties = std::array::from_fn(|i| {
        let a = n.read_u32(p.bs + BS_PARTIES + 4 * i as u32);
        addrs[i] = a;
        if !n.is_ram(a) {
            return Party::default();
        }
        Party {
            capacity: n.read_u32(a) as i32,
            count: n.read_u32(a + PARTY_COUNT) as i32,
            mons: std::array::from_fn(|k| Pokemon::from_game(&n.read_bytes(a + PARTY_MONS + (k * MON_SIZE) as u32, MON_SIZE), encrypted)),
        }
    });
    (ctx, bs, parties, addrs)
}

/// A `repr(C)` integer-only struct from bytes.
fn pod<T: Copy + Default>(bytes: &[u8]) -> T {
    let mut v = T::default();
    let n = std::mem::size_of::<T>().min(bytes.len());
    // SAFETY: the structs used here are `repr(C)` and made of integers only.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), &mut v as *mut T as *mut u8, n) };
    v
}

fn pod_bytes<T: Copy>(v: &T) -> &[u8] {
    // SAFETY: as for `pod`.
    unsafe { std::slice::from_raw_parts(v as *const T as *const u8, std::mem::size_of::<T>()) }
}

impl Start {
    pub fn of(native: &Native, driver: &Driver) -> Result<Start> {
        let ram = main_ram_of(driver.snapshot).ok_or_else(|| anyhow!("the snapshot is not a Nintendo DS state"))?.to_vec();
        let mem = Ram(&ram);
        let ptrs = gen4::state::battle_ptrs(&mem, &native.gen4.addrs).filter(|p| p.ctx != 0).ok_or_else(|| anyhow!("the snapshot is not in a battle"))?;
        let (ctx, bs, parties, party_addrs) = read_battle(&mem, ptrs, native.engine.rom.encrypted_mons, native.engine.rom.game.hgss());
        if bs.battle_type & (BATTLE_TYPE_DOUBLES | BATTLE_TYPE_TAG | BATTLE_TYPE_2VS2) != 0 {
            bail!("double battles are not ported to the native engine");
        }
        Ok(Start { ptrs, ctx, bs, parties, party_addrs, ram: Arc::new(ram) })
    }
}

struct Ram<'a>(&'a [u8]);

impl NdsMem for Ram<'_> {
    fn ram(&self) -> &[u8] {
        self.0
    }
}

/// The native battle's memory as the backend reads RAM: its context, `BattleSystem` fields and
/// parties at the snapshot's addresses, the snapshot's RAM elsewhere.
struct NativeMem<'a, 'e> {
    b: &'a Battle<'e>,
    start: &'a Start,
    encrypted: bool,
}

impl NativeMem<'_, '_> {
    fn byte(&self, addr: u32) -> u8 {
        let p = self.start.ptrs;
        let ctx = self.b.ctx.as_bytes();
        if addr >= p.ctx && addr < p.ctx + ctx.len() as u32 {
            return ctx[(addr - p.ctx) as usize];
        }
        if addr >= p.bs && addr < p.bs + 0x2490 {
            let off = addr - p.bs;
            let bs = &self.b.bs;
            let w = |v: u32, at: u32| v.to_le_bytes()[(off - at) as usize];
            match off {
                o if (BS_BATTLE_TYPE..BS_BATTLE_TYPE + 4).contains(&o) => return w(bs.battle_type, BS_BATTLE_TYPE),
                o if (BS_MAX_BATTLERS..BS_MAX_BATTLERS + 4).contains(&o) => return w(bs.max_battlers as u32, BS_MAX_BATTLERS),
                o if (BS_TRAINERS..BS_TRAINERS + 4 * TRAINER_SIZE).contains(&o) => {
                    let k = ((o - BS_TRAINERS) / TRAINER_SIZE) as usize;
                    return pod_bytes(&bs.trainers[k])[((o - BS_TRAINERS) % TRAINER_SIZE) as usize];
                }
                o if (BS_TAIL..BS_TAIL + std::mem::size_of::<BsTail>() as u32).contains(&o) => return pod_bytes(&bs.tail)[(o - BS_TAIL) as usize],
                _ => {}
            }
        }
        for (i, &a) in self.start.party_addrs.iter().enumerate() {
            if a != 0 && addr >= a && addr < a + 8 + 6 * MON_SIZE as u32 {
                let party = &self.b.parties[i];
                let off = (addr - a) as usize;
                if off < 8 {
                    let v = if off < 4 { party.capacity } else { party.count };
                    return (v as u32).to_le_bytes()[off % 4];
                }
                let (k, o) = ((off - 8) / MON_SIZE, (off - 8) % MON_SIZE);
                return game_bytes(&party.mons[k], self.encrypted)[o];
            }
        }
        self.start.ram.get((addr as usize) & (emu::nds::MAIN_RAM_SIZE - 1)).copied().unwrap_or(0)
    }
}

/// A Pokémon as the backend's reader expects it: plain for the stp builds; for the original games,
/// marked decrypted with its blocks in the personality's order.
fn game_bytes(m: &Pokemon, encrypted: bool) -> Vec<u8> {
    let mut v = m.plain_bytes();
    if encrypted {
        v[4] = 3;
        const ORDER: [[u8; 4]; 24] = [
            [0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [0, 3, 1, 2], [0, 2, 3, 1], [0, 3, 2, 1],
            [1, 0, 2, 3], [1, 0, 3, 2], [2, 0, 1, 3], [3, 0, 1, 2], [2, 0, 3, 1], [3, 0, 2, 1],
            [1, 2, 0, 3], [1, 3, 0, 2], [2, 1, 0, 3], [3, 1, 0, 2], [2, 3, 0, 1], [3, 2, 0, 1],
            [1, 2, 3, 0], [1, 3, 2, 0], [2, 1, 3, 0], [3, 1, 2, 0], [2, 3, 1, 0], [3, 2, 1, 0],
        ];
        let o = ORDER[(((m.personality & 0x3E000) >> 13) % 24) as usize];
        for b in 0..4 {
            let at = 8 + o[b] as usize * 32;
            v[at..at + 32].copy_from_slice(&m.blocks[b * 32..b * 32 + 32]);
        }
    }
    v
}

impl NdsMem for NativeMem<'_, '_> {
    fn ram(&self) -> &[u8] {
        &self.start.ram
    }

    fn read_u8(&self, addr: u32) -> u8 {
        self.byte(addr)
    }

    fn read_bytes(&self, addr: u32, len: usize) -> Vec<u8> {
        (0..len).map(|i| self.byte(addr.wrapping_add(i as u32))).collect()
    }
}

/// The battle and the snapshot it started from (what the host reads).
pub struct Run<'s, 'e> {
    pub start: &'s Start,
    pub battle: Battle<'e>,
}

/// The [`Host`] for one run: the native engine and the run's start.
pub struct RunHost<'a> {
    pub native: &'a Native,
    pub start: &'a Start,
}

impl<'a, 'e> Host<Battle<'e>> for RunHost<'a> {
    fn state(&self, b: &Battle<'e>) -> BattleState {
        let mem = NativeMem { b, start: self.start, encrypted: self.native.engine.rom.encrypted_mons };
        self.native.gen4.state_at(&mem, Some(self.start.ptrs))
    }

    fn my_hp(&self, b: &Battle<'e>) -> u16 {
        b.ctx.battle_mons[0].cur_hp.clamp(0, u16::MAX as i32) as u16
    }

    fn foes_left(&self, b: &Battle<'e>) -> u8 {
        let slot = b.ctx.selected_party_slot[1] as usize;
        let party = &b.parties[1];
        let live = &b.ctx.battle_mons[1];
        (0..party.count.clamp(0, 6) as usize)
            .filter(|&i| {
                let m = &party.mons[i];
                let hp = if i == slot && m.personality == live.personality {
                    live.cur_hp
                } else {
                    m.get_value(&self.native.engine, gen4_native::consts::MON_DATA_HP) as i32
                };
                hp > 0
            })
            .count() as u8
    }

    fn ended(&self, b: &Battle<'e>) -> Option<Outcome> {
        match b.bs.tail.result_mask {
            0 => None,
            RESULT_WIN => Some(Outcome::Win),
            RESULT_DRAW => Some(Outcome::Draw),
            _ => Some(Outcome::Loss),
        }
    }

    /// The enemy's move once its controller has its command (as `Gen4::foe_choice` reads it);
    /// when the AI picks after the player's menu, `Gen4Controller` logs it then.
    fn foe_move(&self, b: &Battle<'e>) -> u16 {
        let mv = b.ctx.move_selected[1];
        let chosen = (13..=14).contains(&b.ctx.cur_command_state[1]) && b.ctx.battler_actions[1][0] == 13;
        if chosen && mv != 0 && b.ctx.battle_mons[1].moves.contains(&mv) { mv } else { 0 }
    }

    fn party_moves(&self, b: &Battle<'e>) -> [u16; 4] {
        let slot = b.ctx.selected_party_slot[0] as i32;
        std::array::from_fn(|i| b.party_mon_get(0, slot, gen4_native::consts::MON_DATA_MOVE1 + i as i32) as u16)
    }

    fn turns(&self, b: &Battle<'e>) -> u32 {
        b.turns
    }

    fn max_turns(&self, b: &Battle<'e>) -> u32 {
        b.max_turns
    }
}

/// The battle of run `index` at the snapshot, seeded as `Gen4::seed` seeds the emulator.
pub fn new_battle<'e>(native: &'e Native, start: &Start, driver: &Driver, index: u64) -> Battle<'e> {
    let mut b = Battle::new(&native.engine, start.ctx.clone(), start.bs.clone(), start.parties.clone());
    let mut rng = Rng::for_run(driver.master_seed, index);
    b.bs.tail.seed_rand_next = (rng.next_u64() >> 32) as u32;
    for i in 0..4 {
        b.ctx.speed_rand[i] = (rng.next_u64() >> 48) as u16;
    }
    b.max_turns = driver.config.max_turns;
    b
}

/// The recorder, which also logs the enemy's move when the AI picks it (after the player's
/// battle menu, as the emulator's driver sees it).
struct Gen4Controller<'a, 'e>(Shared<'a, Battle<'e>>);

impl<'a, 'e> native_core::Controller<Battle<'e>> for Gen4Controller<'a, 'e> {
    fn choose_move(&mut self, b: &Battle<'e>) -> Option<native_core::Choice> {
        self.0.choose_move(b)
    }

    fn learn_move(&mut self, b: &Battle<'e>, new_move: u16) -> Option<u8> {
        self.0.learn_move(b, new_move)
    }

    fn event(&mut self, b: &Battle<'e>, event: &native_core::Event) -> bool {
        if let native_core::Event::FoeChose { move_id } = *event
            && b.ctx.battle_mons[1].moves.contains(&move_id)
        {
            self.0.0.borrow_mut().note_foe_move(b, move_id);
        }
        self.0.event(b, event)
    }
}

/// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
pub fn run(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
    run_with(native, driver, start, index, |_| {}).map(|(r, _)| r)
}

/// [`run`], with a hook at the top of every turn, returning the battle's LCG callers.
pub fn run_with(
    native: &Native,
    driver: &Driver,
    start: &Start,
    index: u64,
    mut on_turn: impl FnMut(&Battle) + 'static,
) -> Result<(RunRecord, Vec<&'static str>), Unsupported> {
    let host = RunHost { native, start };
    let mut battle = new_battle(native, start, driver, index);
    battle.log_random();
    battle.on_turn = Some(Box::new(move |b: &Battle| on_turn(b)));
    let recorder = Rc::new(RefCell::new(Recorder::new(&host, driver, index)));
    let stop = battle.run(Box::new(Gen4Controller(Shared(recorder.clone()))));
    let log = battle.random_log.take().unwrap_or_default();
    battle.controller = None;
    if let Stop::Unsupported(why) = &stop {
        return Err(Unsupported(why.clone(), log));
    }
    let recorder = Rc::try_unwrap(recorder).ok().expect("the battle gave the controller back").into_inner();
    Ok((recorder.finish(&battle, stop), log))
}

// --- native-check -----------------------------------------------------------------------------

/// What is compared at a turn start: the context, the `BattleSystem` tail (the LCG state among
/// it), the trainers and the parties (decrypted).
#[derive(Clone)]
pub struct TurnMemory {
    pub ctx: Vec<u8>,
    pub tail: Vec<u8>,
    pub parties: Vec<Vec<u8>>,
    /// Battle LCG draws so far (native only).
    pub draws: u64,
}

fn turn_memory(ctx: &BattleContext, bs: &Bs, parties: &[Party; 4], draws: u64) -> TurnMemory {
    let mut c = ctx.as_bytes().to_vec();
    // Command selection's first step may already have run in the game's frame: compare as after
    // `BattleControllerPlayer_InitCommandSelection` (which sets these and nothing else the check
    // reads).
    if ctx.command == gen4_native::consts::BATTLE_CONTROL_INIT_COMMAND_SELECTION {
        let mut x = ctx.clone();
        x.command = gen4_native::consts::BATTLE_CONTROL_COMMAND_SELECTION_INPUT;
        for i in 0..4 {
            x.cur_command_state[i] = 0;
            x.battle_mons[i].move_effects_temp = x.battle_mons[i].move_effects_mask;
            x.recorded_command_flags[i] = 0;
        }
        c = x.as_bytes().to_vec();
    }
    TurnMemory {
        ctx: c,
        tail: pod_bytes(&bs.tail).to_vec(),
        parties: parties.iter().map(|p| p.mons.iter().take(p.count.clamp(0, 6) as usize).flat_map(|m| m.plain_bytes()).collect()).collect(),
        draws,
    }
}

/// Context bytes the comparison skips: client I/O, heap pointers, waits and display state.
fn ctx_ignored() -> Vec<std::ops::Range<usize>> {
    use std::mem::{offset_of, size_of_val};
    let c: BattleContext = *BattleContext::from_bytes(&vec![0u8; BATTLE_CONTEXT_SIZE]);
    let f = |o: usize, n: usize| o..o + n;
    vec![
        f(offset_of!(BattleContext, cur_command_state), 8),
        f(offset_of!(BattleContext, io_queue), size_of_val(&c.io_queue)),
        f(offset_of!(BattleContext, io_buffer), size_of_val(&c.io_buffer)),
        f(offset_of!(BattleContext, task_data), 8),
        f(offset_of!(BattleContext, wait_counter), 4),
        f(offset_of!(BattleContext, link_battle_timeout), 4),
        f(offset_of!(BattleContext, waiting_battlers), 4),
        f(offset_of!(BattleContext, recorded_command_flags), 4),
        // The AI's bag answer (`Task_TrainerShowBagMenu`) sets only `item` of its BattleItemUse;
        // the other two bytes are stack leftovers the server copies into battlerActions[b][2].
        f(offset_of!(BattleContext, battler_actions) + 0x0A, 2),
        f(offset_of!(BattleContext, battler_actions) + 0x1A, 2),
        f(offset_of!(BattleContext, battler_actions) + 0x2A, 2),
        f(offset_of!(BattleContext, battler_actions) + 0x3A, 2),
    ]
}

/// `BsTail` bytes the comparison skips (display, link and recording state).
fn tail_ignored() -> Vec<std::ops::Range<usize>> {
    use std::mem::offset_of;
    let f = |o: usize, n: usize| o..o + n;
    vec![
        f(offset_of!(BsTail, battle_initialized), 4),
        f(offset_of!(BsTail, command_selection_flags), 8),
        f(offset_of!(BsTail, recording_collected_pos), 0x88 - offset_of!(BsTail, recording_collected_pos)),
    ]
}

fn ctx_field_name(off: usize) -> String {
    use std::mem::offset_of;
    let fields: &[(&str, usize)] = &[
        ("command", offset_of!(BattleContext, command)),
        ("attacker", offset_of!(BattleContext, attacker)),
        ("script", offset_of!(BattleContext, script_narc)),
        ("msg_buffer", offset_of!(BattleContext, msg_buffer)),
        ("battler_status_flags", offset_of!(BattleContext, battler_status_flags)),
        ("field_conditions_mask", offset_of!(BattleContext, field_conditions_mask)),
        ("side_conditions_mask", offset_of!(BattleContext, side_conditions_mask)),
        ("turn_flags", offset_of!(BattleContext, turn_flags)),
        ("self_turn_flags", offset_of!(BattleContext, self_turn_flags)),
        ("move_fail_flags", offset_of!(BattleContext, move_fail_flags)),
        ("ai_context", offset_of!(BattleContext, ai_context)),
        ("ai_context.move_table", offset_of!(BattleContext, ai_context) + 0x8A),
        ("ai_context.item_table", offset_of!(BattleContext, ai_context) + 0x1DCC),
        ("ai_script_temp", offset_of!(BattleContext, ai_script_temp)),
        ("damage", offset_of!(BattleContext, damage)),
        ("move_status_flags", offset_of!(BattleContext, move_status_flags)),
        ("multi_hit_counter", offset_of!(BattleContext, multi_hit_counter)),
        ("clear_volatile_status", offset_of!(BattleContext, clear_volatile_status)),
        ("selected_party_slot", offset_of!(BattleContext, selected_party_slot)),
        ("battler_actions", offset_of!(BattleContext, battler_actions)),
        ("battler_action_order", offset_of!(BattleContext, battler_action_order)),
        ("mon_speed_values", offset_of!(BattleContext, mon_speed_values)),
        ("io_queue", offset_of!(BattleContext, io_queue)),
        ("battle_script", offset_of!(BattleContext, battle_script)),
        ("battle_mons[0]", offset_of!(BattleContext, battle_mons)),
        ("battle_mons[1]", offset_of!(BattleContext, battle_mons) + 0xC0),
        ("battle_mons[2]", offset_of!(BattleContext, battle_mons) + 0x180),
        ("battle_mons[3]", offset_of!(BattleContext, battle_mons) + 0x240),
        ("move_temp", offset_of!(BattleContext, move_temp)),
        ("move_prev_by_battler", offset_of!(BattleContext, move_prev_by_battler)),
        ("move_selected", offset_of!(BattleContext, move_selected)),
        ("stored_damage", offset_of!(BattleContext, stored_damage)),
        ("speed_rand", offset_of!(BattleContext, speed_rand)),
        ("fling_temp", offset_of!(BattleContext, fling_temp)),
        ("safari_catch_stage", offset_of!(BattleContext, safari_catch_stage)),
        ("recycle_item", offset_of!(BattleContext, recycle_item)),
        ("party_order", offset_of!(BattleContext, party_order)),
        ("exp_jingle_played", offset_of!(BattleContext, exp_jingle_played)),
    ];
    let (name, at) = fields.iter().rev().find(|(_, o)| *o <= off).copied().unwrap_or(("ctx", 0));
    format!("{name}+{:#x} (ctx+{off:#x})", off - at)
}

fn diff(a: &[u8], b: &[u8], ignored: &[std::ops::Range<usize>], name: impl Fn(usize) -> String, max: usize) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        if ignored.iter().any(|r| r.contains(&i)) {
            continue;
        }
        let (x, y) = (a.get(i).copied(), b.get(i).copied());
        if x != y {
            out.push(format!("{} ({:02x?}/{:02x?})", name(i), x, y));
            if out.len() >= max {
                break;
            }
        }
    }
    out
}

/// The emulator's run (parity mode, which is authentic mode on Generation 4): the record and its
/// memory at each turn start.
pub fn emulator_run(native: &Native, driver: &Driver, index: u64) -> Result<(RunRecord, Vec<TurnMemory>)> {
    if driver.config.rng == RngMode::Ideal {
        bail!("the comparison needs the authentic or parity RNG mode (ideal mode reseeds every frame)");
    }
    let mut m = driver.emulator();
    let addrs = native.gen4.addrs.clone();
    let encrypted = native.engine.rom.encrypted_mons;
    let hgss = native.engine.rom.game.hgss();
    let mut turns: Vec<TurnMemory> = Vec::new();
    let mut last_total: Option<i32> = None;
    let start_turn = |n: &emu::nds::Nds| -> Option<(BattlePtrs, i32)> {
        let p = gen4::state::battle_ptrs(n, &addrs).filter(|p| p.ctx != 0)?;
        let cmd = n.read_u32(p.ctx + CTX_COMMAND) as i32;
        let states = n.read_u32(p.ctx + CTX_COMMAND_STATE);
        let total = n.read_u32(p.ctx + CTX_TOTAL_TURNS) as i32;
        let at = cmd == gen4_native::consts::BATTLE_CONTROL_INIT_COMMAND_SELECTION
            || (cmd == gen4_native::consts::BATTLE_CONTROL_COMMAND_SELECTION_INPUT && states == 0);
        at.then_some((p, total))
    };
    let mut capture = |n: &emu::nds::Nds| {
        if let Some((p, total)) = start_turn(n)
            && last_total != Some(total)
        {
            last_total = Some(total);
            let (ctx, bs, parties, _) = read_battle(n, p, encrypted, hgss);
            turns.push(turn_memory(&ctx, &bs, &parties, 0));
        }
    };
    // The snapshot itself is the top of turn 1.
    driver.begin(m.as_mut(), index);
    capture(m.as_any().downcast_ref::<emu::nds::Nds>().expect("a Nintendo DS machine"));
    let mut hook = |mm: &dyn emu::Machine, _: &crate::driver::RunProgress| {
        capture(mm.as_any().downcast_ref::<emu::nds::Nds>().expect("a Nintendo DS machine"));
        true
    };
    let rec = driver.run(m.as_mut(), index, Some(&mut hook));
    Ok((rec, turns))
}

/// Compare run `index` played both ways.
pub fn check(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<Checked> {
    let (emu_rec, emu_turns) = emulator_run(native, driver, index)?;
    let native_turns = Arc::new(Mutex::new(Vec::<TurnMemory>::new()));
    let sink = native_turns.clone();
    let hook = move |b: &Battle| {
        sink.lock().unwrap().push(turn_memory(&b.ctx, &b.bs, &b.parties, b.draws));
    };
    let (nat_rec, nat_calls, unsupported) = match run_with(native, driver, start, index, hook) {
        Ok((rec, calls)) => (Some(rec), calls, None),
        Err(Unsupported(why, calls)) => (None, calls, Some(why)),
    };
    let nat_turns = native_turns.lock().unwrap().clone();
    let differ = |turn: u32, what: String| Ok(Checked::Differs(Divergence { run: index, turn, what }));
    let ci = ctx_ignored();
    let ti = tail_ignored();
    for (t, (a, b)) in emu_turns.iter().zip(nat_turns.iter()).enumerate() {
        let mut d = diff(&a.tail, &b.tail, &ti, |o| format!("BattleSystem+{:#x}", BS_TAIL as usize + o), 6);
        d.extend(diff(&a.ctx, &b.ctx, &ci, ctx_field_name, 12));
        for side in 0..2 {
            d.extend(diff(&a.parties[side], &b.parties[side], &[], |o| format!("party {side} mon {} +{:#x}", o / MON_SIZE, o % MON_SIZE), 4));
        }
        if !d.is_empty() {
            let calls_before = nat_turns.get(t.wrapping_sub(1)).map_or(0, |x| x.draws) as usize;
            let calls = nat_calls.get(calls_before..b.draws as usize).map(|c| c.join(", ")).unwrap_or_default();
            return differ(t as u32 + 1, format!("top of turn {} (game/native): {}; native draws in the turn before: [{calls}]", t + 1, d.join(", ")));
        }
    }
    let Some(nat_rec) = nat_rec else {
        let why = unsupported.unwrap_or_default();
        return Ok(Checked::Unsupported(format!("{why} (after {} matching turns, {} draws)", emu_turns.len().min(nat_turns.len()), nat_calls.len())));
    };
    for (a, b) in emu_rec.log.iter().zip(nat_rec.log.iter()) {
        let hits = |l: &TurnLog| l.hits.iter().map(|h| (h.on_me, h.damage, h.crit, h.move_id)).collect::<Vec<_>>();
        if (a.my_move, a.foe_move) != (b.my_move, b.foe_move) || hits(a) != hits(b) {
            return differ(
                a.turn,
                format!(
                    "turn {}: game {}/{} hits {:?}, native {}/{} hits {:?} (logs: game {:?}; native {:?})",
                    a.turn, a.my_move, a.foe_move, hits(a), b.my_move, b.foe_move, hits(b),
                    emu_rec.log.iter().map(|l| (l.turn, l.my_move, l.foe_move)).collect::<Vec<_>>(),
                    nat_rec.log.iter().map(|l| (l.turn, l.my_move, l.foe_move)).collect::<Vec<_>>()
                ),
            );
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
    Ok(Checked::Same { turns: nat_rec.turns, calls: nat_calls.len() })
}

/// [`check`] runs `range` on `threads` threads, in run order.
pub fn check_many(native: &Native, driver: &Driver, start: &Start, range: std::ops::Range<u64>, threads: usize) -> Result<Vec<(u64, Checked)>> {
    use rayon::prelude::*;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    Ok(pool.install(|| {
        range
            .into_par_iter()
            .map(|i| (i, check(native, driver, start, i).unwrap_or_else(|e| Checked::Unsupported(format!("error: {e:#}")))))
            .collect()
    }))
}
