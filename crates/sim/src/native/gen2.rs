//! Crystal battles on the native engine (`crystal_native`) instead of the emulator
//! (PLAN-native-gen2.md). The battle starts from the snapshot's RAM and draws its random numbers
//! from the parity stream the emulator's parity mode would use for the same run, so a native
//! battle and the emulator's parity battle of the same (seed, index) are the same battle.
//!
//! [`check`] plays runs both ways and reports the first place they part.

use super::{Checked, Divergence, Host, Recorder, Shared, Unsupported, stream_seed};
use crate::backend::BattleState;
use crate::driver::{Driver, Outcome, RngMode, RunRecord, TurnLog};
use crate::game::Game;
use crate::gen2::Gen2;
use anyhow::{Context, Result, bail};
use crystal_native::{Battle, Engine, Stop};
use emu::Mem;
use std::cell::RefCell;
use std::rc::Rc;

/// What a native battle needs from the game: the engine and the Crystal backend (for reading
/// the battle state the strategy sees).
pub struct Native {
    pub engine: Engine,
    pub gen2: Gen2,
}

impl Native {
    pub fn load(game: &Game) -> Result<Native> {
        if game.generation() != 2 {
            bail!("the native engine is Crystal's; this is {}", game.kind.title());
        }
        let gen2 = Gen2::load(&game.rom, &game.paths)?;
        let engine = Engine::new(&game.rom, &gen2.syms).context("setting up the native engine")?;
        Ok(Native { engine, gen2 })
    }
}

impl<'e> Host<Battle<'e>> for Native {
    fn state(&self, b: &Battle<'e>) -> BattleState {
        self.gen2.state_of(b)
    }

    fn my_hp(&self, b: &Battle<'e>) -> u16 {
        let a = &self.gen2.addrs;
        b.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 16)
    }

    fn foes_left(&self, b: &Battle<'e>) -> u8 {
        self.gen2.foes_left(b).0
    }

    fn ended(&self, b: &Battle<'e>) -> Option<Outcome> {
        let a = &self.gen2.addrs;
        (b.read(a.wBattleEnded.bank, a.wBattleEnded.addr) != 0).then(|| match b.read(a.wBattleResult.bank, a.wBattleResult.addr) & 0x3f {
            0 => Outcome::Win,
            1 => Outcome::Loss,
            _ => Outcome::Draw,
        })
    }

    /// `wCurEnemyMove`, 0 if it is not one of its moves, as the driver logs it at the battle menu.
    fn foe_move(&self, b: &Battle<'e>) -> u16 {
        let a = &self.gen2.addrs;
        let mv = b.read(a.wCurEnemyMove.bank, a.wCurEnemyMove.addr);
        let foe = crystal::state::BattleMon::read(b, a.wEnemyMon);
        if foe.moves.contains(&mv) { mv as u16 } else { 0 }
    }

    fn party_moves(&self, b: &Battle<'e>) -> [u16; 4] {
        let a = &self.gen2.addrs;
        let slot = b.read(a.wCurBattleMon.bank, a.wCurBattleMon.addr) as u16;
        let at = a.wPartyMon1.offset(slot * crystal::state::PARTYMON_STRUCT_LENGTH + 2);
        std::array::from_fn(|i| b.read(at.bank, at.addr + i as u16) as u16)
    }

    fn turns(&self, b: &Battle<'e>) -> u32 {
        b.turns
    }

    fn max_turns(&self, b: &Battle<'e>) -> u32 {
        b.max_turns
    }
}

/// The snapshot's RAM (all of WRAM, then HRAM), which every native run of a driver starts from.
pub struct Start {
    pub wram: Vec<u8>,
    pub hram: Vec<u8>,
}

impl Start {
    pub fn of(driver: &Driver) -> Start {
        let mut m = driver.game.machine(driver.machine).expect("creating the emulator");
        m.restore(driver.snapshot);
        let e = m.as_any().downcast_ref::<emu::Emulator>().expect("a Game Boy machine");
        Start { wram: e.wram().to_vec(), hram: e.hram().to_vec() }
    }
}

/// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
pub fn run(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
    run_with(native, driver, start, index, |_| {}).map(|(r, _)| r)
}

/// A map for [`check_with`]: half the values `Random` returns become one of the values the
/// battle code compares with (0, 1, 255, the percentages' thresholds and their neighbours, the
/// damage roll's 217), the other half stay as drawn. Boundary cases then come up every battle.
pub fn boundary_rolls(value: u8, other: u8) -> u8 {
    const EDGES: [u8; 32] = [
        0, 1, 2, 0x18, 0x19, 0x1a, 0x32, 0x33, 0x34, 0x3f, 0x40, 0x41, 0x4c, 0x4d, 0x7f, 0x80, 0x81, 0x99, 0xb2, 0xb3,
        0xbf, 0xc0, 0xcc, 0xcd, 0xd8, 0xd9, 0xda, 0xe5, 0xe6, 0xfd, 0xfe, 0xff,
    ];
    if other & 1 == 0 { EDGES[(other >> 1) as usize % EDGES.len()] } else { value }
}

/// [`run`], with a hook at the top of every turn, returning the battle's `Random` call log.
pub fn run_with(
    native: &Native,
    driver: &Driver,
    start: &Start,
    index: u64,
    on_turn: impl FnMut(&Battle) + 'static,
) -> Result<(RunRecord, Vec<&'static str>), Unsupported> {
    run_mapped(native, driver, start, index, None, on_turn)
}

/// [`run_with`], every `Random` value passed through `roll_map` (see [`boundary_rolls`]).
pub fn run_mapped(
    native: &Native,
    driver: &Driver,
    start: &Start,
    index: u64,
    roll_map: Option<fn(u8, u8) -> u8>,
    mut on_turn: impl FnMut(&Battle) + 'static,
) -> Result<(RunRecord, Vec<&'static str>), Unsupported> {
    let seed = stream_seed(driver.master_seed, index);
    let mut battle = Battle::new(&native.engine, &start.wram, &start.hram, seed);
    battle.max_turns = driver.config.max_turns;
    battle.roll_map = roll_map;
    battle.log_random();
    battle.on_turn = Some(Box::new(move |b: &Battle| on_turn(b)));
    let recorder = Rc::new(RefCell::new(Recorder::new(native, driver, index)));
    let (stop, _) = battle.run(Box::new(Shared(recorder.clone())));
    let log = battle.random_log.take().unwrap_or_default();
    if let Stop::Unsupported(why) = &stop {
        return Err(Unsupported(why.clone(), log));
    }
    let recorder = Rc::try_unwrap(recorder).ok().expect("the battle gave the controller back").into_inner();
    Ok((recorder.finish(&battle, stop), log))
}

// --- native-check -----------------------------------------------------------------------------

/// Memory the comparison skips: what only the screen, sound, menus and statistics use.
/// Whether the byte at (bank, addr) is skipped: every name it has is one of [`ignored`]'s.
pub(crate) fn ignored_at(syms: &crystal::Symbols, bank: u8, addr: u16) -> bool {
    // Battle scratch that is rewritten before every use (the AI's scores are set afresh each
    // turn; in between, the HP bar and HUD code leave leftovers in the bytes they share).
    const SCRATCH: &[(&str, u16)] = &[("wEnemyAIMoveScores", 4)];
    if SCRATCH.iter().any(|&(n, len)| syms.get(n).is_some_and(|s| s.bank == bank && (s.addr..s.addr + len).contains(&addr))) {
        return true;
    }
    let names = syms.names_at(bank, addr);
    !names.is_empty() && names.iter().all(|n| ignored(n))
}

pub(crate) fn ignored(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "wTilemap", "wAttrmap", "wTempTilemap", "wShadowOAM", "wVirtualOAM", "wStack", "wMusic", "wChannel", "wSFX", "wSound",
        "wCry", "wBattleAnim", "wLYOverrides", "wMenu", "w2DMenu", "wStringBuffer", "wStats", "wMoveGrammar", "wTextbox",
        "wWindowStack", "wBGP", "wOBP", "wJoypad", "wRequested", "wSprite", "wTileAnimation", "wPrinter", "wBGMapBuffer",
        "wBGMapPalBuffer", "wBGPals", "wOBPals", "wCurHPAnim", "wHPBar", "wHPBuffer", "wWhichHPBar", "wListMoves",
        "wFXAnimID", "wNumHits", "wBattleAnimParam", "wKeyItems", "wPlayerHPPal", "wEnemyHPPal", "wBattleHUD",
        "wDisplayedMove", "wCurIcon", "wPartyMenu", "wOptions", "wTextDelay", "wGameTime", "wSpriteAnim", "wDexList",
        "wDecompress", "wScrolling", "wPlayerStepVector", "wDayOfWeek", "wTimeOfDay", "wCurTimeOfDay", "wRTC", "wStart",
        "wPalette", "wMobile", "wLinkBattleRNs", "wRedrawRowOrColumn", "wTempMon", "wBuffer", "wScratch", "wDudeMonster",
        "wNamedObjectIndex", "wCurSpecies", "wPokemonData", "wPlayerMinimized", "wEnemyMinimized", "wRestartClock", "wPredefHL",
        // Menus, cursors, far calls, the HP bar's animation, sound, and overworld unions.
        "wNamedObjectType", "wMenuData", "wMoreMenuData", "wCursor", "wFarCall", "wBattleMenuCursorPosition", "wNumMoves",
        "wCurHPAnim", "wCurHPBarPixels", "wLinkBattleRN", "wFieldMoveData", "wCurTrack", "wCurMusicByte", "wCurSFX",
        "wPitchSweep", "wLowHealthAlarm", "wCurChannel", "wCurEnemyItem", "wPredef", "wNewHPBarPixels",
        "wUnusedNamesPointer", "wLZ", "wStereo", "wNoise", "wVolume", "wMusicFade", "wLastVolume", "wSoundOutput", "wSoundInput", "wSFX", "wDanger",
    ];
    const HRAM: &[&str] = &[
        "hROMBank", "hVBlank", "hBGMap", "hSCX", "hSCY", "hWX", "hWY", "hLCD", "hJoy", "hFrame", "hOAM", "hCGB", "hSPB",
        "hTiles", "hGraphic", "hTilesPerCycle", "hInMenu", "hRandomAdd", "hRandomSub", "hMultiplicand", "hMultiplier",
        "hProduct", "hDividend", "hDivisor", "hQuotient", "hRemainder", "hMathBuffer", "hPrintNum", "hSerial", "hClock",
        "hSeconds", "hMinutes", "hHours", "hDelay", "hUsed", "hMapAnims", "hTileAnim", "hLYOverride", "hWRAMBank", "hSRAM",
        "hBuffer", "hMoney", "hConnect", "hDivide", "hStartRow", "hBattleTurn", "hDMA", "hSystemBooted", "hMG", "hFFC",
        "hMapObjectIndex", "hTempBank", "hFarByte",
    ];
    // Unnamed labels (`wd1f3`) say nothing about a byte.
    let anonymous = name.len() == 5 && name.starts_with('w') && name[1..].chars().all(|c| c.is_ascii_hexdigit());
    anonymous || PREFIXES.iter().any(|p| name.starts_with(p)) || HRAM.iter().any(|p| name.starts_with(p))
}

/// Which bytes of battle memory the checks compare: not those whose every name is display or
/// scratch ([`ignored`]), and not those that differ between two plays of the same parity battle
/// with different waits at the menus (they depend on timing, not on the battle).
#[derive(Clone)]
pub struct Mask {
    /// Indices into `C000-DFFF` (bank 0, then bank 1) and `FF80-FFFE`.
    pub wram: Vec<u16>,
    pub hram: Vec<u8>,
}

impl Mask {
    pub fn new(syms: &crystal::Symbols, noise: &[bool]) -> Mask {
        let wram = (0..0x2000u16)
            .filter(|&i| {
                let (bank, addr) = if i < 0x1000 { (0u8, 0xC000 + i) } else { (1u8, 0xD000 + (i - 0x1000)) };
                !noise.get(i as usize).copied().unwrap_or(false) && !ignored_at(syms, bank, addr)
            })
            .collect();
        let hram = (0..0x7fu8)
            .filter(|&i| !noise.get(0x2000 + i as usize).copied().unwrap_or(false) && !ignored_at(syms, 0, 0xFF80 + i as u16))
            .collect();
        Mask { wram, hram }
    }

    /// The compared bytes that differ, named (at most `max`), as (first/second).
    pub fn diffs(&self, syms: &crystal::Symbols, a_wram: &[u8], a_hram: &[u8], b_wram: &[u8], b_hram: &[u8], max: usize) -> Vec<String> {
        let mut out = Vec::new();
        for &i in &self.wram {
            let i = i as usize;
            if a_wram[i] == b_wram[i] {
                continue;
            }
            if out.len() >= max {
                break;
            }
            let (bank, addr) = if i < 0x1000 { (0u8, 0xC000 + i as u16) } else { (1u8, 0xD000 + (i - 0x1000) as u16) };
            let names = syms.names_at(bank, addr);
            let base = names.first().and_then(|n| syms.get(n)).map_or(addr, |s| s.addr);
            out.push(format!("{}+{} ({:02x}/{:02x})", names.join("/"), addr - base, a_wram[i], b_wram[i]));
        }
        for &i in &self.hram {
            let i = i as usize;
            if a_hram.get(i) == b_hram.get(i) || out.len() >= max {
                continue;
            }
            let (a, b) = (a_hram.get(i).copied().unwrap_or(0), b_hram.get(i).copied().unwrap_or(0));
            out.push(format!("{} ({a:02x}/{b:02x})", syms.names_at(0, 0xFF80 + i as u16).join("/")));
        }
        out
    }

    pub fn same(&self, a_wram: &[u8], a_hram: &[u8], b_wram: &[u8], b_hram: &[u8]) -> bool {
        self.wram.iter().all(|&i| a_wram[i as usize] == b_wram[i as usize])
            && self.hram.iter().all(|&i| a_hram.get(i as usize) == b_hram.get(i as usize))
    }
}

/// The bytes that depend on timing: play parity runs `runs` with no waits and with random waits
/// at the menus (the same battles) with `breakpoints`, and mark every byte that differs at a
/// checkpoint. Index `0x2000 + i` is HRAM byte `i`.
pub fn timing_noise(driver: &Driver, breakpoints: &[emu::Breakpoint], runs: &[u64]) -> Result<Vec<bool>> {
    let mut noise = vec![false; 0x2000 + 0x7f];
    for &i in runs {
        let mut plays = Vec::new();
        for delay in [None, Some(120), Some(37)] {
            let d = Driver { config: crate::driver::RunConfig { max_delay: delay, keep_log: false, ..driver.config.clone() }, ..*driver };
            let mut m = d.emulator();
            m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine").set_breakpoints(breakpoints.to_vec(), 0x1d);
            d.run(m.as_mut(), i, None);
            plays.push(m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine").take_hits());
        }
        for other in &plays[1..] {
            for ((ka, a), (kb, b)) in plays[0].iter().zip(other.iter()) {
                if ka != kb {
                    break;
                }
                for j in 0..0x2000 {
                    if a.wram[j] != b.wram[j] {
                        noise[j] = true;
                    }
                }
                for j in 0..0x7f.min(a.hram.len()).min(b.hram.len()) {
                    if a.hram[j] != b.hram[j] {
                        noise[0x2000 + j] = true;
                    }
                }
            }
        }
    }
    Ok(noise)
}

/// The mask `native-check` compares with: names, and timing noise measured at turn starts.
pub fn check_mask(native: &Native, driver: &Driver, runs: &[u64]) -> Result<Mask> {
    let bt = native.gen2.addrs.BattleTurn;
    let noise = timing_noise(driver, &[emu::Breakpoint { bank: bt.bank, addr: bt.addr }], runs)?;
    Ok(Mask::new(&native.gen2.syms, &noise))
}

/// The memory of one turn's start, as the emulator or the engine had it.
#[derive(Clone)]
pub struct TurnMemory {
    /// `C000-DFFF` (bank 0, then bank 1).
    pub wram: Vec<u8>,
    /// `FF80-FFFE`.
    pub hram: Vec<u8>,
}

/// The routine a native or emulator `Random` call came from, without wrappers or local labels.
fn routine(name: &str) -> String {
    let n = name.rsplit(" <- ").next().unwrap_or(name);
    let n = n.split('.').next().unwrap_or(n);
    match n {
        "BattleCommand_CheckTurn" => "CheckTurn".into(),
        other => other.to_string(),
    }
}

/// The emulator's run in parity mode: the record, its memory at each turn's start (the
/// breakpoint at `BattleTurn`), and its `Random` callers.
pub fn emulator_run(native: &Native, driver: &Driver, index: u64) -> Result<(RunRecord, Vec<TurnMemory>, Vec<String>)> {
    emulator_run_mapped(native, driver, index, None)
}

/// [`emulator_run`], every `Random` value passed through `roll_map`.
pub fn emulator_run_mapped(
    native: &Native,
    driver: &Driver,
    index: u64,
    roll_map: Option<fn(u8, u8) -> u8>,
) -> Result<(RunRecord, Vec<TurnMemory>, Vec<String>)> {
    if driver.config.rng != RngMode::Parity {
        bail!("the comparison needs a parity-mode driver");
    }
    let mut m = driver.emulator();
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    e.set_random_override(Some(native.gen2.random_override(true)?));
    if roll_map.is_some() {
        e.set_random_options(emu::RandomOptions { roll_map, ..Default::default() });
    }
    let bt = native.gen2.addrs.BattleTurn;
    e.set_breakpoints(vec![emu::Breakpoint { bank: bt.bank, addr: bt.addr }], 0x1d);
    let rec = driver.run(m.as_mut(), index, None);
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    let turns = e.take_hits().into_iter().map(|(_, c)| TurnMemory { wram: c.wram[..0x2000].to_vec(), hram: c.hram.clone() }).collect();
    let syms = &native.gen2.syms;
    let calls = e.take_random_calls().iter().map(|c| attribute(syms, c)).collect();
    Ok((rec, turns, calls))
}

/// Name the routine a logged emulator call came from (through `BattleRandom` and `RandomRange`).
pub fn attribute(syms: &crystal::Symbols, c: &emu::RandomCall) -> String {
    let in_routine =
        |name: &str, addr: u16| syms.get(name).is_some_and(|s| addr >= s.addr && syms.next_after(s).is_some_and(|e| addr < e.addr));
    let (bank, addr, via) = if in_routine("BattleRandom", c.caller) {
        ((c.deeper[0] >> 8) as u8, c.deeper[1], "BattleRandom <- ")
    } else if in_routine("RandomRange", c.caller) {
        (c.bank, c.deeper[1], "RandomRange <- ")
    } else {
        (c.bank, c.caller, "")
    };
    let name = syms.name_at(bank, addr.wrapping_sub(1)).unwrap_or("?");
    format!("{via}{name}")
}

/// Compare run `index` played both ways.
pub fn check(native: &Native, driver: &Driver, start: &Start, mask: &Mask, index: u64) -> Result<Checked> {
    check_with(native, driver, start, mask, index, None)
}

/// [`check`] with every `Random` value passed through `roll_map` on both sides.
pub fn check_with(native: &Native, driver: &Driver, start: &Start, mask: &Mask, index: u64, roll_map: Option<fn(u8, u8) -> u8>) -> Result<Checked> {
    let (emu_rec, emu_turns, emu_calls) = emulator_run_mapped(native, driver, index, roll_map)?;
    let native_turns = std::sync::Arc::new(std::sync::Mutex::new(Vec::<TurnMemory>::new()));
    let sink = native_turns.clone();
    let hook = move |b: &Battle| {
        let m = b.memory();
        sink.lock().unwrap().push(TurnMemory { wram: m[0xC000..0xE000].to_vec(), hram: m[0xFF80..0xFFFF].to_vec() });
    };
    let (nat_rec, nat_calls, unsupported) = match run_mapped(native, driver, start, index, roll_map, hook) {
        Ok((rec, calls)) => (Some(rec), calls, None),
        Err(Unsupported(why, calls)) => (None, calls, Some(why)),
    };
    let nat_turns = native_turns.lock().unwrap().clone();
    let syms = &native.gen2.syms;
    let differ = |turn: u32, what: String| Ok(Checked::Differs(Divergence { run: index, turn, what }));

    // The `Random` callers, in order (as far as the native battle got).
    for (i, (a, b)) in emu_calls.iter().zip(nat_calls.iter()).enumerate() {
        if routine(a) != routine(b) {
            return differ(0, format!("Random call {} came from {a} in the game, {b} natively", i + 1));
        }
    }
    if nat_calls.len() > emu_calls.len() {
        return differ(0, format!("{} Random calls natively, {} in the game", nat_calls.len(), emu_calls.len()));
    }

    // Memory at the top of each turn both reached.
    for (t, (a, b)) in emu_turns.iter().zip(nat_turns.iter()).enumerate() {
        let diffs = mask.diffs(syms, &a.wram, &a.hram, &b.wram, &b.hram, 12);
        if !diffs.is_empty() {
            return differ(t as u32 + 1, format!("memory at the top of turn {} (game/native): {}", t + 1, diffs.join(", ")));
        }
    }
    let Some(nat_rec) = nat_rec else {
        let why = unsupported.unwrap_or_default();
        return Ok(Checked::Unsupported(format!("{why} (after {} matching Random calls)", nat_calls.len())));
    };

    // The records.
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
    for (a, b) in emu_rec.log.iter().zip(nat_rec.log.iter()) {
        let hits = |l: &TurnLog| l.hits.iter().map(|h| (h.on_me, h.damage, h.crit, h.move_id)).collect::<Vec<_>>();
        if (a.my_move, a.foe_move) != (b.my_move, b.foe_move) || hits(a) != hits(b) {
            return differ(
                a.turn,
                format!(
                    "turn {}: game {}/{} hits {:?}, native {}/{} hits {:?}",
                    a.turn, a.my_move, a.foe_move, hits(a), b.my_move, b.foe_move, hits(b)
                ),
            );
        }
    }
    Ok(Checked::Same { turns: nat_rec.turns, calls: nat_calls.len() })
}

/// [`check`] runs `range` on `threads` threads, in run order.
pub fn check_many(native: &Native, driver: &Driver, start: &Start, range: std::ops::Range<u64>, threads: usize) -> Result<Vec<(u64, Checked)>> {
    use rayon::prelude::*;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    let mask = check_mask(native, driver, &[range.start, range.start + 1])?;
    Ok(pool.install(|| {
        range
            .into_par_iter()
            .map(|i| (i, check(native, driver, start, &mask, i).unwrap_or_else(|e| Checked::Unsupported(format!("error: {e:#}")))))
            .collect()
    }))
}
