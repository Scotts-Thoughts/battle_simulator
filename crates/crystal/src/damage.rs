//! The one re-implemented mechanic: Crystal's damage formula, step for step as
//! `engine/battle/effect_commands.asm` computes it, for `in_ko_range` / `can_ko` conditions.
//! It reads the battle stats from RAM (stat stages, badge boosts, burn already applied), so it
//! only has to redo the arithmetic. `calibrate` checks it against the game hit by hit.

use crate::rom::RomData;
use crate::state::{Side, screens, substatus};
use anyhow::{Result, bail};

/// Move effects the calculator handles specially (pokecrystal `EFFECT_*`).
pub mod effect {
    pub const SELFDESTRUCT: u8 = 7;
    pub const DREAM_EATER: u8 = 8;
    pub const MULTI_HIT: u8 = 29;
    pub const CONVERSION: u8 = 30;
    pub const OHKO: u8 = 38;
    pub const SUPER_FANG: u8 = 40;
    pub const STATIC_DAMAGE: u8 = 41;
    pub const DOUBLE_HIT: u8 = 44;
    pub const POISON_MULTI_HIT: u8 = 77;
    pub const LEVEL_DAMAGE: u8 = 87;
    pub const PSYWAVE: u8 = 88;
    pub const COUNTER: u8 = 89;
    pub const REVERSAL: u8 = 99;
    pub const FALSE_SWIPE: u8 = 101;
    pub const TRIPLE_KICK: u8 = 104;
    pub const ROLLOUT: u8 = 117;
    pub const FURY_CUTTER: u8 = 119;
    pub const RETURN: u8 = 121;
    pub const PRESENT: u8 = 122;
    pub const FRUSTRATION: u8 = 123;
    pub const MAGNITUDE: u8 = 126;
    pub const HIDDEN_POWER: u8 = 135;
    pub const MIRROR_COAT: u8 = 144;
    pub const FUTURE_SIGHT: u8 = 148;
    pub const BEAT_UP: u8 = 154;
}

/// Ids the formula needs to recognise, resolved by name from the ROM.
#[derive(Clone, Debug, Default)]
pub struct KnownIds {
    pub struggle: u8,
    pub pikachu: u8,
    pub cubone: u8,
    pub marowak: u8,
    pub ditto: u8,
    pub light_ball: u8,
    pub thick_club: u8,
    pub metal_powder: u8,
}

impl KnownIds {
    pub fn resolve(rom: &RomData) -> KnownIds {
        let mv = |n: &str| rom.find_move(n).map(|m| m.id).unwrap_or(0);
        let sp = |n: &str| rom.find_species(n).map(|m| m.species).unwrap_or(0);
        let it = |n: &str| rom.find_item(n).map(|m| m.id).unwrap_or(0);
        KnownIds {
            struggle: mv("STRUGGLE"),
            pikachu: sp("PIKACHU"),
            cubone: sp("CUBONE"),
            marowak: sp("MAROWAK"),
            ditto: sp("DITTO"),
            light_ball: it("LIGHT BALL"),
            thick_club: it("THICK CLUB"),
            metal_powder: it("METAL POWDER"),
        }
    }
}

/// Everything about the field the formula reads.
#[derive(Copy, Clone, Debug)]
pub struct Field {
    /// `wBattleWeather`: 0 none, 1 rain, 2 sun, 3 sandstorm.
    pub weather: u8,
    pub johto_badges: u8,
    pub kanto_badges: u8,
}

/// One attack: who hits whom with what.
pub struct Attack<'a> {
    pub rom: &'a RomData,
    pub ids: &'a KnownIds,
    pub attacker: &'a Side,
    pub defender: &'a Side,
    /// True when the player's mon is attacking (badge boosts apply).
    pub attacker_is_player: bool,
    pub field: Field,
}

/// The damage one use of a move can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamageRange {
    /// Lowest and highest damage of a single hit (after the random roll).
    pub min: u16,
    pub max: u16,
    /// How many times the move hits (lowest, highest).
    pub hits: (u8, u8),
    /// Guaranteed knockout regardless of damage (one-hit KO moves that can connect).
    pub ohko: bool,
    /// Every damage one hit can do, equally likely (each hit of a multi-hit move rolls anew).
    pub rolls: Vec<u16>,
}

impl DamageRange {
    pub const NONE: DamageRange = DamageRange { min: 0, max: 0, hits: (1, 1), ohko: false, rolls: Vec::new() };

    pub fn total_max(&self) -> u32 {
        if self.ohko { u32::MAX } else { self.max as u32 * self.hits.1 as u32 }
    }

    pub fn total_min(&self) -> u32 {
        if self.ohko { u32::MAX } else { self.min as u32 * self.hits.0 as u32 }
    }
}

/// Whether the calculator can predict a move's damage (status moves count: they do none).
pub fn is_supported(rom: &RomData, move_id: u8) -> Result<()> {
    let Some(m) = rom.moves.get(move_id as usize) else { bail!("unknown move id {move_id}") };
    use effect::*;
    let unsupported = matches!(
        m.effect,
        PSYWAVE | COUNTER | MIRROR_COAT | REVERSAL | TRIPLE_KICK | ROLLOUT | FURY_CUTTER | PRESENT | MAGNITUDE | FUTURE_SIGHT | BEAT_UP
    );
    if unsupported {
        bail!("the damage calculator does not support {} (its damage depends on more than the battle state)", m.name);
    }
    Ok(())
}

impl Attack<'_> {
    fn is_identified(&self) -> bool {
        self.defender.has(substatus::IDENTIFIED)
    }

    /// Hidden Power's (power, type) from the attacker's DVs.
    pub fn hidden_power(dvs: [u8; 2]) -> (u8, u8) {
        let (atk, def, spd, spc) = (dvs[0] >> 4, dvs[0] & 0xf, dvs[1] >> 4, dvs[1] & 0xf);
        let top = (atk & 8) | ((def & 8) >> 1) | ((spd & 8) >> 2) | ((spc & 8) >> 3);
        let power = (top as u16 * 5 + (spc & 3) as u16) / 2 + 31;
        let mut kind = ((atk & 3) << 2 | (def & 3)) + 1;
        if kind >= 6 {
            kind += 1; // skip BIRD
        }
        if kind >= 10 {
            kind += 10; // skip the unused types
        }
        (power as u8, kind)
    }

    /// Effective (power, type) of a move as the move struct would hold it at damage time.
    fn power_and_type(&self, move_id: u8) -> (u8, u8, u8) {
        let m = &self.rom.moves[move_id as usize];
        match m.effect {
            effect::RETURN => ((self.attacker.mon.happiness as u16 * 10 / 25) as u8, m.kind, m.effect),
            effect::FRUSTRATION => (((255 - self.attacker.mon.happiness) as u16 * 10 / 25) as u8, m.kind, m.effect),
            effect::HIDDEN_POWER => {
                let (p, t) = Self::hidden_power(self.attacker.mon.dvs);
                (p, t, m.effect)
            }
            _ => (m.power, m.kind, m.effect),
        }
    }

    /// The type multiplier entries that apply, or `None` if the target is immune.
    fn matchups(&self, kind: u8) -> Vec<u8> {
        self.rom.effectiveness_entries(kind, self.defender.mon.types, self.is_identified())
    }

    /// `wCurDamage` as it stands when `BattleCommand_DamageVariation` starts: the whole formula
    /// except the random roll. `None` when the move does no damage through the formula.
    pub fn pre_variation(&self, move_id: u8, crit: bool) -> Result<Option<u16>> {
        is_supported(self.rom, move_id)?;
        let (power, kind, eff) = self.power_and_type(move_id);
        let a = self.attacker;
        let d = self.defender;

        // Fixed-damage moves skip the formula (and the roll).
        match eff {
            effect::STATIC_DAMAGE | effect::LEVEL_DAMAGE | effect::SUPER_FANG => return Ok(None),
            effect::OHKO => return Ok(None),
            _ => {}
        }
        if power == 0 && eff != effect::MULTI_HIT && eff != effect::CONVERSION {
            return Ok(None);
        }

        let special = kind >= crate::rom::SPECIAL_TYPE;
        // Defense (with screens) and attack, or the unmodified pair on a critical hit when the
        // defender's stage is at least the attacker's.
        let (atk_i, def_i, screen) = if special { (3, 4, screens::LIGHT_SCREEN) } else { (0, 1, screens::REFLECT) };
        let use_unboosted = crit && d.stat_levels[def_i] >= a.stat_levels[atk_i];
        let (mut atk, mut def): (u32, u32) = if use_unboosted {
            (a.base_stats[atk_i] as u32, d.base_stats[def_i] as u32)
        } else {
            let mut def = d.mon.stats[def_i] as u32;
            if d.has_screen(screen) {
                def = (def << 1) & 0xffff;
            }
            (a.mon.stats[atk_i] as u32, def)
        };

        // Light Ball / Thick Club double the attack stat (16-bit).
        let species = a.mon.species;
        let item = a.mon.item;
        let ids = self.ids;
        let doubled = if special {
            species == ids.pikachu && item == ids.light_ball && ids.light_ball != 0
        } else {
            (species == ids.cubone || species == ids.marowak) && item == ids.thick_club && ids.thick_club != 0
        };
        if doubled {
            atk = (atk << 1) & 0xffff;
        }

        // TruncateHL_BC: quarter both until they fit in a byte.
        while atk > 0xff || def > 0xff {
            def >>= 2;
            if def == 0 {
                def = 1;
            }
            atk >>= 2;
            if atk == 0 {
                atk = 1;
            }
        }
        let (mut b, mut c) = (atk, def);

        // DittoMetalPowder (the defender's item).
        if d.mon.species == ids.ditto && d.mon.item == ids.metal_powder && ids.metal_powder != 0 {
            let sum = c + (c >> 1);
            if sum > 0xff {
                b >>= 1;
                if b == 0 {
                    b = 1;
                }
                c = 0x80 | ((sum & 0xff) >> 1);
            } else {
                c = sum;
            }
        }

        // BattleCommand_DamageCalc.
        if eff == effect::SELFDESTRUCT {
            c >>= 1;
            if c == 0 {
                c = 1;
            }
        }
        if c == 0 {
            c = 1;
        }
        let level = a.mon.level as u32;
        let mut dmg: u32 = (level * 2) / 5 + 2;
        dmg *= power as u32;
        dmg *= b;
        dmg /= c;
        dmg /= 50;

        // Type-boosting held items.
        let held = self.rom.items.get(item as usize).map(|i| (i.held_effect, i.param)).unwrap_or((0, 0));
        if item != 0 && held.0 != 0
            && let Some(&(_, boost_type)) = self.rom.type_boost_items.iter().find(|(e, _)| *e == held.0)
                && boost_type == kind {
                    dmg = dmg * (100 + held.1 as u32) / 100;
                }

        if crit {
            dmg = (dmg * 2).min(0xffff);
        }
        let mut cur: u32 = dmg.min(997) + 2;

        // BattleCommand_Stab: weather, badges, STAB, type chart.
        if move_id == ids.struggle {
            return Ok(Some(cur as u16));
        }
        let weather = self.field.weather;
        let modifier = self
            .rom
            .weather_type_mods
            .iter()
            .find(|(w, t, _)| *w == weather && *t == kind)
            .or_else(|| self.rom.weather_move_mods.iter().find(|(w, e, _)| *w == weather && *e == eff))
            .map(|&(_, _, m)| m);
        if let Some(m) = modifier {
            let q = cur * m as u32 / 10;
            cur = if q > 0xffff { 0xffff } else if q == 0 { 1 } else { q };
        }

        if self.attacker_is_player {
            let mut badges = ((self.field.kanto_badges as u16) << 8) | self.field.johto_badges as u16;
            for &t in &self.rom.badge_types {
                let has = badges & 1 != 0;
                badges >>= 1;
                if has && t == kind {
                    let add = (cur >> 3).max(1);
                    cur = (cur + add).min(0xffff);
                    break;
                }
            }
        }

        if kind == a.mon.types[0] || kind == a.mon.types[1] {
            cur = (cur + (cur >> 1)) & 0xffff;
        }

        for tenths in self.matchups(kind) {
            let product = cur * tenths as u32;
            if product == 0 {
                cur = 0;
            } else {
                let q = product / 10;
                cur = if q == 0 { 1 } else { q & 0xffff };
            }
        }
        Ok(Some(cur as u16))
    }

    /// Damage of one use of `move_id` against the defender as things stand.
    pub fn range(&self, move_id: u8, crit: bool) -> Result<DamageRange> {
        is_supported(self.rom, move_id)?;
        let m = &self.rom.moves[move_id as usize];
        let (_, kind, eff) = self.power_and_type(move_id);
        let immune = move_id != self.ids.struggle && self.matchups(kind).contains(&0);

        let fixed = |v: u16| DamageRange { min: v, max: v, hits: (1, 1), ohko: false, rolls: vec![v] };
        match eff {
            effect::STATIC_DAMAGE | effect::LEVEL_DAMAGE | effect::SUPER_FANG | effect::OHKO if immune => {
                return Ok(DamageRange::NONE);
            }
            effect::STATIC_DAMAGE => return Ok(fixed(m.power as u16)),
            effect::LEVEL_DAMAGE => return Ok(fixed(self.attacker.mon.level as u16)),
            effect::SUPER_FANG => return Ok(fixed((self.defender.mon.hp / 2).max(1))),
            effect::OHKO => {
                let connects = self.attacker.mon.level >= self.defender.mon.level;
                return Ok(DamageRange { ohko: connects, ..DamageRange::NONE });
            }
            _ => {}
        }
        let Some(pre) = self.pre_variation(move_id, crit)? else { return Ok(DamageRange::NONE) };
        let (min, max) = if pre < 2 { (pre, pre) } else { ((pre as u32 * 217 / 255) as u16, pre) };
        let hits = match eff {
            effect::MULTI_HIT => (2, 5),
            effect::DOUBLE_HIT | effect::POISON_MULTI_HIT => (2, 2),
            _ => (1, 1),
        };
        let mut rolls = Self::rolls(pre);
        let (min, max) = if eff == effect::FALSE_SWIPE {
            let cap = self.defender.mon.hp.saturating_sub(1);
            rolls.iter_mut().for_each(|r| *r = (*r).min(cap));
            (min.min(cap), max.min(cap))
        } else {
            (min, max)
        };
        Ok(DamageRange { min, max, hits, ohko: false, rolls })
    }

    /// Every damage value the roll can produce from a pre-variation value, one per roll 217..=255.
    pub fn rolls(pre: u16) -> Vec<u16> {
        if pre < 2 {
            return vec![pre];
        }
        (217u32..=255).map(|r| (pre as u32 * r / 255) as u16).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_power_max() {
        // All DVs 15: Dark, 70 power.
        assert_eq!(Attack::hidden_power([0xff, 0xff]), (70, 27));
        // Attack 14, Defense 15: (2 << 2 | 3) + 1 = 12, skip Bird -> 13, skip unused -> 23 (Electric).
        assert_eq!(Attack::hidden_power([0xef, 0xff]).1, 23);
    }

    #[test]
    fn rolls_are_217_to_255() {
        let r = Attack::rolls(100);
        assert_eq!(r.len(), 39);
        assert_eq!(r[0], 85);
        assert_eq!(*r.last().unwrap(), 100);
    }
}
