//! The strategy language's syntax tree. Move names are kept as written until validation
//! resolves them against the ROM and the save state.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strategy {
    pub sections: Vec<Section>,
    /// `lose when <condition>` before the first section: count the battle as lost when it
    /// holds, whichever enemy is out.
    #[serde(default)]
    pub lose: Vec<LossRule>,
    /// `when <condition>: Move` before the first section: checked for whichever enemy is out,
    /// after that enemy's section's own interrupts and before its steps.
    #[serde(default)]
    pub interrupts: Vec<Interrupt>,
    /// `learn Move over Move`, `learn Move in slot N`, `don't learn Move` (before the first
    /// section): what to answer when a level-up offers a move and every slot is full.
    #[serde(default)]
    pub learn: Vec<LearnRule>,
}

/// What to do when a level-up offers `mv` and my Pokémon already knows four moves. Without a rule
/// the move is not learned. A move learned into an empty slot needs no rule (the game asks
/// nothing). Once learned, the move can be used like any of mine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LearnRule {
    pub mv: MoveRef,
    pub slot: LearnSlot,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LearnSlot {
    /// `learn Move over Move`: forget the slot holding that move.
    Over(MoveRef),
    /// `learn Move in slot N`: forget slot N (1-4).
    Slot(u8),
    /// `don't learn Move`.
    Skip,
}

impl Strategy {
    /// The rule for learning `move_id`, if there is one.
    pub fn learn_rule(&self, move_id: u16) -> Option<&LearnRule> {
        self.learn.iter().find(|r| r.mv.id == move_id && move_id != 0)
    }

    /// The slot (0-3) to forget to learn `move_id`, given the moves known now; `None` to not
    /// learn it (no rule, `don't learn`, or the move to forget is not known).
    pub fn learn_slot(&self, move_id: u16, moves: [u16; 4]) -> Option<usize> {
        match &self.learn_rule(move_id)?.slot {
            LearnSlot::Over(m) => moves.iter().position(|&x| x == m.id && x != 0),
            LearnSlot::Slot(n) => Some((*n as usize).clamp(1, 4) - 1),
            LearnSlot::Skip => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Target {
    /// An enemy species by name.
    Species(String),
    /// An enemy party slot, 1-based (`#3`), for duplicate species.
    Slot(u8),
    /// Any enemy mon without its own section.
    Default,
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Species(s) => write!(f, "{s}"),
            Target::Slot(n) => write!(f, "#{n}"),
            Target::Default => write!(f, "default"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub target: Target,
    pub interrupts: Vec<Interrupt>,
    pub steps: Vec<Step>,
    /// Used when the step's move cannot be used and no later step's move can either.
    pub fallback: Option<MoveRef>,
    /// `lose when <condition>`: count the battle as lost when it holds while this enemy is out.
    #[serde(default)]
    pub lose: Vec<LossRule>,
    pub line: usize,
}

/// `lose when <condition>`: once the condition holds the battle is as good as lost, so it stops
/// there and counts as a loss (and its length stops counting).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LossRule {
    pub cond: Expr,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Interrupt {
    pub cond: Expr,
    pub action: MoveRef,
    /// `off when <condition>: Move`: kept in the strategy but never used (turned off rather than
    /// deleted). Not validated either, so a broken one does not stop a run.
    #[serde(default)]
    pub off: bool,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub action: MoveRef,
    /// `Curse / Protect`: moves used in turn with `action` (Curse, Protect, Curse, ...). A round is
    /// one use of each; `Move xN` counts rounds, and a plain step is one round.
    #[serde(default)]
    pub alternate: Vec<MoveRef>,
    pub repeat: Repeat,
    /// `Move retrap`: once the step is done, use its move again whenever the enemy mon it held
    /// gets free (for Wrap, Bind, Fire Spin, Clamp, Whirlpool, Sand Tomb, Magma Storm).
    #[serde(default)]
    pub retrap: bool,
    pub line: usize,
}

impl Step {
    /// The step's moves in the order it uses them.
    pub fn moves(&self) -> impl Iterator<Item = &MoveRef> {
        std::iter::once(&self.action).chain(&self.alternate)
    }
}

/// Moves that hold the target for a few turns (what `retrap` is for), by name.
pub fn is_trapping_move(name: &str) -> bool {
    let key: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    matches!(key.as_str(), "wrap" | "bind" | "firespin" | "clamp" | "whirlpool" | "sandtomb" | "magmastorm")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Repeat {
    /// `Move`: once (or, as the section's last step, until the enemy mon is KO'd).
    Once,
    /// `Move xN`.
    Times(u32),
    /// `Move until <cond>`; skipped if the condition already holds.
    Until(Expr),
    /// `Move until KO`.
    UntilKo,
    /// `Move to +N` / `Move to atk +N` / `Move to foe.acc -N`: until my (the enemy's) stage of that
    /// stat gets there (see [`stage_reached`]). The stat is `None` until validation infers it from
    /// the move: the one it raises for mine, the one it lowers for the enemy's.
    ToStage(Who, Option<Stat>, i8),
}

/// Whether a stat at stage `now` has got to `goal`: that low or lower for a goal below 0, that
/// high or higher otherwise.
pub fn stage_reached(now: i8, goal: i8) -> bool {
    if goal < 0 { now <= goal } else { now >= goal }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MoveRef {
    pub name: String,
    /// Filled in by validation.
    pub id: u16,
    /// `Mimic(Leer)`: the enemy's move to copy, picked in Generation 1's Mimic menu (steps,
    /// interrupts and the fallback only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<Box<MoveRef>>,
}

impl MoveRef {
    pub fn new(name: &str) -> MoveRef {
        MoveRef { name: name.trim().to_string(), id: 0, copies: None }
    }

    /// A move to use: `Move`, or `Mimic(Move)` naming the move to copy.
    pub fn action(text: &str) -> MoveRef {
        let text = text.trim();
        if let Some((name, rest)) = text.split_once('(')
            && let Some(inner) = rest.strip_suffix(')')
            && !name.trim().is_empty()
        {
            return MoveRef { copies: Some(Box::new(MoveRef::new(inner.trim().trim_matches('"')))), ..MoveRef::new(name) };
        }
        MoveRef::new(text)
    }

    /// The move to copy, if this is `Mimic(Move)`.
    pub fn copy_id(&self) -> Option<u16> {
        self.copies.as_ref().map(|c| c.id)
    }
}

/// The id `best` resolves to: not a move, but "the move [`crate::best`] picks this turn".
pub const BEST: u16 = u16::MAX;

/// Whether a move name is `best` (the move picked each turn from the battle as it stands).
pub fn is_best(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case("best")
}

/// Mimic's move id, the same in every generation.
pub const MIMIC: u16 = 102;

/// Whether a move is Mimic, by name.
pub fn is_mimic(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case("mimic")
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Who {
    Me,
    Foe,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Atk,
    Def,
    Spe,
    Spa,
    Spd,
    Acc,
    Eva,
}

impl Stat {
    pub const ALL: [Stat; 7] = [Stat::Atk, Stat::Def, Stat::Spe, Stat::Spa, Stat::Spd, Stat::Acc, Stat::Eva];

    pub fn parse(s: &str) -> Option<Stat> {
        Some(match s {
            "atk" | "attack" => Stat::Atk,
            "def" | "defense" => Stat::Def,
            "spe" | "speed" => Stat::Spe,
            "spa" | "spatk" | "sp_atk" | "special_attack" => Stat::Spa,
            "spd" | "spdef" | "sp_def" | "special_defense" => Stat::Spd,
            "acc" | "accuracy" => Stat::Acc,
            "eva" | "evasion" => Stat::Eva,
            _ => return None,
        })
    }

    /// Index in the game's stat-level array.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        ["atk", "def", "spe", "spa", "spd", "acc", "eva"][self as usize]
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StatusKind {
    #[default]
    None,
    Par,
    Slp,
    Psn,
    Brn,
    Frz,
    /// Any of the five above: what Rest, Heal Bell and the like cure. Only ever compared against,
    /// never a mon's actual status.
    Any,
}

impl StatusKind {
    pub fn parse(s: &str) -> Option<StatusKind> {
        Some(match s {
            "none" | "healthy" | "ok" => StatusKind::None,
            "par" | "paralyzed" | "paralysis" => StatusKind::Par,
            "slp" | "asleep" | "sleep" => StatusKind::Slp,
            "psn" | "poisoned" | "poison" | "tox" | "toxic" => StatusKind::Psn,
            "brn" | "burned" | "burn" => StatusKind::Brn,
            "frz" | "frozen" | "freeze" => StatusKind::Frz,
            "any" | "statused" => StatusKind::Any,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            StatusKind::None => "none",
            StatusKind::Par => "par",
            StatusKind::Slp => "slp",
            StatusKind::Psn => "psn",
            StatusKind::Brn => "brn",
            StatusKind::Frz => "frz",
            StatusKind::Any => "any",
        }
    }

    /// Whether a mon whose status is `actual` has this one.
    pub fn matches(self, actual: StatusKind) -> bool {
        match self {
            StatusKind::Any => actual != StatusKind::None,
            s => s == actual,
        }
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeatherKind {
    #[default]
    None,
    Rain,
    Sun,
    Sand,
    /// Generation 3 on.
    Hail,
    /// Generation 4 (Platinum's fog; Weather Ball doubles in it, Solar Beam halves).
    Fog,
}

impl WeatherKind {
    pub fn parse(s: &str) -> Option<WeatherKind> {
        Some(match s {
            "none" | "clear" => WeatherKind::None,
            "rain" => WeatherKind::Rain,
            "sun" => WeatherKind::Sun,
            "sand" | "sandstorm" => WeatherKind::Sand,
            "hail" => WeatherKind::Hail,
            "fog" => WeatherKind::Fog,
            _ => return None,
        })
    }
}

/// Screens and volatile conditions that read as true/false.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Flag {
    Reflect,
    LightScreen,
    Safeguard,
    Spikes,
    Confused,
    Attracted,
    Cursed,
    Encored,
    Disabled,
    Seeded,
    Substitute,
    Toxic,
    Nightmare,
    PerishSong,
    Identified,
    Recharging,
    FocusEnergy,
    Mist,
    Protected,
    Flinched,
    Trapped,
    // Generation 4 on.
    StealthRock,
    ToxicSpikes,
    Tailwind,
    LuckyChant,
    Gravity,
    TrickRoom,
    HealBlock,
    Embargo,
    MagnetRise,
    AquaRing,
    Ingrain,
    Taunted,
    /// Held by the other side's Wrap, Bind, Fire Spin, Clamp, Whirlpool, Sand Tomb or Magma
    /// Storm (not Mean Look or Block).
    Bound,
    /// On the first turn of a two-turn move, which it lets loose next turn: Solar Beam, Razor
    /// Wind, Skull Bash, Sky Attack, and Fly, Dig, Dive, Bounce and Shadow Force (which also hide
    /// it, see `SemiInvulnerable`). The turn to Protect against the hit.
    Charging,
    /// Up in the air, underground or underwater (Fly, Bounce, Dig, Dive) or vanished (Shadow
    /// Force): most moves miss it until it comes back down next turn.
    SemiInvulnerable,
}

impl Flag {
    pub fn parse(s: &str) -> Option<Flag> {
        Some(match s {
            "reflect" => Flag::Reflect,
            "light_screen" | "lightscreen" => Flag::LightScreen,
            "safeguard" => Flag::Safeguard,
            "spikes" => Flag::Spikes,
            "confused" => Flag::Confused,
            "attracted" | "infatuated" | "in_love" => Flag::Attracted,
            "cursed" => Flag::Cursed,
            "encored" => Flag::Encored,
            "disabled" => Flag::Disabled,
            "seeded" | "leech_seed" => Flag::Seeded,
            "substitute" => Flag::Substitute,
            "toxic" | "badly_poisoned" => Flag::Toxic,
            "nightmare" => Flag::Nightmare,
            "perish_song" | "perish" => Flag::PerishSong,
            "identified" | "foresight" => Flag::Identified,
            "recharging" | "recharge" => Flag::Recharging,
            "focus_energy" => Flag::FocusEnergy,
            "mist" => Flag::Mist,
            "protected" | "protect" => Flag::Protected,
            "flinched" => Flag::Flinched,
            "trapped" | "cant_run" => Flag::Trapped,
            "stealth_rock" => Flag::StealthRock,
            "toxic_spikes" => Flag::ToxicSpikes,
            "tailwind" => Flag::Tailwind,
            "lucky_chant" => Flag::LuckyChant,
            "gravity" => Flag::Gravity,
            "trick_room" => Flag::TrickRoom,
            "heal_block" | "heal_blocked" => Flag::HealBlock,
            "embargo" | "embargoed" => Flag::Embargo,
            "magnet_rise" => Flag::MagnetRise,
            "aqua_ring" => Flag::AquaRing,
            "ingrain" | "ingrained" => Flag::Ingrain,
            "taunted" | "taunt" => Flag::Taunted,
            "bound" | "wrapped" => Flag::Bound,
            "charging" | "charging_up" | "charge_turn" => Flag::Charging,
            "semi_invulnerable" | "invulnerable" | "semiinvulnerable" => Flag::SemiInvulnerable,
            _ => return None,
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CmpOp {
    pub fn apply(self, a: i64, b: i64) -> bool {
        match self {
            CmpOp::Eq => a == b,
            CmpOp::Ne => a != b,
            CmpOp::Lt => a < b,
            CmpOp::Le => a <= b,
            CmpOp::Gt => a > b,
            CmpOp::Ge => a >= b,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            CmpOp::Eq => "==",
            CmpOp::Ne => "!=",
            CmpOp::Lt => "<",
            CmpOp::Le => "<=",
            CmpOp::Gt => ">",
            CmpOp::Ge => ">=",
        }
    }
}

/// A number-valued quantity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Quantity {
    Literal(i64),
    Hp(Who),
    HpPercent(Who),
    MaxHp(Who),
    Stage(Who, Stat),
    Pp(MoveRef),
    /// `foe.pp(Move)`: PP the enemy mon has left in that move (Generation 2 on; Generation 1
    /// never uses up the enemy's PP).
    FoePp(MoveRef),
    /// Turns the weather has left, counting the turn being chosen: at 1 it ends after this turn.
    /// 0 with no weather; 255 for weather that never runs out (Drought, Drizzle, ...).
    WeatherTurns,
    Turn,
    TurnsHere,
    Level(Who),
    /// Enemy mons left standing (including the one out).
    FoesLeft,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Or(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp(Quantity, CmpOp, Quantity),
    StatusIs(Who, StatusKind),
    WeatherIs(WeatherKind),
    Flag(Who, Flag),
    /// `foe.last_move == Move`
    LastMoveIs(Who, MoveRef),
    /// `foe.used(Move)`: used since this enemy mon came in.
    Used(Who, MoveRef),
    /// `in_ko_range(Move[, crit])` / `in_ko_range(any[, crit])`: the enemy's move can KO me now.
    InKoRange { mv: Option<MoveRef>, crit: bool },
    /// `can_ko(Move[, crit][, 50%])` / `always_kos(Move[, crit])`: my move can KO, with at least
    /// `chance` percent (0: any chance at all; 100: always, = `always_kos`).
    CanKo { mv: MoveRef, crit: bool, chance: u8 },
    /// `outspeeds` / `foe.outspeeds`: that side moves first when both use moves of the same
    /// priority, by the game's own turn-order rule (Quick Claw's random chance aside). A speed
    /// tie, which the game settles at random, counts for neither.
    Outspeeds(Who),
    /// `foe.is(Pidgeot)` / `foe.is(#3)`: the enemy mon out now is that one.
    FoeIs(Target),
    /// `alive(Pidgeot)` / `alive(#3)`: that enemy mon still has HP left, out or in the party (for
    /// a species the trainer has twice, either one). `fainted(Pidgeot)` is `not alive(Pidgeot)`.
    FoeAlive(Target),
    /// `foe.just_in`: the enemy mon out has just come in (sent out, or dragged out by Roar or
    /// Whirlwind): this is the first move I choose against it.
    FoeJustIn,
    /// `knows(Leer)`: one of my moves right now is that one, a move Mimic copied included.
    Knows(MoveRef),
    /// `mimicked(Leer)`: my Mimic has copied that move (it holds Mimic's slot for the rest of the
    /// battle, or until my Pokémon leaves the field). `mimicked` alone: it has copied a move.
    Mimicked(Option<MoveRef>),
    Const(bool),
}

impl Expr {
    /// Visit every enemy mon named in the condition (for validation).
    pub fn foes(&self, f: &mut dyn FnMut(&Target)) {
        match self {
            Expr::Or(a, b) | Expr::And(a, b) => {
                a.foes(f);
                b.foes(f);
            }
            Expr::Not(a) => a.foes(f),
            Expr::FoeIs(t) | Expr::FoeAlive(t) => f(t),
            _ => {}
        }
    }

    /// Visit every move reference (for validation).
    pub fn moves_mut(&mut self, f: &mut dyn FnMut(&mut MoveRef, MoveUse)) {
        match self {
            Expr::Or(a, b) | Expr::And(a, b) => {
                a.moves_mut(f);
                b.moves_mut(f);
            }
            Expr::Not(a) => a.moves_mut(f),
            Expr::Cmp(a, _, b) => {
                for q in [a, b] {
                    match q {
                        Quantity::Pp(m) => f(m, MoveUse::Mine),
                        Quantity::FoePp(m) => f(m, MoveUse::FoePp),
                        _ => {}
                    }
                }
            }
            Expr::LastMoveIs(who, m) | Expr::Used(who, m) => {
                f(m, if *who == Who::Me { MoveUse::Mine } else { MoveUse::FoeAny })
            }
            Expr::InKoRange { mv: Some(m), .. } => f(m, MoveUse::FoeDamage),
            Expr::Knows(m) => f(m, MoveUse::Mine),
            Expr::Mimicked(Some(m)) => f(m, MoveUse::Mimicked),
            Expr::CanKo { mv, .. } => f(mv, MoveUse::MineDamage),
            _ => {}
        }
    }
}

/// How a move named in a condition is used, which decides what validation checks.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MoveUse {
    /// One of my moves.
    Mine,
    /// One of my moves whose damage the calculator must predict.
    MineDamage,
    /// Any move the enemy might use.
    FoeAny,
    /// An enemy move whose PP is read.
    FoePp,
    /// An enemy move whose damage the calculator must predict.
    FoeDamage,
    /// A move my Mimic copies: one some enemy in the battle knows.
    Mimicked,
}
