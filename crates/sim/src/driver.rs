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
    /// (section, interrupt) for every interrupt that fired.
    pub interrupts: Vec<(u16, u16)>,
    /// Turns where the planned move was unusable and another was used.
    pub fallbacks: u32,
    pub log: Vec<TurnLog>,
    /// The strategy's `lose when` rule that ended the battle as a loss, if one did: "Venusaur:
    /// foe.used(Sunny Day)", "every enemy: my.hp% < 50".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gave_up: Option<String>,
    /// The button mask held on each frame, in order (only with `keep_inputs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<u32>>,
}

/// Button cadence: hold 4 frames, release 4. A 2-frame tap can be missed by the games' menus.
fn tap(frame: u64, b: Buttons) -> Buttons {
    if frame % 8 < 4 { b } else { Buttons::NONE }
}

fn reason_text(game: &Game, strategy: &Strategy, section: usize, r: &Reason) -> String {
    let sec = &strategy.sections[section];
    match r {
        Reason::Step(i) => format!("{} step {}", sec.target, i + 1),
        Reason::Interrupt(i) => format!("{} interrupt {} (when line {})", sec.target, i + 1, sec.interrupts[*i].line),
        Reason::Retrap(i) => format!("{} step {} again (the trap wore off)", sec.target, i + 1),
        Reason::Fallback { planned } => format!("{} fallback ({} unusable)", sec.target, game.data.move_name(*planned)),
        Reason::AnyUsable { planned } => format!("{} nothing usable ({} planned)", sec.target, game.data.move_name(*planned)),
    }
}

/// The most frames a battle's inputs are padded by after a knockout (the faint slide takes about
/// 160).
const FAINT_PAD_MAX: u64 = 600;
/// Frames kept after the fainted picture leaves the tilemap, for it to reach the screen.
const FAINT_PAD_TAIL: u32 = 8;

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
        self.game.backend.configure(m.as_mut(), self.config.rng, self.config.turbo).expect("configuring the emulator");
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
    pub fn run(&self, emu: &mut dyn Machine, index: u64, mut hook: Option<FrameHook>) -> RunRecord {
        let game = self.game;
        let backend = &*game.backend;
        let counting = backend.turn_counting();
        let mut rng = self.begin(emu, index);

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
            inputs: self.config.keep_inputs.then(Vec::new),
        };
        let loss_rules = executor.has_loss_rules();
        let mut pending: Option<(u32, strategy::Decision)> = None;
        let mut delay_left = 0u64;
        let mut menu_visits = 0u32;
        // Frames the drawn cursor and the game's cursor variables have disagreed in a row.
        let mut disagree = 0u32;
        let mut prev_my_hp: Option<u16> = None;
        // HP as the last frame read it, and the reading taken as true: one that held for two frames
        // in a row. The Game Boy games write HP a byte at a time, so a heal across 256 (Leftovers
        // taking 240 HP to 256) can read as 0 for one frame, between the two writes.
        let mut raw_hp: Option<(u16, u8, u16, u8)> = None;
        let mut steady_hp: Option<(u16, u8, u16, u8)> = None;
        let mut prev_foe: Option<(u8, u16)> = None;
        let mut last_hit_on_me: Option<crate::driver::Hit> = None;
        // My status and confusion when that hit landed.
        let mut status_at_hit = (StatusKind::None, false);
        let mut last_counter_seen = base_counter;
        // AfterChoice counting: the turn a decision was made for, until the counter catches up.
        let mut decided_turn: Option<u32> = None;
        let mut progress = RunProgress::default();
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

            let now = (fi.my_hp, fi.foe_slot, fi.foe_hp, fi.foes_left);
            let steady = raw_hp.is_none_or(|r| r == now);
            raw_hp = Some(now);
            if steady {
                steady_hp = Some(now);
            }
            let (my_hp, foe_slot, foe_hp, left) = steady_hp.unwrap_or(now);

            // Damage watch: who lost HP this frame and to what.
            let at = fi.attack;
            if let Some(prev) = prev_my_hp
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
            prev_my_hp = Some(my_hp);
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
                        match d.reason {
                            Reason::Interrupt(i) => record.interrupts.push((section as u16, i as u16)),
                            Reason::Fallback { .. } | Reason::AnyUsable { .. } => record.fallbacks += 1,
                            Reason::Step(_) | Reason::Retrap(_) => {}
                        }
                        let why = reason_text(game, self.strategy, section, &d.reason);
                        progress.last_decision = Some(format!("{} ({why})", game.data.move_name(d.move_id)));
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
                        let foe_move = backend.foe_choice(emu, ChoicePoint::Decision);
                        if let Some(l) = record.log.last_mut().filter(|l| l.turn == decision_turn) {
                            l.my_move = d.move_id;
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
                Screen::YesNo { want_yes, yes_selected, .. } => match (want_yes, yes_selected) {
                    (true, true) => tap(f, Buttons::A),
                    (true, false) => tap(f, Buttons::UP),
                    (false, _) => tap(f, Buttons::B),
                },
                Screen::Other => tap(f, Buttons::B),
            };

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
        record.frames = emu.frames() - start_frames;
        record.my_hp = state.me.hp;
        record.my_max_hp = state.me.max_hp;
        record.foe_slot = state.foe_slot;
        record.foe_species = state.foe.species;
        record.foes_left = fi.foes_left;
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
        // A battle stops the moment the last enemy's HP (won) or the player's (lost) reaches 0,
        // before the HP bar has drained; recorded inputs (replays, the viewer) play on, mashing B,
        // until the fainted Pokémon's picture has slid off the screen, plus a few frames for the
        // tilemap to reach the screen. A loss to a `lose when` rule has no knockout to show. The
        // record above describes the battle itself and is not changed by this.
        let fainted_pic_shown: Option<fn(&dyn Backend, &dyn Machine) -> bool> = match record.outcome {
            Outcome::Win => Some(|b, m| b.foe_pic_shown(m)),
            Outcome::Loss if record.gave_up.is_none() => Some(|b, m| b.my_pic_shown(m)),
            _ => None,
        };
        if let Some(pic_shown) = fainted_pic_shown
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
