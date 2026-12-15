//! Changing your Pokémon without making a new save state: its level, stats, moves, PP, IVs, EVs,
//! held item and ability, written into the loaded state before the battle is prepared.
//!
//! The change goes where the game will copy it from: the party data (the save's party and, in
//! Generation 4, the battle's own copy of it). A state saved in the overworld, or at the very start
//! of a battle (as `from_replay` makes them), then has the game build its battle data from the
//! changed Pokémon itself: stats with badge boosts, abilities that act on entry, everything. A state
//! saved after your Pokémon was sent out already holds its battle data; there [`prepare`] also
//! patches what still holds the old values (see [`Backend::patch_battle_lead`]).
//!
//! [`prepare`]: crate::prepare::prepare
//! [`Backend::patch_battle_lead`]: crate::backend::Backend::patch_battle_lead

use serde::{Deserialize, Serialize};

/// Your Pokémon as it is, or as it should be for a test. Stats, IVs and EVs are in the order HP,
/// Attack, Defense, Speed, Sp.Atk, Sp.Def. In Generations 1 and 2, IVs are DVs (0-15; the HP DV
/// follows from the others) and EVs are stat experience (0-65535); both keep one Special value,
/// shown in Sp.Atk and Sp.Def alike (and Generation 1 has a single Special stat too).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonConfig {
    /// Which Pokémon this is for (a config only applies to the same species).
    pub species: u16,
    /// 1-100. A changed level is written with the least experience it takes (unless `exp` is
    /// within it), so the game's own level-from-experience checks agree with it.
    pub level: u8,
    /// Experience points. Written as they are when they fall within `level` (from the least for
    /// that level to one short of the next); otherwise as [`exp_to_write`] says. `None` in
    /// changes saved before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp: Option<u32>,
    /// Max HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u16; 6],
    /// HP now, to start the battle hurt (for Overgrow, Blaze, Torrent, Swarm, Reversal, ...).
    /// Written as [`hp_to_write`] says. `None` in changes saved before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<u16>,
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    pub ivs: [u8; 6],
    pub evs: [u16; 6],
    /// Held item (0 for none; always 0 in Generation 1).
    pub item: u16,
    /// Ability id (Generations 3 and 4; 0 before).
    pub ability: u16,
    /// Nature (Generations 3 and 4), from the personality value. A new one is written as a new
    /// personality with it that keeps the gender, shininess and ability.
    #[serde(default)]
    pub nature: Option<u8>,
    /// Form (Generation 4; it can change base stats): shown, not changed.
    #[serde(default)]
    pub form: u8,
    /// Party slots (0-based) left out of the battle (HM users and the like): their HP is set to 0,
    /// so the battle cannot send them out. Never the slot of the Pokémon this config is for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub benched: Vec<u8>,
}

/// What a game lets you change, and the limits of each value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EditRules {
    pub generation: u8,
    /// Highest IV (15 for DVs, 31).
    pub iv_max: u8,
    /// Highest EV (65535 for stat experience, 255).
    pub ev_max: u16,
    /// The most EVs in total (510 from Generation 3 on).
    pub ev_total: Option<u32>,
    pub items: bool,
    pub abilities: bool,
    /// Any ability can be set (Generation 4 stores the ability itself); otherwise only one of the
    /// species' own (Generation 3 stores which of its two).
    pub any_ability: bool,
    /// Sp.Atk and Sp.Def are separate stats (Generation 2 on).
    pub split_special: bool,
}

impl EditRules {
    /// The most PP a move whose own PP are `pp` can have: with three PP Ups, a fifth of it each (at
    /// most 7 each in Generations 1 and 2, which keep PP in six bits).
    pub fn pp_max(&self, pp: u8) -> u8 {
        let ups = if self.uses_dvs() { (pp / 5).min(7) * 3 } else { (pp as u16 * 60 / 100) as u8 };
        pp.saturating_add(ups)
    }

    pub fn for_generation(generation: u8) -> EditRules {
        match generation {
            1 => EditRules { generation, iv_max: 15, ev_max: u16::MAX, ev_total: None, items: false, abilities: false, any_ability: false, split_special: false },
            2 => EditRules { generation, iv_max: 15, ev_max: u16::MAX, ev_total: None, items: true, abilities: false, any_ability: false, split_special: true },
            3 => EditRules { generation, iv_max: 31, ev_max: 255, ev_total: Some(510), items: true, abilities: true, any_ability: false, split_special: true },
            _ => EditRules { generation, iv_max: 31, ev_max: 255, ev_total: Some(510), items: true, abilities: true, any_ability: true, split_special: true },
        }
    }

    /// DVs: the HP DV is made of the low bits of the other four, and Special is one DV.
    pub fn uses_dvs(&self) -> bool {
        self.generation <= 2
    }
}

/// A Pokémon's gender, as the game works it out.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    Genderless,
}

impl Gender {
    pub fn symbol(self) -> &'static str {
        match self {
            Gender::Male => "♂",
            Gender::Female => "♀",
            Gender::Genderless => "—",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Gender::Male => "Male",
            Gender::Female => "Female",
            Gender::Genderless => "Genderless",
        }
    }
}

/// Generation 2's `GetGender`: the Attack DV (high nibble) and Speed DV (low nibble) against the
/// species' gender ratio byte, female when they are at most the ratio. Every ratio is a multiple
/// of 16 less one, so in effect only the Attack DV decides: female at 1 or less for 87.5% male
/// (31), 3 or less for 75% (63), 7 or less for 50% (127), 11 or less for 25% (191). 0 is always
/// male, 254 always female, 255 genderless.
pub fn gen2_gender(ratio: u8, atk_dv: u8, spe_dv: u8) -> Gender {
    match ratio {
        255 => Gender::Genderless,
        0 => Gender::Male,
        254 => Gender::Female,
        _ if ((atk_dv & 15) << 4 | (spe_dv & 15)) <= ratio => Gender::Female,
        _ => Gender::Male,
    }
}

/// The HP DV of Generations 1 and 2: the low bit of Attack, Defense, Speed and Special.
pub fn hp_dv(atk: u8, def: u8, spe: u8, spc: u8) -> u8 {
    ((atk & 1) << 3) | ((def & 1) << 2) | ((spe & 1) << 1) | (spc & 1)
}

impl MonConfig {
    /// Keep the values within what the game stores: level 1-100, the IV and EV limits, Generation
    /// 1 and 2's shared Special DV and stat experience and derived HP DV, and PP within what is
    /// stored (63 in Generations 1 and 2; 64 after, a 40 PP move with three PP Ups).
    pub fn normalize(&mut self, rules: &EditRules) {
        self.level = self.level.clamp(1, 100);
        for v in self.ivs.iter_mut() {
            *v = (*v).min(rules.iv_max);
        }
        for v in self.evs.iter_mut() {
            *v = (*v).min(rules.ev_max);
        }
        if rules.uses_dvs() {
            self.ivs[5] = self.ivs[4];
            self.evs[5] = self.evs[4];
            self.ivs[0] = hp_dv(self.ivs[1], self.ivs[2], self.ivs[3], self.ivs[4]);
        }
        if !rules.split_special {
            self.stats[5] = self.stats[4];
        }
        // HP now stays as set, even over a max HP that is lower for the moment (a lower level or
        // HP stat on the way to another): clamping it here kept the lower number after the max
        // went back up. It is clamped to the max HP where it is written ([`hp_to_write`]).
        if let Some(h) = self.hp.as_mut() {
            *h = (*h).max(1);
        }
        let pp_max = if rules.uses_dvs() { 63 } else { 64 };
        for (k, p) in self.pp.iter_mut().enumerate() {
            *p = if self.moves[k] == 0 { 0 } else { (*p).min(pp_max) };
        }
        if !rules.items {
            self.item = 0;
        }
        if !rules.abilities {
            self.ability = 0;
        }
    }

    /// What differs from `other`, in words ("Attack 120 -> 135, Ice Beam for Surf").
    pub fn changes(&self, other: &MonConfig, move_name: impl Fn(u16) -> String, item_name: impl Fn(u16) -> String, ability_name: impl Fn(u16) -> String) -> Vec<String> {
        const STATS: [&str; 6] = ["HP", "Atk", "Def", "Spe", "SpA", "SpD"];
        let mut out = Vec::new();
        if self.benched != other.benched {
            let slots: Vec<String> = self.benched.iter().map(|s| (s + 1).to_string()).collect();
            out.push(if slots.is_empty() { "whole party in".to_string() } else { format!("party slot {} left out", slots.join(", ")) });
        }
        if self.level != other.level {
            out.push(format!("level {} (was {})", self.level, other.level));
        }
        if let (Some(a), Some(b)) = (self.exp, other.exp)
            && a != b
        {
            out.push(format!("exp {a} (was {b})"));
        }
        if let (Some(a), Some(b)) = (self.hp, other.hp)
            && a != b
        {
            out.push(format!("HP now {a} (was {b})"));
        }
        for k in 0..4 {
            if self.moves[k] != other.moves[k] {
                out.push(format!("move {}: {} (was {})", k + 1, move_name(self.moves[k]), move_name(other.moves[k])));
            } else if self.pp[k] != other.pp[k] {
                out.push(format!("{} PP {} (was {})", move_name(self.moves[k]), self.pp[k], other.pp[k]));
            }
        }
        if self.item != other.item {
            out.push(format!("item {} (was {})", item_name(self.item), item_name(other.item)));
        }
        if self.ability != other.ability {
            out.push(format!("ability {} (was {})", ability_name(self.ability), ability_name(other.ability)));
        }
        for (what, a, b) in [("IV", self.ivs.map(|v| v as u16), other.ivs.map(|v| v as u16)), ("EV", self.evs, other.evs), ("", self.stats, other.stats)] {
            for k in 0..6 {
                if a[k] != b[k] {
                    let label = if what.is_empty() { STATS[k].to_string() } else { format!("{} {what}", STATS[k]) };
                    out.push(format!("{label} {} (was {})", a[k], b[k]));
                }
            }
        }
        out
    }
}

/// The HP now to write for `cfg` over a Pokémon that had `old_hp` of `old_max`: `cfg`'s own when
/// it was changed (within 1 and the new maximum), else full if it was full, else the old HP within
/// the new maximum.
pub fn hp_to_write(cfg: &MonConfig, old_hp: u16, old_max: u16) -> u16 {
    match cfg.hp {
        Some(h) if h != old_hp => h.clamp(1, cfg.stats[0].max(1)),
        _ if old_hp == old_max => cfg.stats[0],
        _ => old_hp.min(cfg.stats[0]),
    }
}

/// The experience to write for `cfg` over a Pokémon that had `old_level` and `old_exp`: `cfg`'s
/// own when it lies within `range` (the experience its level allows, if known), else the old
/// experience if the level is the same, else the least for the level.
pub fn exp_to_write(cfg: &MonConfig, old_level: u8, old_exp: u32, range: Option<(u32, u32)>) -> u32 {
    match (cfg.exp, range) {
        (Some(e), Some((lo, hi))) if (lo..=hi).contains(&e) => e,
        (Some(e), None) => e,
        _ if cfg.level == old_level => old_exp,
        (_, Some((lo, _))) => lo,
        (_, None) => old_exp,
    }
}

/// The names of the 25 natures, by number, and the stat each raises and lowers (indices into
/// Attack, Defense, Speed, Sp.Atk, Sp.Def; the same for both means neutral).
pub const NATURES: [&str; 25] = [
    "Hardy", "Lonely", "Brave", "Adamant", "Naughty", "Bold", "Docile", "Relaxed", "Impish", "Lax", "Timid", "Hasty", "Serious", "Jolly", "Naive", "Modest", "Mild",
    "Quiet", "Bashful", "Rash", "Calm", "Gentle", "Sassy", "Careful", "Quirky",
];

/// The stat a nature raises and the one it lowers (0 Attack .. 4 Sp.Def), or `None` if neutral.
pub fn nature_effect(nature: u8) -> Option<(usize, usize)> {
    let (up, down) = ((nature / 5) as usize, (nature % 5) as usize);
    (up != down).then_some((up, down))
}

/// How the games derive a battle stat from the party stat: as it is, a badge boost (x9/8, capped
/// at 999; Generations 1 and 2), burn (/2) and paralysis (/4), alone or together.
fn transforms() -> [fn(u16) -> u16; 6] {
    fn boost(v: u16) -> u16 {
        (v as u32 + v as u32 / 8).min(999) as u16
    }
    [|v| v, boost, |v| (v / 2).max(1), |v| (v / 4).max(1), |v| (boost(v) / 2).max(1), |v| (boost(v) / 4).max(1)]
}

/// The badge boosts your Pokémon gets in this battle: which badges are owned, and how the game
/// applies them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum BadgeBoosts {
    /// Red, Blue, Yellow (`ApplyBadgeStatBoosts`): Boulder, Thunder, Soul and Volcano Badges
    /// (bits 0, 2, 4, 6) boost Attack, Defense, Speed and Special by an eighth, capped at 999.
    /// Written into the battle stats when the battle starts.
    Gen1 { badges: u8 },
    /// Crystal (`BadgeStatBoosts`): Zephyr Attack, Mineral Defense, Plain Speed, Glacier Special
    /// Attack, by an eighth, capped at 999; Special Defense goes with Glacier by the game's bug
    /// (only when the boosted Special Attack leaves an odd `a`). Written into the battle stats.
    Crystal { johto: u8 },
    /// Generation 3 (`ShouldGetStatBadgeBoost`): badges 1, 5, 3 and 7 boost Attack, Defense,
    /// Speed and both Specials by a tenth, in the damage formula and turn order only (the battle
    /// stats stay as the party has them).
    Gen3 { badges: u8 },
}

impl BadgeBoosts {
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def with the boosts on (Generation 1: Special in both
    /// of the last two).
    pub fn apply(&self, s: [u16; 5]) -> [u16; 5] {
        let eighth = |v: u16| (v as u32 + v as u32 / 8).min(999) as u16;
        let tenth = |v: u16| (v as u32 * 110 / 100) as u16;
        let mut out = s;
        match *self {
            BadgeBoosts::Gen1 { badges } => {
                for i in 0..4 {
                    if badges & 1 << (2 * i) != 0 {
                        out[i] = eighth(s[i]);
                    }
                }
                out[4] = out[3];
            }
            BadgeBoosts::Crystal { johto } => {
                // ZEPHYR 0, PLAIN 2, MINERAL 4, GLACIER 6.
                for (i, bit) in [0, 4, 2, 6].into_iter().enumerate() {
                    if johto & 1 << bit != 0 {
                        out[i] = eighth(s[i]);
                    }
                }
                if johto & 1 << 6 != 0 {
                    // `BoostStat` leaves `a` = high byte - HIGH(999) - borrow, or LOW(999) (odd)
                    // when capped; `srl a` then decides Special Defense.
                    let v = s[3].wrapping_add(s[3] >> 3);
                    let (lo, hi) = (v as u8, (v >> 8) as u8);
                    let borrow = (lo < (999 & 0xff) as u8) as u8;
                    let capped = hi as u16 >= (999 >> 8) + borrow as u16;
                    let a = if capped { (999 & 0xff) as u8 } else { hi.wrapping_sub((999u16 >> 8) as u8).wrapping_sub(borrow) };
                    if a & 1 != 0 {
                        out[4] = eighth(s[4]);
                    }
                }
            }
            BadgeBoosts::Gen3 { badges } => {
                for (i, bit) in [0, 4, 2, 6, 6].into_iter().enumerate() {
                    if badges & 1 << bit != 0 {
                        out[i] = tenth(s[i]);
                    }
                }
            }
        }
        out
    }

    /// Whether the game writes the boosts into the battle stats (Generations 1 and 2).
    pub fn in_battle_stats(&self) -> bool {
        !matches!(self, BadgeBoosts::Gen3 { .. })
    }

    /// Whether any badge owned boosts a stat.
    pub fn any(&self) -> bool {
        match *self {
            BadgeBoosts::Gen1 { badges } | BadgeBoosts::Gen3 { badges } => badges & 0b0101_0101 != 0,
            BadgeBoosts::Crystal { johto } => johto & 0b0101_0101 != 0,
        }
    }
}

/// Whether `battle` is `party` as some battle would derive it.
fn derives(party: u16, battle: u16) -> bool {
    transforms().iter().any(|f| f(party) == battle)
}

/// A battle stat built from `old_party`, rebuilt for `new_party` the same way (a transform the
/// games use, else in proportion).
pub fn same_transform(old_party: u16, old_battle: u16, new_party: u16) -> u16 {
    if let Some(f) = transforms().iter().find(|f| f(old_party) == old_battle) {
        return f(new_party);
    }
    if old_party == 0 {
        return new_party;
    }
    (new_party as u64 * old_battle as u64 / old_party as u64).min(u16::MAX as u64) as u16
}

/// Your Pokémon's battle data, as far as a [`MonConfig`] touches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleLead {
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def as the battle uses them.
    pub stats: [u16; 5],
    pub moves: [u16; 4],
    /// PP left (without the PP Up bits).
    pub pp: [u8; 4],
    pub ivs: [u8; 6],
    pub item: u16,
    pub ability: u16,
}

/// What to change in battle data that was built before the change: every value that still holds
/// what `original` gave it (and not what `cfg` gives), rebuilt from `cfg`. `None` when the battle
/// data already came from `cfg` (the game built it after the change).
pub fn patch_battle(original: &MonConfig, cfg: &MonConfig, battle: &BattleLead) -> Option<BattleLead> {
    let mut out = battle.clone();
    if cfg.moves != original.moves && battle.moves == original.moves {
        out.moves = cfg.moves;
        out.pp = cfg.pp;
    } else if battle.moves == cfg.moves && cfg.pp != original.pp && battle.pp == original.pp {
        out.pp = cfg.pp;
    }
    if cfg.item != original.item && battle.item == original.item {
        out.item = cfg.item;
    }
    if cfg.ability != original.ability && battle.ability == original.ability {
        out.ability = cfg.ability;
    }
    if cfg.ivs != original.ivs && battle.ivs == original.ivs {
        out.ivs = cfg.ivs;
    }
    if cfg.level != original.level && battle.level == original.level {
        out.level = cfg.level;
    }
    if cfg.stats[0] != original.stats[0] && battle.max_hp == original.stats[0] {
        out.max_hp = cfg.stats[0];
        out.hp = if battle.hp == battle.max_hp { cfg.stats[0] } else { battle.hp.min(cfg.stats[0]) };
    }
    // HP now, set by hand, over the HP the battle copied from before.
    if let (Some(h), Some(was)) = (cfg.hp, original.hp)
        && h != was
        && battle.hp == was
    {
        out.hp = h.clamp(1, out.max_hp.max(1));
    }
    for k in 0..5 {
        let (was, now, b) = (original.stats[k + 1], cfg.stats[k + 1], battle.stats[k]);
        // Exactly the old party stat: rebuild it, even when it happens to be a transform of the
        // new one too (a Sp.Atk of 101 is 90 with a badge boost). Exactly the new one: leave it.
        if was != now && b != now && (b == was || !derives(now, b)) {
            out.stats[k] = same_transform(was, b, now);
        }
    }
    (out != *battle).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> MonConfig {
        MonConfig { species: 1, level: 50, exp: Some(125_000), stats: [100; 6], hp: Some(100), moves: [1, 2, 0, 0], pp: [10, 70, 5, 0], ivs: [31; 6], evs: [300; 6], item: 4, ability: 9, nature: None, form: 0, benched: Vec::new() }
    }

    #[test]
    fn experience_stays_within_the_level() {
        let range = Some((125_000, 132_650));
        let mut c = cfg();
        // Its own, within the level.
        c.exp = Some(130_000);
        assert_eq!(exp_to_write(&c, 50, 125_500, range), 130_000);
        // Outside it: the old experience for the same level, the least for a new one.
        c.exp = Some(140_000);
        assert_eq!(exp_to_write(&c, 50, 125_500, range), 125_500);
        assert_eq!(exp_to_write(&c, 49, 120_000, range), 125_000);
        // Not given (saved before it was kept).
        c.exp = None;
        assert_eq!(exp_to_write(&c, 50, 125_500, range), 125_500);
        assert_eq!(exp_to_write(&c, 52, 140_000, range), 125_000);
    }

    #[test]
    fn normalize_follows_each_generation() {
        let mut a = cfg();
        a.ivs = [0, 15, 14, 15, 9, 3];
        a.normalize(&EditRules::for_generation(1));
        assert_eq!((a.ivs, a.item, a.ability), ([hp_dv(15, 14, 15, 9), 15, 14, 15, 9, 9], 0, 0));
        assert_eq!((a.pp, a.stats[5]), ([10, 63, 0, 0], a.stats[4]));
        let mut b = cfg();
        b.normalize(&EditRules::for_generation(3));
        assert_eq!((b.evs, b.ivs, b.item, b.ability), ([255; 6], [31; 6], 4, 9));
        assert_eq!(hp_dv(15, 15, 15, 15), 15);
        assert_eq!(hp_dv(14, 14, 14, 14), 0);
    }

    #[test]
    fn badge_boosts_follow_each_game() {
        let s = [200, 300, 400, 100, 120];
        // Red: Boulder and Soul (Attack, Speed); Special copied into both.
        assert_eq!(BadgeBoosts::Gen1 { badges: 0b0001_0001 }.apply(s), [225, 300, 450, 100, 100]);
        assert_eq!(BadgeBoosts::Gen1 { badges: 0xff }.apply([900, 1, 1, 1, 1])[0], 999);
        // Crystal: Mineral (bit 4) is Defense, Plain (bit 2) Speed.
        assert_eq!(BadgeBoosts::Crystal { johto: 0b0001_0000 }.apply(s), [200, 337, 400, 100, 120]);
        assert_eq!(BadgeBoosts::Crystal { johto: 0b0000_0100 }.apply(s), [200, 300, 450, 100, 120]);
        // Glacier: Special Defense only when the boosted Special Attack leaves an odd `a`
        // (112: high byte 0, borrow 1, a = 0 - 3 - 1 = 0xFC, even; 300 -> 337 = 0x151: a = 1 - 3 - 1 = 0xFD, odd).
        assert_eq!(BadgeBoosts::Crystal { johto: 0b0100_0000 }.apply(s)[3..], [112, 120]);
        assert_eq!(BadgeBoosts::Crystal { johto: 0b0100_0000 }.apply([1, 1, 1, 300, 120])[3..], [337, 135]);
        // Generation 3: a tenth, badge 7 for both Specials, not in the battle stats.
        let g3 = BadgeBoosts::Gen3 { badges: 0b0101_0101 };
        assert_eq!(g3.apply(s), [220, 330, 440, 110, 132]);
        assert!(!g3.in_battle_stats() && g3.any() && !BadgeBoosts::Gen3 { badges: 0b1010_1010 }.any());
    }

    #[test]
    fn battle_stats_follow_the_games_transform() {
        // A badge boost (x9/8), burn (/2), paralysis (/4), and none.
        assert_eq!(same_transform(200, 225, 240), 270);
        assert_eq!(same_transform(200, 100, 240), 120);
        assert_eq!(same_transform(200, 50, 240), 60);
        assert_eq!(same_transform(200, 200, 240), 240);
        assert_eq!(same_transform(950, 999, 990), 999);
    }

    #[test]
    fn battle_data_is_patched_only_where_it_holds_the_old_values() {
        let original = cfg();
        let mut changed = cfg();
        changed.moves = [3, 2, 0, 0];
        changed.pp = [20, 63, 0, 0];
        changed.stats[1] = 120;
        changed.stats[0] = 110;
        changed.level = 52;
        let stale = BattleLead { level: 50, hp: 100, max_hp: 100, stats: [112, 100, 100, 100, 100], moves: [1, 2, 0, 0], pp: [10, 63, 0, 0], ivs: [31; 6], item: 4, ability: 9 };
        let p = patch_battle(&original, &changed, &stale).unwrap();
        assert_eq!((p.moves, p.pp, p.max_hp, p.hp, p.stats[0], p.level), ([3, 2, 0, 0], [20, 63, 0, 0], 110, 110, 135, 52));
        // Built by the game after the change: nothing to do.
        let fresh = BattleLead { level: 52, hp: 110, max_hp: 110, stats: [135, 100, 100, 100, 100], moves: [3, 2, 0, 0], pp: [20, 63, 0, 0], ivs: [31; 6], item: 4, ability: 9 };
        assert_eq!(patch_battle(&original, &changed, &fresh), None);
    }

    /// A new nature on a state saved after the send-out: the battle's old Sp.Atk (101) is also
    /// the new one (90) with a badge boost, but it is exactly the old party stat, so it is rebuilt.
    /// And a fresh battle stat that is a transform of the old one is still left alone.
    #[test]
    fn a_stat_that_is_the_old_one_exactly_is_rebuilt() {
        let mut original = cfg();
        original.stats = [200, 170, 101, 59, 101, 155];
        let mut changed = original.clone();
        changed.stats[1] = 170;
        changed.stats[4] = 90;
        let stale = BattleLead { level: 50, hp: 200, max_hp: 200, stats: [170, 101, 59, 101, 155], moves: [1, 2, 0, 0], pp: [10, 70, 5, 0], ivs: [31; 6], item: 4, ability: 9 };
        assert_eq!(patch_battle(&original, &changed, &stale).unwrap().stats, [170, 101, 59, 90, 155]);
        // Built by the game: Attack 80 -> 90 (90 is 80 with a badge boost); nothing to do.
        let mut was = cfg();
        was.stats[1] = 80;
        let mut now = was.clone();
        now.stats[1] = 90;
        let fresh = BattleLead { level: 50, hp: 100, max_hp: 100, stats: [90, 100, 100, 100, 100], moves: [1, 2, 0, 0], pp: [10, 70, 5, 0], ivs: [31; 6], item: 4, ability: 9 };
        assert_eq!(patch_battle(&was, &now, &fresh), None);
    }

    /// Issue 44: HP now set by hand is written within 1 and the maximum; left alone, full HP
    /// follows a new maximum and a hurt one is kept within it.
    #[test]
    fn hp_now() {
        let mut c = cfg();
        assert_eq!(hp_to_write(&c, 100, 100), 100);
        c.stats[0] = 120;
        assert_eq!(hp_to_write(&c, 100, 100), 120, "full stays full");
        c.hp = Some(60);
        assert_eq!(hp_to_write(&c, 60, 100), 60, "hurt stays hurt");
        c.hp = Some(40);
        assert_eq!(hp_to_write(&c, 100, 100), 40);
        c.hp = Some(500);
        assert_eq!(hp_to_write(&c, 100, 100), 120);
        c.hp = Some(0);
        assert_eq!(hp_to_write(&c, 100, 100), 1, "never fainted");
        c.normalize(&EditRules::for_generation(3));
        assert_eq!(c.hp, Some(1));
        // A max HP lower for the moment (the level lowered, then raised again) leaves HP now as
        // it was: full stays full, a hurt or hand-set one keeps its number.
        for (hp, want) in [(100, 120), (60, 60)] {
            let mut c = cfg();
            c.hp = Some(hp);
            c.stats[0] = 30;
            c.normalize(&EditRules::for_generation(3));
            assert_eq!(hp_to_write(&c, hp, 100), 30);
            c.stats[0] = 120;
            c.normalize(&EditRules::for_generation(3));
            assert_eq!(hp_to_write(&c, hp, 100), want);
        }

        // A battle built before the change: its HP follows.
        let original = cfg();
        let mut changed = original.clone();
        changed.hp = Some(33);
        let built = BattleLead { level: 50, hp: 100, max_hp: 100, stats: [100; 5], moves: [1, 2, 0, 0], pp: [10, 70, 5, 0], ivs: [31; 6], item: 4, ability: 9 };
        assert_eq!(patch_battle(&original, &changed, &built).map(|b| b.hp), Some(33));
        // Built after it: nothing to patch.
        let after = BattleLead { hp: 33, ..built };
        assert_eq!(patch_battle(&original, &changed, &after), None);
    }

    #[test]
    fn natures() {
        assert_eq!(NATURES[3], "Adamant");
        assert_eq!(nature_effect(3), Some((0, 3)));
        assert_eq!(nature_effect(12), None);
    }
}

#[cfg(test)]
mod gender_tests {
    use super::{Gender, gen2_gender};

    #[test]
    fn gen2_gender_follows_the_attack_dv() {
        // (ratio, highest female Attack DV)
        for (ratio, last_female) in [(31u8, 1u8), (63, 3), (127, 7), (191, 11)] {
            for atk in 0..16 {
                for spe in [0, 15] {
                    let want = if atk <= last_female { Gender::Female } else { Gender::Male };
                    assert_eq!(gen2_gender(ratio, atk, spe), want, "ratio {ratio} atk {atk} spe {spe}");
                }
            }
        }
        assert_eq!(gen2_gender(0, 0, 0), Gender::Male);
        assert_eq!(gen2_gender(254, 15, 15), Gender::Female);
        assert_eq!(gen2_gender(255, 0, 0), Gender::Genderless);
    }
}
