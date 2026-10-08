//! The one re-implemented mechanic: Generation 1's damage formula, step for step as
//! `GetDamageVarsForPlayerAttack`/`GetDamageVarsForEnemyAttack`, `CalculateDamage`,
//! `AdjustDamageForMoveType` and `RandomizeDamage` (engine/battle/core.asm) compute it, for
//! `in_ko_range` / `can_ko` conditions. It reads the battle stats from RAM (stat stages, badge
//! boosts, burn and paralysis already applied), so it only has to redo the arithmetic, quirks
//! included. `calibrate` checks it against the game hit by hit.

use crate::rom::{RomData, SPECIAL_TYPE};
use crate::state::{BattleState, Side, status};
use anyhow::{Result, bail};

/// Move effects the calculator handles specially (`constants/move_effect_constants.asm`).
pub mod effect {
    pub const EXPLODE: u8 = 0x07;
    pub const BIDE: u8 = 0x1a;
    pub const TWO_TO_FIVE_ATTACKS: u8 = 0x1d;
    pub const EFFECT_1E: u8 = 0x1e;
    pub const OHKO: u8 = 0x26;
    pub const SUPER_FANG: u8 = 0x28;
    pub const SPECIAL_DAMAGE: u8 = 0x29;
    pub const ATTACK_TWICE: u8 = 0x2c;
    pub const TWINEEDLE: u8 = 0x4d;
}

/// The moves `SPECIAL_DAMAGE` covers, resolved by name from the ROM.
#[derive(Clone, Debug, Default)]
pub struct KnownIds {
    pub seismic_toss: u8,
    pub night_shade: u8,
    pub sonicboom: u8,
    pub dragon_rage: u8,
    pub counter: u8,
}

impl KnownIds {
    pub fn resolve(rom: &RomData) -> KnownIds {
        let mv = |n: &str| rom.find_move(n).map(|m| m.id).unwrap_or(0);
        KnownIds {
            seismic_toss: mv("SEISMIC TOSS"),
            night_shade: mv("NIGHT SHADE"),
            sonicboom: mv("SONICBOOM"),
            dragon_rage: mv("DRAGON RAGE"),
            counter: mv("COUNTER"),
        }
    }
}

/// The damage one use of a move can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamageRange {
    pub min: u16,
    pub max: u16,
    pub hits: (u8, u8),
    pub ohko: bool,
    /// Every damage the roll can produce, equally likely (every hit of a multi-hit move does the
    /// first hit's damage).
    pub rolls: Vec<u16>,
}

impl DamageRange {
    pub const NONE: DamageRange = DamageRange { min: 0, max: 0, hits: (1, 1), ohko: false, rolls: Vec::new() };
}

/// One attack: who hits whom with what.
pub struct Attack<'a> {
    pub rom: &'a RomData,
    pub ids: &'a KnownIds,
    pub attacker: &'a Side,
    pub defender: &'a Side,
    /// True when the player's mon is attacking.
    pub attacker_is_player: bool,
    /// The stats a critical hit uses: the player's party struct; the enemy's recomputed from base
    /// stats and DVs without stat experience (`GetEnemyMonStat`). Attack, Defense, Speed, Special.
    pub attacker_crit_stats: [u16; 4],
    pub defender_crit_stats: [u16; 4],
}

/// Gen 1 `CalcStat` for a non-HP stat with no stat experience (what `GetEnemyMonStat` does).
pub fn stat_without_exp(base: u8, dv: u8, level: u8) -> u16 {
    (((base as u32 + dv as u32) * 2) * level as u32 / 100 + 5) as u16
}

/// The stats `GetEnemyMonStat` recomputes for the enemy mon on a critical hit.
pub fn enemy_crit_stats(rom: &RomData, foe: &Side) -> [u16; 4] {
    let Some(b) = rom.base_of(foe.mon.species) else { return foe.mon.stats };
    let dv = [foe.mon.dvs[0] >> 4, foe.mon.dvs[0] & 0xf, foe.mon.dvs[1] >> 4, foe.mon.dvs[1] & 0xf];
    let l = foe.mon.level;
    [
        stat_without_exp(b.stats[1], dv[0], l),
        stat_without_exp(b.stats[2], dv[1], l),
        stat_without_exp(b.stats[3], dv[2], l),
        stat_without_exp(b.stats[4], dv[3], l),
    ]
}

impl<'a> Attack<'a> {
    /// The attack `attacker_is_player` makes in `state`.
    pub fn new(rom: &'a RomData, ids: &'a KnownIds, state: &'a BattleState, attacker_is_player: bool) -> Attack<'a> {
        let foe_crit = enemy_crit_stats(rom, &state.foe);
        let (attacker, defender, a_crit, d_crit) = if attacker_is_player {
            (&state.me, &state.foe, state.my_party_stats, foe_crit)
        } else {
            (&state.foe, &state.me, foe_crit, state.my_party_stats)
        };
        Attack { rom, ids, attacker, defender, attacker_is_player, attacker_crit_stats: a_crit, defender_crit_stats: d_crit }
    }
}

/// Whether the calculator can predict a move's damage (status moves count: they do none).
pub fn is_supported(rom: &RomData, ids: &KnownIds, move_id: u8) -> Result<()> {
    let Some(m) = rom.moves.get(move_id as usize) else { bail!("unknown move id {move_id}") };
    let psywave = m.effect == effect::SPECIAL_DAMAGE
        && ![ids.seismic_toss, ids.night_shade, ids.sonicboom, ids.dragon_rage].contains(&move_id);
    if psywave || m.effect == effect::BIDE || move_id == ids.counter {
        bail!("the damage calculator does not support {} (its damage depends on more than the battle state)", m.name);
    }
    Ok(())
}

impl Attack<'_> {
    fn defender_screen(&self, special: bool) -> bool {
        self.defender.has(if special { status::HAS_LIGHT_SCREEN_UP } else { status::HAS_REFLECT_UP })
    }

    /// `wDamage` as it stands when `RandomizeDamage` starts: the whole formula except the random
    /// roll. `None` when the move does not go through the formula (no power, fixed damage, OHKO,
    /// or a defense that scales to 0, which freezes the real game).
    pub fn pre_roll(&self, move_id: u8, crit: bool) -> Result<Option<u16>> {
        is_supported(self.rom, self.ids, move_id)?;
        let m = &self.rom.moves[move_id as usize];
        let (a, d) = (self.attacker, self.defender);
        match m.effect {
            effect::SUPER_FANG | effect::SPECIAL_DAMAGE | effect::OHKO => return Ok(None),
            _ => {}
        }
        if m.power == 0 {
            return Ok(None);
        }

        // GetDamageVarsFor*Attack.
        let special = m.kind >= SPECIAL_TYPE;
        let i = if special { 3 } else { 1 };
        let mut def: u32 = d.mon.stats[i] as u32;
        if self.defender_screen(special) {
            def = (def << 1) & 0xffff;
        }
        let mut atk: u32 = a.mon.stats[if special { 3 } else { 0 }] as u32;
        if crit {
            def = self.defender_crit_stats[i] as u32;
            atk = self.attacker_crit_stats[if special { 3 } else { 0 }] as u32;
        }
        if (atk >> 8) | (def >> 8) != 0 {
            def >>= 2;
            atk >>= 2;
            if atk == 0 {
                atk = 1;
            }
        }
        let b = atk & 0xff;
        let mut c = def & 0xff;
        let mut e = a.mon.level as u32;
        if crit {
            e = (e << 1) & 0xff;
        }

        // CalculateDamage.
        if m.effect == effect::EXPLODE {
            c >>= 1;
            if c == 0 {
                c = 1;
            }
        }
        if c == 0 {
            return Ok(None);
        }
        let mut dmg: u32 = (e * 2) / 5 + 2;
        dmg *= m.power as u32;
        dmg *= b;
        dmg /= c;
        dmg /= 50;
        let mut cur: u32 = dmg.min(997) + 2;

        // AdjustDamageForMoveType: STAB, then the type chart entry by entry.
        if m.kind == a.mon.types[0] || m.kind == a.mon.types[1] {
            cur = (cur + (cur >> 1)) & 0xffff;
        }
        for tenths in self.rom.effectiveness_entries(m.kind, d.mon.types) {
            cur = (cur * tenths as u32 / 10) & 0xffff;
        }
        Ok(Some(cur as u16))
    }

    /// Damage of one use of `move_id` against the defender as things stand.
    pub fn range(&self, move_id: u8, crit: bool) -> Result<DamageRange> {
        is_supported(self.rom, self.ids, move_id)?;
        let m = &self.rom.moves[move_id as usize];
        let fixed = |v: u16| DamageRange { min: v, max: v, hits: (1, 1), ohko: false, rolls: vec![v] };
        match m.effect {
            // Set-damage moves skip the formula and the type chart altogether.
            effect::SPECIAL_DAMAGE => {
                let v = if move_id == self.ids.sonicboom {
                    20
                } else if move_id == self.ids.dragon_rage {
                    40
                } else {
                    self.attacker.mon.level as u16
                };
                return Ok(fixed(v));
            }
            effect::SUPER_FANG => return Ok(fixed((self.defender.mon.hp / 2).max(1))),
            effect::OHKO => {
                // Hits only if the user is at least as fast, and the type chart does not cancel it.
                let faster = self.attacker.mon.stats[2] >= self.defender.mon.stats[2];
                let immune = self.rom.effectiveness_entries(m.kind, self.defender.mon.types).contains(&0);
                return Ok(DamageRange { ohko: faster && !immune, ..DamageRange::NONE });
            }
            _ => {}
        }
        let Some(pre) = self.pre_roll(move_id, crit)? else { return Ok(DamageRange::NONE) };
        let (min, max) = if pre < 2 { (pre, pre) } else { ((pre as u32 * 217 / 255) as u16, pre) };
        let hits = match m.effect {
            effect::TWO_TO_FIVE_ATTACKS | effect::EFFECT_1E => (2, 5),
            effect::ATTACK_TWICE | effect::TWINEEDLE => (2, 2),
            _ => (1, 1),
        };
        Ok(DamageRange { min, max, hits, ohko: false, rolls: Self::rolls(pre) })
    }

    /// Every damage value the roll can produce from a pre-roll value, one per roll 217..=255.
    pub fn rolls(pre: u16) -> Vec<u16> {
        if pre < 2 {
            return vec![pre];
        }
        (217u32..=255).map(|r| (pre as u32 * r / 255) as u16).collect()
    }

    /// The chance (out of 256) that `CriticalHitTest` makes this attack a critical hit.
    pub fn crit_threshold(&self, move_id: u8) -> Option<u8> {
        let m = self.rom.moves.get(move_id as usize)?;
        if m.power == 0 {
            return None;
        }
        let base_speed = self.rom.base_of(self.attacker.mon.species)?.stats[3] as u32;
        let mut b = base_speed >> 1;
        if self.attacker.has(status::GETTING_PUMPED) {
            b >>= 1; // the Focus Energy bug
        } else {
            b = (b << 1).min(255);
        }
        if self.rom.high_crit_moves.contains(&move_id) {
            b = (b << 1).min(255);
            b = (b << 1).min(255);
        } else {
            b >>= 1;
        }
        Some(b as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_are_217_to_255() {
        let r = Attack::rolls(100);
        assert_eq!(r.len(), 39);
        assert_eq!(r[0], 85);
        assert_eq!(*r.last().unwrap(), 100);
        assert_eq!(Attack::rolls(1), vec![1]);
    }

    #[test]
    fn stat_without_exp_matches_calcstat() {
        // Base 100, DV 8, level 50: ((100 + 8) * 2) * 50 / 100 + 5 = 113.
        assert_eq!(stat_without_exp(100, 8, 50), 113);
    }
}
