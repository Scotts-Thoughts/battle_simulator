//! Battles on a native engine instead of the emulator (PLAN-native-gen2.md,
//! PLAN-native-gen1-4.md). A native battle starts from the snapshot's memory and draws its random
//! numbers from the same stream the emulator's parity mode uses for the same run, so a native
//! battle and the emulator's parity battle of the same (seed, index) are the same battle. The
//! record is built here, once for every engine, the way
//! [`Driver::run`](crate::driver::Driver::run) builds it from the emulator's frames; each game's
//! module gives the [`Host`] that reads its battle.
//!
//! Each game's `check` plays runs both ways and reports the first place they part.

pub mod gen1;
pub mod gen2;
pub mod gen3;
pub mod gen4;

pub use gen2::{Mask, timing_noise};

use crate::backend::BattleState;
use crate::driver::{Driver, EVERY_ENEMY, Hit, KoCause, LevelUp, Outcome, RunRecord, TurnLog};
use crate::game::Game;
use crate::rng::Rng;
use crate::view::View;
use anyhow::{Result, bail};
use native_core::{Choice, Controller, Event, Stop};
use std::cell::RefCell;
use std::rc::Rc;
use strategy::ast::{Flag, StatusKind};
use strategy::{Executor, Reason, Strategy};

/// Struggle's move id.
const STRUGGLE: u16 = 165;

/// The parity stream's seed for run `index`: what each backend's parity mode seeds the emulator
/// with.
pub fn stream_seed(master: u64, index: u64) -> u64 {
    Rng::for_run(master, index).next_u64()
}

/// Why a native battle could not be played (the battle is handed to the emulator), with the
/// `Random` callers up to that point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub String, pub Vec<&'static str>);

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
    /// The engine stopped at something it does not cover; everything up to there matched.
    Unsupported(String),
    Differs(Divergence),
}

/// What the recorder reads from a game's native battle `B`.
pub trait Host<B> {
    /// The battle as the strategy sees it (the backend's own reader, on the engine's memory).
    fn state(&self, b: &B) -> BattleState;
    /// The player's active Pokémon's HP.
    fn my_hp(&self, b: &B) -> u16;
    /// Enemy Pokémon not fainted.
    fn foes_left(&self, b: &B) -> u8;
    /// The battle's result once the game has ended it.
    fn ended(&self, b: &B) -> Option<Outcome>;
    /// The move the enemy AI picked for this turn (0 if none of its moves).
    fn foe_move(&self, b: &B) -> u16;
    /// The active Pokémon's moves in its party struct (what a level-up can replace).
    fn party_moves(&self, b: &B) -> [u16; 4];
    /// Turns begun.
    fn turns(&self, b: &B) -> u32;
    fn max_turns(&self, b: &B) -> u32;
}

/// A native engine for one game, set up once per run set.
pub enum Native {
    Gen1(gen1::Native),
    Gen2(gen2::Native),
    Gen3(gen3::Native),
    Gen4(gen4::Native),
}

/// The snapshot's memory every native run of a driver starts from.
pub enum Start {
    Gen1(gen1::Start),
    Gen2(gen2::Start),
    /// Or why the snapshot cannot be played natively (a double battle).
    Gen3(Result<gen3::Start, String>),
    /// Or why the snapshot cannot be played natively (a double battle).
    Gen4(Result<gen4::Start, String>),
}

impl Native {
    /// The native engine for the driver's game, if it has one.
    pub fn load(game: &Game) -> Result<Native> {
        match game.generation() {
            1 => Ok(Native::Gen1(gen1::Native::load(game)?)),
            2 => Ok(Native::Gen2(gen2::Native::load(game)?)),
            3 => Ok(Native::Gen3(gen3::Native::load(game)?)),
            4 => Ok(Native::Gen4(gen4::Native::load(game)?)),
            _ => bail!("{} has no native engine yet", game.kind.title()),
        }
    }

    /// Whether `game` has a native engine (it may still refuse the ROM when loading).
    pub fn supports(game: &Game) -> bool {
        matches!(game.generation(), 1 | 2 | 3 | 4)
    }

    pub fn start(&self, driver: &Driver) -> Start {
        match self {
            Native::Gen1(_) => Start::Gen1(gen1::Start::of(driver)),
            Native::Gen2(_) => Start::Gen2(gen2::Start::of(driver)),
            Native::Gen3(n) => Start::Gen3(gen3::Start::of(n, driver).map_err(|e| format!("{e:#}"))),
            Native::Gen4(n) => Start::Gen4(gen4::Start::of(n, driver).map_err(|e| format!("{e:#}"))),
        }
    }

    /// Play run `index` natively. `Err` when the battle uses something the engine does not cover.
    pub fn run(&self, driver: &Driver, start: &Start, index: u64) -> Result<RunRecord, Unsupported> {
        match (self, start) {
            (Native::Gen1(n), Start::Gen1(s)) => gen1::run(n, driver, s, index),
            (Native::Gen2(n), Start::Gen2(s)) => gen2::run(n, driver, s, index),
            (Native::Gen3(n), Start::Gen3(Ok(s))) => gen3::run(n, driver, s, index),
            (Native::Gen3(_), Start::Gen3(Err(e))) => Err(Unsupported(e.clone(), Vec::new())),
            (Native::Gen4(n), Start::Gen4(Ok(s))) => gen4::run(n, driver, s, index),
            (Native::Gen4(_), Start::Gen4(Err(e))) => Err(Unsupported(e.clone(), Vec::new())),
            _ => Err(Unsupported("the start state is another game's".into(), Vec::new())),
        }
    }

    /// Play runs `range` both ways (the emulator in parity mode, and natively) and compare them.
    pub fn check_many(&self, driver: &Driver, start: &Start, range: std::ops::Range<u64>, threads: usize) -> Result<Vec<(u64, Checked)>> {
        match (self, start) {
            (Native::Gen1(n), Start::Gen1(s)) => gen1::check_many(n, driver, s, range, threads),
            (Native::Gen2(n), Start::Gen2(s)) => gen2::check_many(n, driver, s, range, threads),
            (Native::Gen3(n), Start::Gen3(Ok(s))) => gen3::check_many(n, driver, s, range, threads),
            (Native::Gen3(_), Start::Gen3(Err(e))) => bail!("{e}"),
            (Native::Gen4(n), Start::Gen4(Ok(s))) => gen4::check_many(n, driver, s, range, threads),
            (Native::Gen4(_), Start::Gen4(Err(e))) => bail!("{e}"),
            _ => bail!("the start state is another game's"),
        }
    }
}

/// The [`Recorder`] as the battle's controller, shared so the record can be taken after.
pub struct Shared<'a, B>(pub Rc<RefCell<Recorder<'a, B>>>);

impl<B> Controller<B> for Shared<'_, B> {
    fn choose_move(&mut self, b: &B) -> Option<Choice> {
        self.0.borrow_mut().choose_move(b)
    }

    fn learn_move(&mut self, b: &B, new_move: u16) -> Option<u8> {
        self.0.borrow_mut().learn_move(b, new_move)
    }

    fn mimic_pick(&mut self, b: &B) -> Option<u8> {
        self.0.borrow_mut().mimic_pick(b)
    }

    fn event(&mut self, b: &B, event: &Event) -> bool {
        self.0.borrow_mut().event(b, event)
    }
}

/// Builds the run's record from the battle's events, as the driver does from frames, and makes
/// the strategy's choices.
pub struct Recorder<'a, B> {
    host: &'a dyn Host<B>,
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
    /// The move this turn's decision has Mimic copy (`Mimic(Leer)`), for Generation 1's menu.
    copy: Option<u16>,
    last_hit_on_me: Option<Hit>,
    status_at_hit: (StatusKind, bool),
    outcome: Option<Outcome>,
}

impl<'a, B> Recorder<'a, B> {
    pub fn new(host: &'a dyn Host<B>, driver: &'a Driver, index: u64) -> Recorder<'a, B> {
        let game = driver.game;
        let executor = Executor::new(driver.strategy);
        Recorder {
            host,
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
            copy: None,
            last_hit_on_me: None,
            status_at_hit: (StatusKind::None, false),
            outcome: None,
        }
    }

    fn state(&self, b: &B) -> BattleState {
        self.host.state(b)
    }

    fn turn(&self, b: &B) -> u32 {
        self.host.turns(b)
    }

    /// The driver's outcome checks, after something changed.
    fn check_outcome(&mut self, b: &B) -> bool {
        let my_hp = self.host.my_hp(b);
        let left = self.host.foes_left(b);
        if let Some(o) = self.host.ended(b) {
            self.outcome = Some(o);
            return false;
        }
        if my_hp == 0 && left > 0 {
            self.outcome = Some(Outcome::Loss);
            return false;
        }
        // As the driver: a game that gives its own verdict (Generations 3 and 4) is won when it
        // says so, after what the last knockout still sets off (experience, Aftermath...).
        if left == 0 && my_hp > 0 && !self.game.backend.waits_for_verdict() {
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

    /// The enemy's move for the current turn, when the game picks it after the player's menu (the
    /// emulator's driver logs it when it sees it).
    pub fn note_foe_move(&mut self, b: &B, move_id: u16) {
        let turn = self.host.turns(b);
        if let Some(l) = self.record.log.last_mut().filter(|l| l.turn == turn && l.foe_move == 0) {
            l.foe_move = move_id;
        }
    }

    pub fn finish(mut self, b: &B, stop: Stop) -> RunRecord {
        let state = self.state(b);
        let record = &mut self.record;
        record.turns = self.host.turns(b);
        match (stop, self.outcome) {
            (_, Some(o)) => record.outcome = o,
            (Stop::Ended, None) => record.outcome = self.host.ended(b).unwrap_or(Outcome::Draw),
            (Stop::TurnCap, None) => record.stall_reason = Some(format!("turn cap ({}) reached", self.host.max_turns(b))),
            (s, None) => record.stall_reason = Some(format!("{s:?}")),
        }
        record.my_hp = state.me.hp;
        record.my_max_hp = state.me.max_hp;
        record.foe_slot = state.foe_slot;
        record.foe_species = state.foe.species;
        record.foes_left = self.host.foes_left(b);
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

impl<B> Recorder<'_, B> {
    fn choose_move(&mut self, b: &B) -> Option<Choice> {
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
        let why = reason_text(game, self.strategy, d.section, &d.reason);
        let turn = self.host.turns(b);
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
        let foe_move = self.host.foe_move(b);
        if let Some(l) = record.log.last_mut().filter(|l| l.turn == turn) {
            l.my_move = my_move;
            l.reason = Some(why);
            l.foe_move = foe_move;
        }
        self.copy = d.copy;
        Some(Choice { slot: d.slot as u8 })
    }

    /// Mimic's menu of the enemy's moves: the one this turn's decision names, if the enemy out
    /// knows it (else the menu's first).
    fn mimic_pick(&mut self, b: &B) -> Option<u8> {
        let want = self.copy?;
        let foe = self.state(b).foe.moves;
        foe.iter().position(|&m| m == want && m != 0).map(|s| s as u8)
    }

    fn learn_move(&mut self, b: &B, new_move: u16) -> Option<u8> {
        // The moves it knows now (the party struct: a move Mimic copied is not one to forget).
        let moves = self.host.party_moves(b);
        let pick = if self.game.backend.can_forget_moves() { self.strategy.learn_slot(new_move, moves) } else { None };
        if pick.is_none() && !self.declined.contains(&new_move) {
            self.declined.push(new_move);
        }
        pick.map(|s| s as u8)
    }

    fn event(&mut self, b: &B, event: &Event) -> bool {
        match *event {
            Event::TurnStart => {
                if self.keep_log {
                    let state = self.state(b);
                    let turn = self.turn(b);
                    self.record.log.push(new_turn_log(turn, &state));
                }
                self.record.turns = self.host.turns(b);
            }
            Event::Damage { on_player, amount, hp_after, by_move, crit } => {
                let hit = Hit { on_me: on_player, move_id: by_move, damage: amount, crit, hp_after };
                if on_player {
                    self.last_hit_on_me = Some(hit.clone());
                    let me = self.state(b).me;
                    self.status_at_hit = (me.status, me.flags & crate::backend::flag_bit(Flag::Confused) != 0);
                } else if by_move == self.struggle && self.record.struggled.is_none() {
                    self.record.struggled = Some(self.forced_struggle.unwrap_or(self.host.turns(b)));
                }
                if let Some(l) = self.record.log.last_mut() {
                    l.hits.push(hit);
                }
            }
            // Generation 1 picks the enemy's move after the player's: log it then, as the driver
            // does when the turn counter moves (0 when it is not one of the enemy's moves: it
            // cannot move). Crystal picks first, and the menu logs it again.
            Event::FoeChose { .. } => {
                let mv = self.host.foe_move(b);
                let turn = self.host.turns(b);
                if let Some(l) = self.record.log.last_mut().filter(|l| l.turn == turn) {
                    l.foe_move = mv;
                }
            }
            Event::Heal { .. } | Event::FoeSentOut { .. } | Event::LevelUp { .. } | Event::Changed => {}
        }
        self.check_outcome(b)
    }
}

