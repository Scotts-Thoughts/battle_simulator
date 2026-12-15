//! What differs between the games, behind one trait: [`Backend`]. The driver, the runner, the
//! statistics and the front ends only see this, the generation-neutral types around it, and
//! [`emu::Machine`].
//!
//! A backend reads everything from RAM through the symbols of the build under test, and drives the
//! game only with button presses (plus the RNG seed of the authentic mode and the speed options).

use crate::calibrate::{DamageCheck, RngGate};
use crate::driver::{Driver, Outcome, RngMode, RunRecord};
use crate::edit::{EditRules, Gender, MonConfig};
use crate::rng::Rng;
use anyhow::{Result, bail};
use emu::{Buttons, Machine};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

/// The emulator (and Game Boy model) a battle runs on: the one its save state was made with.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineKind {
    /// Game Boy Color (CGB-0), Super Shuckie's model for Color games and, with its "always Game
    /// Boy Color" setting, for every Game Boy game.
    Cgb,
    /// Original Game Boy (DMG-B), for Game Boy games in Game Boy mode.
    Dmg,
    /// Super Game Boy 2, for Game Boy games with Super Game Boy enabled.
    Sgb2,
    /// Game Boy Advance (mGBA).
    Gba,
    /// Nintendo DS (melonDS).
    Nds,
}

impl MachineKind {
    pub fn gb_model(self) -> Option<emu::Model> {
        match self {
            MachineKind::Cgb => Some(emu::Model::Cgb0),
            MachineKind::Dmg => Some(emu::Model::DmgB),
            MachineKind::Sgb2 => Some(emu::Model::Sgb2),
            MachineKind::Gba | MachineKind::Nds => None,
        }
    }

    pub fn from_gb_model(model: emu::Model) -> Option<MachineKind> {
        Some(match model {
            emu::Model::Cgb0 => MachineKind::Cgb,
            emu::Model::DmgB => MachineKind::Dmg,
            emu::Model::Sgb2 => MachineKind::Sgb2,
            _ => return None,
        })
    }
}

/// One move as the ROM defines it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MoveInfo {
    pub id: u16,
    pub name: String,
    /// Base power (0 for status moves; see `variable_power`).
    pub power: u8,
    /// Type id (index into [`Dex::types`]).
    pub kind: u8,
    /// Accuracy in percent (100 for moves that cannot miss by accuracy).
    pub accuracy: u8,
    pub pp: u8,
    /// The game's own effect id.
    pub effect: u16,
    /// Power computed at battle time (Return, Hidden Power, Magnitude, ...).
    pub variable_power: bool,
    /// Turn-order priority: positive goes first (Quick Attack), negative last (Counter).
    pub priority: i8,
    /// Never misses by accuracy: the stat stages do not matter (Swift; accuracy 0 in Generation 3 on).
    pub sure_hit: bool,
}

/// The priority of a move in Generations 1 and 2, which keep it in code rather than in the move
/// data: Quick Attack (Mach Punch and ExtremeSpeed in Generation 2) first; Protect, Detect and
/// Endure before them; Counter (and in Generation 2 Mirror Coat, Roar and Whirlwind) last.
pub fn gb_priority(generation: u8, name: &str) -> i8 {
    match (generation, normalize(name).as_str()) {
        (_, "QUICKATTACK") => 1,
        (_, "COUNTER") => -1,
        (2, "MACHPUNCH" | "EXTREMESPEED") => 1,
        (2, "PROTECT" | "DETECT" | "ENDURE") => 3,
        (2, "MIRRORCOAT" | "ROAR" | "WHIRLWIND") => -1,
        _ => 0,
    }
}

/// Moves of Generations 1 and 2 that skip the accuracy check: Swift (and in Generation 2 Faint
/// Attack and Vital Throw).
pub fn gb_sure_hit(generation: u8, name: &str) -> bool {
    match normalize(name).as_str() {
        "SWIFT" => true,
        "FAINTATTACK" | "FEINTATTACK" | "VITALTHROW" => generation == 2,
        _ => false,
    }
}

/// The ROM's name tables.
#[derive(Clone, Debug, Default)]
pub struct Dex {
    /// Indexed by move id; index 0 is a placeholder.
    pub moves: Vec<MoveInfo>,
    /// Indexed by species id; index 0 is a placeholder.
    pub species: Vec<String>,
    /// Indexed by item id; index 0 is a placeholder.
    pub items: Vec<String>,
    pub types: Vec<String>,
    pub trainer_classes: Vec<String>,
    /// Indexed by ability id (empty before Generation 3).
    pub abilities: Vec<String>,
}

/// Normalize a name for lookup: letters and digits only, uppercase ("Body Slam" == "BODY SLAM",
/// "Nidoran♀" == "NIDORAN").
pub fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_uppercase())
        .map(|c| if c == 'É' { 'E' } else { c })
        .collect()
}

impl Dex {
    pub fn move_name(&self, id: u16) -> &str {
        self.moves.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn species_name(&self, id: u16) -> &str {
        self.species.get(id as usize).map(|s| s.as_str()).unwrap_or("???")
    }

    pub fn item_name(&self, id: u16) -> &str {
        if id == 0 {
            return "no item";
        }
        self.items.get(id as usize).map(|s| s.as_str()).unwrap_or("???")
    }

    pub fn type_name(&self, id: u8) -> &str {
        self.types.get(id as usize).map(|s| s.as_str()).unwrap_or("???")
    }

    pub fn ability_name(&self, id: u16) -> &str {
        self.abilities.get(id as usize).map(|s| s.as_str()).unwrap_or("???")
    }

    pub fn trainer_class_name(&self, id: u16) -> &str {
        self.trainer_classes.get(id as usize).map(|s| s.as_str()).unwrap_or("???")
    }

    pub fn find_move(&self, name: &str) -> Option<&MoveInfo> {
        let n = normalize(name);
        self.moves.iter().skip(1).find(|m| normalize(&m.name) == n)
    }

    pub fn find_species(&self, name: &str) -> Option<u16> {
        let n = normalize(name);
        self.species.iter().enumerate().skip(1).find(|(_, s)| normalize(s) == n).map(|(i, _)| i as u16)
    }

    pub fn find_item(&self, name: &str) -> Option<u16> {
        let n = normalize(name);
        self.items.iter().enumerate().skip(1).find(|(_, s)| normalize(s) == n).map(|(i, _)| i as u16)
    }
}

/// A Pokémon as `inspect` shows it.
#[derive(Clone, Debug, Serialize)]
pub struct MonInfo {
    pub species: u16,
    pub species_name: String,
    pub level: u8,
    pub item: u16,
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def (Generation 1: Special twice).
    pub stats: [u16; 5],
}

/// One of your party's Pokémon, as the state has it (for leaving some out of a test).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartyMember {
    pub species: u16,
    pub species_name: String,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub egg: bool,
}

impl PartyMember {
    /// Whether the battle can send it out (HP left, not an egg).
    pub fn can_fight(&self) -> bool {
        self.species != 0 && self.hp != 0 && !self.egg
    }
}

/// The party slot the battle sends out first: the first that can fight.
pub fn lead_slot(party: &[PartyMember]) -> Option<usize> {
    party.iter().position(PartyMember::can_fight)
}

/// The battle as it stands at the top of turn 1.
#[derive(Clone, Debug, Serialize)]
pub struct BattleInfo {
    pub game: String,
    pub trainer_class: u16,
    pub trainer_id: u16,
    pub class_name: String,
    pub trainer_name: String,
    pub foe_party: Vec<MonInfo>,
    /// The party slots (0-based) in the order the trainer sends them out, by the game's own rule
    /// (see [`crate::order`]).
    pub foe_order: Vec<u8>,
    /// How many of `foe_order`'s first entries are certain; the rest come in an order the battle
    /// decides, listed in party order.
    pub foe_order_fixed: usize,
    pub me: MonInfo,
    pub my_nickname: String,
    pub my_party_size: u8,
    /// Badges, as the game shows them (e.g. "8 Johto, 8 Kanto").
    pub badges: String,
    /// The badge boosts your Pokémon gets (`None`: the game has none, Generation 4).
    pub badge_boosts: Option<crate::edit::BadgeBoosts>,
}

/// One side of the battle, as the strategy sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SideState {
    pub species: u16,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    #[serde(serialize_with = "ser_status")]
    pub status: StatusKind,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def, Accuracy, Evasion: -6..=+6.
    pub stages: [i8; 7],
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    /// The slot (0-3) of a disabled move.
    pub disabled_slot: Option<usize>,
    /// Slots the game will not let this side pick for another reason (Taunt, Torment, Encore,
    /// Imprison, a Choice Band lock).
    pub locked: [bool; 4],
    /// The last move this side used (0 = none since it came in).
    pub last_move: u16,
    /// Screens and volatile conditions that hold (bits from [`flag_bit`]).
    pub flags: u64,
    pub item: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def as the game uses them now, in the generations
    /// where a stat stops at 999 and at 1 (1 and 2: there Special answers for both Sp.Atk and
    /// Sp.Def). `None` from Generation 3 on, where stats have no such limit.
    pub limited_stats: Option<[u16; 5]>,
}

fn ser_status<S: serde::Serializer>(s: &StatusKind, ser: S) -> Result<S::Ok, S::Error> {
    ser.serialize_str(s.name())
}

/// Moves that charge for a turn before they hit (their ids are the same in every generation):
/// Razor Wind, Fly, Solar Beam, Dig, Skull Bash, Sky Attack, Dive, Bounce, Shadow Force. What a
/// side locked into one of these is doing is charging (rampages, Uproar, Bide and Rollout lock a
/// side in too).
pub const TWO_TURN_MOVES: [u16; 9] = [13, 19, 76, 91, 130, 143, 291, 340, 467];

/// The bit of `flag` in [`SideState::flags`].
pub fn flag_bit(flag: Flag) -> u64 {
    1 << (flag as u32)
}

impl SideState {
    pub fn has(&self, flag: Flag) -> bool {
        self.flags & flag_bit(flag) != 0
    }

    pub fn set(&mut self, flag: Flag, on: bool) {
        if on {
            self.flags |= flag_bit(flag);
        } else {
            self.flags &= !flag_bit(flag);
        }
    }

    pub fn stage(&self, stat: Stat) -> i8 {
        self.stages[stat.index()]
    }

    /// The stage as the strategy reads it: [`Self::stage`], except that in Generations 1 and 2 a
    /// stat at 999 counts as +6 and one at 1 as -6. The game will not raise a stat already at 999
    /// or lower one at 1, so its stage can go no further, and `Curse to atk +6` or
    /// `when my.atk == +6` would otherwise wait for a stage that never comes.
    pub fn strategy_stage(&self, stat: Stat) -> i8 {
        let stage = self.stage(stat);
        let Some(stats) = &self.limited_stats else { return stage };
        let Some(&value) = stats.get(stat.index()) else { return stage }; // accuracy, evasion
        match value {
            MAX_LIMITED_STAT if stage >= 0 => 6,
            1 if stage <= 0 => -6,
            _ => stage,
        }
    }
}

/// Where Generations 1 and 2 stop raising a stat.
pub const MAX_LIMITED_STAT: u16 = 999;

/// [`BattleState::weather_turns`] of weather from an ability, the overworld or Platinum's fog.
pub const WEATHER_FOREVER: u8 = u8::MAX;

/// The battle at a decision point: what the strategy reads, plus the backend's own reading of RAM
/// for its damage calculator.
#[derive(Clone)]
pub struct BattleState {
    pub me: SideState,
    pub foe: SideState,
    pub weather: WeatherKind,
    /// Turns the weather has left, counting the turn about to be chosen (it ends after a turn
    /// that starts at 1); 0 with no weather, [`WEATHER_FOREVER`] for weather that never runs out.
    pub weather_turns: u8,
    /// Enemy party slot of the mon on the field.
    pub foe_slot: u8,
    pub foe_party_hp: Vec<u16>,
    pub foe_party_species: Vec<u16>,
    pub raw: Arc<dyn Any + Send + Sync>,
}

impl BattleState {
    pub fn side(&self, who: Who) -> &SideState {
        match who {
            Who::Me => &self.me,
            Who::Foe => &self.foe,
        }
    }
}

/// The damage one use of a move can do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DamageRange {
    /// Lowest and highest damage of a single hit (after the random roll).
    pub min: u16,
    pub max: u16,
    /// How many times the move hits (lowest, highest).
    pub hits: (u8, u8),
    /// Guaranteed knockout regardless of damage (one-hit KO moves that can connect).
    pub ohko: bool,
    /// Every damage one hit can do, equally likely; empty when not known value by value (then
    /// every damage from `min` to `max` counts alike).
    pub rolls: Vec<u16>,
    /// Every hit does the first hit's damage (Generation 1) rather than rolling anew.
    pub same_roll_each_hit: bool,
}

impl DamageRange {
    pub const NONE: DamageRange = DamageRange { min: 0, max: 0, hits: (1, 1), ohko: false, rolls: Vec::new(), same_roll_each_hit: false };

    pub fn fixed(v: u16) -> DamageRange {
        DamageRange { min: v, max: v, hits: (1, 1), ohko: false, rolls: vec![v], same_roll_each_hit: false }
    }

    /// The chance (0 to 1) that one use takes at least `hp`: over the damage roll and, for a
    /// multi-hit move, the number of hits (2 to 5 hits: 3/8, 3/8, 1/8, 1/8). It assumes the move
    /// hits, and counts a critical hit only if the range was worked out for one.
    pub fn ko_chance(&self, hp: u32) -> f64 {
        if self.ohko || hp == 0 || self.total_min() >= hp {
            return 1.0;
        }
        if self.total_max() < hp {
            return 0.0;
        }
        let rolls: Vec<u32> =
            if self.rolls.is_empty() { (self.min as u32..=self.max as u32).collect() } else { self.rolls.iter().map(|&r| r as u32).collect() };
        let n = rolls.len() as f64;
        let hit_odds: Vec<(u32, f64)> = match self.hits {
            (2, 5) => vec![(2, 0.375), (3, 0.375), (4, 0.125), (5, 0.125)],
            (lo, hi) => {
                let lo = lo.max(1).min(hi.max(1));
                let k = (hi.max(lo) - lo + 1) as f64;
                (lo..=hi.max(lo)).map(|h| (h as u32, 1.0 / k)).collect()
            }
        };
        let cap = hp as usize;
        hit_odds
            .into_iter()
            .map(|(hits, p)| {
                let ko = if self.same_roll_each_hit {
                    rolls.iter().filter(|&&r| r * hits >= hp).count() as f64 / n
                } else {
                    // The odds of each total so far, everything at or past `hp` kept together.
                    let mut dist = vec![0.0; cap + 1];
                    dist[0] = 1.0;
                    for _ in 0..hits {
                        let mut next = vec![0.0; cap + 1];
                        for (total, &q) in dist.iter().enumerate().filter(|(_, q)| **q > 0.0) {
                            for &r in &rolls {
                                next[(total + r as usize).min(cap)] += q / n;
                            }
                        }
                        dist = next;
                    }
                    dist[cap]
                };
                p * ko
            })
            .sum()
    }

    /// The damage one use does when it connects, as (damage, chance) pairs summing to 1: over the
    /// damage roll and, for a multi-hit move, the number of hits (as [`DamageRange::ko_chance`]).
    /// Damage at or past `cap` (the target's HP) is counted as `cap`. A critical hit counts only
    /// if the range was worked out for one.
    pub fn distribution(&self, cap: u32) -> Vec<(u32, f64)> {
        let cap = cap.max(1);
        if self.ohko {
            return vec![(cap, 1.0)];
        }
        if self.total_max() == 0 {
            return Vec::new();
        }
        let rolls: Vec<u32> =
            if self.rolls.is_empty() { (self.min as u32..=self.max as u32).collect() } else { self.rolls.iter().map(|&r| r as u32).collect() };
        let n = rolls.len() as f64;
        let hit_odds: Vec<(u32, f64)> = match self.hits {
            (2, 5) => vec![(2, 0.375), (3, 0.375), (4, 0.125), (5, 0.125)],
            (lo, hi) => {
                let lo = lo.max(1).min(hi.max(1));
                let k = (hi.max(lo) - lo + 1) as f64;
                (lo..=hi.max(lo)).map(|h| (h as u32, 1.0 / k)).collect()
            }
        };
        let c = cap as usize;
        let mut out = vec![0.0f64; c + 1];
        for (hits, p) in hit_odds {
            if self.same_roll_each_hit {
                for &r in &rolls {
                    out[((r * hits) as usize).min(c)] += p / n;
                }
            } else {
                let mut dist = vec![0.0; c + 1];
                dist[0] = 1.0;
                for _ in 0..hits {
                    let mut next = vec![0.0; c + 1];
                    for (total, &q) in dist.iter().enumerate().filter(|(_, q)| **q > 0.0) {
                        for &r in &rolls {
                            next[(total + r as usize).min(c)] += q / n;
                        }
                    }
                    dist = next;
                }
                for (d, q) in dist.into_iter().enumerate() {
                    out[d] += p * q;
                }
            }
        }
        out.into_iter().enumerate().filter(|(_, p)| *p > 0.0).map(|(d, p)| (d as u32, p)).collect()
    }

    pub fn total_max(&self) -> u32 {
        if self.ohko { u32::MAX } else { self.max as u32 * self.hits.1 as u32 }
    }

    pub fn total_min(&self) -> u32 {
        if self.ohko { u32::MAX } else { self.min as u32 * self.hits.0 as u32 }
    }
}

/// The attack being carried out right now, for telling which move took HP away.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AttackInfo {
    /// The player's mon is the attacker.
    pub by_me: bool,
    pub move_id: u16,
    /// The damage the game computed for it (0 when none is set).
    pub damage: u16,
    pub crit: bool,
}

/// What the driver reads every frame (a few bytes of RAM).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FrameInfo {
    /// A counter that goes up by one every battle turn (see [`TurnCounting`]).
    pub turn_counter: u32,
    /// Which of my party is out, so another one's HP is not taken for damage: Crystal, where Roar
    /// and Whirlwind drag one out. 0 in the other games (not read).
    pub my_slot: u8,
    pub my_hp: u16,
    pub foe_hp: u16,
    pub foe_slot: u8,
    pub attack: AttackInfo,
    /// The game has decided the battle.
    pub ended: Option<Outcome>,
    /// Enemy mons with HP left (the party structs, and live HP for the one out).
    pub foes_left: u8,
}

/// When [`FrameInfo::turn_counter`] goes up relative to the player's choice of move.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TurnCounting {
    /// At the start of the turn, before the battle menu (Crystal; Generation 3).
    BeforeChoice,
    /// After both sides have chosen, before the moves run (Generation 1).
    AfterChoice,
}

/// What is on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The battle menu; cursor 0 is FIGHT.
    BattleMenu { cursor: Option<u8> },
    /// The move list; the cursor is the move slot it is on.
    MoveMenu { cursor: Option<u8> },
    /// Generation 1's Mimic: pick one of the enemy's moves to copy; the cursor is the enemy's
    /// move slot it is on.
    CopyMenu { cursor: Option<u8> },
    /// A yes/no question: whether the answer should be yes, and where the cursor is.
    YesNo { want_yes: bool, yes_selected: bool, text: String },
    /// A level-up offers `learning` with every slot full: "Delete an older move to make room for
    /// it?" (`stop` false), or, after declining, "Abandon / Stop learning it?" (`stop` true). The
    /// driver answers from the strategy's `learn` rules.
    LearnAsk { stop: bool, yes_selected: bool, learning: u16 },
    /// "Which move should be forgotten?": the list of my moves; the cursor is the slot it is on.
    ForgetMenu { cursor: Option<u8> },
    /// Text, animations, transitions: press B.
    Other,
}

/// When the driver asks which move the enemy chose (see [`Backend::foe_choice`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChoicePoint {
    /// At the battle menu, as the player decides.
    Decision,
    /// When the turn counter goes up.
    Counter,
    /// Every frame of the turn.
    Frame,
}

/// What `calibrate` reports.
pub struct Calibration {
    pub damage: DamageCheck,
    pub gate: RngGate,
    pub records: Vec<RunRecord>,
}

/// How a battle is written as a Super Shuckie replay.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ReplayFormat {
    /// `ReplayConsoleType` in Super Shuckie's replay header.
    pub console: u32,
    /// The core version string Super Shuckie writes.
    pub core: &'static str,
    /// Bytes per input packet (1 for the Game Boy's mask, 2 for the GBA's KEYINPUT).
    pub input_bytes: u8,
}

/// A test battle to build without playing (see [`Backend::fixture`]).
#[derive(Clone, Debug, Default)]
pub struct FixtureSpec {
    /// Replace the party: `SPECIES:LEVEL:MOVE,MOVE,...[:ITEM[:HP[:STATUS]]]` per mon.
    pub mons: Vec<String>,
    /// Queue a battle with this trainer (by name, e.g. `RED`, or `CLASS:ID`).
    pub trainer: Option<String>,
    /// Give every badge.
    pub badges: bool,
    /// Give the first this many badges instead (and take the rest away): the region's eight, then
    /// Kanto's in Crystal and HeartGold/SoulSilver (up to 16).
    pub badge_count: Option<u8>,
}

impl FixtureSpec {
    /// The badges to set, if any: (the region's, Kanto's), one bit per badge from the first.
    pub fn badge_sets(&self) -> Option<(u8, u8)> {
        let mask = |n: u8| if n >= 8 { 0xff } else { (1u8 << n) - 1 };
        match self.badge_count {
            Some(n) => Some((mask(n.min(8)), mask(n.saturating_sub(8).min(8)))),
            None => self.badges.then_some((0xff, 0xff)),
        }
    }
}

/// Everything game-specific.
pub trait Backend: Send + Sync {
    fn generation(&self) -> u8;
    fn dex(&self) -> &Dex;

    /// The machine a save state needs (and a clear error if it cannot be one of this game's).
    fn machine_kind_for_state(&self, state: &[u8]) -> Result<MachineKind>;
    /// A fresh machine with the ROM inserted.
    fn new_machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>>;
    /// Load a user's save state (with checks).
    fn load_state(&self, m: &mut dyn Machine, state: &[u8]) -> Result<()>;

    /// Instant text, animations off, SET battle style: timing only.
    fn apply_speed_flags(&self, m: &mut dyn Machine);
    fn in_battle(&self, m: &dyn Machine) -> bool;
    /// The trainer of the trainer battle running, if one is, from the battle's first frame on
    /// (for finding battles in replays): `class << 8 | id` on the Game Boy, the trainer's number
    /// after (see [`crate::from_replay::trainer_key`]).
    fn battle_trainer(&self, _m: &dyn Machine) -> Option<u16> {
        None
    }
    /// What [`Self::battle_trainer`] and [`Self::in_battle`] say of a machine with `state` loaded,
    /// read straight from the state's bytes, or `None` where this game cannot (load it instead).
    /// Finding the battles in a replay reads every keyframe, and loading a 20 MB Nintendo DS
    /// state costs about a hundred times as much as reading the few words these need.
    fn battle_in_state(&self, _state: &[u8]) -> Option<(Option<u16>, bool)> {
        None
    }
    /// In battle and waiting at one of the player's menus (the state was saved mid-battle).
    fn at_menu(&self, m: &dyn Machine) -> bool;
    /// From the start of the battle, press B through the intro until the very top of turn 1,
    /// before anything random happens.
    fn reach_first_turn(&self, m: &mut dyn Machine) -> Result<()>;
    /// Refuse what the simulator cannot handle (wild battles, link battles, double battles).
    fn check_battle(&self, m: &dyn Machine) -> Result<()>;
    fn battle_info(&self, m: &dyn Machine) -> BattleInfo;
    /// The lead party mon and the party size, before the battle.
    fn lead(&self, m: &dyn Machine) -> (MonInfo, u8);

    /// Set a machine up for a run mode: the ideal mode's hooks, the turbo patch.
    fn configure(&self, m: &mut dyn Machine, rng: RngMode, turbo: bool) -> Result<()>;
    /// Whether a battle whose last enemy has fainted waits for the game's own verdict
    /// ([`FrameInfo::ended`]) instead of counting as won at once: in Generation 3 the same action
    /// can still knock the player's Pokémon out (recoil, the enemy's Explosion, Destiny Bond, Rough
    /// Skin), and the game then calls it a draw, which it treats as a defeat.
    fn waits_for_verdict(&self) -> bool {
        false
    }
    /// Whether the enemy's picture is still on screen: a won battle's recorded inputs play on
    /// until it has slid off (see [`Driver::run`](crate::driver::Driver::run)). Games that wait
    /// for the verdict are already past that when the run ends.
    fn foe_pic_shown(&self, _m: &dyn Machine) -> bool {
        false
    }
    /// Whether the player's picture is still on screen: a battle lost to a knockout plays on
    /// until it has slid off, as a won one does for the enemy's.
    fn my_pic_shown(&self, _m: &dyn Machine) -> bool {
        false
    }
    /// The longest random wait at a menu in authentic mode when `--max-delay` is not given. The
    /// waits spread presses over the RNG states a player hits where the RNG moves with time;
    /// Generation 4's battle RNG ignores time, so it does not wait.
    fn default_max_delay(&self) -> u16 {
        120
    }
    /// Whether `--turbo` (fixed waits shortened in ROM) exists for this game.
    fn turbo_supported(&self) -> bool {
        true
    }
    /// Seed a run that starts from the snapshot.
    fn seed(&self, m: &mut dyn Machine, rng: &mut Rng, mode: RngMode);
    /// Called before every frame of a run (the GBA's ideal mode reseeds its RNG here).
    fn before_frame(&self, _m: &mut dyn Machine, _rng: &mut Rng, _mode: RngMode) {}

    fn turn_counting(&self) -> TurnCounting;
    /// The turn counter at the snapshot, from which runs count turns: by default what
    /// [`Backend::frame`] reads there. (Generation 3 counts finished turns, so its frame reading
    /// runs one ahead of the game's counter.)
    fn turn_base(&self, m: &dyn Machine) -> u32 {
        self.frame(m).turn_counter
    }
    fn frame(&self, m: &dyn Machine) -> FrameInfo;
    /// The screen, and whether the game's cursor variables agree with what is drawn.
    fn screen(&self, m: &dyn Machine) -> (Screen, bool);
    fn state(&self, m: &dyn Machine) -> BattleState;
    /// Which way to press from `cursor` on the battle menu to reach FIGHT (A when on it).
    fn battle_menu_press(&self, cursor: u8) -> Buttons;
    /// Which way to press from `cursor` on the move list to reach `slot` (A when on it).
    fn move_menu_press(&self, cursor: u8, slot: u8) -> Buttons;
    /// The move the enemy chose this turn, if the game has it at this point.
    fn foe_choice(&self, m: &dyn Machine, at: ChoicePoint) -> Option<u16>;

    /// The stat a move raises, for `Move to +N`.
    fn raised_stat(&self, move_id: u16) -> Option<Stat>;
    /// The enemy's stat a move lowers (always, like Growl, or by chance, like Aurora Beam), for
    /// `Move to -N`.
    fn lowered_stat(&self, move_id: u16) -> Option<Stat>;
    /// Whether the damage calculator can predict this move.
    fn damage_supported(&self, move_id: u16) -> Result<(), String>;
    /// The damage `move_id` can do from `attacker` to the other side, as things stand.
    fn damage(&self, state: &BattleState, attacker: Who, move_id: u16, crit: bool) -> DamageRange;
    /// Who moves first when both sides use moves of the same priority, by the game's own
    /// turn-order rule as things stand (Quick Claw's random chance aside): `Greater` me, `Less`
    /// the enemy, `Equal` a speed tie the game settles at random.
    fn speed_order(&self, state: &BattleState) -> std::cmp::Ordering;

    /// Check the damage calculator and the RNG against the game over `runs` battles.
    fn calibrate(&self, driver: &Driver, runs: u64, threads: usize) -> Result<Calibration>;

    fn replay_format(&self, kind: MachineKind) -> ReplayFormat;

    /// Power on and play a new game's intro until the player stands in the overworld; the state
    /// there, on a machine of `kind`.
    fn new_game(&self, kind: MachineKind) -> Result<Vec<u8>>;
    /// Power on with battery save data and continue until the player stands in the overworld.
    fn continue_save(&self, sav: &[u8]) -> Result<Vec<u8>>;
    /// The cartridge's battery save data as `m` holds it now: what survives a power cycle.
    fn battery(&self, m: &dyn Machine) -> Vec<u8>;
    /// Power a `kind` machine on with battery save data (Super Shuckie's reset) and continue as
    /// [`Backend::continue_save`] does: the state once the player can act, and the frames from
    /// power-on to the first frame they could.
    fn continue_timed(&self, kind: MachineKind, sav: &[u8]) -> Result<(Vec<u8>, u64)>;
    /// The buttons that open the overworld's start menu, the likeliest first.
    fn start_menu_buttons(&self) -> &'static [Buttons] {
        &[Buttons::START]
    }
    /// Whether a won battle's "<player> defeated <trainer>!" message is printed in full: with
    /// accurate time accounting a win is played until then.
    fn win_text_done(&self, m: &dyn Machine) -> bool;
    /// From an overworld state: set up the party and badges and queue a trainer battle, so the
    /// battle starts by itself (the opener's presses are harmless); the resulting state.
    fn fixture(&self, base: &[u8], spec: &FixtureSpec) -> Result<Vec<u8>>;
    /// Every trainer in the ROM's party data: (`CLASS:ID`, class name, party as text).
    fn trainers(&self) -> Vec<(String, String, String)>;

    /// What [`MonConfig`] can change in this game, and the limits.
    fn edit_rules(&self) -> EditRules {
        EditRules::for_generation(self.generation())
    }
    /// The Pokémon the battle sends out first (the first in the party able to fight), as its party
    /// data holds it; `None` with no such Pokémon.
    fn lead_config(&self, _m: &dyn Machine) -> Option<MonConfig> {
        None
    }
    /// Max HP and the five stats that `cfg`'s IVs and EVs give at its level (and nature).
    fn calc_stats(&self, cfg: &MonConfig) -> [u16; 6] {
        cfg.stats
    }
    /// The least experience a species (in a form) has at `level`; `None` where unknown.
    fn exp_at_level(&self, _species: u16, _form: u8, _level: u8) -> Option<u32> {
        None
    }
    /// The experience a Pokémon at `level` can have: from the least for that level to one short
    /// of the next (just the least at level 100).
    fn exp_range(&self, species: u16, form: u8, level: u8) -> Option<(u32, u32)> {
        let lo = self.exp_at_level(species, form, level)?;
        let hi = if level >= 100 { lo } else { self.exp_at_level(species, form, level + 1)?.saturating_sub(1).max(lo) };
        Some((lo, hi))
    }
    /// The moves a species (in a form) learns by levelling up: (level, move), in the game's order.
    fn learnset(&self, _species: u16, _form: u8) -> Vec<(u8, u16)> {
        Vec::new()
    }
    /// Whether the driver can pick the move to forget for a move a level-up offers
    /// ([`Screen::LearnAsk`] and [`Screen::ForgetMenu`]); without it every such move is declined.
    fn can_forget_moves(&self) -> bool {
        false
    }
    /// The gender `cfg` has, where it follows from what [`MonConfig`] holds (Generation 2: the
    /// Attack DV and the species' gender ratio); `None` where it does not.
    fn gender(&self, _cfg: &MonConfig) -> Option<Gender> {
        None
    }
    /// The species' own abilities (ids; Generation 3 can only pick between these).
    fn species_abilities(&self, _species: u16) -> Vec<u16> {
        Vec::new()
    }
    /// Write `cfg` over the lead Pokémon's party data (everywhere the battle will copy it from).
    fn write_lead_config(&self, _m: &mut dyn Machine, _cfg: &MonConfig) -> Result<()> {
        bail!("changing your Pokémon is not supported for this game")
    }
    /// Make the lead Pokémon a `species` instead, everywhere the battle will copy it from: the
    /// same Pokémon (level, moves, IVs, EVs, held item, friendship, trainer and personality) as
    /// that species, named after it, with the least experience its level takes for the new
    /// species. [`Backend::write_lead_config`] then writes the rest. Only before the battle has
    /// built your Pokémon's data (in the overworld, or at the start of a battle as `from_replay`
    /// makes them).
    fn write_lead_species(&self, _m: &mut dyn Machine, _species: u16) -> Result<()> {
        bail!("changing your Pokémon's species is not supported for this game")
    }
    /// Your party, slot by slot, as the battle will copy it (empty where this game cannot say).
    fn party(&self, _m: &dyn Machine) -> Vec<PartyMember> {
        Vec::new()
    }
    /// Leave party `slots` (0-based) out of the battle: their HP goes to 0 everywhere the battle
    /// reads it from, so the battle cannot send them out, as if they were not in the party.
    fn bench_party(&self, _m: &mut dyn Machine, _slots: &[u8]) -> Result<()> {
        bail!("leaving party members out is not supported for this game")
    }
    /// Every species a Pokémon of yours can be, by id, with its name (no eggs or blanks).
    fn species_list(&self) -> Vec<(u16, String)> {
        Vec::new()
    }
    /// In a battle: where the battle's data for your Pokémon was built from the party before `cfg`
    /// was written (Generation 4 builds it as the battle starts; any game once it is sent out),
    /// change it to match, as the game would have built it. Whether anything needed changing.
    fn patch_battle_lead(&self, _m: &mut dyn Machine, _cfg: &MonConfig, _original: &MonConfig) -> Result<bool> {
        Ok(false)
    }
}

/// What [`crate::prepare`] says when your Pokémon's battle data had to be changed with no intro
/// left to play (the state was saved after the send-out).
pub const PATCHED_NOTE: &str =
    "your Pokémon was already sent out in this state, so its battle data was changed directly; an ability that acts on entry did not act";

/// Whether a message box's text is the whole of a won battle's "<player> defeated <trainer>!"
/// ("<trainer> was defeated!" in Crystal): the words are there and the closing "!" is drawn.
pub fn defeated_text_done(text: &str) -> bool {
    text.contains("defeated") && text.trim_end().ends_with('!')
}

/// The status a strategy condition compares against.
pub fn status_name(s: StatusKind) -> &'static str {
    s.name()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolled(rolls: Vec<u16>, hits: (u8, u8), same: bool) -> DamageRange {
        let (min, max) = (*rolls.iter().min().unwrap(), *rolls.iter().max().unwrap());
        DamageRange { min, max, hits, ohko: false, rolls, same_roll_each_hit: same }
    }

    #[test]
    fn ko_chance_counts_rolls() {
        // 16 rolls 85..=100: 50 HP or less is certain, 101 impossible, 93 needs 8 of 16.
        let r = rolled((85..=100).collect(), (1, 1), false);
        assert_eq!(r.ko_chance(85), 1.0);
        assert_eq!(r.ko_chance(101), 0.0);
        assert_eq!(r.ko_chance(93), 0.5);
        // A repeated value counts as often as it comes up.
        assert_eq!(rolled(vec![10, 10, 10, 20], (1, 1), false).ko_chance(15), 0.25);
    }

    #[test]
    fn ko_chance_multi_hit() {
        // Two hits of 1 or 2: totals 2, 3, 3, 4.
        let r = rolled(vec![1, 2], (2, 2), false);
        assert_eq!(r.ko_chance(3), 0.75);
        assert_eq!(r.ko_chance(4), 0.25);
        // The same roll every hit (Generation 1): 2 or 4.
        assert_eq!(rolled(vec![1, 2], (2, 2), true).ko_chance(3), 0.5);
        // 2 to 5 hits of 10: 3+ hits needed for 30 HP, 3/8 + 1/8 + 1/8.
        assert_eq!(rolled(vec![10], (2, 5), false).ko_chance(30), 0.625);
    }

    #[test]
    fn distribution_matches_ko_chance() {
        let r = rolled(vec![1, 2], (2, 2), false);
        assert_eq!(r.distribution(10), vec![(2, 0.25), (3, 0.5), (4, 0.25)]);
        // Past the cap is lumped at it.
        assert_eq!(r.distribution(3), vec![(2, 0.25), (3, 0.75)]);
        let r = rolled(vec![10], (2, 5), false);
        let d = r.distribution(30);
        assert_eq!(d, vec![(20, 0.375), (30, 0.625)]);
        assert_eq!(DamageRange { ohko: true, ..DamageRange::NONE }.distribution(77), vec![(77, 1.0)]);
        assert!(DamageRange::NONE.distribution(5).is_empty());
    }

    #[test]
    fn ko_chance_without_rolls_spreads_evenly() {
        let r = DamageRange { min: 1, max: 4, ..DamageRange::NONE };
        assert_eq!(r.ko_chance(4), 0.25);
        assert_eq!(DamageRange { ohko: true, ..DamageRange::NONE }.ko_chance(500), 1.0);
    }

    #[test]
    fn stat_at_its_limit_reads_as_the_last_stage() {
        // Flareon at L77 in Crystal: Attack at 999 after +5 (286 x 3.5, capped).
        let mut side = SideState { stages: [5, 6, -6, 0, 0, 0, 0], limited_stats: Some([999, 400, 40, 209, 232]), ..SideState::default() };
        assert_eq!(side.strategy_stage(Stat::Atk), 6);
        assert_eq!(side.strategy_stage(Stat::Def), 6);
        assert_eq!(side.strategy_stage(Stat::Spe), -6);
        side.limited_stats.as_mut().unwrap()[2] = 1;
        side.stages[2] = -5;
        assert_eq!(side.strategy_stage(Stat::Spe), -6);
        // Accuracy and evasion have no stat value.
        assert_eq!(side.strategy_stage(Stat::Acc), 0);
        // Below the limit, the stage as it is.
        side.limited_stats.as_mut().unwrap()[0] = 990;
        assert_eq!(side.strategy_stage(Stat::Atk), 5);
        // Generation 3 on: no limit.
        side.limited_stats = None;
        side.stages[0] = 5;
        assert_eq!(side.strategy_stage(Stat::Atk), 5);
    }
}
