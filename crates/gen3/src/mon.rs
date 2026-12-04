//! `struct Pokemon` (100 bytes): the party's data, with the 48-byte "secure" part split into four
//! 12-byte substructures (growth, attacks, EVs, misc) in an order set by the personality value and
//! XOR-encrypted with `personality ^ otId`. Some builds (the stp patches among them) store the
//! substructures in plain text and in a fixed order; [`Codec`] says which, read from the build's
//! own code. Reading decodes; building encodes and fills in the checksum and the stats, so the
//! game accepts the result as its own.

use crate::rom::RomData;
use crate::syms::Syms;

pub const MON_SIZE: usize = 100;
pub const SECURE_SIZE: usize = 48;

/// Substructure order for `personality % 24`: the position of growth (G), attacks (A), EVs (E) and
/// misc (M) in the secure block.
const ORDERS: [[u8; 4]; 24] = [
    *b"GAEM", *b"GAME", *b"GEAM", *b"GEMA", *b"GMAE", *b"GMEA", *b"AGEM", *b"AGME", *b"AEGM", *b"AEMG", *b"AMGE", *b"AMEG",
    *b"EGAM", *b"EGMA", *b"EAGM", *b"EAMG", *b"EMGA", *b"EMAG", *b"MGAE", *b"MGEA", *b"MAGE", *b"MAEG", *b"MEGA", *b"MEAG",
];

/// How a build stores the secure part of a Pokémon.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Codec {
    /// XOR-encrypted with `personality ^ otId`.
    pub encrypted: bool,
    /// Substructures ordered by `personality % 24` (else always growth, attacks, EVs, misc).
    pub shuffled: bool,
}

impl Codec {
    /// The retail games.
    pub const RETAIL: Codec = Codec { encrypted: true, shuffled: true };
    /// Plain text in a fixed order.
    pub const PLAIN: Codec = Codec { encrypted: false, shuffled: false };

    /// From the build's code: `DecryptBoxMon` is an empty function (`bx lr`, 2 bytes) when the
    /// encryption is gone, and `GetSubstruct` a few instructions instead of a 24-way switch when the
    /// order is fixed. Retail when the symbols are missing.
    pub fn detect(syms: &Syms) -> Codec {
        let size = |name: &str| syms.get_in(name, "pokemon.o").or_else(|| syms.get(name)).map(|s| s.size);
        Codec {
            encrypted: size("DecryptBoxMon").is_none_or(|n| n > 4),
            shuffled: size("GetSubstruct").is_none_or(|n| n > 0x100),
        }
    }

    fn key(self, personality: u32, ot_id: u32) -> u32 {
        if self.encrypted { personality ^ ot_id } else { 0 }
    }

    /// Offset in the secure block of substructure `which` (b'G', b'A', b'E' or b'M').
    fn sub_offset(self, personality: u32, which: u8) -> usize {
        let order = if self.shuffled { ORDERS[(personality % 24) as usize] } else { ORDERS[0] };
        order.iter().position(|&c| c == which).unwrap() * 12
    }
}

/// A party member, decrypted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mon {
    pub personality: u32,
    pub ot_id: u32,
    pub nickname: [u8; 10],
    pub species: u16,
    pub item: u16,
    pub experience: u32,
    pub pp_bonuses: u8,
    pub friendship: u8,
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub evs: [u8; 6],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub ivs: [u8; 6],
    pub is_egg: bool,
    pub ability_num: u8,
    pub status: u32,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u16; 5],
    /// The checksum stored matches the decrypted data.
    pub checksum_ok: bool,
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn checksum(secure: &[u8]) -> u16 {
    secure.chunks_exact(2).fold(0u16, |acc, w| acc.wrapping_add(u16::from_le_bytes([w[0], w[1]])))
}

fn crypt(secure: &mut [u8], key: u32) {
    for w in secure.chunks_exact_mut(4) {
        let v = u32::from_le_bytes([w[0], w[1], w[2], w[3]]) ^ key;
        w.copy_from_slice(&v.to_le_bytes());
    }
}

impl Mon {
    /// Read and decode a 100-byte `struct Pokemon`.
    pub fn read(b: &[u8], codec: Codec) -> Mon {
        let personality = le32(b, 0);
        let ot_id = le32(b, 4);
        let mut secure = b[32..32 + SECURE_SIZE].to_vec();
        crypt(&mut secure, codec.key(personality, ot_id));
        let g = codec.sub_offset(personality, b'G');
        let a = codec.sub_offset(personality, b'A');
        let e = codec.sub_offset(personality, b'E');
        let m = codec.sub_offset(personality, b'M');
        let ivs_word = le32(&secure, m + 4);
        let iv = |shift: u32| ((ivs_word >> shift) & 0x1f) as u8;
        let mut nickname = [0u8; 10];
        nickname.copy_from_slice(&b[8..18]);
        Mon {
            personality,
            ot_id,
            nickname,
            species: le16(&secure, g),
            item: le16(&secure, g + 2),
            experience: le32(&secure, g + 4),
            pp_bonuses: secure[g + 8],
            friendship: secure[g + 9],
            moves: [le16(&secure, a), le16(&secure, a + 2), le16(&secure, a + 4), le16(&secure, a + 6)],
            pp: [secure[a + 8], secure[a + 9], secure[a + 10], secure[a + 11]],
            evs: [secure[e], secure[e + 1], secure[e + 2], secure[e + 3], secure[e + 4], secure[e + 5]],
            ivs: [iv(0), iv(5), iv(10), iv(15), iv(20), iv(25)],
            is_egg: ivs_word >> 30 & 1 != 0,
            ability_num: (ivs_word >> 31) as u8,
            status: le32(b, 80),
            level: b[84],
            hp: le16(b, 86),
            max_hp: le16(b, 88),
            stats: [le16(b, 90), le16(b, 92), le16(b, 94), le16(b, 96), le16(b, 98)],
            checksum_ok: checksum(&secure) == le16(b, 28),
        }
    }
}

/// Generation 3 stat formula. `nature_tenths` is 11, 10 or 9.
pub fn calc_stat(base: u8, iv: u8, ev: u8, level: u8, is_hp: bool, nature_tenths: u32) -> u16 {
    let core = (2 * base as u32 + iv as u32 + ev as u32 / 4) * level as u32 / 100;
    if is_hp {
        if base == 1 {
            return 1; // Shedinja
        }
        (core + level as u32 + 10) as u16
    } else {
        ((core + 5) * nature_tenths / 10) as u16
    }
}

/// What to build.
#[derive(Clone, Debug)]
pub struct NewMon {
    pub species: u16,
    pub level: u8,
    pub moves: [u16; 4],
    pub item: u16,
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub ivs: [u8; 6],
    pub evs: [u8; 6],
    pub friendship: u8,
    /// Which of the species' two abilities.
    pub ability_num: u8,
    pub hp: Option<u16>,
    pub status: u32,
    pub ot_id: u32,
    pub ot_name: [u8; 7],
    pub nickname: [u8; 10],
    /// The game's language byte (2 = English).
    pub language: u8,
    /// The "modern fateful encounter" ribbon bit, without which Emerald's Mew and Deoxys disobey.
    pub fateful_encounter: bool,
}

/// A personality with a neutral nature (Hardy, 0) whose substructure order and gender do not
/// matter: the lowest multiple of 25 at or above `seed`.
pub fn neutral_personality(seed: u32) -> u32 {
    seed - seed % 25
}

/// Build a 100-byte `struct Pokemon` the game will accept as its own (encoded as `codec` says,
/// checksum and stats filled in; the nature comes from `personality`).
pub fn build(rom: &RomData, m: &NewMon, personality: u32, codec: Codec) -> Vec<u8> {
    let info = &rom.species[m.species as usize];
    let mut out = vec![0u8; MON_SIZE];
    out[0..4].copy_from_slice(&personality.to_le_bytes());
    out[4..8].copy_from_slice(&m.ot_id.to_le_bytes());
    out[8..18].copy_from_slice(&m.nickname);
    out[18] = m.language;
    out[19] = 0b0000_0010; // hasSpecies
    out[20..27].copy_from_slice(&m.ot_name);

    let mut secure = [0u8; SECURE_SIZE];
    let g = codec.sub_offset(personality, b'G');
    let a = codec.sub_offset(personality, b'A');
    let e = codec.sub_offset(personality, b'E');
    let mi = codec.sub_offset(personality, b'M');
    secure[g..g + 2].copy_from_slice(&m.species.to_le_bytes());
    secure[g + 2..g + 4].copy_from_slice(&m.item.to_le_bytes());
    secure[g + 4..g + 8].copy_from_slice(&rom.exp_at_level(info.growth_rate, m.level).to_le_bytes());
    secure[g + 9] = m.friendship;
    for (k, &mv) in m.moves.iter().enumerate() {
        secure[a + k * 2..a + k * 2 + 2].copy_from_slice(&mv.to_le_bytes());
        secure[a + 8 + k] = if mv == 0 { 0 } else { rom.moves.get(mv as usize).map(|d| d.pp).unwrap_or(0) };
    }
    secure[e..e + 6].copy_from_slice(&m.evs);
    // Met at level 5 in a Poké Ball (only cosmetic).
    secure[mi + 2..mi + 4].copy_from_slice(&((5u16) | (4 << 11)).to_le_bytes());
    let ivs_word = m.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 0x1f) << (k * 5))) | ((m.ability_num as u32 & 1) << 31);
    secure[mi + 4..mi + 8].copy_from_slice(&ivs_word.to_le_bytes());
    if m.fateful_encounter {
        secure[mi + 8..mi + 12].copy_from_slice(&(1u32 << 31).to_le_bytes());
    }
    out[28..30].copy_from_slice(&checksum(&secure).to_le_bytes());
    crypt(&mut secure, codec.key(personality, m.ot_id));
    out[32..32 + SECURE_SIZE].copy_from_slice(&secure);

    let s = |i: usize| calc_stat(info.stats[i], m.ivs[i], m.evs[i], m.level, i == 0, 10);
    let max_hp = s(0);
    out[80..84].copy_from_slice(&m.status.to_le_bytes());
    out[84] = m.level;
    out[86..88].copy_from_slice(&m.hp.unwrap_or(max_hp).min(max_hp).to_le_bytes());
    out[88..90].copy_from_slice(&max_hp.to_le_bytes());
    for (k, i) in [1, 2, 3, 4, 5].into_iter().enumerate() {
        out[90 + k * 2..92 + k * 2].copy_from_slice(&s(i).to_le_bytes());
    }
    out
}

/// What [`rewrite`] changes in a Pokémon's secure part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecureEdit {
    pub item: u16,
    pub experience: u32,
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub evs: [u8; 6],
    pub ivs: [u8; 6],
    /// Which of the species' two abilities.
    pub ability_num: u8,
    /// PP Ups, two bits per move slot.
    pub pp_bonuses: u8,
}

/// Change a 100-byte `struct Pokemon` in place: decode its secure part, set what `e` holds, and
/// encode it again with a new checksum (the party stats, outside the secure part, are the
/// caller's).
pub fn rewrite(b: &mut [u8], codec: Codec, e: &SecureEdit) {
    let personality = le32(b, 0);
    let ot_id = le32(b, 4);
    let key = codec.key(personality, ot_id);
    let mut secure = b[32..32 + SECURE_SIZE].to_vec();
    crypt(&mut secure, key);
    let g = codec.sub_offset(personality, b'G');
    let a = codec.sub_offset(personality, b'A');
    let ev = codec.sub_offset(personality, b'E');
    let m = codec.sub_offset(personality, b'M');
    secure[g + 2..g + 4].copy_from_slice(&e.item.to_le_bytes());
    secure[g + 4..g + 8].copy_from_slice(&e.experience.to_le_bytes());
    secure[g + 8] = e.pp_bonuses;
    for k in 0..4 {
        secure[a + k * 2..a + k * 2 + 2].copy_from_slice(&e.moves[k].to_le_bytes());
        secure[a + 8 + k] = e.pp[k];
    }
    secure[ev..ev + 6].copy_from_slice(&e.evs);
    let old = le32(&secure, m + 4);
    let ivs = e.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 0x1f) << (k * 5)));
    let word = ivs | (old & (1 << 30)) | ((e.ability_num as u32 & 1) << 31);
    secure[m + 4..m + 8].copy_from_slice(&word.to_le_bytes());
    b[28..30].copy_from_slice(&checksum(&secure).to_le_bytes());
    crypt(&mut secure, key);
    b[32..32 + SECURE_SIZE].copy_from_slice(&secure);
}

/// Make a 100-byte `struct Pokemon` a `species` instead, in place: the species and `experience`
/// in its secure part (re-checksummed), the first of the species' abilities (`ability_num` 0),
/// and `nickname`. The rest stays, the personality (nature, gender) included; the party stats
/// are the caller's.
pub fn set_species(b: &mut [u8], codec: Codec, species: u16, experience: u32, nickname: [u8; 10]) {
    let personality = le32(b, 0);
    let ot_id = le32(b, 4);
    let key = codec.key(personality, ot_id);
    let mut secure = b[32..32 + SECURE_SIZE].to_vec();
    crypt(&mut secure, key);
    let g = codec.sub_offset(personality, b'G');
    let m = codec.sub_offset(personality, b'M');
    secure[g..g + 2].copy_from_slice(&species.to_le_bytes());
    secure[g + 4..g + 8].copy_from_slice(&experience.to_le_bytes());
    let word = le32(&secure, m + 4) & !(1 << 31);
    secure[m + 4..m + 8].copy_from_slice(&word.to_le_bytes());
    b[28..30].copy_from_slice(&checksum(&secure).to_le_bytes());
    crypt(&mut secure, key);
    b[32..32 + SECURE_SIZE].copy_from_slice(&secure);
    b[8..18].copy_from_slice(&nickname);
}

/// A personality with `nature` (`personality % 25`) that keeps `old`'s low byte (gender) and
/// whether it is shiny for `ot_id`: the nearest such value above `old`'s high bits. The ability is
/// stored on its own (Generation 3's ability bit, Generation 4's ability), so it stays too.
pub fn personality_with_nature(old: u32, ot_id: u32, nature: u8) -> u32 {
    let shiny = |p: u32| ((ot_id >> 16) ^ (ot_id & 0xFFFF) ^ (p >> 16) ^ (p & 0xFFFF)) < 8;
    let was_shiny = shiny(old);
    let low = old & 0xFF;
    let start = old >> 8;
    (0u32..0x0100_0000)
        .map(|k| (start.wrapping_add(k) & 0x00FF_FFFF) << 8 | low)
        .find(|&p| p % 25 == nature as u32 % 25 && shiny(p) == was_shiny)
        .unwrap_or(old)
}

/// Give a 100-byte `struct Pokemon` a new personality, in place: the secure part re-ordered and
/// encrypted for it (same checksum, the data unchanged).
pub fn set_personality(b: &mut [u8], codec: Codec, personality: u32) {
    let old = le32(b, 0);
    let ot_id = le32(b, 4);
    let mut secure = b[32..32 + SECURE_SIZE].to_vec();
    crypt(&mut secure, codec.key(old, ot_id));
    let mut moved = vec![0u8; SECURE_SIZE];
    for which in [b'G', b'A', b'E', b'M'] {
        let (from, to) = (codec.sub_offset(old, which), codec.sub_offset(personality, which));
        moved[to..to + 12].copy_from_slice(&secure[from..from + 12]);
    }
    crypt(&mut moved, codec.key(personality, ot_id));
    b[32..32 + SECURE_SIZE].copy_from_slice(&moved);
    b[0..4].copy_from_slice(&personality.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewritten_mons_read_back() {
        for (codec, personality) in [(Codec::RETAIL, 0x1234_5679u32), (Codec::RETAIL, 23), (Codec::PLAIN, 77)] {
            let info = crate::rom::SpeciesInfo { stats: [50; 6], types: [0, 0], catch_rate: 45, exp_yield: 64, gender_ratio: 127, friendship: 70, growth_rate: 0, abilities: [1, 2] };
            let rom = RomData { species: vec![info; 300], exp_tables: vec![(0..=100).map(|l| l * l * l).collect(); 6], ..Default::default() };
            let m = NewMon {
                species: 280,
                level: 30,
                moves: [33, 45, 0, 0],
                item: 12,
                ivs: [1, 2, 3, 4, 5, 6],
                evs: [0; 6],
                friendship: 70,
                ability_num: 0,
                hp: None,
                status: 0,
                ot_id: 0xBEEF_0042,
                ot_name: [0xFF; 7],
                nickname: [0xFF; 10],
                language: 2,
                fateful_encounter: false,
            };
            let mut b = build(&rom, &m, personality, codec);
            let e = SecureEdit { item: 200, experience: 30_000, moves: [94, 33, 57, 0], pp: [10, 35, 15, 0], evs: [252, 0, 4, 252, 0, 2], ivs: [31, 30, 29, 28, 27, 26], ability_num: 1, pp_bonuses: 0b11 };
            rewrite(&mut b, codec, &e);
            let r = Mon::read(&b, codec);
            assert!(r.checksum_ok, "{codec:?}");
            assert_eq!((r.species, r.item, r.moves, r.pp, r.evs, r.ivs, r.ability_num), (280, 200, e.moves, e.pp, e.evs, e.ivs, 1), "{codec:?}");
            assert_eq!((r.experience, r.friendship, r.level, r.pp_bonuses), (30_000, 70, 30, 0b11));
        }
    }

    #[test]
    fn a_new_species_reads_back() {
        for (codec, personality) in [(Codec::RETAIL, 0x1234_5679u32), (Codec::PLAIN, 77)] {
            let info = crate::rom::SpeciesInfo { stats: [50; 6], types: [0, 0], catch_rate: 45, exp_yield: 64, gender_ratio: 127, friendship: 70, growth_rate: 0, abilities: [1, 2] };
            let rom = RomData { species: vec![info; 300], exp_tables: vec![(0..=100).map(|l| l * l * l).collect(); 6], ..Default::default() };
            let m = NewMon { species: 280, level: 30, moves: [33, 45, 0, 0], item: 12, ivs: [1, 2, 3, 4, 5, 6], evs: [0; 6], friendship: 70, ability_num: 1, hp: None, status: 0, ot_id: 0xBEEF_0042, ot_name: [0xFF; 7], nickname: [0xFF; 10], language: 2, fateful_encounter: false };
            let mut b = build(&rom, &m, personality, codec);
            set_species(&mut b, codec, 25, 9_000, [0xBB; 10]);
            let r = Mon::read(&b, codec);
            assert!(r.checksum_ok, "{codec:?}");
            assert_eq!((r.species, r.experience, r.ability_num, r.moves, r.ivs, r.item, r.nickname), (25, 9_000, 0, m.moves, m.ivs, 12, [0xBB; 10]), "{codec:?}");
        }
    }

    #[test]
    fn a_new_nature_reads_back() {
        for (codec, personality) in [(Codec::RETAIL, 0x1234_5679u32), (Codec::PLAIN, 77)] {
            let info = crate::rom::SpeciesInfo { stats: [50; 6], types: [0, 0], catch_rate: 45, exp_yield: 64, gender_ratio: 127, friendship: 70, growth_rate: 0, abilities: [1, 2] };
            let rom = RomData { species: vec![info; 300], exp_tables: vec![(0..=100).map(|l| l * l * l).collect(); 6], ..Default::default() };
            let m = NewMon { species: 280, level: 30, moves: [33, 45, 0, 0], item: 12, ivs: [1, 2, 3, 4, 5, 6], evs: [9, 0, 0, 0, 0, 0], friendship: 70, ability_num: 1, hp: None, status: 0, ot_id: 0xBEEF_0042, ot_name: [0xFF; 7], nickname: [0xFF; 10], language: 2, fateful_encounter: false };
            let mut b = build(&rom, &m, personality, codec);
            for nature in [0u8, 3, 13, 24] {
                let p = personality_with_nature(personality, m.ot_id, nature);
                assert_eq!((p % 25, p & 0xFF), (nature as u32, personality & 0xFF));
                set_personality(&mut b, codec, p);
                let r = Mon::read(&b, codec);
                assert!(r.checksum_ok, "{codec:?}");
                assert_eq!((r.personality, r.species, r.moves, r.ivs, r.evs, r.ability_num, r.item), (p, 280, m.moves, m.ivs, m.evs, 1, 12), "{codec:?}");
            }
        }
    }

    #[test]
    fn substructure_orders_are_permutations() {
        for o in ORDERS {
            let mut s = o;
            s.sort();
            assert_eq!(&s, b"AEGM");
        }
        let c = Codec::RETAIL;
        assert_eq!(c.sub_offset(0, b'G'), 0);
        assert_eq!(c.sub_offset(23, b'M'), 0);
        assert_eq!(c.sub_offset(23, b'G'), 36);
        assert_eq!(Codec::PLAIN.sub_offset(23, b'G'), 0);
    }

    #[test]
    fn stats() {
        // Base 100, IV 31, EV 0, level 50, neutral: (200 + 31) * 50 / 100 + 5 = 120.
        assert_eq!(calc_stat(100, 31, 0, 50, false, 10), 120);
        // HP: (200 + 31) * 50 / 100 + 50 + 10 = 175.
        assert_eq!(calc_stat(100, 31, 0, 50, true, 10), 175);
        assert_eq!(neutral_personality(60), 50);
    }
}
