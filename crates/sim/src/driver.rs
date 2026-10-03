//! Plays one battle from the snapshot: reads the screen every frame, answers the battle menu
//! from the strategy, mashes B through text, and stops the moment the outcome is certain.

use crate::game::Game;
use crate::rng::Rng;
use crate::view::View;
use crystal::screen::{Screen, Tilemap};
use crystal::state::{BattleState, PARTYMON_STRUCT_LENGTH};
use emu::{Buttons, Emulator, Mem};
use serde::{Deserialize, Serialize};
use strategy::{Executor, Reason, Strategy};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RngMode {
    /// The game as played: the RNG bytes are seeded once when the battle starts (turn 1 comes
    /// before any menu), after that only a random wait at each menu, the way a person's timing
    /// randomizes the real game. Nothing in RAM is written after the start.
    ///
    /// (An earlier version re-seeded the RNG bytes at every menu; that decouples them from the
    /// divider's phase, which they accumulate on real hardware, and measurably skews the enemy
    /// AI's choices. See docs/verification.md.)
    Authentic,
    /// Replace every `rDIV` read inside `Random` with a host random byte: every roll uniform and
    /// independent, the textbook model.
    Ideal,
}

#[derive(Clone, Debug)]
pub struct RunConfig {
    pub rng: RngMode,
    pub max_frames: u64,
    pub max_turns: u32,
    /// Longest random wait (frames) before acting on a menu in authentic mode (default 120;
    /// results do not depend on it, see docs/verification.md). Ideal mode does not wait.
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
    pub move_id: u8,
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
    pub foe_species: u8,
    /// My move as chosen (0 when the game chose for me: recharging, locked in, ...).
    pub my_move: u8,
    pub reason: Option<String>,
    /// The move the enemy AI picked for this turn.
    pub foe_move: u8,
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
    pub foe_species: u8,
    /// The enemy move that landed the KO; 0 for residual damage or my own move (recoil, Curse...).
    pub move_id: u8,
    pub crit: bool,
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
    pub foe_species: u8,
    /// Enemy mons still standing at the end.
    pub foes_left: u8,
    pub ko: Option<KoCause>,
    /// (section, interrupt) for every interrupt that fired.
    pub interrupts: Vec<(u16, u16)>,
    /// Turns where the planned move was unusable and another was used.
    pub fallbacks: u32,
    pub log: Vec<TurnLog>,
    /// The button mask held on each frame, in order (only with `keep_inputs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<u8>>,
}

/// Button cadence: hold 4 frames, release 4. A 2-frame tap can be missed by Crystal's menus.
fn tap(frame: u64, b: Buttons) -> Buttons {
    if frame % 8 < 4 { b } else { Buttons::NONE }
}

fn reason_text(game: &Game, strategy: &Strategy, section: usize, r: &Reason) -> String {
    let sec = &strategy.sections[section];
    match r {
        Reason::Step(i) => format!("{} step {}", sec.target, i + 1),
        Reason::Interrupt(i) => format!("{} interrupt {} (when line {})", sec.target, i + 1, sec.interrupts[*i].line),
        Reason::Fallback { planned } => format!("{} fallback ({} unusable)", sec.target, game.data.move_name(*planned)),
        Reason::AnyUsable { planned } => format!("{} nothing usable ({} planned)", sec.target, game.data.move_name(*planned)),
    }
}

/// Enemy mons with HP left: the party structs for the others, live HP for the one out.
pub fn foes_left(game: &Game, mem: &impl Mem) -> (u8, u8) {
    let a = &game.addrs;
    let count = mem.read(a.wOTPartyCount.bank, a.wOTPartyCount.addr).min(6);
    let cur = mem.read(a.wCurOTMon.bank, a.wCurOTMon.addr);
    let live = mem.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 16);
    let mut left = 0;
    for i in 0..count {
        let hp = if i == cur {
            live
        } else {
            let at = a.wOTPartyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH + 34);
            mem.read_u16_be(at.bank, at.addr)
        };
        if hp > 0 {
            left += 1;
        }
    }
    (left, count)
}

/// Turbo: `DelayFrames` (`call DelayFrame / dec c / jr nz / ret`) becomes
/// `call DelayFrame / ld c, 0 / ret`, so every fixed wait lasts one frame.
pub fn patch_turbo(game: &Game, emu: &mut Emulator) -> anyhow::Result<()> {
    let df = game.syms.require("DelayFrames")?;
    let one = game.syms.require("DelayFrame")?;
    let [lo, hi] = one.addr.to_le_bytes();
    let off = df.rom_offset();
    let expected = [0xcd, lo, hi, 0x0d, 0x20, 0xfa, 0xc9];
    if game.rom.get(off..off + 7) != Some(&expected[..]) {
        anyhow::bail!("DelayFrames is not the expected code; turbo mode cannot patch this ROM");
    }
    emu.patch_rom(off, &[0xcd, lo, hi, 0x0e, 0x00, 0xc9]);
    Ok(())
}

/// `stall_reason` of a run abandoned because its frame hook said stop.
pub const CANCELLED: &str = "cancelled";

/// Per-frame observer (the viewer uses it to draw). Returning false abandons the run.
pub type FrameHook<'h> = &'h mut dyn FnMut(&Emulator, &RunProgress) -> bool;

/// What the driver is doing, for viewers.
#[derive(Clone, Debug, Default)]
pub struct RunProgress {
    pub frame: u64,
    pub turn: u32,
    pub last_decision: Option<String>,
}

pub struct Driver<'g> {
    pub game: &'g Game,
    pub strategy: &'g Strategy,
    pub snapshot: &'g [u8],
    pub config: RunConfig,
    pub master_seed: u64,
}

impl Driver<'_> {
    /// An emulator set up for this driver's RNG mode.
    pub fn emulator(&self) -> Emulator {
        let mut emu = self.game.emulator();
        if self.config.rng == RngMode::Ideal {
            emu.set_div_override(Some(self.game.random_range()));
        }
        if self.config.turbo {
            patch_turbo(self.game, &mut emu).expect("turbo patch");
        }
        emu
    }

    /// Restore the snapshot and seed run `index`: the state the battle starts from.
    pub fn begin(&self, emu: &mut Emulator, index: u64) -> Rng {
        let a = &self.game.addrs;
        let mut rng = Rng::for_run(self.master_seed, index);
        emu.restore(self.snapshot);
        match self.config.rng {
            RngMode::Authentic => {
                // Turn 1 begins before any menu, so the battle's entropy goes in here.
                emu.write(a.hRandomAdd.bank, a.hRandomAdd.addr, &[rng.byte()]);
                emu.write(a.hRandomSub.bank, a.hRandomSub.addr, &[rng.byte()]);
            }
            RngMode::Ideal => emu.seed_div_override(rng.next_u64()),
        }
        rng
    }

    /// The seeded save state run `index` starts from (what a replay file begins with).
    pub fn start_state(&self, emu: &mut Emulator, index: u64) -> Vec<u8> {
        self.begin(emu, index);
        emu.save_state()
    }

    /// Play run `index` on `emu` (from [`Driver::emulator`]).
    pub fn run(&self, emu: &mut Emulator, index: u64, mut hook: Option<FrameHook>) -> RunRecord {
        let game = self.game;
        let a = &game.addrs;
        let mut rng = self.begin(emu, index);

        let start_frames = emu.frames();
        let counter_of = |m: &dyn Fn(crystal::Sym) -> u8| u16::from_be_bytes([m(a.wBattleTurnCounter), m(a.wBattleTurnCounter.offset(1))]);
        let base_counter = {
            let v = emu.view();
            // At the snapshot (top of BattleTurn) the counter has not yet been bumped for turn 1.
            counter_of(&|s| v.read(s.bank, s.addr))
        };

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
            inputs: self.config.keep_inputs.then(Vec::new),
        };
        let mut pending: Option<(u16, strategy::Decision)> = None;
        let mut delay_left = 0u64;
        let mut menu_visits = 0u32;
        // Frames the tilemap cursor and the game's cursor variables have disagreed in a row.
        let mut disagree = 0u32;
        let mut prev_my_hp: Option<u16> = None;
        let mut prev_foe: Option<(u8, u16)> = None;
        let mut last_hit_on_me: Option<Hit> = None;
        let mut last_turn_seen = base_counter;
        let mut progress = RunProgress::default();
        let mut f = 0u64;

        loop {
            if f >= self.config.max_frames {
                record.stall_reason = Some(format!("frame cap ({}) reached", self.config.max_frames));
                break;
            }
            let v = emu.view();
            let r = |s: crystal::Sym| v.read(s.bank, s.addr);
            let counter = counter_of(&r);
            let turn = counter.wrapping_sub(base_counter) as u32;
            if turn > self.config.max_turns {
                record.stall_reason = Some(format!("turn cap ({}) reached", self.config.max_turns));
                break;
            }
            if counter != last_turn_seen {
                last_turn_seen = counter;
                if self.config.keep_log {
                    // Placeholder; filled in if a decision is made this turn (else a forced turn).
                    let state = BattleState::read(&v, a);
                    record.log.push(TurnLog {
                        turn,
                        foe_slot: state.foe_slot,
                        foe_species: state.foe.mon.species,
                        my_move: 0,
                        reason: None,
                        foe_move: 0,
                        my_hp: state.me.mon.hp,
                        foe_hp: state.foe.mon.hp,
                        my_status: state.me.mon.status().short().into(),
                        foe_status: state.foe.mon.status().short().into(),
                        my_stages: std::array::from_fn(|i| state.me.stage(i)),
                        hits: vec![],
                    });
                }
            }

            // Damage watch: who lost HP this frame and to what.
            let my_hp = v.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 16);
            let foe_slot = r(a.wCurOTMon);
            let foe_hp = v.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 16);
            let battle_turn = r(a.hBattleTurn);
            let cur_damage = v.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr);
            let crit = r(a.wCriticalHit) != 0;
            if let Some(prev) = prev_my_hp
                && my_hp < prev {
                    let dmg = prev - my_hp;
                    let is_attack = battle_turn == 1 && cur_damage > 0 && dmg == cur_damage.min(prev);
                    let hit = Hit {
                        on_me: true,
                        move_id: if is_attack { r(a.wCurEnemyMove) } else { 0 },
                        damage: dmg,
                        crit: is_attack && crit,
                        hp_after: my_hp,
                    };
                    last_hit_on_me = Some(hit.clone());
                    if let Some(l) = record.log.last_mut() {
                        l.hits.push(hit);
                    }
                }
            if let Some((pslot, php)) = prev_foe
                && pslot == foe_slot && foe_hp < php {
                    let dmg = php - foe_hp;
                    let is_attack = battle_turn == 0 && cur_damage > 0 && dmg == cur_damage.min(php);
                    if let Some(l) = record.log.last_mut() {
                        l.hits.push(Hit {
                            on_me: false,
                            move_id: if is_attack { r(a.wCurPlayerMove) } else { 0 },
                            damage: dmg,
                            crit: is_attack && crit,
                            hp_after: foe_hp,
                        });
                    }
                }
            prev_my_hp = Some(my_hp);
            prev_foe = Some((foe_slot, foe_hp));

            // Outcome.
            let ended = r(a.wBattleEnded) != 0;
            let (left, _) = foes_left(game, &v);
            record.turns = turn;
            if ended {
                record.outcome = match r(a.wBattleResult) & 0x3f {
                    0 => Outcome::Win,
                    1 => Outcome::Loss,
                    _ => Outcome::Draw,
                };
                break;
            }
            if my_hp == 0 && left > 0 {
                // A solo run is lost the moment its Pokémon faints.
                record.outcome = Outcome::Loss;
                break;
            }
            if left == 0 && my_hp > 0 {
                record.outcome = Outcome::Win;
                break;
            }

            // Input. The tilemap says which menu is up; the game's own cursor variables must agree
            // with the cursor drawn on it before anything is pressed (a menu still being drawn,
            // or one not yet reading the joypad, can disagree for a frame or two).
            let tiles = Tilemap::read(&v, a);
            let mut screen = tiles.screen();
            let (cy, cx) = (r(a.wMenuCursorY), r(a.wMenuCursorX));
            let agrees = match &screen {
                Screen::BattleMenu { cursor: Some(c) } => cy >= 1 && cx >= 1 && (cy - 1) * 2 + (cx - 1) == *c,
                Screen::MoveMenu { cursor: Some(c) } => cy == c + 1,
                _ => true,
            };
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
                        let state = BattleState::read(&v, a);
                        let view = View { game, state: &state };
                        executor.observe(&view);
                        let species = game.data.species_name(state.foe.mon.species).to_string();
                        let norm = crystal::rom::normalize(&species);
                        let section = executor
                            .section_for(state.foe_slot, |n| crystal::rom::normalize(n) == norm)
                            .unwrap_or(0);
                        let d = executor.decide(&view, section);
                        match d.reason {
                            Reason::Interrupt(i) => record.interrupts.push((section as u16, i as u16)),
                            Reason::Fallback { .. } | Reason::AnyUsable { .. } => record.fallbacks += 1,
                            Reason::Step(_) => {}
                        }
                        let why = reason_text(game, self.strategy, section, &d.reason);
                        progress.last_decision = Some(format!("{} ({why})", game.data.move_name(d.move_id)));
                        if let Some(l) = record.log.last_mut().filter(|l| l.turn == turn) {
                            l.my_move = d.move_id;
                            l.reason = Some(why);
                            // The AI chose before the menu opened.
                            l.foe_move = if state.foe.mon.moves.contains(&r(a.wCurEnemyMove)) { r(a.wCurEnemyMove) } else { 0 };
                        }
                        pending = Some((counter, d));
                        menu_visits = 0;
                        delay_left = match self.config.rng {
                            RngMode::Authentic => rng.below(self.config.max_delay.unwrap_or(120) as u64 + 1),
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
                            Some(0) => tap(f, Buttons::A),
                            Some(1) => tap(f, Buttons::LEFT),
                            Some(_) => tap(f, Buttons::UP),
                            None => Buttons::NONE,
                        }
                    }
                }
                Screen::MoveMenu { cursor } => match (&pending, cursor) {
                    (Some((c, d)), Some(cur)) if *c == counter => {
                        if *cur as usize == d.slot {
                            tap(f, Buttons::A)
                        } else if (*cur as usize) < d.slot {
                            tap(f, Buttons::DOWN)
                        } else {
                            tap(f, Buttons::UP)
                        }
                    }
                    (Some(_), None) => Buttons::NONE,
                    _ => tap(f, Buttons::B),
                },
                Screen::YesNo { text, yes_selected } => {
                    // Decline everything (learning a move, switching) except "Stop learning X?".
                    let want_yes = text.to_ascii_lowercase().contains("stop learning");
                    match (want_yes, yes_selected) {
                        (true, true) => tap(f, Buttons::A),
                        (true, false) => tap(f, Buttons::UP),
                        (false, _) => tap(f, Buttons::B),
                    }
                }
                Screen::Other => tap(f, Buttons::B),
            };

            if let Some(inputs) = record.inputs.as_mut() {
                inputs.push(buttons.0);
            }
            emu.run_frame(buttons);
            f += 1;
            if let Some(h) = hook.as_mut() {
                progress.frame = f;
                progress.turn = turn;
                if !h(emu, &progress) {
                    record.stall_reason = Some(CANCELLED.into());
                    break;
                }
            }
        }

        let v = emu.view();
        let state = BattleState::read(&v, a);
        let (left, _) = foes_left(game, &v);
        record.frames = emu.frames() - start_frames;
        record.my_hp = state.me.mon.hp;
        record.my_max_hp = state.me.mon.max_hp;
        record.foe_slot = state.foe_slot;
        record.foe_species = state.foe.mon.species;
        record.foes_left = left;
        if record.outcome == Outcome::Loss {
            record.ko = Some(KoCause {
                foe_slot: state.foe_slot,
                foe_species: state.foe.mon.species,
                move_id: last_hit_on_me.as_ref().map(|h| h.move_id).unwrap_or(0),
                crit: last_hit_on_me.as_ref().is_some_and(|h| h.crit),
            });
        }
        if !self.config.keep_log {
            record.log.clear();
        }
        record
    }
}
