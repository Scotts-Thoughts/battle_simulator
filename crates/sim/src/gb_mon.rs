//! A Game Boy Pokémon's party and battle structs as a [`MonConfig`] (Generations 1 and 2 differ
//! only in where each field sits, and in Generation 2's held item and split Special).

use crate::edit::{BattleLead, MonConfig, hp_dv};

/// Where the fields sit (big-endian words throughout).
pub struct Layout {
    pub party_len: usize,
    pub item: Option<usize>,
    pub moves: usize,
    /// Experience (three bytes).
    pub exp: usize,
    /// Stat experience: HP, Attack, Defense, Speed, Special.
    pub stat_exp: usize,
    pub dvs: usize,
    /// Low six bits PP, high two PP Ups.
    pub pp: usize,
    pub level: usize,
    /// Generation 1 keeps a second copy of the level (the box struct's).
    pub box_level: Option<usize>,
    pub hp: usize,
    pub max_hp: usize,
    /// Attack, Defense, Speed, then Special (Generation 1) or Sp.Atk and Sp.Def.
    pub stats: usize,
    pub battle_len: usize,
    pub b_item: Option<usize>,
    pub b_moves: usize,
    pub b_dvs: usize,
    pub b_level: usize,
    pub b_pp: usize,
    pub b_hp: usize,
    pub b_max_hp: usize,
    pub b_stats: usize,
    /// Generation 2 keeps Sp.Atk and Sp.Def apart.
    pub split_special: bool,
}

/// `party_mon` (Generation 1).
pub const GEN1: Layout = Layout {
    party_len: 44,
    item: None,
    moves: 8,
    exp: 14,
    stat_exp: 17,
    dvs: 27,
    pp: 29,
    level: 33,
    box_level: Some(3),
    hp: 1,
    max_hp: 34,
    stats: 36,
    battle_len: 29,
    b_item: None,
    b_moves: 8,
    b_dvs: 12,
    b_level: 14,
    b_pp: 25,
    b_hp: 1,
    b_max_hp: 15,
    b_stats: 17,
    split_special: false,
};

/// `party_struct` / `battle_struct` (Crystal).
pub const GEN2: Layout = Layout {
    party_len: 48,
    item: Some(1),
    moves: 2,
    exp: 8,
    stat_exp: 11,
    dvs: 21,
    pp: 23,
    level: 31,
    box_level: None,
    hp: 34,
    max_hp: 36,
    stats: 38,
    battle_len: 32,
    b_item: Some(1),
    b_moves: 2,
    b_dvs: 6,
    b_level: 13,
    b_pp: 8,
    b_hp: 16,
    b_max_hp: 18,
    b_stats: 20,
    split_special: true,
};

fn w(b: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([b[i], b[i + 1]])
}

fn put(b: &mut [u8], i: usize, v: u16) {
    b[i..i + 2].copy_from_slice(&v.to_be_bytes());
}

/// DVs as IVs: HP (derived), Attack, Defense, Speed, Special, Special.
fn ivs_of(dvs: [u8; 2]) -> [u8; 6] {
    let (atk, def, spe, spc) = (dvs[0] >> 4, dvs[0] & 15, dvs[1] >> 4, dvs[1] & 15);
    [hp_dv(atk, def, spe, spc), atk, def, spe, spc, spc]
}

fn dvs_of(ivs: &[u8; 6]) -> [u8; 2] {
    [(ivs[1] & 15) << 4 | (ivs[2] & 15), (ivs[3] & 15) << 4 | (ivs[4] & 15)]
}

/// Attack, Defense, Speed, Sp.Atk, Sp.Def from a struct's stats.
fn five(b: &[u8], at: usize, split: bool) -> [u16; 5] {
    let spd = if split { w(b, at + 8) } else { w(b, at + 6) };
    [w(b, at), w(b, at + 2), w(b, at + 4), w(b, at + 6), spd]
}

fn put_five(b: &mut [u8], at: usize, split: bool, s: [u16; 5]) {
    for (k, v) in s.iter().take(if split { 5 } else { 4 }).enumerate() {
        put(b, at + k * 2, *v);
    }
}

/// New PP bytes: the PP Ups stay with a move that stays.
fn pp_bytes(old_bytes: &[u8], old_moves: &[u16; 4], moves: &[u16; 4], pp: &[u8; 4]) -> [u8; 4] {
    std::array::from_fn(|k| if moves[k] == 0 { 0 } else if moves[k] == old_moves[k] { (old_bytes[k] & 0xC0) | (pp[k] & 0x3F) } else { pp[k] & 0x3F })
}

pub fn read_party(b: &[u8], l: &Layout) -> MonConfig {
    let s = five(b, l.stats, l.split_special);
    let e = |k: usize| w(b, l.stat_exp + k * 2);
    MonConfig {
        species: b[0] as u16,
        level: b[l.level],
        exp: Some(u32::from_be_bytes([0, b[l.exp], b[l.exp + 1], b[l.exp + 2]])),
        stats: [w(b, l.max_hp), s[0], s[1], s[2], s[3], s[4]],
        hp: Some(w(b, l.hp)),
        moves: std::array::from_fn(|k| b[l.moves + k] as u16),
        pp: std::array::from_fn(|k| b[l.pp + k] & 0x3F),
        ivs: ivs_of([b[l.dvs], b[l.dvs + 1]]),
        evs: [e(0), e(1), e(2), e(3), e(4), e(4)],
        item: l.item.map(|i| b[i] as u16).unwrap_or(0),
        ability: 0,
        nature: None,
        form: 0,
        benched: Vec::new(),
    }
}

/// Write `cfg` over a party struct, with `exp` experience points (see
/// [`crate::edit::exp_to_write`]), and HP now as [`crate::edit::hp_to_write`] says.
pub fn write_party(b: &mut [u8], l: &Layout, cfg: &MonConfig, exp: u32) {
    let old = read_party(b, l);
    if cfg.level != old.level {
        b[l.level] = cfg.level;
        if let Some(i) = l.box_level {
            b[i] = cfg.level;
        }
    }
    b[l.exp..l.exp + 3].copy_from_slice(&exp.min(0xFF_FFFF).to_be_bytes()[1..]);
    if let Some(i) = l.item {
        b[i] = cfg.item as u8;
    }
    let pp = pp_bytes(&b[l.pp..l.pp + 4], &old.moves, &cfg.moves, &cfg.pp);
    for k in 0..4 {
        b[l.moves + k] = cfg.moves[k] as u8;
        b[l.pp + k] = pp[k];
    }
    for k in 0..5 {
        put(b, l.stat_exp + k * 2, cfg.evs[k]);
    }
    let dvs = dvs_of(&cfg.ivs);
    b[l.dvs..l.dvs + 2].copy_from_slice(&dvs);
    let hp = w(b, l.hp);
    put(b, l.hp, crate::edit::hp_to_write(cfg, hp, old.stats[0]));
    put(b, l.max_hp, cfg.stats[0]);
    put_five(b, l.stats, l.split_special, [cfg.stats[1], cfg.stats[2], cfg.stats[3], cfg.stats[4], cfg.stats[5]]);
}

pub fn read_battle(b: &[u8], l: &Layout) -> BattleLead {
    BattleLead {
        level: b[l.b_level],
        hp: w(b, l.b_hp),
        max_hp: w(b, l.b_max_hp),
        stats: five(b, l.b_stats, l.split_special),
        moves: std::array::from_fn(|k| b[l.b_moves + k] as u16),
        pp: std::array::from_fn(|k| b[l.b_pp + k] & 0x3F),
        ivs: ivs_of([b[l.b_dvs], b[l.b_dvs + 1]]),
        item: l.b_item.map(|i| b[i] as u16).unwrap_or(0),
        ability: 0,
    }
}

pub fn write_battle(b: &mut [u8], l: &Layout, lead: &BattleLead) {
    let old = read_battle(b, l);
    if let Some(i) = l.b_item {
        b[i] = lead.item as u8;
    }
    let pp = pp_bytes(&b[l.b_pp..l.b_pp + 4], &old.moves, &lead.moves, &lead.pp);
    for k in 0..4 {
        b[l.b_moves + k] = lead.moves[k] as u8;
        b[l.b_pp + k] = pp[k];
    }
    let dvs = dvs_of(&lead.ivs);
    b[l.b_dvs..l.b_dvs + 2].copy_from_slice(&dvs);
    b[l.b_level] = lead.level;
    put(b, l.b_hp, lead.hp);
    put(b, l.b_max_hp, lead.max_hp);
    put_five(b, l.b_stats, l.split_special, lead.stats);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn party_structs_round_trip() {
        for l in [&GEN1, &GEN2] {
            let mut b = vec![0u8; l.party_len];
            b[0] = 25;
            b[l.level] = 50;
            b[l.moves] = 85;
            b[l.pp] = 0xC0 | 15;
            put(&mut b, l.hp, 100);
            put(&mut b, l.max_hp, 100);
            let mut cfg = read_party(&b, l);
            cfg.moves = [85, 87, 0, 0];
            cfg.pp = [10, 16, 0, 0];
            cfg.ivs = [0, 15, 14, 13, 12, 12];
            cfg.evs = [1, 2, 3, 4, 5, 5];
            cfg.stats = [120, 1, 2, 3, 4, if l.split_special { 6 } else { 4 }];
            cfg.level = 52;
            write_party(&mut b, l, &cfg, 140_608);
            let back = read_party(&b, l);
            assert_eq!((back.level, &b[l.exp..l.exp + 3], back.exp), (52, &[0x02, 0x25, 0x40][..], Some(140_608)));
            assert!(l.box_level.is_none_or(|i| b[i] == 52));
            assert_eq!(back.ivs, [hp_dv(15, 14, 13, 12), 15, 14, 13, 12, 12]);
            assert_eq!((back.moves, back.pp, back.evs, back.stats), (cfg.moves, cfg.pp, cfg.evs, cfg.stats));
            // The PP Ups stay with the move that stayed; full HP stays full.
            assert_eq!((b[l.pp] & 0xC0, w(&b, l.hp)), (0xC0, 120));
        }
    }
}
