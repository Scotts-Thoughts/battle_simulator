//! Red, Blue and Yellow battles on the native engine (`gen1_native`) instead of the emulator
//! (PLAN-native-gen1-4.md). As for Crystal (`native::gen2`): the battle starts from the snapshot's
//! RAM and draws its random numbers from the parity stream the emulator's parity mode uses for
//! the same run, so the two are the same battle.
//!
//! [`check`] plays runs both ways and reports the first place they part.

use super::{Checked, Divergence, Host, Recorder, Shared, Unsupported, stream_seed};
use crate::backend::BattleState;
use crate::driver::{Driver, Outcome, RngMode, RunRecord, TurnLog};
use crate::game::Game;
use crate::gen1::Gen1;
use anyhow::{Context, Result, bail};
use emu::Mem;
use gen1_native::{Battle, Engine, Stop};
use std::cell::RefCell;
use std::rc::Rc;

/// What a native battle needs from the game: the engine and the Gen 1 backend (for reading the
/// battle state the strategy sees).
pub struct Native {
    pub engine: Engine,
    pub gen1: Gen1,
}

impl Native {
    pub fn load(game: &Game) -> Result<Native> {
        if game.generation() != 1 {
            bail!("this native engine is Generation 1's; this is {}", game.kind.title());
        }
        let gen1 = Gen1::load(game.kind, &game.rom, &game.paths)?;
        let engine = Engine::new(&game.rom, &gen1.syms).context("setting up the native engine")?;
        Ok(Native { engine, gen1 })
    }
}

impl<'e> Host<Battle<'e>> for Native {
    fn state(&self, b: &Battle<'e>) -> BattleState {
        self.gen1.state_of(b)
    }

    fn my_hp(&self, b: &Battle<'e>) -> u16 {
        let a = &self.gen1.addrs;
        b.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 1)
    }

    fn foes_left(&self, b: &Battle<'e>) -> u8 {
        gen1::state::foes_left(b, &self.gen1.addrs).0
    }

    /// Both fainted: the game's verdict is whether anyone else in the party can still fight (as
    /// the backend's frame reader decides it).
    fn ended(&self, b: &Battle<'e>) -> Option<Outcome> {
        let both = self.my_hp(b) == 0 && self.foes_left(b) == 0;
        both.then(|| if self.gen1.others_alive(b) { Outcome::Win } else { Outcome::Loss })
    }

    /// `wEnemySelectedMove`, 0 if it is not one of its moves.
    fn foe_move(&self, b: &Battle<'e>) -> u16 {
        let a = &self.gen1.addrs;
        let mv = b.read(a.wEnemySelectedMove.bank, a.wEnemySelectedMove.addr);
        let foe = gen1::state::BattleMon::read(b, a.wEnemyMon);
        if foe.moves.contains(&mv) { mv as u16 } else { 0 }
    }

    fn party_moves(&self, b: &Battle<'e>) -> [u16; 4] {
        let a = &self.gen1.addrs;
        let slot = b.read(a.wPlayerMonNumber.bank, a.wPlayerMonNumber.addr) as u16;
        let at = a.wPartyMon1.offset(slot * gen1::state::PARTYMON_STRUCT_LENGTH + 8);
        std::array::from_fn(|i| b.read(at.bank, at.addr + i as u16) as u16)
    }

    fn turns(&self, b: &Battle<'e>) -> u32 {
        b.turns
    }

    fn max_turns(&self, b: &Battle<'e>) -> u32 {
        b.max_turns
    }
}

/// The snapshot's RAM (`C000-DFFF`, then HRAM), which every native run of a driver starts from.
pub struct Start {
    pub wram: Vec<u8>,
    pub hram: Vec<u8>,
}

impl Start {
    pub fn of(driver: &Driver) -> Start {
        let mut m = driver.game.machine(driver.machine).expect("creating the emulator");
        m.restore(driver.snapshot);
        let e = m.as_any().downcast_ref::<emu::Emulator>().expect("a Game Boy machine");
        Start { wram: e.wram()[..0x2000].to_vec(), hram: e.hram().to_vec() }
    }
}

/// A test stream for the comparisons: `Random`'s value replaced, a quarter of the time, by one of
/// the values the game compares rolls against (0, 255, the thresholds and one either side),
/// chosen by the second byte. Native and emulator apply the same map (`--boundary`).
pub fn boundary_roll(first: u8, second: u8) -> u8 {
    const EDGES: &[u8] = &[
        0, 1, 2, 0xfe, 0xff, // ends
        0x3e, 0x3f, 0x40, // 25 percent (63)
        0x7e, 0x7f, 0x80, 0x81, // 50 percent + 1 (128), confusion ($80)
        0xbd, 0xbe, 0xbf, // 75 percent - 1 (190)
        0x65, 0x66, 0x67, // Dewgong ($66)
        0x54, 0x55, 0x56, // 33 percent + 1 (85)
        0x19, 0x1a, 0x1b, // 10 percent + 1 (26)
        0x4c, 0x4d, 0x4e, // 30 percent + 1 (77)
        0xd8, 0xd9, 0xda, // the damage roll's 217 (after rrca: 0xb1-0xb3 / 0xb2)
        0xb1, 0xb2, 0xb3, 0x63, 0x64, 0x65,
    ];
    if second & 3 == 0 { EDGES[(second >> 2) as usize % EDGES.len()] } else { first }
}

/// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
pub fn run(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
    run_with(native, driver, start, index, None, |_| {}).map(|(r, _)| r)
}

/// [`run`], with a roll map (the boundary test streams) and a hook at the top of every turn,
/// returning the battle's `Random` call log.
pub fn run_with(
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

/// Whether a memory byte's name is display, sound, menus, text, scratch the game rewrites
/// before reading, or the stp builds' statistics.
pub(crate) fn ignored(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "wTileMap", "wSerial", "wOAMBuffer", "wShadowOAM", "wAudio", "wChannel", "wMusic", "wSFX", "wSound", "wFrequency",
        "wMenu", "wCurrentMenuItem", "wTopMenuItem", "wMaxMenuItem", "wLastMenuItem", "wTileBehindCursor", "wHPBar",
        "wTextBox", "wStringBuffer", "wNameBuffer", "wMoveGrammar", "wAnimation", "wAnimPal", "wSprite", "wLetterPrinting",
        "wOptions", "wStats", "wPlayerHPBarColor", "wEnemyHPBarColor", "wLowHealthAlarm", "wJoy", "wRedrawRowOrColumn",
        "wBGMap", "wMovesString", "wBattleAndStartSavedMenuItem", "wTextDest", "wPrintItemPrices", "wListScrollOffset",
        "wDisableVBlankWYUpdate", "wSlotMachine", "wOverworldMap", "wTempCoord", "wNewSoundID", "wTempo", "wDisable",
        "wLastMusicSoundID", "wSavedLastMusic", "wPikachu", "wDexMaxSeenMon", "wFlags", "wNumMovesMinusOne", "wPPUpCount",
        "wWhichTrade", "wTrainerScreen", "wUnusedC", "wUnusedD", "wSimulatedJoypad", "wOverrideSimulatedJoypad",
        "wCurOpponentTrainerClass", "wSpriteStateData", "wTilesetGraphics", "wMapView", "wPrinter", "wSaveFile", "wLinkMenu",
        "wDownscaled", "wSwitchPartyMonTempBuffer", "wPartyMenu", "wNameList", "wPredef", "wFont", "wCGB", "wPal",
        "wUpdateSpritesEnabled", "wBGP", "wOBP", "wWindowStack", "wLetterPrintingDelay", "wSkipTextDelay", "wTextBoxID",
        "wAutoTextBox", "wCoord", "wTrainerHeader", "wNPC", "wEnemyMonNick", "wBattleMonNick", "wMoves", "wFrame",
        // Sound (Yellow spells them `wSfx`), screen and animation leftovers, text buffers.
        "wSfx", "wMonDataLocation", "wCheckFor180DegreeTurn", "wStatusScreen", "wNormalMaxPPList", "wGainBoostedExp",
        "wVBlankSavedROMBank", "wTempPic", "wGBCPal", "wLastOBP", "wFBTileCounter", "wNumFBTiles", "wSubAnim",
        "wTileMapBackup", "wSurfingMinigame", "wcd6d", "wHoF", "wOaksAide", "wPlayerSpinInPlace", "wPlayerSpinWhileMoving",
        "wAnimatedObject", "wCurrentAnimatedObject", "wCurAnimatedObject", "wAnimSoundID", "wLYOverrides", "wHandshakeFrameDelay", "wFarCopyDataSavedROMBank", "wSerialPartyMonsPatchList", "wSlotMachine", "wChangeMonPic", "wUnusedNamePointer",
        "wExpAmountGained", "wPlayTime", "wSavedVolume", "wIgnoreInputCounter", "wAIItem", "wUsedItemOnWhichPokemon", "wEvosMovesEnd", "wEvoDataBuffer", "wMoveData", "wPPUpCountAndMaxPP", "wBattleMenuCurrentPP",
        // Rewritten before every read: the AI's scores and the yes/no box's saved tiles.
        "wBuffer",
        // The stack and what follows the boxes.
        "wBoxDataEnd", "wBoxMonNicksEnd", "wStack", "wBGPPalsBuffer",
    ];
    // Unnamed labels (`wd11e`) say nothing about a byte.
    let anonymous = name.len() == 5 && name.starts_with('w') && name[1..].chars().all(|c| c.is_ascii_hexdigit());
    anonymous || PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Whether the byte at `addr` is skipped: every name it has is one of [`ignored`]'s, or it is in
/// HRAM other than `hWhoseTurn` (math scratch, the joypad, the screen, the RNG bytes VBlank
/// keeps stirring).
pub(crate) fn ignored_at(syms: &crystal::Symbols, addr: u16) -> bool {
    if addr >= 0xFF80 {
        return syms.get("hWhoseTurn").is_none_or(|s| s.addr != addr);
    }
    // wBuffer's 30 bytes, whatever their other names: the AI's scores and the yes/no box's saved
    // screen tiles, each written before it is read.
    if syms.get("wBuffer").is_some_and(|s| (s.addr..s.addr + 30).contains(&addr)) {
        return true;
    }
    // Union bytes have many names: skip the byte when any of them is display or scratch, unless
    // one of them is battle state.
    const KEEP: &[&str] = &[
        "wBattleMon", "wEnemyMon", "wPlayerBattleStatus", "wEnemyBattleStatus", "wPlayerMove", "wEnemyMove", "wPlayerSelected",
        "wEnemySelected", "wPartyMon", "wDamage", "wMoveMissed", "wCriticalHit", "wTotalPayDay", "wAICount", "wActionResult",
        "wMoveDidntMiss", "wEscaped", "wIsInBattle", "wAILayer2", "wPlayerMon", "wEnemyMon", "wPlayerConfused", "wEnemyConfused",
        "wPlayerToxic", "wEnemyToxic", "wPlayerDisabled", "wEnemyDisabled", "wPlayerBide", "wEnemyBide", "wPlayerNumAttacks",
        "wEnemyNumAttacks", "wPlayerSubstitute", "wEnemySubstitute", "wPlayerUsedMove", "wEnemyUsedMove",
        "wTransformedEnemyMonOriginalDVs", "wPartyGainExpFlags", "wPartyFoughtCurrentEnemyFlags", "wEnemyPartyCount",
        "wPartyCount", "wPlayerID", "wObtainedBadges", "wTrainerClass",
    ];
    let names = syms.names_at(0, addr);
    if names.is_empty() {
        return false;
    }
    let keep = names.iter().any(|n| KEEP.iter().any(|k| n.starts_with(k)) && !n.ends_with("Nick") && !n.ends_with("HPBarColor"));
    !keep && names.iter().any(|n| ignored(n))
}

/// Which bytes the checks compare (`C000-DFFF`, then HRAM).
#[derive(Clone)]
pub struct Mask {
    pub wram: Vec<u16>,
    pub hram: Vec<u8>,
}

impl Mask {
    pub fn new(syms: &crystal::Symbols, noise: &[bool]) -> Mask {
        let wram = (0..0x2000u16).filter(|&i| !noise.get(i as usize).copied().unwrap_or(false) && !ignored_at(syms, 0xC000 + i)).collect();
        let hram = (0..0x7fu8)
            .filter(|&i| !noise.get(0x2000 + i as usize).copied().unwrap_or(false) && !ignored_at(syms, 0xFF80 + i as u16))
            .collect();
        Mask { wram, hram }
    }

    /// The compared bytes that differ, named (at most `max`), as (first/second).
    pub fn diffs(&self, syms: &crystal::Symbols, a: &TurnMemory, b: &TurnMemory, max: usize) -> Vec<String> {
        let mut out = Vec::new();
        for &i in &self.wram {
            let i = i as usize;
            if a.wram[i] == b.wram[i] {
                continue;
            }
            if out.len() >= max {
                break;
            }
            let addr = 0xC000 + i as u16;
            let names = syms.names_at(0, addr);
            let base = names.first().and_then(|n| syms.get(n)).map_or(addr, |s| s.addr);
            out.push(format!("{}+{} ({:02x}/{:02x})", names.join("/"), addr - base, a.wram[i], b.wram[i]));
        }
        for &i in &self.hram {
            let i = i as usize;
            if a.hram.get(i) == b.hram.get(i) || out.len() >= max {
                continue;
            }
            let (x, y) = (a.hram.get(i).copied().unwrap_or(0), b.hram.get(i).copied().unwrap_or(0));
            out.push(format!("{} ({x:02x}/{y:02x})", syms.names_at(0, 0xFF80 + i as u16).join("/")));
        }
        out
    }
}

/// The memory of one turn's start.
#[derive(Clone)]
pub struct TurnMemory {
    /// `C000-DFFF`.
    pub wram: Vec<u8>,
    /// `FF80-FFFE`.
    pub hram: Vec<u8>,
}

/// An emulator for `driver` in parity mode, logging `Random` calls, with `roll_map`.
fn parity_emulator(native: &Native, driver: &Driver, roll_map: Option<fn(u8, u8) -> u8>, log: bool) -> Result<Box<dyn emu::Machine>> {
    let mut m = driver.emulator();
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    let mut options = native.gen1.random_options()?;
    options.roll_map = roll_map;
    e.set_random_options(options);
    e.set_random_override(Some(native.gen1.random_override(log)?));
    Ok(m)
}

/// The bytes that depend on timing: play parity runs `runs` with no waits and with random waits
/// at the menus (the same battles) and mark every byte that differs at a turn's start. Index
/// `0x2000 + i` is HRAM byte `i`.
pub fn timing_noise(native: &Native, driver: &Driver, runs: &[u64]) -> Result<Vec<bool>> {
    let mut noise = vec![false; 0x2000 + 0x7f];
    let ml = native.gen1.addrs.MainInBattleLoop;
    let bank_hram = native.gen1.addrs.rom_bank_hram();
    for &i in runs {
        let mut plays = Vec::new();
        for delay in [None, Some(120), Some(37)] {
            let d = Driver { config: crate::driver::RunConfig { max_delay: delay, keep_log: false, ..driver.config.clone() }, ..*driver };
            let mut m = parity_emulator(native, &d, None, false)?;
            let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
            e.set_breakpoints(vec![emu::Breakpoint { bank: ml.bank, addr: ml.addr }], bank_hram);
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
    let noise = timing_noise(native, driver, runs)?;
    Ok(Mask::new(&native.gen1.syms, &noise))
}

/// The routine a `Random` call came from, without local labels.
fn routine(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

/// The emulator's run in parity mode: the record, its memory at each turn's start (the
/// breakpoint at `MainInBattleLoop`), and its `Random` callers.
pub fn emulator_run(native: &Native, driver: &Driver, index: u64, roll_map: Option<fn(u8, u8) -> u8>) -> Result<(RunRecord, Vec<TurnMemory>, Vec<String>)> {
    if driver.config.rng != RngMode::Parity {
        bail!("the comparison needs a parity-mode driver");
    }
    let mut m = parity_emulator(native, driver, roll_map, true)?;
    let ml = native.gen1.addrs.MainInBattleLoop;
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    e.set_breakpoints(vec![emu::Breakpoint { bank: ml.bank, addr: ml.addr }], native.gen1.addrs.rom_bank_hram());
    let rec = driver.run(m.as_mut(), index, None);
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    let turns = e.take_hits().into_iter().map(|(_, c)| TurnMemory { wram: c.wram[..0x2000].to_vec(), hram: c.hram.clone() }).collect();
    let syms = &native.gen1.syms;
    let calls = e.take_random_calls().iter().map(|c| syms.name_at(c.bank, c.caller.wrapping_sub(1)).unwrap_or("?").to_string()).collect();
    Ok((rec, turns, calls))
}

/// Compare run `index` played both ways.
pub fn check(native: &Native, driver: &Driver, start: &Start, mask: &Mask, index: u64) -> Result<Checked> {
    check_with(native, driver, start, mask, index, None)
}

/// [`check`] with a roll map (the boundary test streams).
pub fn check_with(native: &Native, driver: &Driver, start: &Start, mask: &Mask, index: u64, roll_map: Option<fn(u8, u8) -> u8>) -> Result<Checked> {
    let (emu_rec, emu_turns, emu_calls) = emulator_run(native, driver, index, roll_map)?;
    let native_turns = std::sync::Arc::new(std::sync::Mutex::new(Vec::<TurnMemory>::new()));
    let sink = native_turns.clone();
    let hook = move |b: &Battle| {
        let m = b.memory();
        sink.lock().unwrap().push(TurnMemory { wram: m[0xC000..0xE000].to_vec(), hram: m[0xFF80..0xFFFF].to_vec() });
    };
    let (nat_rec, nat_calls, unsupported) = match run_with(native, driver, start, index, roll_map, hook) {
        Ok((rec, calls)) => (Some(rec), calls, None),
        Err(Unsupported(why, calls)) => (None, calls, Some(why)),
    };
    let nat_turns = native_turns.lock().unwrap().clone();
    let syms = &native.gen1.syms;
    let differ = |turn: u32, what: String| Ok(Checked::Differs(Divergence { run: index, turn, what }));

    for (i, (a, b)) in emu_calls.iter().zip(nat_calls.iter()).enumerate() {
        if routine(a) != routine(b) {
            return differ(0, format!("Random call {} came from {a} in the game, {b} natively", i + 1));
        }
    }
    if nat_calls.len() > emu_calls.len() {
        return differ(
            0,
            format!(
                "{} Random calls natively, {} in the game (the game's run: {:?} in {} turns{}; native next: {})",
                nat_calls.len(),
                emu_calls.len(),
                emu_rec.outcome,
                emu_rec.turns,
                emu_rec.stall_reason.as_deref().map(|s| format!(", {s}")).unwrap_or_default(),
                nat_calls[emu_calls.len()]
            ),
        );
    }
    for (t, (a, b)) in emu_turns.iter().zip(nat_turns.iter()).enumerate() {
        let diffs = mask.diffs(syms, a, b, 12);
        if !diffs.is_empty() {
            return differ(t as u32 + 1, format!("memory at the top of turn {} (game/native): {}", t + 1, diffs.join(", ")));
        }
    }
    let Some(nat_rec) = nat_rec else {
        let why = unsupported.unwrap_or_default();
        return Ok(Checked::Unsupported(format!("{why} (after {} matching Random calls)", nat_calls.len())));
    };
    if nat_calls.len() != emu_calls.len() {
        return differ(nat_rec.turns, format!("{} Random calls natively, {} in the game", nat_calls.len(), emu_calls.len()));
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
    for (a, b) in emu_rec.log.iter().zip(nat_rec.log.iter()) {
        let hits = |l: &TurnLog| l.hits.iter().map(|h| (h.on_me, h.damage, h.crit, h.move_id)).collect::<Vec<_>>();
        if (a.my_move, a.foe_move) != (b.my_move, b.foe_move) || hits(a) != hits(b) {
            return differ(
                a.turn,
                format!("turn {}: game {}/{} hits {:?}, native {}/{} hits {:?}", a.turn, a.my_move, a.foe_move, hits(a), b.my_move, b.foe_move, hits(b)),
            );
        }
    }
    Ok(Checked::Same { turns: nat_rec.turns, calls: nat_calls.len() })
}

/// [`check`] runs `range` on `threads` threads, in run order.
pub fn check_many(native: &Native, driver: &Driver, start: &Start, range: std::ops::Range<u64>, threads: usize) -> Result<Vec<(u64, Checked)>> {
    check_many_with(native, driver, start, range, threads, None)
}

/// [`check_many`] with a roll map.
pub fn check_many_with(
    native: &Native,
    driver: &Driver,
    start: &Start,
    range: std::ops::Range<u64>,
    threads: usize,
    roll_map: Option<fn(u8, u8) -> u8>,
) -> Result<Vec<(u64, Checked)>> {
    use rayon::prelude::*;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    let mask = check_mask(native, driver, &[range.start, range.start + 1])?;
    Ok(pool.install(|| {
        range
            .into_par_iter()
            .map(|i| (i, check_with(native, driver, start, &mask, i, roll_map).unwrap_or_else(|e| Checked::Unsupported(format!("error: {e:#}")))))
            .collect()
    }))
}
