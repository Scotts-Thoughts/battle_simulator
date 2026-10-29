//! Crystal battles on the native engine (`crystal_native`) instead of the emulator
//! (PLAN-native-gen2.md). The battle starts from the snapshot's RAM and draws its random numbers
//! from the parity stream the emulator's parity mode would use for the same run, so a native
//! battle and the emulator's parity battle of the same (seed, index) are the same battle; the
//! record is built the way [`Driver::run`](crate::driver::Driver::run) builds it from the
//! emulator's frames.
//!
//! [`check`] plays runs both ways and reports the first place they part.

use crate::backend::BattleState;
use crate::driver::{Driver, EVERY_ENEMY, Hit, KoCause, LevelUp, Outcome, RngMode, RunRecord, TurnLog};
use crate::game::Game;
use crate::gen2::Gen2;
use crate::rng::Rng;
use crate::view::View;
use anyhow::{Context, Result, bail};
use crystal_native::{Battle, Choice, Controller, Engine, Event, Stop};
use emu::Mem;
use strategy::ast::{Flag, StatusKind};
use std::cell::RefCell;
use std::rc::Rc;
use strategy::{Executor, Reason, Strategy};

/// Struggle's move id.
const STRUGGLE: u16 = 165;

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

/// The parity stream's seed for run `index`: what [`Gen2`]'s `seed` gives the emulator.
pub fn stream_seed(master: u64, index: u64) -> u64 {
    Rng::for_run(master, index).next_u64()
}

/// Why a native battle could not be played (the battle is handed to the emulator), with the
/// `Random` callers up to that point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub String, pub Vec<&'static str>);

/// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
pub fn run(native: &Native, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
    run_with(native, driver, start, index, |_| {}).map(|(r, _)| r)
}

/// [`run`], with a hook at the top of every turn, returning the battle's `Random` call log.
pub fn run_with(
    native: &Native,
    driver: &Driver,
    start: &Start,
    index: u64,
    mut on_turn: impl FnMut(&Battle) + 'static,
) -> Result<(RunRecord, Vec<&'static str>), Unsupported> {
    let seed = stream_seed(driver.master_seed, index);
    let mut battle = Battle::new(&native.engine, &start.wram, &start.hram, seed);
    battle.max_turns = driver.config.max_turns;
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

/// The [`Recorder`] as the battle's controller, shared so the record can be taken after.
struct Shared<'a>(Rc<RefCell<Recorder<'a>>>);

impl Controller for Shared<'_> {
    fn choose_move(&mut self, b: &Battle) -> Option<Choice> {
        self.0.borrow_mut().choose_move(b)
    }

    fn learn_move(&mut self, b: &Battle, new_move: u8) -> Option<u8> {
        self.0.borrow_mut().learn_move(b, new_move)
    }

    fn event(&mut self, b: &Battle, event: &Event) -> bool {
        self.0.borrow_mut().event(b, event)
    }
}

/// Builds the run's record from the battle's events, as the driver does from frames, and makes
/// the strategy's choices.
struct Recorder<'a> {
    native: &'a Native,
    game: &'a Game,
    strategy: &'a Strategy,
    executor: Executor<'a>,
    record: RunRecord,
    keep_log: bool,
    struggle: u16,
    forced_struggle: Option<u32>,
    loss_rules: bool,
    seen_me: Option<(u8, [u16; 4], u8, u16)>,
    learnset: Option<Vec<u16>>,
    declined: Vec<u16>,
    learned: Vec<(u8, u16, u16)>,
    last_hit_on_me: Option<Hit>,
    status_at_hit: (StatusKind, bool),
    outcome: Option<Outcome>,
}

impl<'a> Recorder<'a> {
    fn new(native: &'a Native, driver: &'a Driver, index: u64) -> Recorder<'a> {
        let game = driver.game;
        let executor = Executor::new(driver.strategy);
        Recorder {
            native,
            game,
            strategy: driver.strategy,
            loss_rules: executor.has_loss_rules(),
            executor,
            record: RunRecord {
                run: index,
                outcome: Outcome::Stalled,
                stall_reason: None,
                turns: 0,
                frames: 0,
                my_hp: 0,
                my_max_hp: 0,
                foe_slot: 0,
                foe_species: 0,
                foes_left: 0,
                ko: None,
                interrupts: vec![],
                fallbacks: 0,
                log: vec![],
                gave_up: None,
                out_of_attacks: None,
                struggled: None,
                level_ups: vec![],
                inputs: None,
                handover: None,
                native: true,
            },
            keep_log: driver.config.keep_log,
            struggle: game.data.find_move("Struggle").map_or(STRUGGLE, |m| m.id),
            forced_struggle: None,
            seen_me: None,
            learnset: None,
            declined: Vec::new(),
            learned: Vec::new(),
            last_hit_on_me: None,
            status_at_hit: (StatusKind::None, false),
            outcome: None,
        }
    }

    fn state(&self, b: &Battle) -> BattleState {
        self.native.gen2.state_of(b)
    }

    fn turn(&self, b: &Battle) -> u32 {
        b.turns
    }

    /// The driver's outcome checks, after something changed.
    fn check_outcome(&mut self, b: &Battle) -> bool {
        let a = &self.native.gen2.addrs;
        let my_hp = b.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 16);
        let left = self.native.gen2.foes_left(b).0;
        if b.read(a.wBattleEnded.bank, a.wBattleEnded.addr) != 0 {
            self.outcome = Some(match b.read(a.wBattleResult.bank, a.wBattleResult.addr) & 0x3f {
                0 => Outcome::Win,
                1 => Outcome::Loss,
                _ => Outcome::Draw,
            });
            return false;
        }
        if my_hp == 0 && left > 0 {
            self.outcome = Some(Outcome::Loss);
            return false;
        }
        if left == 0 && my_hp > 0 {
            self.outcome = Some(Outcome::Win);
            return false;
        }
        if self.loss_rules {
            let state = self.state(b);
            let view = View { game: self.game, state: &state };
            let norm = crate::backend::normalize(self.game.data.species_name(state.foe.species));
            let section = self.executor.section_for(state.foe_slot, |n| crate::backend::normalize(n) == norm);
            if let Some(rule) = self.executor.lost(&view, section) {
                self.outcome = Some(Outcome::Loss);
                self.record.gave_up = Some(rule);
                return false;
            }
        }
        true
    }

    fn finish(mut self, b: &Battle, stop: Stop) -> RunRecord {
        let state = self.state(b);
        let record = &mut self.record;
        record.turns = b.turns;
        match (stop, self.outcome) {
            (_, Some(o)) => record.outcome = o,
            (Stop::Ended, None) => {
                let a = &self.native.gen2.addrs;
                record.outcome = match b.read(a.wBattleResult.bank, a.wBattleResult.addr) & 0x3f {
                    0 => Outcome::Win,
                    1 => Outcome::Loss,
                    _ => Outcome::Draw,
                };
            }
            (Stop::TurnCap, None) => record.stall_reason = Some(format!("turn cap ({}) reached", b.max_turns)),
            (s, None) => record.stall_reason = Some(format!("{s:?}")),
        }
        record.my_hp = state.me.hp;
        record.my_max_hp = state.me.max_hp;
        record.foe_slot = state.foe_slot;
        record.foe_species = state.foe.species;
        record.foes_left = self.native.gen2.foes_left(b).0;
        if record.struggled.is_none() && state.me.last_move == self.struggle {
            record.struggled = Some(self.forced_struggle.unwrap_or(record.turns));
        }
        if record.outcome == Outcome::Loss && record.gave_up.is_none() {
            record.ko = Some(KoCause {
                foe_slot: state.foe_slot,
                foe_species: state.foe.species,
                move_id: self.last_hit_on_me.as_ref().map(|h| h.move_id).unwrap_or(0),
                crit: self.last_hit_on_me.as_ref().is_some_and(|h| h.crit),
                my_status: self.status_at_hit.0.name().into(),
                confused: self.status_at_hit.1,
            });
        }
        if !self.keep_log {
            record.log.clear();
        }
        self.record
    }
}

fn new_turn_log(turn: u32, state: &BattleState) -> TurnLog {
    TurnLog {
        turn,
        foe_slot: state.foe_slot,
        foe_species: state.foe.species,
        my_move: 0,
        reason: None,
        foe_move: 0,
        my_hp: state.me.hp,
        foe_hp: state.foe.hp,
        my_status: state.me.status.name().into(),
        foe_status: state.foe.status.name().into(),
        my_stages: state.me.stages,
        hits: vec![],
    }
}

fn reason_text(game: &Game, strategy: &Strategy, section: usize, r: &Reason) -> String {
    let sec = &strategy.sections[section];
    let planned = |id: u16| if id == strategy::ast::BEST { "best".to_string() } else { game.data.move_name(id).to_string() };
    match r {
        Reason::Step(i) => format!("{} step {}", sec.target, i + 1),
        Reason::Interrupt(i) => format!("{} interrupt {} (when line {})", sec.target, i + 1, sec.interrupts[*i].line),
        Reason::GlobalInterrupt(i) => format!("every-enemy interrupt {} (when line {})", i + 1, strategy.interrupts[*i].line),
        Reason::Retrap(i) => format!("{} step {} again (the trap wore off)", sec.target, i + 1),
        Reason::Fallback { planned: p } => format!("{} fallback ({} unusable)", sec.target, planned(*p)),
        Reason::AnyUsable { planned: p } => format!("{} nothing usable ({} planned)", sec.target, planned(*p)),
    }
}

impl Recorder<'_> {
    fn choose_move(&mut self, b: &Battle) -> Option<Choice> {
        let game = self.game;
        let state = self.state(b);
        let view = View { game, state: &state };
        self.executor.observe(&view);
        let species = game.data.species_name(state.foe.species).to_string();
        let norm = crate::backend::normalize(&species);
        let section = self.executor.section_for(state.foe_slot, |n| crate::backend::normalize(n) == norm).unwrap_or(0);
        let d = self.executor.decide(&view, section);
        let usable = strategy::exec::usable_slots(&view);
        let forced = !usable.contains(&true);
        let damaging = |m: u16| game.data.moves.get(m as usize).is_some_and(|i| i.power > 0 || i.variable_power);
        let has_attack = (0..4).any(|s| state.me.moves[s] != 0 && state.me.pp[s] > 0 && damaging(state.me.moves[s]));
        let struggle = self.struggle;
        let record = &mut self.record;
        if record.struggled.is_none() && self.forced_struggle.is_some() && state.me.last_move == struggle {
            record.struggled = self.forced_struggle;
        }
        match d.reason {
            Reason::Interrupt(i) => record.interrupts.push((section as u16, i as u16)),
            Reason::GlobalInterrupt(i) => record.interrupts.push((EVERY_ENEMY, i as u16)),
            Reason::Fallback { .. } | Reason::AnyUsable { .. } => record.fallbacks += 1,
            Reason::Step(_) | Reason::Retrap(_) => {}
        }
        let why = reason_text(game, self.strategy, section, &d.reason);
        let turn = b.turns;
        if has_attack {
            record.out_of_attacks = None;
        } else {
            record.out_of_attacks.get_or_insert(turn);
        }
        if let Some((level, moves, foe_slot, foe_species)) = self.seen_me
            && state.me.level > level
        {
            let ls = self
                .learnset
                .get_or_insert_with(|| game.backend.learnset(state.me.species, 0).into_iter().map(|(_, m)| m).collect());
            let learned = (0..4)
                .filter(|&k| state.me.moves[k] != moves[k] && state.me.moves[k] != 0 && (ls.is_empty() || ls.contains(&state.me.moves[k])))
                .map(|k| (k as u8, moves[k], state.me.moves[k]))
                .collect();
            record.level_ups.push(LevelUp {
                turn: turn.saturating_sub(1).max(1),
                from: level,
                level: state.me.level,
                foe_slot,
                foe_species,
                learned,
                declined: std::mem::take(&mut self.declined),
            });
            self.learned.clear();
        }
        self.seen_me = Some((state.me.level, state.me.moves, state.foe_slot, state.foe.species));
        let (my_move, why) = if forced {
            self.forced_struggle.get_or_insert(turn);
            (struggle, "no move usable: the game uses Struggle".to_string())
        } else {
            (d.move_id, why)
        };
        let foe_move = foe_move(&self.native.gen2, b);
        if let Some(l) = record.log.last_mut().filter(|l| l.turn == turn) {
            l.my_move = my_move;
            l.reason = Some(why);
            l.foe_move = foe_move;
        }
        Some(Choice { slot: d.slot as u8 })
    }

    fn learn_move(&mut self, b: &Battle, new_move: u8) -> Option<u8> {
        let a = &self.native.gen2.addrs;
        // The moves it knows now (the party struct: a move Mimic copied is not one to forget).
        let slot = b.read(a.wCurBattleMon.bank, a.wCurBattleMon.addr) as u16;
        let at = a.wPartyMon1.offset(slot * crystal::state::PARTYMON_STRUCT_LENGTH + 2);
        let moves: [u16; 4] = std::array::from_fn(|i| b.read(at.bank, at.addr + i as u16) as u16);
        let pick = if self.game.backend.can_forget_moves() { self.strategy.learn_slot(new_move as u16, moves) } else { None };
        if pick.is_none() && !self.declined.contains(&(new_move as u16)) {
            self.declined.push(new_move as u16);
        }
        pick.map(|s| s as u8)
    }

    fn event(&mut self, b: &Battle, event: &Event) -> bool {
        match *event {
            Event::TurnStart => {
                if self.keep_log {
                    let state = self.state(b);
                    let turn = self.turn(b);
                    self.record.log.push(new_turn_log(turn, &state));
                }
                self.record.turns = b.turns;
            }
            Event::Damage { on_player, amount, hp_after, by_move, crit } => {
                let hit = Hit { on_me: on_player, move_id: by_move as u16, damage: amount, crit, hp_after };
                if on_player {
                    self.last_hit_on_me = Some(hit.clone());
                    let me = self.state(b).me;
                    self.status_at_hit = (me.status, me.flags & crate::backend::flag_bit(Flag::Confused) != 0);
                } else if by_move as u16 == self.struggle && self.record.struggled.is_none() {
                    self.record.struggled = Some(self.forced_struggle.unwrap_or(b.turns));
                }
                if let Some(l) = self.record.log.last_mut() {
                    l.hits.push(hit);
                }
            }
            Event::FoeChose { .. } | Event::Heal { .. } | Event::FoeSentOut { .. } | Event::LevelUp { .. } | Event::Changed => {}
        }
        self.check_outcome(b)
    }
}

/// The move the enemy AI picked for this turn (`wCurEnemyMove`, 0 if it is not one of its
/// moves), as the driver logs it at the battle menu.
fn foe_move(gen2: &Gen2, mem: &impl Mem) -> u16 {
    {
        let a = &gen2.addrs;
        let mv = mem.read(a.wCurEnemyMove.bank, a.wCurEnemyMove.addr);
        let foe = crystal::state::BattleMon::read(mem, a.wEnemyMon);
        if foe.moves.contains(&mv) { mv as u16 } else { 0 }
    }
}

// --- native-check -----------------------------------------------------------------------------

/// One difference between a native battle and the emulator's.
#[derive(Clone, Debug)]
pub struct Divergence {
    pub run: u64,
    pub turn: u32,
    pub what: String,
}

/// How a run compared.
#[derive(Clone, Debug)]
pub enum Checked {
    Same { turns: u32, calls: usize },
    /// The engine stopped at something it does not cover; everything up to there (the memory at
    /// the turns it began, `calls` Random calls) matched.
    Unsupported(String),
    Differs(Divergence),
}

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
    if driver.config.rng != RngMode::Parity {
        bail!("the comparison needs a parity-mode driver");
    }
    let mut m = driver.emulator();
    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().expect("a Game Boy machine");
    e.set_random_override(Some(native.gen2.random_override(true)?));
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
    let (emu_rec, emu_turns, emu_calls) = emulator_run(native, driver, index)?;
    let native_turns = std::sync::Arc::new(std::sync::Mutex::new(Vec::<TurnMemory>::new()));
    let sink = native_turns.clone();
    let hook = move |b: &Battle| {
        let m = b.memory();
        sink.lock().unwrap().push(TurnMemory { wram: m[0xC000..0xE000].to_vec(), hram: m[0xFF80..0xFFFF].to_vec() });
    };
    let (nat_rec, nat_calls, unsupported) = match run_with(native, driver, start, index, hook) {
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
