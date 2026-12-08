//! Plays one battle from the snapshot: reads the screen every frame, answers the battle menu
//! from the strategy, mashes B through text, and stops the moment the outcome is certain. Everything
//! game-specific comes from the game's [`Backend`](crate::backend::Backend).

use crate::backend::{Backend, ChoicePoint, MachineKind, Screen, TurnCounting};
use crate::game::Game;
use crate::rng::Rng;
use crate::view::View;
use emu::{Buttons, Machine};
use serde::{Deserialize, Serialize};
use strategy::ast::{Flag, StatusKind};
use strategy::{Executor, Reason, Strategy};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RngMode {
    /// The game as played: the RNG is seeded once when the battle starts (turn 1 comes before
    /// any menu), after that only a random wait at each menu, the way a person's timing
    /// randomizes the real game. Nothing in RAM is written after the start.
    ///
    /// (An earlier version re-seeded the RNG bytes at every menu; on the Game Boy that decouples
    /// them from the divider's phase, which they accumulate on real hardware, and measurably skews
    /// the enemy AI's choices. See docs/verification.md.)
    Authentic,
    /// Every random number uniform and independent, the textbook model: on the Game Boy every
    /// `rDIV` read inside `Random` returns a host random byte; on the Game Boy Advance the RNG
    /// state is replaced with a host random value every frame.
    Ideal,
    /// Ideal mode with a different injection, on Crystal: each call of `Random` returns the next
    /// value of a host stream (see `emu::RandomOverride`), so the native battle engine, drawing
    /// from the same stream, plays the same battle roll for roll. The other games treat it as
    /// ideal mode (Generation 4 as authentic: its battle RNG is already a seeded stream).
    Parity,
}

#[derive(Clone, Debug)]
pub struct RunConfig {
    pub rng: RngMode,
    pub max_frames: u64,
    pub max_turns: u32,
    /// Longest random wait (frames) before acting on a menu in authentic mode (default: the
    /// backend's, 120 frames, none in Generation 4; results do not depend on it, see
    /// docs/verification.md). Ideal mode does not wait.
    pub max_delay: Option<u16>,
    /// Keep the per-turn log in each record.
    pub keep_log: bool,
    /// Experimental: shorten every `DelayFrames` wait to one frame (in the in-memory ROM copy).
    /// Changes timing only; see `--turbo` in the README for how it was checked.
    pub turbo: bool,
    /// Keep every frame's button mask in the record (for replay files and playback).
    pub keep_inputs: bool,
    /// Accurate time accounting: time each battle as it is played. A win goes on until the
    /// "<player> defeated <trainer>!" message is printed in full and a loss to a knockout until
    /// the fainted Pokémon has left the screen (where a player resets), and turbo is off.
    /// (The opening is played at the game's own text speed and animations too: see
    /// [`crate::prepare::SetupOptions::fast`].)
    pub accurate_time: bool,
    /// Crystal: play each battle on the native engine (`crystal_native`), in parity mode; a
    /// battle the engine does not cover yet is played on the emulator from the same random stream
    /// (the same battle), so the results do not depend on which played it. Not with accurate time
    /// accounting, which needs frames.
    pub native: bool,
}

impl Default for RunConfig {
    fn default() -> Self {
        RunConfig {
            rng: RngMode::Authentic,
            max_frames: 200_000,
            max_turns: 300,
            max_delay: None,
            keep_log: true,
            turbo: false,
            keep_inputs: false,
            accurate_time: false,
            native: false,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Outcome {
    Win,
    Loss,
    Draw,
    Stalled,
}

/// One hit of damage seen during a turn.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hit {
    /// Who took the damage.
    pub on_me: bool,
    /// The move that did it; 0 for anything else (poison, recoil, weather, Curse, ...).
    pub move_id: u16,
    pub damage: u16,
    pub crit: bool,
    /// HP left after the hit.
    pub hp_after: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TurnLog {
    /// Battle turn (1 = first).
    pub turn: u32,
    pub foe_slot: u8,
    pub foe_species: u16,
    /// My move as chosen (0 when the game chose for me: recharging, locked in, ...).
    pub my_move: u16,
    pub reason: Option<String>,
    /// The move the enemy AI picked for this turn.
    pub foe_move: u16,
    pub my_hp: u16,
    pub foe_hp: u16,
    /// Status at the start of the turn (`none`, `par`, `slp`, ...).
    pub my_status: String,
    pub foe_status: String,
    /// My stat stages at the start of the turn (atk, def, spe, spa, spd, acc, eva).
    pub my_stages: [i8; 7],
    pub hits: Vec<Hit>,
}

/// My Pokémon levelling up during the battle (from the experience for knocking out an enemy).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelUp {
    /// The turn the enemy whose experience did it was knocked out.
    pub turn: u32,
    /// The level before and after (a big gain can raise it more than one).
    pub from: u8,
    pub level: u8,
    /// The enemy knocked out: its party slot and species.
    pub foe_slot: u8,
    pub foe_species: u16,
    /// Moves learned: the slot (0-3), the move it held before (0 if empty) and the new one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learned: Vec<(u8, u16, u16)>,
    /// Moves offered with every slot full and not learned (no `learn` rule, or `don't learn`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub declined: Vec<u16>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KoCause {
    pub foe_slot: u8,
    pub foe_species: u16,
    /// The enemy move that landed the KO; 0 for residual damage or my own move (recoil, Curse...).
    pub move_id: u16,
    pub crit: bool,
    /// My status when the KO landed (`none`, `par`, `slp`, ...; empty in records saved before
    /// it was kept).
    #[serde(default)]
    pub my_status: String,
    /// I was confused when the KO landed.
    #[serde(default)]
    pub confused: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunRecord {
    pub run: u64,
    pub outcome: Outcome,
    pub stall_reason: Option<String>,
    pub turns: u32,
    pub frames: u64,
    pub my_hp: u16,
    pub my_max_hp: u16,
    /// Enemy mon on the field at the end.
    pub foe_slot: u8,
    pub foe_species: u16,
    /// Enemy mons still standing at the end.
    pub foes_left: u8,
    pub ko: Option<KoCause>,
    /// (section, interrupt) for every interrupt that fired; [`EVERY_ENEMY`] for the section of
    /// one written before the first section.
    pub interrupts: Vec<(u16, u16)>,
    /// Turns where the planned move was unusable and another was used.
    pub fallbacks: u32,
    pub log: Vec<TurnLog>,
    /// The strategy's `lose when` rule that ended the battle as a loss, if one did: "Venusaur:
    /// foe.used(Sunny Day)", "every enemy: my.hp% < 50".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gave_up: Option<String>,
    /// The first turn my mon started with no damaging move left with PP (it may still have had
    /// status moves to use, or gone on to Struggle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_of_attacks: Option<u32>,
    /// The first turn my mon used Struggle: every move out of PP (or the rest disabled), so the
    /// game chose it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub struggled: Option<u32>,
    /// Every level-up during the battle, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level_ups: Vec<LevelUp>,
    /// The button mask held on each frame, in order (only with `keep_inputs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<u32>>,
    /// With the native engine: why this battle was played on the emulator instead (what the
    /// engine does not cover yet). `None` for a native battle, or with the emulator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handover: Option<String>,
    /// Played on the native engine (its `frames` is then an estimate, see `sim::native`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub native: bool,
}

impl RunRecord {
    /// Lost after running out of damaging moves, before Struggle was ever used.
    pub fn lost_out_of_attacks(&self) -> bool {
        self.outcome == Outcome::Loss && self.out_of_attacks.is_some() && self.struggled.is_none()
    }

    /// Won or lost having used Struggle.
    pub fn decided_by_struggle(&self) -> bool {
        matches!(self.outcome, Outcome::Win | Outcome::Loss) && self.struggled.is_some()
    }
}

/// Button cadence: hold 4 frames, release 4. A 2-frame tap can be missed by the games' menus.
fn tap(frame: u64, b: Buttons) -> Buttons {
    if frame % 8 < 4 { b } else { Buttons::NONE }
}

/// Struggle's move id in every generation (used if the ROM's move names do not have it).
const STRUGGLE: u16 = 165;

/// The "section" of a [`RunRecord::interrupts`] entry for an interrupt of the whole battle.
pub const EVERY_ENEMY: u16 = u16::MAX;

/// A planned move's name; `best` when the plan was the best attack (none usable).
fn planned_name(game: &Game, id: u16) -> &str {
    if id == strategy::ast::BEST { "best" } else { game.data.move_name(id) }
}

fn reason_text(game: &Game, strategy: &Strategy, section: usize, r: &Reason) -> String {
    let sec = &strategy.sections[section];
    match r {
        Reason::Step(i) => format!("{} step {}", sec.target, i + 1),
        Reason::Interrupt(i) => format!("{} interrupt {} (when line {})", sec.target, i + 1, sec.interrupts[*i].line),
        Reason::GlobalInterrupt(i) => format!("every-enemy interrupt {} (when line {})", i + 1, strategy.interrupts[*i].line),
        Reason::Retrap(i) => format!("{} step {} again (the trap wore off)", sec.target, i + 1),
        Reason::Fallback { planned } => format!("{} fallback ({} unusable)", sec.target, planned_name(game, *planned)),
        Reason::AnyUsable { planned } => format!("{} nothing usable ({} planned)", sec.target, planned_name(game, *planned)),
    }
}

/// The most frames a battle's inputs are padded by after a knockout (the faint slide takes about
/// 160).
const FAINT_PAD_MAX: u64 = 600;
/// Frames kept after the fainted picture leaves the tilemap, for it to reach the screen.
const FAINT_PAD_TAIL: u32 = 8;
/// With accurate time accounting, the most frames a won battle is played on for its "defeated"
/// message.
const WIN_TEXT_MAX: u64 = 3600;

/// Something a backend reads off the screen at the end of a battle.
type ScreenCheck = fn(&dyn Backend, &dyn Machine) -> bool;

/// `stall_reason` of a run abandoned because its frame hook said stop.
pub const CANCELLED: &str = "cancelled";

/// Per-frame observer (the viewer uses it to draw). Returning false abandons the run.
pub type FrameHook<'h> = &'h mut dyn FnMut(&dyn Machine, &RunProgress) -> bool;

/// What the driver is doing, for viewers.
#[derive(Clone, Debug, Default)]
pub struct RunProgress {
    pub frame: u64,
    /// The buttons held on that frame.
    pub buttons: u32,
    pub turn: u32,
    pub last_decision: Option<String>,
}

pub struct Driver<'g> {
    pub game: &'g Game,
    pub strategy: &'g Strategy,
    pub snapshot: &'g [u8],
    /// The machine the snapshot was taken on.
    pub machine: MachineKind,
    pub config: RunConfig,
    pub master_seed: u64,
}

impl Driver<'_> {
    /// An emulator set up for this driver's RNG mode.
    pub fn emulator(&self) -> Box<dyn Machine> {
        let mut m = self.game.machine(self.machine).expect("creating the emulator");
        let turbo = self.config.turbo && !self.config.accurate_time;
        self.game.backend.configure(m.as_mut(), self.config.rng, turbo).expect("configuring the emulator");
        m
    }

    /// Restore the snapshot and seed run `index`: the state the battle starts from.
    pub fn begin(&self, emu: &mut dyn Machine, index: u64) -> Rng {
        let mut rng = Rng::for_run(self.master_seed, index);
        emu.restore(self.snapshot);
        self.game.backend.seed(emu, &mut rng, self.config.rng);
        rng
    }

    /// The seeded save state run `index` starts from (what a replay file begins with).
    pub fn start_state(&self, emu: &mut dyn Machine, index: u64) -> Vec<u8> {
        self.begin(emu, index);
        emu.save_state()
    }

    /// Play run `index` on `emu` (from [`Driver::emulator`]).
    pub fn run(&self, emu: &mut dyn Machine, index: u64, hook: Option<FrameHook>) -> RunRecord {
        self.run_from(emu, index, None, hook)
    }

    /// [`Driver::run`], or, with `state`, from that state (a battle under way, at a battle menu)
    /// instead of the seeded snapshot: the strategy then starts afresh there, and run `index`'s
    /// generator only times the menus.
    pub fn run_from(&self, emu: &mut dyn Machine, index: u64, state: Option<&[u8]>, mut hook: Option<FrameHook>) -> RunRecord {
        let game = self.game;
        let backend = &*game.backend;
        let counting = backend.turn_counting();
        let mut rng = match state {
            None => self.begin(emu, index),
            Some(st) => {
                emu.restore(st);
                Rng::for_run(self.master_seed, index)
            }
        };

        let start_frames = emu.frames();
        // At the snapshot (the top of turn 1) the counter has not yet been bumped for turn 1.
        let base_counter = backend.turn_base(emu);

        let mut executor = Executor::new(self.strategy);
        let mut record = RunRecord {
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
            inputs: self.config.keep_inputs.then(Vec::new),
            handover: None,
            native: false,
        };
        let struggle = game.data.find_move("Struggle").map_or(STRUGGLE, |m| m.id);
        // The first turn the game chose Struggle for me, until it is seen used (a KO first and it
        // never is).
        let mut forced_struggle: Option<u32> = None;
        let loss_rules = executor.has_loss_rules();
        let mut pending: Option<(u32, strategy::Decision)> = None;
        let mut delay_left = 0u64;
        let mut menu_visits = 0u32;
        // Frames the drawn cursor and the game's cursor variables have disagreed in a row.
        let mut disagree = 0u32;
        let mut prev_me: Option<(u8, u16)> = None;
        // HP as the last frame read it, and the reading taken as true: one that held for two frames
        // in a row. The Game Boy games write HP a byte at a time, so a heal across 256 (Leftovers
        // taking 240 HP to 256) can read as 0 for one frame, between the two writes.
        let mut raw_hp: Option<(u8, u16, u8, u16, u8)> = None;
        let mut steady_hp: Option<(u8, u16, u8, u16, u8)> = None;
        let mut prev_foe: Option<(u8, u16)> = None;
        let mut last_hit_on_me: Option<crate::driver::Hit> = None;
        // My status and confusion when that hit landed.
        let mut status_at_hit = (StatusKind::None, false);
        let mut last_counter_seen = base_counter;
        // AfterChoice counting: the turn a decision was made for, until the counter catches up.
        let mut decided_turn: Option<u32> = None;
        let mut progress = RunProgress::default();
        // My level and moves at the last decision, with the enemy then out: a higher level at the
        // next one is a level-up from knocking that enemy out.
        let mut seen_me: Option<(u8, [u16; 4], u8, u16)> = None;
        // The move a level-up is offering with every slot full: the slot the strategy forgets
        // for it (`None`: decline), and how many times the list of moves to forget has come up
        // (the game asks again when the move picked is an HM, which cannot be forgotten).
        let mut learning: Option<(u16, Option<usize>, u32)> = None;
        let mut declined: Vec<u16> = Vec::new();
        let mut in_forget_menu = false;
        let mut learnset: Option<Vec<u16>> = None;
        let mut f = 0u64;

        loop {
            if f >= self.config.max_frames {
                record.stall_reason = Some(format!("frame cap ({}) reached", self.config.max_frames));
                break;
            }
            backend.before_frame(emu, &mut rng, self.config.rng);
            let fi = backend.frame(emu);
            let counter = fi.turn_counter;
            let counted = counter.wrapping_sub(base_counter);
            // The turn in progress (1 = first).
            let turn = match counting {
                TurnCounting::BeforeChoice => counted,
                TurnCounting::AfterChoice => counted.max(decided_turn.unwrap_or(0)),
            };
            if turn > self.config.max_turns {
                record.stall_reason = Some(format!("turn cap ({}) reached", self.config.max_turns));
                break;
            }
            if counter != last_counter_seen {
                last_counter_seen = counter;
                match counting {
                    TurnCounting::BeforeChoice => {
                        if self.config.keep_log {
                            // Placeholder; filled in if a decision is made this turn (else a forced turn).
                            let state = backend.state(emu);
                            record.log.push(new_turn_log(turn, &state));
                        }
                    }
                    TurnCounting::AfterChoice => {
                        if decided_turn == Some(counted) {
                            decided_turn = None;
                        } else if self.config.keep_log {
                            // No menu this turn: the game chose for me.
                            let state = backend.state(emu);
                            record.log.push(new_turn_log(counted, &state));
                        }
                    }
                }
                if let Some(mv) = backend.foe_choice(emu, ChoicePoint::Counter)
                    && let Some(l) = record.log.last_mut()
                    && l.foe_move == 0
                {
                    l.foe_move = mv;
                }
            }
            if let Some(mv) = backend.foe_choice(emu, ChoicePoint::Frame)
                && mv != 0
                && let Some(l) = record.log.last_mut()
                && l.turn == turn
                && l.foe_move == 0
            {
                l.foe_move = mv;
            }

            let now = (fi.my_slot, fi.my_hp, fi.foe_slot, fi.foe_hp, fi.foes_left);
            let steady = raw_hp.is_none_or(|r| r == now);
            raw_hp = Some(now);
            if steady {
                steady_hp = Some(now);
            }
            let (my_slot, my_hp, foe_slot, foe_hp, left) = steady_hp.unwrap_or(now);

            // Damage watch: who lost HP this frame and to what.
            let at = fi.attack;
            if let Some((pslot, prev)) = prev_me
                && pslot == my_slot
                && my_hp < prev
            {
                let dmg = prev - my_hp;
                let is_attack = !at.by_me && at.damage > 0 && dmg == at.damage.min(prev);
                let hit = Hit {
                    on_me: true,
                    move_id: if is_attack { at.move_id } else { 0 },
                    damage: dmg,
                    crit: is_attack && at.crit,
                    hp_after: my_hp,
                };
                last_hit_on_me = Some(hit.clone());
                let me = backend.state(emu).me;
                status_at_hit = (me.status, me.flags & crate::backend::flag_bit(Flag::Confused) != 0);
                if let Some(l) = record.log.last_mut() {
                    l.hits.push(hit);
                }
            }
            if let Some((pslot, php)) = prev_foe
                && pslot == foe_slot
                && foe_hp < php
            {
                let dmg = php - foe_hp;
                let is_attack = at.by_me && at.damage > 0 && dmg == at.damage.min(php);
                if is_attack && at.move_id == struggle && record.struggled.is_none() {
                    record.struggled = Some(forced_struggle.unwrap_or(turn));
                }
                if let Some(l) = record.log.last_mut() {
                    l.hits.push(Hit {
                        on_me: false,
                        move_id: if is_attack { at.move_id } else { 0 },
                        damage: dmg,
                        crit: is_attack && at.crit,
                        hp_after: foe_hp,
                    });
                }
            }
            prev_me = Some((my_slot, my_hp));
            prev_foe = Some((foe_slot, foe_hp));

            // Outcome.
            record.turns = turn;
            if let Some(o) = fi.ended {
                record.outcome = o;
                break;
            }
            if my_hp == 0 && left > 0 {
                // A solo run is lost the moment its Pokémon faints.
                record.outcome = Outcome::Loss;
                break;
            }
            if left == 0 && my_hp > 0 && !backend.waits_for_verdict() {
                record.outcome = Outcome::Win;
                break;
            }
            // The strategy's own `lose when` rules, every frame the HP reading is steady: the battle
            // stops the moment one holds, so it is not counted (or timed) any further.
            if loss_rules && steady {
                let state = backend.state(emu);
                let view = View { game, state: &state };
                let norm = crate::backend::normalize(game.data.species_name(state.foe.species));
                let section = executor.section_for(state.foe_slot, |n| crate::backend::normalize(n) == norm);
                if let Some(rule) = executor.lost(&view, section) {
                    record.outcome = Outcome::Loss;
                    record.gave_up = Some(rule);
                    break;
                }
            }

            // Input. The screen says which menu is up; the game's own cursor variables must agree
            // with the cursor drawn on it before anything is pressed (a menu still being drawn,
            // or one not yet reading the joypad, can disagree for a frame or two).
            let (mut screen, agrees) = backend.screen(emu);
            if agrees {
                disagree = 0;
            } else {
                disagree += 1;
                if disagree < 60 {
                    screen = match screen {
                        Screen::BattleMenu { .. } => Screen::BattleMenu { cursor: None },
                        Screen::MoveMenu { .. } => Screen::MoveMenu { cursor: None },
                        Screen::CopyMenu { .. } => Screen::CopyMenu { cursor: None },
                        s => s,
                    };
                }
            }
            let buttons = match &screen {
                Screen::BattleMenu { cursor } => {
                    if pending.as_ref().map(|p| p.0) != Some(counter) {
                        let state = backend.state(emu);
                        let view = View { game, state: &state };
                        executor.observe(&view);
                        let species = game.data.species_name(state.foe.species).to_string();
                        let norm = crate::backend::normalize(&species);
                        let section =
                            executor.section_for(state.foe_slot, |n| crate::backend::normalize(n) == norm).unwrap_or(0);
                        let d = executor.decide(&view, section);
                        // Out of attacks, or out of moves altogether: the game then uses Struggle
                        // whatever was picked.
                        let usable = strategy::exec::usable_slots(&view);
                        let forced = !usable.contains(&true);
                        let damaging = |m: u16| game.data.moves.get(m as usize).is_some_and(|i| i.power > 0 || i.variable_power);
                        let has_attack = (0..4).any(|s| state.me.moves[s] != 0 && state.me.pp[s] > 0 && damaging(state.me.moves[s]));
                        if record.struggled.is_none() && forced_struggle.is_some() && state.me.last_move == struggle {
                            record.struggled = forced_struggle;
                        }
                        match d.reason {
                            Reason::Interrupt(i) => record.interrupts.push((section as u16, i as u16)),
                            Reason::GlobalInterrupt(i) => record.interrupts.push((EVERY_ENEMY, i as u16)),
                            Reason::Fallback { .. } | Reason::AnyUsable { .. } => record.fallbacks += 1,
                            Reason::Step(_) | Reason::Retrap(_) => {}
                        }
                        let why = reason_text(game, self.strategy, d.section, &d.reason);
                        let copy = d.copy.map(|c| format!("({})", game.data.move_name(c))).unwrap_or_default();
                        progress.last_decision = Some(format!("{}{copy} ({why})", game.data.move_name(d.move_id)));
                        let decision_turn = match counting {
                            TurnCounting::BeforeChoice => turn,
                            TurnCounting::AfterChoice => {
                                let t = counted + 1;
                                decided_turn = Some(t);
                                if self.config.keep_log {
                                    record.log.push(new_turn_log(t, &state));
                                }
                                t
                            }
                        };
                        if has_attack {
                            // A berry put PP back.
                            record.out_of_attacks = None;
                        } else {
                            record.out_of_attacks.get_or_insert(decision_turn);
                        }
                        if let Some((level, moves, foe_slot, foe_species)) = seen_me
                            && state.me.level > level
                        {
                            // Moves in a level-up learnset only: Mimic's copy going back to Mimic
                            // is not learning.
                            let ls = learnset.get_or_insert_with(|| backend.learnset(state.me.species, 0).into_iter().map(|(_, m)| m).collect());
                            let learned = (0..4)
                                .filter(|&k| state.me.moves[k] != moves[k] && state.me.moves[k] != 0 && (ls.is_empty() || ls.contains(&state.me.moves[k])))
                                .map(|k| (k as u8, moves[k], state.me.moves[k]))
                                .collect();
                            record.level_ups.push(LevelUp {
                                turn: decision_turn.saturating_sub(1).max(1),
                                from: level,
                                level: state.me.level,
                                foe_slot,
                                foe_species,
                                learned,
                                declined: std::mem::take(&mut declined),
                            });
                        }
                        seen_me = Some((state.me.level, state.me.moves, state.foe_slot, state.foe.species));
                        learning = None;
                        let (my_move, why) = if forced {
                            forced_struggle.get_or_insert(decision_turn);
                            progress.last_decision = Some(format!("{} (no move usable)", game.data.move_name(struggle)));
                            (struggle, "no move usable: the game uses Struggle".to_string())
                        } else {
                            (d.move_id, why)
                        };
                        let foe_move = backend.foe_choice(emu, ChoicePoint::Decision);
                        if let Some(l) = record.log.last_mut().filter(|l| l.turn == decision_turn) {
                            l.my_move = my_move;
                            l.reason = Some(why);
                            if let Some(mv) = foe_move {
                                l.foe_move = mv;
                            }
                        }
                        pending = Some((counter, d));
                        menu_visits = 0;
                        delay_left = match self.config.rng {
                            RngMode::Authentic => rng.below(self.config.max_delay.unwrap_or(backend.default_max_delay()) as u64 + 1),
                            RngMode::Ideal => 0,
                            // Parity battles do not depend on timing; waits only when asked for (to
                            // check exactly that).
                            RngMode::Parity => self.config.max_delay.map_or(0, |d| rng.below(d as u64 + 1)),
                        };
                    }
                    menu_visits += 1;
                    if menu_visits > 2000 {
                        record.stall_reason = Some("stuck at the battle menu".into());
                        break;
                    }
                    if delay_left > 0 {
                        delay_left -= 1;
                        Buttons::NONE
                    } else {
                        match cursor {
                            Some(c) => tap(f, backend.battle_menu_press(*c)),
                            None => Buttons::NONE,
                        }
                    }
                }
                Screen::MoveMenu { cursor } => match (&pending, cursor) {
                    (Some((c, d)), Some(cur)) if *c == counter => tap(f, backend.move_menu_press(*cur, d.slot as u8)),
                    (Some(_), None) => Buttons::NONE,
                    _ => tap(f, Buttons::B),
                },
                // Mimic's list of the enemy's moves (it does not take B): the move the decision
                // names, else the one under the cursor (Mimic called by Metronome, a plain `Mimic`).
                Screen::CopyMenu { cursor: Some(cur) } => {
                    let foe = backend.state(emu).foe.moves;
                    let want = pending.as_ref().and_then(|(_, d)| d.copy).and_then(|c| foe.iter().position(|&m| m == c));
                    tap(f, backend.move_menu_press(*cur, want.map_or(*cur, |s| s as u8)))
                }
                Screen::CopyMenu { cursor: None } => Buttons::NONE,
                Screen::YesNo { want_yes, yes_selected, .. } => match (want_yes, yes_selected) {
                    (true, true) => tap(f, Buttons::A),
                    (true, false) => tap(f, Buttons::UP),
                    (false, _) => tap(f, Buttons::B),
                },
                // A new move with every slot full: the strategy's `learn` rule says which slot to
                // forget, against the moves the Pokémon knows now (its party data: a move Mimic
                // copied is not one it can forget). Without one, or once the game has refused the
                // move picked twice (an HM), the move is not learned.
                Screen::LearnAsk { stop, yes_selected, learning: mv } => {
                    if learning.is_none_or(|l| l.0 != *mv) {
                        let moves = backend.lead_config(emu).map_or(backend.state(emu).me.moves, |c| c.moves);
                        let slot = if backend.can_forget_moves() { self.strategy.learn_slot(*mv, moves) } else { None };
                        learning = Some((*mv, slot, 0));
                    }
                    let (_, slot, menus) = learning.unwrap();
                    let learn = slot.is_some() && menus < 2;
                    if *stop && !learn && !declined.contains(mv) {
                        declined.push(*mv);
                    }
                    // Yes to "Delete a move?" to learn it; yes to "Stop learning?" not to.
                    match (learn != *stop, yes_selected) {
                        (true, true) => tap(f, Buttons::A),
                        (true, false) => tap(f, Buttons::UP),
                        (false, _) => tap(f, Buttons::B),
                    }
                }
                Screen::ForgetMenu { cursor } => {
                    if !in_forget_menu && let Some(l) = learning.as_mut() {
                        l.2 += 1;
                    }
                    match (learning.and_then(|l| l.1.filter(|_| l.2 <= 2)), cursor) {
                        (Some(slot), Some(c)) => tap(f, backend.move_menu_press(*c, slot as u8)),
                        (Some(_), None) => Buttons::NONE,
                        (None, _) => tap(f, Buttons::B),
                    }
                }
                Screen::Other => tap(f, Buttons::B),
            };
            in_forget_menu = matches!(screen, Screen::ForgetMenu { .. });

            if let Some(inputs) = record.inputs.as_mut() {
                inputs.push(buttons.0);
            }
            emu.run_frame(buttons);
            f += 1;
            if let Some(h) = hook.as_mut() {
                progress.frame = f;
                progress.buttons = buttons.0;
                progress.turn = turn;
                if !h(&*emu, &progress) {
                    record.stall_reason = Some(CANCELLED.into());
                    break;
                }
            }
        }

        let state = backend.state(emu);
        let fi = backend.frame(emu);
        record.my_hp = state.me.hp;
        record.my_max_hp = state.me.max_hp;
        record.foe_slot = state.foe_slot;
        record.foe_species = state.foe.species;
        record.foes_left = fi.foes_left;
        if record.struggled.is_none() && state.me.last_move == struggle {
            record.struggled = Some(forced_struggle.unwrap_or(record.turns));
        }
        if record.outcome == Outcome::Loss && record.gave_up.is_none() {
            record.ko = Some(KoCause {
                foe_slot: state.foe_slot,
                foe_species: state.foe.species,
                move_id: last_hit_on_me.as_ref().map(|h| h.move_id).unwrap_or(0),
                crit: last_hit_on_me.as_ref().is_some_and(|h| h.crit),
                my_status: status_at_hit.0.name().into(),
                confused: status_at_hit.1,
            });
        }
        // Accurate time accounting: play on, mashing B as a player does, to where the player
        // would stop the clock (see `RunConfig::accurate_time`). A loss to a `lose when` rule
        // stops at once: the player resets as soon as it holds.
        if self.config.accurate_time && record.stall_reason.as_deref() != Some(CANCELLED) {
            let (going, most): (ScreenCheck, u64) = match record.outcome {
                Outcome::Win => (|b, m| !b.win_text_done(m), WIN_TEXT_MAX),
                Outcome::Loss if record.gave_up.is_none() => (|b, m| b.my_pic_shown(m), FAINT_PAD_MAX),
                _ => (|_, _| false, 0),
            };
            for _ in 0..most {
                if !going(backend, emu) {
                    break;
                }
                let buttons = tap(f, Buttons::B);
                if let Some(inputs) = record.inputs.as_mut() {
                    inputs.push(buttons.0);
                }
                emu.run_frame(buttons);
                f += 1;
                if let Some(h) = hook.as_mut() {
                    progress.frame = f;
                    progress.buttons = buttons.0;
                    if !h(&*emu, &progress) {
                        break;
                    }
                }
            }
        }
        record.frames = emu.frames() - start_frames;
        // A battle stops the moment the last enemy's HP (won) or the player's (lost) reaches 0,
        // before the HP bar has drained; recorded inputs (replays, the viewer) play on, mashing B,
        // until the fainted Pokémon's picture has slid off the screen, plus a few frames for the
        // tilemap to reach the screen. A loss to a `lose when` rule has no knockout to show. The
        // record above describes the battle itself and is not changed by this.
        let fainted_pic_shown: Option<ScreenCheck> = match record.outcome {
            Outcome::Win => Some(|b, m| b.foe_pic_shown(m)),
            Outcome::Loss if record.gave_up.is_none() => Some(|b, m| b.my_pic_shown(m)),
            _ => None,
        };
        if let Some(pic_shown) = fainted_pic_shown.filter(|_| !self.config.accurate_time)
            && let Some(inputs) = record.inputs.as_mut()
        {
            let mut tail = FAINT_PAD_TAIL;
            for padded in 0..FAINT_PAD_MAX {
                if !pic_shown(backend, emu) {
                    if padded == 0 || tail == 0 {
                        break;
                    }
                    tail -= 1;
                }
                let buttons = tap(f, Buttons::B);
                inputs.push(buttons.0);
                emu.run_frame(buttons);
                f += 1;
                if let Some(h) = hook.as_mut() {
                    progress.frame = f;
                    progress.buttons = buttons.0;
                    if !h(&*emu, &progress) {
                        break;
                    }
                }
            }
        }
        if !self.config.keep_log {
            record.log.clear();
        }
        record
    }
}

fn new_turn_log(turn: u32, state: &crate::backend::BattleState) -> TurnLog {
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
