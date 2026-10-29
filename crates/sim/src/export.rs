//! Super Shuckie replays of parity-mode (native engine) battles, in Super Shuckie's own format
//! (PLAN-native-gen2.md 2.5).
//!
//! A parity battle draws its random numbers from a host stream, which a replay cannot carry. What
//! a replay can carry is the start state (with the RNG bytes in it) and every button press, and on
//! the Game Boy *when* a button is pressed decides the random numbers (each frame of waiting moves
//! the divider). So the export searches for the timing: from the start, and then turn by turn from
//! the battle menu, it plays the battle on the emulator in authentic mode with different seeds
//! (turn 1's AI choice comes before any menu) and different waits before each press, and keeps the
//! first that plays the same battle. "The same" is checked as the battle goes, at every battle
//! command (`DoMove.ReadMoveEffectCommand`), every turn (`BattleTurn`) and every battle menu
//! (`BattleMenu`): the battle's memory there must equal the parity battle's (what only the screen,
//! sound and the RNG bytes themselves use aside). A wrong timing is dropped at the first command
//! that differs, usually a few frames in.
//!
//! The replay is then an ordinary authentic battle: the moves, hits, misses, critical hits, damage
//! numbers, added effects and AI choices of the parity battle, played as a person could have.

use crate::backend::Screen;
use crate::driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
use anyhow::{Context, Result, bail};
use emu::{Breakpoint, Buttons, Emulator, Machine, RamCopy};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// How far the search looks at each turn.
#[derive(Clone, Debug)]
pub struct Window {
    /// Frames of waiting before pressing FIGHT, and before choosing the move.
    pub fight: u16,
    pub choose: u16,
    /// Phases of the B presses through the turn's text (0..8).
    pub phases: u8,
    /// Turn 1's AI choice comes before any menu: RNG seeds tried for it.
    pub seeds: u32,
}

impl Default for Window {
    fn default() -> Self {
        Window { fight: 90, choose: 40, phases: 4, seeds: 65536 }
    }
}

/// The result of a search.
pub struct Found {
    /// The start state (the snapshot with the chosen RNG bytes).
    pub start: Vec<u8>,
    /// One button mask per frame.
    pub inputs: Vec<u32>,
    /// Turns played as in the parity battle, and the battle's turns.
    pub turns_matched: u32,
    pub turns: u32,
    /// Timings tried.
    pub tried: u64,
}

/// The kind of checkpoint at a battle menu, in the order of [`breakpoints`] (0 is a battle
/// command, 1 a turn's start).
const MENU: usize = 2;

fn breakpoints(gen2: &crate::gen2::Gen2) -> Result<Vec<Breakpoint>> {
    let s = &gen2.syms;
    let cmd = s.require("DoMove.ReadMoveEffectCommand")?;
    let turn = s.require("BattleTurn")?;
    let menu = s.require("BattleMenu")?;
    Ok(vec![
        Breakpoint { bank: cmd.bank, addr: cmd.addr },
        Breakpoint { bank: turn.bank, addr: turn.addr },
        Breakpoint { bank: menu.bank, addr: menu.addr },
    ])
}

use crate::native::Mask;

fn same(mask: &Mask, a: &Checkpoint, b: &RamCopy) -> bool {
    mask.same(&a.wram, &a.hram, &b.wram, &b.hram)
}

/// The parity battle's memory at one checkpoint.
struct Checkpoint {
    kind: usize,
    wram: Vec<u8>,
    hram: Vec<u8>,
}

/// The parity battle: its checkpoints and record, and the player's move slot at each battle menu.
struct Target {
    points: Vec<Checkpoint>,
    record: RunRecord,
    /// For the n-th battle menu: the move slot chosen there (`wCurMoveNum` after it).
    slots: Vec<u8>,
}

fn target(driver: &Driver, gen2: &crate::gen2::Gen2, index: u64) -> Result<Target> {
    let mut m = driver.emulator();
    let e = gb(m.as_mut());
    e.set_breakpoints(breakpoints(gen2)?, 0x1d);
    let record = driver.run(m.as_mut(), index, None);
    let points: Vec<Checkpoint> = gb(m.as_mut())
        .take_hits()
        .into_iter()
        .map(|(kind, c)| Checkpoint { kind, wram: c.wram[..0x2000].to_vec(), hram: c.hram.clone() })
        .collect();
    let mv = gen2.addrs.wCurMoveNum;
    let off = |s: crystal::Sym| if s.addr < 0xD000 { (s.addr - 0xC000) as usize } else { (s.addr - 0xD000) as usize + 0x1000 };
    let mut slots = Vec::new();
    for (i, p) in points.iter().enumerate() {
        if p.kind != MENU {
            continue;
        }
        // The slot as the next checkpoint after the menu has it.
        let after = points[i + 1..].iter().find(|q| q.kind != MENU).unwrap_or(p);
        slots.push(after.wram[off(mv)]);
    }
    Ok(Target { points, record, slots })
}

fn gb(m: &mut dyn Machine) -> &mut Emulator {
    m.as_any_mut().downcast_mut::<Emulator>().expect("a Game Boy machine")
}

/// One timing to try from a turn's start: waits before FIGHT and before the move, and the phase
/// of the B presses through the turn's text.
#[derive(Copy, Clone, Debug)]
struct Plan {
    fight: u16,
    choose: u16,
    phase: u8,
}

/// Where a candidate starts: an emulator state at a battle menu (or the battle's start), how many
/// of the target's checkpoints are behind it, and which battle menu comes next.
#[derive(Clone)]
struct Base {
    state: Vec<u8>,
    point: usize,
    menu: usize,
}

enum Tried {
    /// Parted from the parity battle: where (the checkpoint, and the first bytes that differ).
    Differs(String),
    /// Played the turn as the parity battle did: at the next battle menu (or the end).
    Same { base: Base, inputs: Vec<u32>, ended: bool },
}

/// Play one candidate from `base` (at a battle menu, its checkpoint behind it) until it parts
/// from the target or reaches the next battle menu (or the end of the battle).
fn try_plan(ctx: &Ctx, m: &mut dyn Machine, base: &Base, plan: Plan) -> Tried {
    let backend = &*ctx.driver.game.backend;
    m.restore(&base.state);
    gb(m).take_hits();
    let mut point = base.point;
    let mut inputs = Vec::new();
    let mut waited_fight = 0u16;
    let mut waited_choose = 0u16;
    let slot = ctx.target.slots.get(base.menu).copied().unwrap_or(0);
    // The next battle menu's checkpoint matched: the turn (or turns, past a locked-in one) is done
    // once that menu takes input.
    let mut next_menu = false;
    // A level-up's move on offer, and the slot the strategy forgets for it.
    let mut forget: Option<u8> = None;
    for f in 0..ctx.max_frames {
        let (screen, agrees) = backend.screen(m);
        if next_menu && matches!(screen, Screen::BattleMenu { cursor: Some(_) }) && agrees {
            return Tried::Same { base: Base { state: m.save_state(), point, menu: base.menu + 1 }, inputs, ended: false };
        }
        let press = |b: Buttons| tap(f, plan.phase, b);
        let buttons = match screen {
            Screen::BattleMenu { cursor: Some(c) } if agrees => {
                if waited_fight < plan.fight {
                    waited_fight += 1;
                    Buttons::NONE
                } else {
                    press(backend.battle_menu_press(c))
                }
            }
            Screen::MoveMenu { cursor: Some(c) } if agrees => {
                if waited_choose < plan.choose {
                    waited_choose += 1;
                    Buttons::NONE
                } else {
                    press(backend.move_menu_press(c, slot))
                }
            }
            Screen::BattleMenu { .. } | Screen::MoveMenu { .. } => Buttons::NONE,
            // As the driver answers them.
            Screen::YesNo { want_yes, yes_selected, .. } => match (want_yes, yes_selected) {
                (true, true) => press(Buttons::A),
                (true, false) => press(Buttons::UP),
                (false, _) => press(Buttons::B),
            },
            Screen::LearnAsk { stop, yes_selected, learning } => {
                let moves = backend.lead_config(m).map_or(backend.state(m).me.moves, |c| c.moves);
                forget = if backend.can_forget_moves() { ctx.driver.strategy.learn_slot(learning, moves).map(|s| s as u8) } else { None };
                match (forget.is_some() != stop, yes_selected) {
                    (true, true) => press(Buttons::A),
                    (true, false) => press(Buttons::UP),
                    (false, _) => press(Buttons::B),
                }
            }
            Screen::ForgetMenu { cursor } => match (forget, cursor) {
                (Some(s), Some(c)) => press(backend.move_menu_press(c, s)),
                (Some(_), None) => Buttons::NONE,
                (None, _) => press(Buttons::B),
            },
            Screen::CopyMenu { .. } | Screen::Other => press(Buttons::B),
        };
        inputs.push(buttons.0);
        m.run_frame(buttons);
        for (kind, copy) in gb(m).take_hits() {
            let Some(want) = ctx.target.points.get(point) else { break };
            if want.kind != kind || !same(&ctx.mask, want, &copy) {
                let diffs = if want.kind != kind {
                    vec![format!("a checkpoint of kind {kind} where the battle has kind {}", want.kind)]
                } else {
                    ctx.mask.diffs(&ctx.syms, &want.wram, &want.hram, &copy.wram, &copy.hram, 3)
                };
                return Tried::Differs(format!("checkpoint {point}: {}", diffs.join(", ")));
            }
            if kind == MENU {
                next_menu = true;
            }
            point += 1;
        }
        if ctx.decided(m) {
            // Decided as the parity battle was (every checkpoint so far the same).
            return Tried::Same { base: Base { state: m.save_state(), point, menu: base.menu + 1 }, inputs, ended: true };
        }
    }
    Tried::Differs(format!("no next battle menu within {} frames (checkpoint {point})", ctx.max_frames))
}

fn tap(frame: u64, phase: u8, b: Buttons) -> Buttons {
    if (frame + phase as u64) % 8 < 4 { b } else { Buttons::NONE }
}

struct Ctx<'a> {
    driver: &'a Driver<'a>,
    syms: crystal::Symbols,
    target: Target,
    mask: Mask,
    max_frames: u64,
}

impl Ctx<'_> {
    /// The driver's own outcome rules: the battle is decided at this frame.
    fn decided(&self, m: &dyn Machine) -> bool {
        let fi = self.driver.game.backend.frame(m);
        fi.ended.is_some() || (fi.my_hp == 0 && fi.foes_left > 0) || (fi.foes_left == 0 && fi.my_hp > 0)
    }
}

/// Find a replay of parity run `index` of `driver` (which must be in parity mode).
pub fn search(driver: &Driver, index: u64, window: &Window, threads: usize, cancel: &AtomicBool, progress: &(dyn Fn(u32, u64) + Sync)) -> Result<Found> {
    if driver.config.rng != RngMode::Parity {
        bail!("the export search is for parity-mode (native engine) battles");
    }
    if driver.game.generation() != 2 {
        bail!("the export search is for Crystal");
    }
    let gen2 = crate::gen2::Gen2::load(&driver.game.rom, &driver.game.paths)?;
    let target = target(driver, &gen2, index).context("playing the battle in parity mode")?;
    let authentic = Driver { config: RunConfig { rng: RngMode::Authentic, keep_log: false, ..driver.config.clone() }, ..*driver };
    let noise = crate::native::timing_noise(driver, &breakpoints(&gen2)?, &[index])?;
    let ctx = Ctx { driver: &authentic, syms: gen2.syms.clone(), mask: Mask::new(&gen2.syms, &noise), max_frames: 20_000, target };
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    let bps = breakpoints(&gen2)?;
    let new_machine = || {
        let mut m = authentic.emulator();
        gb(m.as_mut()).set_breakpoints(bps.clone(), 0x1d);
        m
    };
    let turns = ctx.target.record.turns;
    let mut tried = 0u64;

    // Turn 1: the RNG bytes at the start decide the AI's first choice (before any menu). Try
    // seeds until one reaches the first battle menu as the parity battle did, then search that
    // turn's timing from there; a seed whose turn cannot be matched gives way to the next.
    let mut snapshot_machine = new_machine();
    snapshot_machine.restore(driver.snapshot);
    let a = &gen2.addrs;
    let mut seeded = |s: u32| -> Vec<u8> {
        let m = snapshot_machine.as_mut();
        m.restore(driver.snapshot);
        let e = gb(m);
        e.write(a.hRandomAdd.bank, a.hRandomAdd.addr, &[(s >> 8) as u8]);
        e.write(a.hRandomSub.bank, a.hRandomSub.addr, &[s as u8]);
        e.save_state()
    };
    let mut seed = 0u32;
    let (mut base, mut inputs, start) = loop {
        if cancel.load(Ordering::Relaxed) {
            bail!("cancelled");
        }
        if seed >= window.seeds {
            bail!("no start seed plays turn 1 as the parity battle does ({tried} timings tried)");
        }
        // Seeds in parallel batches: each runs to the first battle menu (no waits).
        let batch: Vec<u32> = (seed..(seed + 256).min(window.seeds)).collect();
        seed += batch.len() as u32;
        let starts: Vec<(u32, Vec<u8>)> = batch.iter().map(|&s| (s, seeded(s))).collect();
        let passing: Vec<(u32, Vec<u8>, Base, Vec<u32>)> = pool.install(|| {
            starts
                .par_iter()
                .map_init(new_machine, |m, (s, st)| {
                    let b = Base { state: st.clone(), point: 0, menu: 0 };
                    match reach_first_menu(&ctx, m.as_mut(), &b) {
                        Some((nb, ins)) => Some((*s, st.clone(), nb, ins)),
                        None => None,
                    }
                })
                .flatten()
                .collect()
        });
        tried += batch.len() as u64;
        progress(0, tried);
        let mut found = None;
        for (_, st, b, ins) in passing {
            if let Some((nb, more, t)) = search_turn(&ctx, &pool, &new_machine, &b, window, cancel)? {
                tried += t;
                let mut all = ins;
                all.extend(more);
                found = Some((nb, all, st));
                break;
            }
        }
        if let Some(f) = found {
            break f;
        }
    };
    let mut matched = 1u32;
    progress(matched, tried);
    while !base.1 {
        if cancel.load(Ordering::Relaxed) {
            bail!("cancelled");
        }
        match search_turn(&ctx, &pool, &new_machine, &base.0, window, cancel)? {
            Some((nb, more, t)) => {
                tried += t;
                inputs.extend(more);
                base = nb;
                matched += 1;
                progress(matched, tried);
            }
            None => {
                // No timing plays this turn as the parity battle did (on hardware, random numbers
                // drawn close together are tied by the divider, so some sequences cannot happen).
                // From here the replay is an authentic battle with the same strategy.
                let mut m = new_machine();
                let rest = Driver { config: RunConfig { keep_inputs: true, ..authentic.config.clone() }, ..authentic };
                let rec = rest.run_from(m.as_mut(), index, Some(&base.0.state), None);
                inputs.extend(rec.inputs.unwrap_or_default());
                return Ok(Found { start, inputs, turns_matched: matched, turns, tried });
            }
        }
    }
    // Play on to where the driver's replays stop: the fainted Pokémon off the screen.
    let mut m = new_machine();
    m.restore(&base.0.state);
    let backend = &*driver.game.backend;
    let pic: fn(&dyn crate::backend::Backend, &dyn Machine) -> bool =
        if ctx.target.record.outcome == Outcome::Win { |b, m| b.foe_pic_shown(m) } else { |b, m| b.my_pic_shown(m) };
    let mut tail = 8;
    for f in 0..600u64 {
        if !pic(backend, m.as_ref()) {
            if f == 0 || tail == 0 {
                break;
            }
            tail -= 1;
        }
        let b = tap(f, 0, Buttons::B);
        inputs.push(b.0);
        m.run_frame(b);
    }
    Ok(Found { start, inputs, turns_matched: matched.min(turns), turns, tried })
}

/// From the battle's start, play to the first battle menu without waiting: the checkpoints on the
/// way (the AI's first choice) must match.
fn reach_first_menu(ctx: &Ctx, m: &mut dyn Machine, base: &Base) -> Option<(Base, Vec<u32>)> {
    let backend = &*ctx.driver.game.backend;
    m.restore(&base.state);
    gb(m).take_hits();
    let mut point = 0usize;
    let mut inputs = Vec::new();
    for f in 0..4000u64 {
        let (screen, agrees) = backend.screen(m);
        if matches!(screen, Screen::BattleMenu { cursor: Some(_) }) && agrees && point > 0 {
            return Some((Base { state: m.save_state(), point, menu: 0 }, inputs));
        }
        let b = if matches!(screen, Screen::Other) { tap(f, 0, Buttons::B) } else { Buttons::NONE };
        inputs.push(b.0);
        m.run_frame(b);
        for (kind, copy) in gb(m).take_hits() {
            let want = ctx.target.points.get(point)?;
            if want.kind != kind || !same(&ctx.mask, want, &copy) {
                return None;
            }
            point += 1;
        }
    }
    None
}

/// Search the timings of one turn from `base` (at its battle menu): the first that plays it as
/// the parity battle did, its inputs, and how many were tried.
#[allow(clippy::type_complexity)]
fn search_turn(
    ctx: &Ctx,
    pool: &rayon::ThreadPool,
    new_machine: &(dyn Fn() -> Box<dyn Machine> + Sync),
    base: &Base,
    window: &Window,
    cancel: &AtomicBool,
) -> Result<Option<((Base, bool), Vec<u32>, u64)>> {
    // Short waits first.
    let mut plans = Vec::new();
    for total in 0..=(window.fight + window.choose) {
        for fight in 0..=total.min(window.fight) {
            let choose = total - fight;
            if choose > window.choose {
                continue;
            }
            for phase in 0..window.phases {
                plans.push(Plan { fight, choose, phase });
            }
        }
    }
    let mut tried = 0u64;
    let mut why: std::collections::BTreeMap<String, u64> = Default::default();
    for chunk in plans.chunks(96) {
        if cancel.load(Ordering::Relaxed) {
            bail!("cancelled");
        }
        let results: Vec<Result<(Base, Vec<u32>, bool), String>> = pool.install(|| {
            chunk
                .par_iter()
                .map_init(new_machine, |m, plan| match try_plan(ctx, m.as_mut(), base, *plan) {
                    Tried::Same { base, inputs, ended } => Ok((base, inputs, ended)),
                    Tried::Differs(w) => Err(w),
                })
                .collect()
        });
        tried += chunk.len() as u64;
        // The first in plan order, so the result does not depend on scheduling.
        let mut found = None;
        for r in results {
            match r {
                Ok(x) if found.is_none() => found = Some(x),
                Ok(_) => {}
                Err(w) => *why.entry(w.split(" (").next().unwrap_or(&w).to_string()).or_default() += 1,
            }
        }
        if let Some((b, ins, ended)) = found {
            return Ok(Some(((b, ended), ins, tried)));
        }
    }
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (w, n) in why.iter().take(6) {
        eprintln!("
    {n:>6}x parted at {w}");
    }
    Ok(None)
}

/// Search and write the replay. Returns what was found.
pub fn export(driver: &Driver, index: u64, rom_path: &std::path::Path, path: &std::path::Path, threads: usize, progress: &(dyn Fn(u32, u64) + Sync)) -> Result<Found> {
    let found = search(driver, index, &Window::default(), threads, &AtomicBool::new(false), progress)?;
    crate::replay::write_shuckie_replay(path, driver.game, driver.machine, rom_path, &found.start, &found.inputs)?;
    Ok(found)
}

/// Check a found replay: play its inputs from its start state on a fresh emulator; every
/// checkpoint the parity battle reached must match.
pub fn verify(driver: &Driver, index: u64, found: &Found) -> Result<bool> {
    let gen2 = crate::gen2::Gen2::load(&driver.game.rom, &driver.game.paths)?;
    let target = target(driver, &gen2, index)?;
    let noise = crate::native::timing_noise(driver, &breakpoints(&gen2)?, &[index])?;
    let mask = Mask::new(&gen2.syms, &noise);
    let mut m = driver.game.machine(driver.machine)?;
    gb(m.as_mut()).set_breakpoints(breakpoints(&gen2)?, 0x1d);
    m.restore(&found.start);
    for &b in &found.inputs {
        m.run_frame(Buttons(b));
    }
    let hits = gb(m.as_mut()).take_hits();
    // The parity battle's own run plays on a little past the result; the replay need not.
    let decided = target.points.len().min(hits.len());
    Ok(decided > 0 && hits.iter().zip(&target.points).take(decided).all(|((k, c), p)| *k == p.kind && same(&mask, p, c)))
}

/// For debugging the search: for the first `seeds` start seeds, played without waiting, where
/// each first parts from the parity battle (checkpoint index and kind, the first bytes that
/// differ).
pub fn diagnose(driver: &Driver, index: u64, seeds: u32) -> Result<Vec<String>> {
    let gen2 = crate::gen2::Gen2::load(&driver.game.rom, &driver.game.paths)?;
    let target = target(driver, &gen2, index)?;
    let noise = crate::native::timing_noise(driver, &breakpoints(&gen2)?, &[index])?;
    let mask = Mask::new(&gen2.syms, &noise);
    let authentic = Driver { config: RunConfig { rng: RngMode::Authentic, keep_log: false, ..driver.config.clone() }, ..*driver };
    let mut m = authentic.emulator();
    gb(m.as_mut()).set_breakpoints(breakpoints(&gen2)?, 0x1d);
    let a = &gen2.addrs;
    let backend = &*driver.game.backend;
    let mut out = vec![format!("target: {} checkpoints, {:?} in {} turns", target.points.len(), target.record.outcome, target.record.turns)];
    // With BATTLESIM_DIAG_PARITY set, candidates draw from the parity battle's own stream: they
    // must then match it all the way (a control for the comparison itself).
    let control = std::env::var_os("BATTLESIM_DIAG_PARITY").is_some();
    if control {
        gb(m.as_mut()).set_random_override(Some(gen2.random_override(false)?));
    }
    for s in 0..seeds {
        m.restore(driver.snapshot);
        let e = gb(m.as_mut());
        if control {
            e.seed_div_override(crate::native::stream_seed(driver.master_seed, index));
        }
        e.write(a.hRandomAdd.bank, a.hRandomAdd.addr, &[(s >> 8) as u8]);
        e.write(a.hRandomSub.bank, a.hRandomSub.addr, &[s as u8]);
        e.take_hits();
        let mut point = 0usize;
        let mut line = None;
        'frames: for f in 0..3000u64 {
            let (screen, agrees) = backend.screen(m.as_ref());
            let b = match screen {
                Screen::BattleMenu { cursor: Some(c) } if agrees => tap(f, 0, backend.battle_menu_press(c)),
                Screen::MoveMenu { cursor: Some(c) } if agrees => tap(f, 0, backend.move_menu_press(c, target.slots.first().copied().unwrap_or(0))),
                Screen::Other => tap(f, 0, Buttons::B),
                _ => Buttons::NONE,
            };
            m.run_frame(b);
            for (kind, copy) in gb(m.as_mut()).take_hits() {
                let Some(want) = target.points.get(point) else { break 'frames };
                if want.kind != kind || !same(&mask, want, &copy) {
                    let mut diffs = mask.diffs(&gen2.syms, &want.wram, &want.hram, &copy.wram, &copy.hram, 6);
                    let sc = (a.wEnemyMon.addr as usize).wrapping_sub(0xD000).wrapping_add(0x1000);
                    let _ = sc;
                    let scores = gen2.syms.require("wEnemyAIMoveScores").map(|s| (s.addr - 0xD000) as usize + 0x1000).unwrap_or(0);
                    diffs.push(format!("scores {:02x?} vs {:02x?}, enemy move {:02x}/{:02x}", &want.wram[scores..scores + 4], &copy.wram[scores..scores + 4], want.wram[(a.wCurEnemyMove.addr - 0xC000) as usize], copy.wram[(a.wCurEnemyMove.addr - 0xC000) as usize]));
                    line = Some(format!("seed {s}: parts at checkpoint {point} (kind {kind} vs {}): {}", want.kind, diffs.join(", ")));
                    break 'frames;
                }
                point += 1;
            }
        }
        out.push(line.unwrap_or_else(|| format!("seed {s}: matched {point} checkpoints")));
    }
    Ok(out)
}
