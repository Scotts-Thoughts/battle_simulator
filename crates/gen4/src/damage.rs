//! The Generation 4 damage formula, step by step as Platinum computes it (HeartGold/SoulSilver's
//! copy has the same arithmetic): `BattleSystem_CalcMoveDamage` (battle_lib.c), the steps
//! `BattleScript_CalcMoveDamage` adds (critical hit, Life Orb, Metronome), the random roll
//! (`BattleSystem_CalcDamageVariance`, 85-100%), and only then STAB and the type chart
//! (`BattleSystem_ApplyTypeChart`, row by row with `BattleSystem_Divide`). Every truncation is the
//! game's; damage is kept positive here (the game negates it after the roll, and its divisions
//! truncate toward zero either way).

use crate::rom::{CLASS_PHYSICAL, CLASS_SPECIAL, RomData, STAT_STAGE_RATIOS};
use crate::state::{BattleMon, Snapshot};

/// Type ids.
pub mod types {
    pub const NORMAL: u8 = 0;
    pub const FIGHTING: u8 = 1;
    pub const FLYING: u8 = 2;
    pub const POISON: u8 = 3;
    pub const GROUND: u8 = 4;
    pub const ROCK: u8 = 5;
    pub const BUG: u8 = 6;
    pub const GHOST: u8 = 7;
    pub const STEEL: u8 = 8;
    pub const MYSTERY: u8 = 9;
    pub const FIRE: u8 = 10;
    pub const WATER: u8 = 11;
    pub const GRASS: u8 = 12;
    pub const ELECTRIC: u8 = 13;
    pub const PSYCHIC: u8 = 14;
    pub const ICE: u8 = 15;
    pub const DRAGON: u8 = 16;
    pub const DARK: u8 = 17;
}
use types::*;

/// The battle bits the formula reads (`condition.h`).
pub mod bits {
    pub const STATUS_SLEEP: u32 = 0x7;
    pub const STATUS_POISON: u32 = 1 << 3;
    pub const STATUS_BURN: u32 = 1 << 4;
    pub const STATUS_PARALYSIS: u32 = 1 << 6;
    pub const STATUS_TOXIC: u32 = 1 << 7;
    pub const VOL_MOVE_LOCKED: u32 = 1 << 12;
    pub const VOL_TRANSFORM: u32 = 1 << 21;
    pub const VOL_SUBSTITUTE: u32 = 1 << 24;
    pub const VOL_FORESIGHT: u32 = 1 << 29;
    pub const VOL_DEFENSE_CURL: u32 = 1 << 30;
    pub const ME_FLY: u32 = 1 << 6;
    pub const ME_DIG: u32 = 1 << 7;
    pub const ME_MINIMIZE: u32 = 1 << 8;
    pub const ME_CHARGE: u32 = 1 << 9;
    pub const ME_INGRAIN: u32 = 1 << 10;
    pub const ME_MUD_SPORT: u32 = 1 << 16;
    pub const ME_WATER_SPORT: u32 = 1 << 17;
    pub const ME_DIVE: u32 = 1 << 18;
    pub const ME_ABILITY_SUPPRESSED: u32 = 1 << 21;
    pub const ME_MIRACLE_EYE: u32 = 1 << 22;
    pub const ME_SHADOW_FORCE: u32 = 1 << 29;
    pub const SIDE_REFLECT: u32 = 1 << 0;
    pub const SIDE_LIGHT_SCREEN: u32 = 1 << 1;
    pub const SIDE_LUCKY_CHANT: u32 = 0x7 << 12;
    pub const FIELD_RAIN: u32 = 0x3;
    pub const FIELD_SANDSTORM: u32 = 0xC;
    pub const FIELD_SUNNY: u32 = 0x30;
    pub const FIELD_HAIL: u32 = 0xC0;
    pub const FIELD_FOG: u32 = 1 << 15;
    pub const FIELD_GRAVITY: u32 = 0x7 << 12;
    pub const FIELD_WEATHER: u32 = FIELD_RAIN | FIELD_SANDSTORM | FIELD_SUNNY | FIELD_HAIL | FIELD_FOG;
    pub const FIELD_SOLAR_DOWN: u32 = FIELD_RAIN | FIELD_SANDSTORM | FIELD_HAIL | FIELD_FOG;
    pub const FIELD_TRICK_ROOM: u32 = 0x7 << 16;
    pub const SIDE_TAILWIND: u32 = 0x3 << 8;
    /// `MON_CONDITION_ANY`.
    pub const STATUS_ANY: u32 = 0xFF;
}
use bits::*;

/// Type chart multipliers (tenths) and the marker row Foresight stops at.
const MUL_IMMUNE: u8 = 0;
const MUL_NOT_VERY: u8 = 5;
const MUL_SUPER: u8 = 20;
const CHART_FORESIGHT: u8 = 0xFE;

/// What a move's script sets before `CalcDamage` (`movePower`, `moveType`, `powerMul`); 0 power or
/// type means the move's own.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub power: u16,
    pub kind: u8,
    /// In tenths (10: unchanged).
    pub power_mul: u16,
}

impl Context {
    pub const PLAIN: Context = Context { power: 0, kind: 0, power_mul: 10 };
}

/// The damage one use of a move can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prediction {
    pub min: i32,
    pub max: i32,
    pub hits: (u8, u8),
    pub ohko: bool,
    /// Every damage one hit can do, equally likely (each hit rolls anew; a random power counts
    /// each of its values alike). Empty when not known value by value (a damage range like Psywave's).
    pub rolls: Vec<i32>,
}

impl Prediction {
    pub const NONE: Prediction = Prediction { min: 0, max: 0, hits: (1, 1), ohko: false, rolls: Vec::new() };
}

/// How a move does its damage.
enum Plan {
    /// No damage (status move, a move that fails as things stand).
    Nothing,
    Ohko,
    /// Fixed damage, from `lo` to `hi`.
    Fixed(i32, i32),
    /// The formula with any of these contexts, then the roll (or none: Spit Up).
    Formula { contexts: Vec<Context>, hits: (u8, u8), roll: bool },
}

/// `BattleSystem_CompareBattlerSpeed` for two moves of the same priority: `Greater` when the
/// player's battler goes first, `Less` the enemy's, `Equal` a tie the game settles at random.
/// Quick Claw's random chance counts as not happening.
pub fn speed_order(rom: &RomData, st: &Snapshot) -> std::cmp::Ordering {
    let a = Attack::new(rom, st, 0);
    let (s1, custap1, lag1) = a.turn_speed(0);
    let (s2, custap2, lag2) = a.turn_speed(1);
    let (stall1, stall2) = (a.has(0, "STALL"), a.has(1, "STALL"));
    // A side that goes first (or last) whatever its speed; when both do, the slower (faster) one.
    let flag = |f1: bool, f2: bool| (f1 || f2).then(|| f1.cmp(&f2));
    if let Some(o) = flag(custap1, custap2) {
        return if custap1 && custap2 { s1.cmp(&s2) } else { o };
    }
    if let Some(o) = flag(lag1, lag2).or_else(|| flag(stall1, stall2)) {
        return if o.is_eq() { s2.cmp(&s1) } else { o.reverse() };
    }
    if st.field & FIELD_TRICK_ROOM != 0 { s2.cmp(&s1) } else { s1.cmp(&s2) }
}

/// `BattleSystem_Divide`: truncate toward zero, but never turn a nonzero value into 0.
pub fn divide(n: i32, d: i32) -> i32 {
    if n == 0 {
        return 0;
    }
    let q = n / d;
    if q == 0 { n.signum() } else { q }
}

/// One attack: `attacker` (0 the player, 1 the enemy) on the other side.
pub struct Attack<'a> {
    rom: &'a RomData,
    st: &'a Snapshot,
    a: usize,
    d: usize,
}

impl<'a> Attack<'a> {
    pub fn new(rom: &'a RomData, st: &'a Snapshot, attacker: usize) -> Attack<'a> {
        Attack { rom, st, a: attacker, d: 1 - attacker }
    }

    fn att(&self) -> &BattleMon {
        &self.st.mons[self.a]
    }

    fn def(&self) -> &BattleMon {
        &self.st.mons[self.d]
    }

    /// `Battler_Ability`: none while Gastro Acid holds.
    fn ability(&self, b: usize) -> u8 {
        let m = &self.st.mons[b];
        if m.effects_mask & ME_ABILITY_SUPPRESSED != 0 { 0 } else { m.ability }
    }

    fn has(&self, b: usize, ability: &str) -> bool {
        self.ability(b) == self.rom.known.ability(ability)
    }

    /// `Battler_IgnorableAbility`: the defender has it and the attacker lacks Mold Breaker.
    fn def_has(&self, ability: &str) -> bool {
        !self.has(self.a, "MOLD BREAKER") && self.has(self.d, ability)
    }

    /// `Battler_HeldItem`: nothing under Klutz or Embargo.
    fn item(&self, b: usize) -> u16 {
        let m = &self.st.mons[b];
        if self.has(b, "KLUTZ") || (m.effects_word(1) >> 19) & 7 != 0 { 0 } else { m.item }
    }

    /// (hold effect, its parameter).
    fn hold(&self, b: usize) -> (u8, u8) {
        let item = self.item(b);
        if item == 0 { (0, 0) } else { self.rom.hold_effect(item) }
    }

    fn holds(&self, b: usize, item: &str) -> bool {
        let (he, _) = self.hold(b);
        he != 0 && he == self.rom.known.hold(item)
    }

    fn is_species(&self, b: usize, name: &str) -> bool {
        self.st.mons[b].species == self.rom.known.species(name)
    }

    /// `NO_CLOUD_NINE`.
    fn no_cloud_nine(&self) -> bool {
        (0..2).all(|b| !self.has(b, "CLOUD NINE") && !self.has(b, "AIR LOCK"))
    }

    fn move_data(&self, move_id: u16) -> Option<&crate::rom::MoveData> {
        self.rom.moves.get(move_id as usize)
    }

    /// The move's type as the script sees it (Normalize, then the context, then the data).
    fn move_type(&self, move_id: u16, ctx: Context) -> u8 {
        if self.has(self.a, "NORMALIZE") {
            NORMAL
        } else if ctx.kind != 0 {
            ctx.kind & 0x3F
        } else {
            self.move_data(move_id).map(|m| m.kind).unwrap_or(NORMAL)
        }
    }

    /// `BattleSystem_CalcMoveDamage` (ending with its +2).
    pub fn base(&self, move_id: u16, ctx: Context, crit_mul: i32) -> i32 {
        let Some(mv) = self.move_data(move_id) else { return 0 };
        let rom = self.rom;
        let (att, def) = (self.att(), self.def());
        let (a, d) = (self.a, self.d);
        let mut attack = att.stats[0] as u32;
        let mut defense = def.stats[1] as u32;
        let mut sp_attack = att.stats[3] as u32;
        let mut sp_defense = def.stats[4] as u32;
        let mut attack_stage = att.stat_stages[1] as i32 - 6;
        let mut defense_stage = def.stat_stages[2] as i32 - 6;
        let mut sp_attack_stage = att.stat_stages[4] as i32 - 6;
        let mut sp_defense_stage = def.stat_stages[5] as i32 - 6;
        let level = att.level as u32;
        let (ahe, ahp) = self.hold(a);
        let (dhe, _) = self.hold(d);
        let k = &rom.known;
        let frontier = self.st.battle_type & (1 << 7) != 0;

        let mut power = if ctx.power == 0 { mv.power as u32 } else { ctx.power as u32 };
        let kind = self.move_type(move_id, ctx);
        power = power * ctx.power_mul.max(10) as u32 / 10;
        if att.effects_mask & ME_CHARGE != 0 && kind == ELECTRIC {
            power *= 2;
        }
        if self.has(a, "TECHNICIAN") && move_id != k.struggle && power <= 60 {
            power = power * 15 / 10;
        }
        let class = mv.class;
        if self.has(a, "HUGE POWER") || self.has(a, "PURE POWER") {
            attack *= 2;
        }
        if self.has(a, "SLOW START") && self.st.total_turns.wrapping_sub(att.effects_word(4)) < 5 {
            attack /= 2;
        }
        let boosts: Vec<(u8, u8)> = if rom.type_boosts.is_empty() { type_boosts_by_name(rom) } else { rom.type_boosts.clone() };
        if ahe != 0
            && let Some(_) = boosts.iter().find(|&&(he, t)| he == ahe && t == kind)
        {
            power = power * (100 + ahp as u32) / 100;
        }
        let he = |n: &str| k.hold(n);
        if ahe == he("CHOICE BAND") {
            attack = attack * 150 / 100;
        }
        if ahe == he("CHOICE SPECS") {
            sp_attack = sp_attack * 150 / 100;
        }
        let lati = |b: usize| self.is_species(b, "LATIOS") || self.is_species(b, "LATIAS");
        if ahe == he("SOUL DEW") && !frontier && lati(a) {
            sp_attack = sp_attack * 150 / 100;
        }
        if dhe == he("SOUL DEW") && !frontier && lati(d) {
            sp_defense = sp_defense * 150 / 100;
        }
        if ahe == he("DEEPSEATOOTH") && self.is_species(a, "CLAMPERL") {
            sp_attack *= 2;
        }
        if dhe == he("DEEPSEASCALE") && self.is_species(d, "CLAMPERL") {
            sp_defense *= 2;
        }
        if ahe == he("LIGHT BALL") && self.is_species(a, "PIKACHU") {
            power *= 2;
        }
        if dhe == he("METAL POWDER") && self.is_species(d, "DITTO") {
            defense *= 2;
        }
        if ahe == he("THICK CLUB") && (self.is_species(a, "CUBONE") || self.is_species(a, "MAROWAK")) {
            attack *= 2;
        }
        if ahe == he("ADAMANT ORB") && (kind == DRAGON || kind == STEEL) && self.is_species(a, "DIALGA") {
            power = power * (100 + ahp as u32) / 100;
        }
        if ahe == he("LUSTROUS ORB") && (kind == DRAGON || kind == WATER) && self.is_species(a, "PALKIA") {
            power = power * (100 + ahp as u32) / 100;
        }
        if ahe == he("GRISEOUS ORB") && (kind == DRAGON || kind == GHOST) && att.status_volatile & VOL_TRANSFORM == 0 && self.is_species(a, "GIRATINA") {
            power = power * (100 + ahp as u32) / 100;
        }
        if ahe == he("MUSCLE BAND") && class == CLASS_PHYSICAL {
            power = power * (100 + ahp as u32) / 100;
        }
        if ahe == he("WISE GLASSES") && class == CLASS_SPECIAL {
            power = power * (100 + ahp as u32) / 100;
        }
        if self.def_has("THICK FAT") && (kind == FIRE || kind == ICE) {
            power /= 2;
        }
        if self.has(a, "HUSTLE") {
            attack = attack * 150 / 100;
        }
        if self.has(a, "GUTS") && att.status != 0 {
            attack = attack * 150 / 100;
        }
        if self.def_has("MARVEL SCALE") && def.status != 0 {
            defense = defense * 150 / 100;
        }
        // Plus and Minus need a partner: singles have none.
        let sport = |bit: u32| self.st.mons.iter().any(|m| m.effects_mask & bit != 0);
        if kind == ELECTRIC && sport(ME_MUD_SPORT) {
            power /= 2;
        }
        if kind == FIRE && sport(ME_WATER_SPORT) {
            power /= 2;
        }
        let pinch = att.hp <= (att.max_hp / 3) as i32;
        for (ab, t) in [("OVERGROW", GRASS), ("BLAZE", FIRE), ("TORRENT", WATER), ("SWARM", BUG)] {
            if kind == t && self.has(a, ab) && pinch {
                power = power * 150 / 100;
            }
        }
        if kind == FIRE && self.def_has("HEATPROOF") {
            power /= 2;
        }
        if kind == FIRE && self.def_has("DRY SKIN") {
            power = power * 125 / 100;
        }
        let clamp6 = |s: i32| s.clamp(-6, 6);
        if self.has(a, "SIMPLE") {
            attack_stage = clamp6(attack_stage * 2);
            sp_attack_stage = clamp6(sp_attack_stage * 2);
        }
        if self.def_has("SIMPLE") {
            defense_stage = clamp6(defense_stage * 2);
            sp_defense_stage = clamp6(sp_defense_stage * 2);
        }
        if self.def_has("UNAWARE") {
            attack_stage = 0;
            sp_attack_stage = 0;
        }
        if self.has(a, "UNAWARE") {
            defense_stage = 0;
            sp_defense_stage = 0;
        }
        let (attack_stage, defense_stage, sp_attack_stage, sp_defense_stage) =
            ((attack_stage + 6) as usize, (defense_stage + 6) as usize, (sp_attack_stage + 6) as usize, (sp_defense_stage + 6) as usize);
        // Rivalry: genders 2 is genderless.
        if self.has(a, "RIVALRY") && att.gender != 2 && def.gender != 2 {
            power = if att.gender == def.gender { power * 125 / 100 } else { power * 75 / 100 };
        }
        if self.has(a, "IRON FIST") && rom.punching_moves.contains(&move_id) {
            power = power * 12 / 10;
        }
        let field = self.st.field;
        if self.no_cloud_nine() {
            if field & FIELD_SUNNY != 0 && self.has(a, "SOLAR POWER") {
                sp_attack = sp_attack * 15 / 10;
            }
            if field & FIELD_SANDSTORM != 0 && (def.types[0] == ROCK || def.types[1] == ROCK) {
                sp_defense = sp_defense * 15 / 10;
            }
            if field & FIELD_SUNNY != 0 && self.has(a, "FLOWER GIFT") {
                attack = attack * 15 / 10;
            }
            if field & FIELD_SUNNY != 0 && !self.has(a, "MOLD BREAKER") && self.has(d, "FLOWER GIFT") {
                sp_defense = sp_defense * 15 / 10;
            }
        }
        if mv.effect == rom.effects.halve_defense {
            defense /= 2;
        }
        // The stats and power are 16-bit in the game.
        let (attack, defense, sp_attack, sp_defense, power) =
            (attack & 0xFFFF, defense & 0xFFFF, sp_attack & 0xFFFF, sp_defense & 0xFFFF, power & 0xFFFF);
        let ratios = if rom.stat_stage_ratios.len() == 13 { rom.stat_stage_ratios.clone() } else { STAT_STAGE_RATIOS.to_vec() };
        let staged = |stat: u32, stage: usize| -> i32 { (stat as i32 * ratios[stage].0 as i32) / ratios[stage].1 as i32 };
        let crit = crit_mul > 1;
        let side = self.st.sides[d];
        let screens = !crit && mv.effect != rom.effects.remove_screens;
        let mut damage: i32;
        if class == CLASS_PHYSICAL {
            damage = if crit && attack_stage <= 6 { attack as i32 } else { staged(attack, attack_stage) };
            damage *= power as i32;
            damage *= (level * 2 / 5 + 2) as i32;
            let divisor = if crit && defense_stage >= 6 { defense as i32 } else { staged(defense, defense_stage) };
            damage /= divisor.max(1);
            damage /= 50;
            if att.status & STATUS_BURN != 0 && !self.has(a, "GUTS") {
                damage /= 2;
            }
            if side & SIDE_REFLECT != 0 && screens {
                damage /= 2;
            }
        } else if class == CLASS_SPECIAL {
            damage = if crit && sp_attack_stage <= 6 { sp_attack as i32 } else { staged(sp_attack, sp_attack_stage) };
            damage *= power as i32;
            damage *= (level * 2 / 5 + 2) as i32;
            let divisor = if crit && sp_defense_stage >= 6 { sp_defense as i32 } else { staged(sp_defense, sp_defense_stage) };
            damage /= divisor.max(1);
            damage /= 50;
            if side & SIDE_LIGHT_SCREEN != 0 && screens {
                damage /= 2;
            }
        } else {
            damage = 0;
        }
        if self.no_cloud_nine() {
            if field & FIELD_RAIN != 0 {
                match kind {
                    FIRE => damage /= 2,
                    WATER => damage = damage * 15 / 10,
                    _ => {}
                }
            }
            if field & FIELD_SOLAR_DOWN != 0 && move_id == k.solar_beam {
                damage /= 2;
            }
            if field & FIELD_SUNNY != 0 {
                match kind {
                    FIRE => damage = damage * 15 / 10,
                    WATER => damage /= 2,
                    _ => {}
                }
            }
        }
        if att.effects_word(0) & (1 << 31) != 0 && kind == FIRE {
            damage = damage * 15 / 10;
        }
        damage + 2
    }

    /// `BattleScript_CalcMoveDamage`: the formula, then the critical hit, Life Orb and the
    /// Metronome item (Me First, which needs the turn order, is left out).
    pub fn pre_roll(&self, move_id: u16, ctx: Context, crit_mul: i32) -> i32 {
        let mut d = self.base(move_id, ctx, crit_mul) * crit_mul;
        let (he, param) = self.hold(self.a);
        if he != 0 && he == self.rom.known.hold("LIFE ORB") {
            d = d * (100 + param as i32) / 100;
        }
        if he != 0 && he == self.rom.known.hold("METRONOME") {
            let n = (self.att().effects_word(1) >> 23) & 0xF;
            d = d * (10 + n as i32) / 10;
        }
        d
    }

    /// The 16 values `BattleSystem_CalcDamageVariance` can make of `pre`, lowest first.
    pub fn rolls(pre: i32) -> [i32; 16] {
        std::array::from_fn(|i| {
            if pre == 0 {
                return 0;
            }
            let v = pre * (85 + i as i32) / 100;
            if v == 0 { 1 } else { v }
        })
    }

    /// `BattleSystem_ApplyTypeChart` on rolled damage: `None` when the move does nothing (an
    /// immunity, Levitate, Magnet Rise, Wonder Guard).
    pub fn chart(&self, move_id: u16, ctx: Context, mut d: i32) -> Option<i32> {
        let rom = self.rom;
        if move_id == rom.known.struggle {
            return Some(d);
        }
        let (att, def) = (self.att(), self.def());
        let kind = self.move_type(move_id, ctx);
        let power = self.move_data(move_id).map(|m| m.power).unwrap_or(0);
        if att.types.contains(&kind) {
            d = if self.has(self.a, "ADAPTABILITY") { d * 2 } else { d * 15 / 10 };
        }
        let (dhe, _) = self.hold(self.d);
        let iron_ball = dhe != 0 && dhe == rom.known.hold("IRON BALL");
        if kind == GROUND && !iron_ball {
            if self.def_has("LEVITATE") {
                return None;
            }
            if (def.effects_word(1) >> 13) & 7 != 0 && def.effects_mask & ME_INGRAIN == 0 {
                return None;
            }
        }
        let (mut se, mut nve, mut immune) = (false, false, false);
        let identified = def.status_volatile & VOL_FORESIGHT != 0 || self.has(self.a, "SCRAPPY");
        let roosting = self.st.roosting[self.d];
        for r in &rom.matchups {
            if r.attacker == CHART_FORESIGHT {
                if identified {
                    break;
                }
                continue;
            }
            if r.attacker != kind {
                continue;
            }
            // `BasicTypeMulApplies`.
            let applies = !((iron_ball || def.effects_mask & ME_INGRAIN != 0) && r.defender == FLYING && r.tenths == MUL_IMMUNE)
                && !(roosting && r.defender == FLYING)
                && !(self.st.field & FIELD_GRAVITY != 0 && r.defender == FLYING && r.tenths == MUL_IMMUNE)
                && !(def.effects_mask & ME_MIRACLE_EYE != 0 && r.defender == DARK && r.tenths == MUL_IMMUNE);
            let hits_type1 = r.defender == def.types[0];
            let hits_type2 = r.defender == def.types[1] && def.types[0] != def.types[1];
            for hit in [hits_type1, hits_type2] {
                if !(hit && applies) {
                    continue;
                }
                if d != 0 {
                    d = divide(d * r.tenths as i32, 10);
                }
                match r.tenths {
                    MUL_IMMUNE => {
                        immune = true;
                        se = false;
                        nve = false;
                    }
                    MUL_NOT_VERY if power != 0 => {
                        if se {
                            se = false;
                        } else {
                            nve = true;
                        }
                    }
                    MUL_SUPER if power != 0 => {
                        if nve {
                            nve = false;
                        } else {
                            se = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        if immune {
            return None;
        }
        if self.def_has("WONDER GUARD") && power != 0 && !se {
            return None;
        }
        if se && power != 0 {
            if self.def_has("FILTER") || self.def_has("SOLID ROCK") {
                d = divide(d * 3, 4);
            }
            let (ahe, ahp) = self.hold(self.a);
            if ahe != 0 && ahe == rom.known.hold("EXPERT BELT") {
                d = d * (100 + ahp as i32) / 100;
            }
        }
        if nve && power != 0 && self.has(self.a, "TINTED LENS") {
            d *= 2;
        }
        Some(d)
    }

    /// The 16 final damages of one context (before resist berries), or `None` if the move does
    /// nothing.
    pub fn finals(&self, move_id: u16, ctx: Context, crit_mul: i32) -> Option<[i32; 16]> {
        let pre = self.pre_roll(move_id, ctx, crit_mul);
        let r = Self::rolls(pre);
        let mut out = [0; 16];
        for (o, v) in out.iter_mut().zip(r) {
            *o = self.chart(move_id, ctx, v)?;
        }
        Some(out)
    }

    /// Why the calculator does not predict a move, if it does not.
    pub fn unsupported(rom: &RomData, move_id: u16) -> Option<&'static str> {
        let e = &rom.effects;
        let fx = rom.moves.get(move_id as usize)?.effect;
        if [e.counter, e.mirror_coat, e.metal_burst].contains(&fx) {
            Some("returns damage taken this turn")
        } else if fx == e.bide {
            Some("returns damage taken over two turns")
        } else if e.future_sight.contains(&fx) {
            Some("hits two turns later")
        } else if fx == e.beat_up {
            Some("depends on the whole party")
        } else {
            None
        }
    }

    /// The game's effective speed of each battler as of the last turn order (`monSpeedValues`),
    /// or the stat with its stage when the battle has not computed one.
    fn speed(&self, b: usize) -> u32 {
        let s = self.st.speeds[b];
        if s != 0 {
            return s;
        }
        let m = &self.st.mons[b];
        let r = STAT_STAGE_RATIOS[(m.stat_stages[3] as i32).clamp(0, 12) as usize];
        m.stats[2] as u32 * r.0 as u32 / r.1 as u32
    }

    /// `BattleSystem_CompareBattlerSpeed`'s view of battler `b`, Quick Claw aside: its speed,
    /// whether a Custap Berry sends it first, whether a Lagging Tail or Full Incense sends it last.
    fn turn_speed(&self, b: usize) -> (u32, bool, bool) {
        let m = &self.st.mons[b];
        let mut stage = m.stat_stages[3] as i32;
        if self.has(b, "SIMPLE") {
            stage = (6 + (stage - 6) * 2).clamp(0, 12);
        }
        let ratios = &self.rom.stat_stage_ratios;
        let (n, d) = if ratios.len() == 13 { ratios[stage.clamp(0, 12) as usize] } else { STAT_STAGE_RATIOS[stage.clamp(0, 12) as usize] };
        let mut speed = m.stats[2] as u32 * n as u32 / d as u32;
        let field = self.st.field;
        if self.no_cloud_nine()
            && ((self.has(b, "SWIFT SWIM") && field & FIELD_RAIN != 0) || (self.has(b, "CHLOROPHYLL") && field & FIELD_SUNNY != 0))
        {
            speed *= 2;
        }
        // Not ignored under Klutz or Embargo.
        let raw = if m.item == 0 { 0 } else { self.rom.hold_effect(m.item).0 };
        let k = &self.rom.known;
        let halving = ["MACHO BRACE", "IRON BALL", "POWER WEIGHT", "POWER BRACER", "POWER BELT", "POWER LENS", "POWER BAND", "POWER ANKLET"];
        if raw != 0 && halving.iter().any(|i| k.hold(i) == raw) {
            speed /= 2;
        }
        if self.holds(b, "CHOICE SCARF") {
            speed = speed * 15 / 10;
        }
        if self.holds(b, "QUICK POWDER") && self.is_species(b, "DITTO") {
            speed *= 2;
        }
        if self.has(b, "QUICK FEET") && m.status & STATUS_ANY != 0 {
            speed = speed * 15 / 10;
        } else if m.status & STATUS_PARALYSIS != 0 {
            speed /= 4;
        }
        if self.has(b, "SLOW START") && self.st.total_turns.wrapping_sub(m.effects_word(4)) < 5 {
            speed /= 2;
        }
        if self.has(b, "UNBURDEN") && m.effects_word(1) & (1 << 22) != 0 && m.item == 0 {
            speed *= 2;
        }
        if self.st.sides[b] & SIDE_TAILWIND != 0 {
            speed *= 2;
        }
        let (he, mut param) = self.hold(b);
        let custap = he != 0 && he == k.hold("CUSTAP BERRY") && {
            if self.has(b, "GLUTTONY") {
                param /= 2;
            }
            param != 0 && m.hp.max(0) as u32 <= m.max_hp / param as u32
        };
        let lagging = he != 0 && he == k.hold("LAGGING TAIL");
        (speed, custap, lagging)
    }

    fn plan(&self, move_id: u16) -> Result<Plan, &'static str> {
        let rom = self.rom;
        let e = &rom.effects;
        let mv = self.move_data(move_id).ok_or("unknown move")?;
        if let Some(why) = Self::unsupported(rom, move_id) {
            return Err(why);
        }
        let (att, def) = (self.att(), self.def());
        let fx = mv.effect;
        let one = |power: u16, kind: u8, power_mul: u16| Plan::Formula { contexts: vec![Context { power, kind, power_mul }], hits: (1, 1), roll: true };
        let mul2 = |cond: bool| one(0, 0, if cond { 20 } else { 10 });
        let hp = |m: &BattleMon| m.hp.max(0);
        Ok(if fx == e.dragon_rage {
            Plan::Fixed(40, 40)
        } else if fx == e.sonicboom {
            Plan::Fixed(20, 20)
        } else if fx == e.level_damage {
            Plan::Fixed(att.level as i32, att.level as i32)
        } else if fx == e.super_fang {
            let v = divide(hp(def), 2);
            Plan::Fixed(v, v)
        } else if fx == e.endeavor {
            let v = (hp(def) - hp(att)).max(0);
            if v == 0 { Plan::Nothing } else { Plan::Fixed(v, v) }
        } else if fx == e.psywave {
            let l = att.level as i32;
            Plan::Fixed((l * 5 / 10).max(1), (l * 15 / 10).max(1))
        } else if fx == e.ohko {
            if def.level > att.level || self.def_has("STURDY") {
                Plan::Nothing
            } else {
                Plan::Ohko
            }
        } else if mv.class == crate::rom::CLASS_STATUS || (mv.power == 0 && fx != e.spit_up) {
            Plan::Nothing
        } else if fx == e.spit_up {
            let n = (att.effects_word(0) >> 21) & 7;
            if n == 0 {
                Plan::Nothing
            } else {
                Plan::Formula { contexts: vec![Context { power: 100 * n as u16, ..Context::PLAIN }], hits: (1, 1), roll: false }
            }
        } else if fx == e.return_ {
            one(att.friendship as u16 * 10 / 25, 0, 10)
        } else if fx == e.frustration {
            one((255 - att.friendship as u16) * 10 / 25, 0, 10)
        } else if fx == e.flail {
            let px = hp_pixels(hp(att), att.max_hp as i32);
            let power = match px {
                ..=1 => 200,
                2..=5 => 150,
                6..=12 => 100,
                13..=21 => 80,
                22..=42 => 40,
                _ => 20,
            };
            one(power, 0, 10)
        } else if fx == e.hidden_power {
            let (power, kind) = hidden_power(att.ivs);
            one(power, kind, 10)
        } else if fx == e.eruption {
            one((mv.power as i32 * hp(att) / (att.max_hp as i32).max(1)).max(1) as u16, 0, 10)
        } else if fx == e.wring_out {
            one((1 + 120 * hp(def) / (def.max_hp as i32).max(1)) as u16, 0, 10)
        } else if fx == e.gyro_ball {
            one((1 + 25 * self.speed(self.d) / self.speed(self.a).max(1)).min(150) as u16, 0, 10)
        } else if fx == e.low_kick {
            let w = def.weight;
            let power = match w {
                ..=100 => 20,
                101..=250 => 40,
                251..=500 => 60,
                501..=1000 => 80,
                1001..=2000 => 100,
                _ => 120,
            };
            one(power, 0, 10)
        } else if fx == e.punishment {
            let up: i32 = def.stat_stages.iter().map(|&s| (s as i32 - 6).max(0)).sum();
            one((60 + 20 * up).min(200) as u16, 0, 10)
        } else if fx == e.trump_card {
            // The PP left after this use.
            let slot = att.moves.iter().position(|&m| m == move_id).unwrap_or(0);
            let left = att.pp[slot].saturating_sub(1).min(4);
            one([200, 80, 60, 50, 40][left as usize], 0, 10)
        } else if fx == e.brine {
            mul2(hp(def) <= def.max_hp as i32 / 2)
        } else if fx == e.facade {
            mul2(att.status & (STATUS_POISON | STATUS_TOXIC | STATUS_BURN | STATUS_PARALYSIS) != 0)
        } else if fx == e.weather_ball {
            let f = self.st.field;
            if !self.no_cloud_nine() || f & FIELD_WEATHER == 0 {
                one(0, 0, 10)
            } else {
                let kind = if f & FIELD_RAIN != 0 {
                    WATER
                } else if f & FIELD_SANDSTORM != 0 {
                    ROCK
                } else if f & FIELD_SUNNY != 0 {
                    FIRE
                } else if f & FIELD_HAIL != 0 {
                    ICE
                } else {
                    0
                };
                one(mv.power as u16 * 2, kind, 10)
            }
        } else if fx == e.rollout {
            // This turn's count: a fresh Rollout starts at 5 and counts down.
            let count = if att.status_volatile & VOL_MOVE_LOCKED != 0 { (att.effects_word(0) >> 15) & 7 } else { 5 };
            let left = count.saturating_sub(1);
            let mut power = mv.power as u16;
            for _ in 1..(5 - left) {
                power *= 2;
            }
            if att.status_volatile & VOL_DEFENSE_CURL != 0 {
                power *= 2;
            }
            one(power, 0, 10)
        } else if fx == e.fury_cutter {
            let n = (((att.effects_word(0) >> 18) & 7) + 1).min(5);
            one(mv.power as u16 * (1 << (n - 1)), 0, 10)
        } else if fx == e.natural_gift {
            let it = self.item(self.a);
            let d = rom.items.get(it as usize);
            match d.filter(|d| d.natural_gift_power != 0) {
                Some(d) => one(d.natural_gift_power as u16, d.natural_gift_type, 10),
                None => Plan::Nothing,
            }
        } else if fx == e.fling {
            let it = self.item(self.a);
            match rom.items.get(it as usize).filter(|d| d.fling_power != 0) {
                Some(d) => one(d.fling_power as u16, 0, 10),
                None => Plan::Nothing,
            }
        } else if fx == e.smelling_salt {
            mul2(def.status & STATUS_PARALYSIS != 0 && def.status_volatile & VOL_SUBSTITUTE == 0)
        } else if fx == e.wake_up_slap {
            mul2(def.status & STATUS_SLEEP != 0 && def.status_volatile & VOL_SUBSTITUTE == 0)
        } else if e.hit_flying.contains(&fx) {
            mul2(def.effects_mask & ME_FLY != 0)
        } else if fx == e.hit_digging {
            mul2(def.effects_mask & ME_DIG != 0)
        } else if fx == e.hit_diving {
            mul2(def.effects_mask & ME_DIVE != 0)
        } else if fx == e.hit_minimized {
            mul2(def.effects_mask & ME_MINIMIZE != 0)
        } else if fx == e.magnitude {
            let contexts = [10u16, 30, 50, 70, 90, 110, 150].iter().map(|&p| Context { power: p, power_mul: if def.effects_mask & ME_DIG != 0 { 20 } else { 10 }, kind: 0 }).collect();
            Plan::Formula { contexts, hits: (1, 1), roll: true }
        } else if fx == e.present {
            let contexts = [40u16, 80, 120].iter().map(|&p| Context { power: p, ..Context::PLAIN }).collect();
            Plan::Formula { contexts, hits: (1, 1), roll: true }
        } else if [e.payback, e.revenge, e.assurance, e.pursuit].contains(&fx) {
            // Doubled or not by what happens earlier in the turn.
            Plan::Formula { contexts: vec![Context::PLAIN, Context { power_mul: 20, ..Context::PLAIN }], hits: (1, 1), roll: true }
        } else if fx == e.multi_hit {
            let hits = if self.has(self.a, "SKILL LINK") { (5, 5) } else { (2, 5) };
            Plan::Formula { contexts: vec![Context::PLAIN], hits, roll: true }
        } else if e.double_hit.contains(&fx) {
            Plan::Formula { contexts: vec![Context::PLAIN], hits: (2, 2), roll: true }
        } else if fx == e.triple_kick {
            let contexts = [10u16, 20, 30].iter().map(|&p| Context { power: p, ..Context::PLAIN }).collect();
            Plan::Formula { contexts, hits: (1, 3), roll: true }
        } else if e.reckless.contains(&fx) && self.has(self.a, "RECKLESS") {
            one(0, 0, 12)
        } else {
            one(0, 0, 10)
        })
    }

    /// The damage a move can do as things stand (each hit, after the roll and the type chart).
    pub fn range(&self, move_id: u16, crit: bool) -> Result<Prediction, &'static str> {
        let crit_mul = if !crit {
            1
        } else if self.has(self.a, "SNIPER") {
            3
        } else {
            2
        };
        let def_hp = self.def().hp.max(0);
        let cap_false_swipe = |v: i32| {
            let fs = self.move_data(move_id).map(|m| m.effect) == Some(self.rom.effects.false_swipe);
            if fs && self.def().status_volatile & VOL_SUBSTITUTE == 0 { v.min(def_hp - 1).max(0) } else { v }
        };
        Ok(match self.plan(move_id)? {
            Plan::Nothing => Prediction::NONE,
            Plan::Ohko => Prediction { min: def_hp, max: def_hp, hits: (1, 1), ohko: true, rolls: Vec::new() },
            Plan::Fixed(lo, hi) => {
                // Fixed damage still respects immunities.
                if self.chart(move_id, Context::PLAIN, 1).is_none() {
                    Prediction::NONE
                } else {
                    Prediction { min: lo, max: hi, hits: (1, 1), ohko: false, rolls: if lo == hi { vec![lo] } else { Vec::new() } }
                }
            }
            Plan::Formula { contexts, hits, roll } => {
                let (mut min, mut max) = (i32::MAX, 0);
                let mut rolls = Vec::new();
                for ctx in contexts {
                    let pre = self.pre_roll(move_id, ctx, crit_mul);
                    let values: Vec<i32> = if roll { Self::rolls(pre).to_vec() } else { vec![pre] };
                    for v in values {
                        if let Some(f) = self.chart(move_id, ctx, v) {
                            min = min.min(f);
                            max = max.max(f);
                            rolls.push(f);
                        }
                    }
                }
                if max == 0 {
                    Prediction::NONE
                } else {
                    let rolls = rolls.into_iter().map(cap_false_swipe).collect();
                    Prediction { min: cap_false_swipe(min), max: cap_false_swipe(max), hits, ohko: false, rolls }
                }
            }
        })
    }

    /// The crit stage `BattleSystem_CalcCriticalMulti` uses (an index into the rates), or `None`
    /// when the attack cannot be a critical hit.
    pub fn crit_stage(&self, move_id: u16) -> Option<usize> {
        let rom = self.rom;
        let att = self.att();
        if self.def_has("BATTLE ARMOR") || self.def_has("SHELL ARMOR") || self.st.sides[self.d] & SIDE_LUCKY_CHANT != 0 {
            return None;
        }
        let fx = rom.moves.get(move_id as usize)?.effect;
        let focus = att.status_volatile & (1 << 20) != 0;
        let stage = 2 * focus as usize
            + (self.holds(self.a, "SCOPE LENS")) as usize
            + rom.effects.high_crit.contains(&fx) as usize
            + self.has(self.a, "SUPER LUCK") as usize
            + 2 * (self.holds(self.a, "LUCKY PUNCH") && self.is_species(self.a, "CHANSEY")) as usize
            + 2 * (self.holds(self.a, "STICK") && self.is_species(self.a, "FARFETCHD")) as usize;
        Some(stage.min(rom.crit_rates.len().saturating_sub(1)))
    }

    /// The context the move's script would set as things stand, when it does not depend on luck
    /// or on what happens earlier in the turn (for checking against the game).
    pub fn derived_context(&self, move_id: u16) -> Option<Context> {
        match self.plan(move_id).ok()? {
            Plan::Formula { contexts, hits: (1, 1), .. } if contexts.len() == 1 => Some(contexts[0]),
            _ => None,
        }
    }
}

/// `App_PixelCount(hp, maxHP, 64)`: the HP bar's pixels (at least 1 while HP is left).
pub fn hp_pixels(hp: i32, max_hp: i32) -> i32 {
    if max_hp <= 0 {
        return 0;
    }
    let px = hp * 64 / max_hp;
    if px == 0 && hp > 0 { 1 } else { px }
}

/// `BtlCmd_CalcHiddenPowerParams`: (power, type) from the IVs word of a `BattleMon`.
pub fn hidden_power(ivs: u32) -> (u16, u8) {
    let iv = |k: u32| (ivs >> (5 * k)) & 31;
    let bit = |k: u32, b: u32| (iv(k) >> b) & 1;
    let power = (0..6).fold(0, |acc, k| acc | (bit(k, 1) << k));
    let kind = (0..6).fold(0, |acc, k| acc | (bit(k, 0) << k));
    let power = power * 40 / 63 + 30;
    let mut kind = kind * 15 / 63 + 1;
    if kind >= MYSTERY as u32 {
        kind += 1;
    }
    (power as u16, kind as u8)
}

/// The type-boosting items and plates by name, for builds whose symbol list does not name the
/// game's table.
fn type_boosts_by_name(rom: &RomData) -> Vec<(u8, u8)> {
    let pairs: [(&str, u8); 33] = [
        ("SILVERPOWDER", BUG),
        ("METAL COAT", STEEL),
        ("SOFT SAND", GROUND),
        ("HARD STONE", ROCK),
        ("MIRACLE SEED", GRASS),
        ("BLACKGLASSES", DARK),
        ("BLACK BELT", FIGHTING),
        ("MAGNET", ELECTRIC),
        ("MYSTIC WATER", WATER),
        ("SHARP BEAK", FLYING),
        ("POISON BARB", POISON),
        ("NEVERMELTICE", ICE),
        ("SPELL TAG", GHOST),
        ("TWISTEDSPOON", PSYCHIC),
        ("CHARCOAL", FIRE),
        ("DRAGON FANG", DRAGON),
        ("SILK SCARF", NORMAL),
        ("FLAME PLATE", FIRE),
        ("SPLASH PLATE", WATER),
        ("ZAP PLATE", ELECTRIC),
        ("MEADOW PLATE", GRASS),
        ("ICICLE PLATE", ICE),
        ("FIST PLATE", FIGHTING),
        ("TOXIC PLATE", POISON),
        ("EARTH PLATE", GROUND),
        ("SKY PLATE", FLYING),
        ("MIND PLATE", PSYCHIC),
        ("INSECT PLATE", BUG),
        ("STONE PLATE", ROCK),
        ("SPOOKY PLATE", GHOST),
        ("DRACO PLATE", DRAGON),
        ("DREAD PLATE", DARK),
        ("IRON PLATE", STEEL),
    ];
    pairs.iter().filter_map(|&(n, t)| rom.find_item(n).map(|i| (i.hold_effect, t))).filter(|&(he, _)| he != 0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_and_division() {
        let r = Attack::rolls(100);
        assert_eq!((r[0], r[15]), (85, 100));
        assert_eq!(Attack::rolls(1), [1; 16]);
        assert_eq!(Attack::rolls(0), [0; 16]);
        assert_eq!(divide(7, 10), 1);
        assert_eq!(divide(-7, 10), -1);
        assert_eq!(divide(35, 10), 3);
        assert_eq!(divide(0, 10), 0);
    }

    #[test]
    fn hidden_power_from_ivs() {
        // All 31s: power 70, type Dark.
        let all = (0..6).fold(0u32, |acc, k| acc | 31 << (5 * k));
        assert_eq!(hidden_power(all), (70, DARK));
        // All 30s: power 70 (bit 1 set), type Fighting... with the low bits clear: 0*15/63+1 = 1.
        let thirty = (0..6).fold(0u32, |acc, k| acc | 30 << (5 * k));
        assert_eq!(hidden_power(thirty), (70, FIGHTING));
        assert_eq!(hp_pixels(1, 200), 1);
        assert_eq!(hp_pixels(100, 100), 64);
    }
}
