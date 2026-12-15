//! A party Pokémon (`Pokemon`, 236 bytes): the 136-byte box data (personality, checksum, four
//! 32-byte blocks in an order the personality picks) and the 100-byte party extension (status,
//! level, HP, stats). Unpatched games encrypt both parts with the battle LCG (the blocks seeded with
//! the checksum, the extension with the personality); your stp builds store them as they are, in
//! A, B, C, D order.

use crate::msg;
use crate::rom::RomData;
use crate::syms::Syms;

pub const MON_SIZE: usize = 0xEC;
pub const BOX_SIZE: usize = 0x88;
const BLOCKS: usize = 0x08;
const EXT: usize = 0x88;

/// How the build stores Pokémon data.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Codec {
    /// Encrypted, blocks shuffled by personality (the original games).
    Encrypted,
    /// Plain, blocks in A, B, C, D order (the stp builds empty `Pokemon_EncryptData` /
    /// `MonEncryptSegment` and fix the order).
    Plain,
}

impl Codec {
    /// From the build: an emptied encryption function is a few bytes long.
    pub fn detect(syms: &Syms) -> Codec {
        match syms.get("Pokemon_EncryptData").or_else(|| syms.get("MonEncryptSegment")) {
            Some(s) if s.size <= 4 => Codec::Plain,
            _ => Codec::Encrypted,
        }
    }
}

/// Where blocks A, B, C and D sit, by `(personality & 0x3E000) >> 13` (24-31 repeat 0-7), as
/// `BoxPokemon_GetDataBlock` places them.
const ORDER: [[u8; 4]; 24] = [
    [0, 1, 2, 3],
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 3, 1, 2],
    [0, 2, 3, 1],
    [0, 3, 2, 1],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [2, 0, 1, 3],
    [3, 0, 1, 2],
    [2, 0, 3, 1],
    [3, 0, 2, 1],
    [1, 2, 0, 3],
    [1, 3, 0, 2],
    [2, 1, 0, 3],
    [3, 1, 0, 2],
    [2, 3, 0, 1],
    [3, 2, 0, 1],
    [1, 2, 3, 0],
    [1, 3, 2, 0],
    [2, 1, 3, 0],
    [3, 1, 2, 0],
    [2, 3, 1, 0],
    [3, 2, 1, 0],
];

fn order(personality: u32) -> [u8; 4] {
    ORDER[(((personality & 0x3E000) >> 13) as usize) % 24]
}

/// The game's `EncodeData`: XOR every halfword with the next LCG output (it is its own inverse).
pub fn crypt(data: &mut [u8], seed: u32) {
    let mut s = seed;
    for hw in data.chunks_exact_mut(2) {
        s = s.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        let v = u16::from_le_bytes([hw[0], hw[1]]) ^ (s >> 16) as u16;
        hw.copy_from_slice(&v.to_le_bytes());
    }
}

/// The checksum over the four blocks (decrypted, any order).
pub fn checksum(blocks: &[u8]) -> u16 {
    blocks.chunks_exact(2).fold(0u16, |a, p| a.wrapping_add(u16::from_le_bytes([p[0], p[1]])))
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// The decoded fields the simulator uses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mon {
    pub personality: u32,
    pub species: u16,
    pub item: u16,
    pub ot_id: u32,
    pub exp: u32,
    pub friendship: u8,
    pub ability: u8,
    pub evs: [u8; 6],
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    pub pp_ups: [u8; 4],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub ivs: [u8; 6],
    pub is_egg: bool,
    pub form: u8,
    pub nickname: String,
    pub status: u32,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u16; 5],
}

impl Mon {
    /// The four blocks in A, B, C, D order, and the party extension, decrypted.
    pub fn plain_parts(bytes: &[u8], codec: Codec) -> (Vec<u8>, Vec<u8>) {
        let personality = le32(bytes, 0);
        let flags = le16(bytes, 4);
        let mut blocks = bytes[BLOCKS..BOX_SIZE].to_vec();
        let mut ext = bytes.get(EXT..MON_SIZE).map(|e| e.to_vec()).unwrap_or_default();
        if codec == Codec::Plain {
            return (blocks, ext);
        }
        // Flag bits 0 and 1: the party extension / the blocks are decrypted in RAM right now.
        if flags & 2 == 0 {
            crypt(&mut blocks, le16(bytes, 6) as u32);
        }
        if flags & 1 == 0 && !ext.is_empty() {
            crypt(&mut ext, personality);
        }
        let o = order(personality);
        let ordered: Vec<u8> = (0..4).flat_map(|b| blocks[o[b] as usize * 32..o[b] as usize * 32 + 32].to_vec()).collect();
        (ordered, ext)
    }

    /// Decode a party Pokémon (236 bytes) or a box Pokémon (136 bytes, no party fields).
    pub fn read(bytes: &[u8], codec: Codec) -> Mon {
        let (b, ext) = Self::plain_parts(bytes, codec);
        let (a, bb, c) = (&b[0..32], &b[32..64], &b[64..96]);
        let ivs = le32(bb, 16);
        let iv = |k: u32| ((ivs >> (5 * k)) & 31) as u8;
        let nick: Vec<u16> = (0..11).map(|i| le16(c, i * 2)).collect();
        let mut m = Mon {
            personality: le32(bytes, 0),
            species: le16(a, 0),
            item: le16(a, 2),
            ot_id: le32(a, 4),
            exp: le32(a, 8),
            friendship: a[12],
            ability: a[13],
            evs: [a[16], a[17], a[18], a[19], a[20], a[21]],
            moves: [le16(bb, 0), le16(bb, 2), le16(bb, 4), le16(bb, 6)],
            pp: [bb[8], bb[9], bb[10], bb[11]],
            pp_ups: [bb[12], bb[13], bb[14], bb[15]],
            ivs: [iv(0), iv(1), iv(2), iv(3), iv(4), iv(5)],
            is_egg: ivs & (1 << 30) != 0,
            form: bb[24] >> 3,
            nickname: msg::decode(&nick),
            ..Mon::default()
        };
        if ext.len() >= 0x14 {
            m.status = le32(&ext, 0);
            m.level = ext[4];
            m.hp = le16(&ext, 6);
            m.max_hp = le16(&ext, 8);
            m.stats = [le16(&ext, 10), le16(&ext, 12), le16(&ext, 14), le16(&ext, 16), le16(&ext, 18)];
        }
        m
    }
}

/// A Pokémon to build (for `fixture --mon`).
#[derive(Clone, Debug)]
pub struct NewMon {
    pub species: u16,
    pub form: u8,
    pub level: u8,
    pub moves: [u16; 4],
    pub item: u16,
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub ivs: [u8; 6],
    pub evs: [u8; 6],
    pub friendship: u8,
    /// Current HP (default: full).
    pub hp: Option<u16>,
    /// `MON_CONDITION_*` bits.
    pub status: u32,
    pub ot_id: u32,
    pub ot_name: [u16; 8],
    pub ot_gender: u8,
    pub nickname: [u16; 11],
    /// The game's language byte (2 = English).
    pub language: u8,
    /// The version the Pokémon comes from (12 Platinum, 7 HeartGold, 8 SoulSilver).
    pub origin_game: u8,
    /// Without it, Mew, Deoxys, Darkrai, Shaymin and Arceus disobey.
    pub fateful_encounter: bool,
}

/// `Pokemon_GetGenderOf`: 0 male, 1 female, 2 genderless.
pub fn gender_of(gender_ratio: u8, personality: u32) -> u8 {
    match gender_ratio {
        0 => 0,
        254 => 1,
        255 => 2,
        r => u8::from(r > (personality & 0xFF) as u8),
    }
}

/// The nature (`personality % 25`): Attack, Defense, Speed, Sp.Atk or Sp.Def raised by a tenth
/// (`nature / 5`) and one lowered (`nature % 5`); the same stat both ways is neutral.
pub fn nature_of(personality: u32) -> u8 {
    (personality % 25) as u8
}

/// `Pokemon_CalcStats` for one Pokémon: HP, Attack, Defense, Speed, Sp.Atk, Sp.Def. Shedinja's HP
/// is always 1.
pub fn calc_stats(base: [u8; 6], ivs: [u8; 6], evs: [u8; 6], level: u8, nature: u8, shedinja: bool) -> [u16; 6] {
    let core = |i: usize| (2 * base[i] as u32 + ivs[i] as u32 + evs[i] as u32 / 4) * level as u32 / 100;
    let mut out = [0u16; 6];
    out[0] = if shedinja { 1 } else { (core(0) + level as u32 + 10) as u16 };
    let (up, down) = ((nature / 5) as usize, (nature % 5) as usize);
    for (i, stat) in out.iter_mut().enumerate().skip(1) {
        let v = core(i) + 5;
        let k = i - 1;
        *stat = match (k == up, k == down) {
            (true, false) => v * 110 / 100,
            (false, true) => v * 90 / 100,
            _ => v,
        } as u16;
    }
    out
}

/// A personality with a neutral nature (Hardy) that is not shiny for `ot_id`: the lowest multiple
/// of 25. It also picks the first ability and, for most species, the female gender.
pub fn neutral_personality(ot_id: u32) -> u32 {
    (0u32..)
        .map(|k| k * 25)
        .find(|&p| ((ot_id >> 16) ^ (ot_id & 0xFFFF) ^ (p >> 16) ^ (p & 0xFFFF)) >= 8)
        .unwrap()
}

/// The 236 bytes of a party Pokémon, in the build's format: blocks A-D (shuffled and encrypted for
/// the original games), checksum, party extension with the stats computed.
pub fn build(rom: &RomData, m: &NewMon, personality: u32, codec: Codec) -> Vec<u8> {
    let info = rom.species_info(m.species, m.form).cloned().unwrap_or_default();
    let mut blocks = [0u8; 128];
    // A: species, item, OT, experience, friendship, ability, language, EVs.
    let a = &mut blocks[0..32];
    a[0..2].copy_from_slice(&m.species.to_le_bytes());
    a[2..4].copy_from_slice(&m.item.to_le_bytes());
    a[4..8].copy_from_slice(&m.ot_id.to_le_bytes());
    a[8..12].copy_from_slice(&rom.exp_at_level(info.growth_rate, m.level).to_le_bytes());
    a[12] = m.friendship;
    a[13] = if info.abilities[1] != 0 && personality & 1 == 1 { info.abilities[1] } else { info.abilities[0] };
    a[15] = m.language;
    a[16..22].copy_from_slice(&m.evs);
    // B: moves, PP, IVs, fateful encounter, gender, form.
    let b = &mut blocks[32..64];
    for (k, &mv) in m.moves.iter().enumerate() {
        b[k * 2..k * 2 + 2].copy_from_slice(&mv.to_le_bytes());
        b[8 + k] = if mv == 0 { 0 } else { rom.moves.get(mv as usize).map(|d| d.pp).unwrap_or(0) };
    }
    let ivs = m.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 31) << (5 * k)));
    b[16..20].copy_from_slice(&ivs.to_le_bytes());
    b[24] = u8::from(m.fateful_encounter) | gender_of(info.gender_ratio, personality) << 1 | (m.form & 31) << 3;
    // C: nickname, origin game.
    let c = &mut blocks[64..96];
    for (k, &ch) in m.nickname.iter().enumerate() {
        c[k * 2..k * 2 + 2].copy_from_slice(&ch.to_le_bytes());
    }
    c[23] = m.origin_game;
    // D: OT name, Poké Ball, met level and OT gender.
    let d = &mut blocks[96..128];
    for (k, &ch) in m.ot_name.iter().enumerate() {
        d[k * 2..k * 2 + 2].copy_from_slice(&ch.to_le_bytes());
    }
    d[27] = 4;
    d[28] = (m.level & 0x7F) | (m.ot_gender & 1) << 7;
    let sum = checksum(&blocks);

    let shedinja = rom.species_name(m.species) == "SHEDINJA";
    let stats = calc_stats(info.stats, m.ivs, m.evs, m.level, nature_of(personality), shedinja);
    let mut ext = vec![0u8; MON_SIZE - EXT];
    ext[0..4].copy_from_slice(&m.status.to_le_bytes());
    ext[4] = m.level;
    ext[6..8].copy_from_slice(&m.hp.unwrap_or(stats[0]).min(stats[0]).to_le_bytes());
    for (k, v) in stats.iter().enumerate() {
        ext[8 + k * 2..10 + k * 2].copy_from_slice(&v.to_le_bytes());
    }

    let mut out = vec![0u8; MON_SIZE];
    out[0..4].copy_from_slice(&personality.to_le_bytes());
    out[6..8].copy_from_slice(&sum.to_le_bytes());
    match codec {
        Codec::Plain => {
            out[BLOCKS..BOX_SIZE].copy_from_slice(&blocks);
        }
        Codec::Encrypted => {
            let o = order(personality);
            for k in 0..4 {
                let at = BLOCKS + o[k] as usize * 32;
                out[at..at + 32].copy_from_slice(&blocks[k * 32..k * 32 + 32]);
            }
            crypt(&mut out[BLOCKS..BOX_SIZE], sum as u32);
            crypt(&mut ext, personality);
        }
    }
    out[EXT..].copy_from_slice(&ext);
    out
}

/// Give a Pokémon a new personality, in place: its blocks re-ordered and both parts encrypted for
/// it as the game stores them. Choose one that keeps the gender (the low byte), as
/// `gen3::mon::personality_with_nature` does; the ability is stored on its own.
pub fn set_personality(bytes: &mut [u8], codec: Codec, personality: u32) {
    let (blocks, ext) = Mon::plain_parts(bytes, codec);
    bytes[0..4].copy_from_slice(&personality.to_le_bytes());
    store(bytes, codec, &blocks, ext);
}

/// Set a party Pokémon's HP now (236 bytes), in place: the party extension decrypted, changed
/// and encrypted again as it was.
pub fn set_hp(bytes: &mut [u8], codec: Codec, hp: u16) {
    let (blocks, mut ext) = Mon::plain_parts(bytes, codec);
    if ext.len() >= 8 {
        ext[6..8].copy_from_slice(&hp.to_le_bytes());
        store(bytes, codec, &blocks, ext);
    }
}

/// What [`rewrite`] changes in a Pokémon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonEdit {
    pub item: u16,
    pub ability: u8,
    pub exp: u32,
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub evs: [u8; 6],
    pub moves: [u16; 4],
    pub pp: [u8; 4],
    pub pp_ups: [u8; 4],
    pub ivs: [u8; 6],
    /// Level, current HP, and max HP, Attack, Defense, Speed, Sp.Atk, Sp.Def (party Pokémon only).
    pub level: u8,
    pub hp: u16,
    pub stats: [u16; 6],
}

/// Change a Pokémon (236 bytes; a 136-byte box Pokémon gets no stats) in place: decode it, set what
/// `e` holds, and encode it again as it was (the blocks re-checksummed, each part encrypted again
/// unless the game has it decrypted right now).
pub fn rewrite(bytes: &mut [u8], codec: Codec, e: &MonEdit) {
    let (mut blocks, mut ext) = Mon::plain_parts(bytes, codec);
    let a = 0;
    blocks[a + 2..a + 4].copy_from_slice(&e.item.to_le_bytes());
    blocks[a + 8..a + 12].copy_from_slice(&e.exp.to_le_bytes());
    blocks[a + 13] = e.ability;
    blocks[a + 16..a + 22].copy_from_slice(&e.evs);
    let b = 32;
    for k in 0..4 {
        blocks[b + k * 2..b + k * 2 + 2].copy_from_slice(&e.moves[k].to_le_bytes());
        blocks[b + 8 + k] = e.pp[k];
        blocks[b + 12 + k] = e.pp_ups[k];
    }
    let old = le32(&blocks, b + 16);
    let ivs = e.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 31) << (5 * k)));
    blocks[b + 16..b + 20].copy_from_slice(&(ivs | (old & 0xC000_0000)).to_le_bytes());
    if ext.len() >= 0x14 {
        ext[4] = e.level;
        ext[6..8].copy_from_slice(&e.hp.to_le_bytes());
        for (k, v) in e.stats.iter().enumerate() {
            ext[8 + k * 2..10 + k * 2].copy_from_slice(&v.to_le_bytes());
        }
    }
    store(bytes, codec, &blocks, ext);
}

/// Put decrypted blocks (A, B, C, D order) and party extension back into a Pokémon as it was
/// stored: re-checksummed, each part encrypted again unless the game has it decrypted right now.
fn store(bytes: &mut [u8], codec: Codec, blocks: &[u8], mut ext: Vec<u8>) {
    let personality = le32(bytes, 0);
    let flags = le16(bytes, 4);
    let sum = checksum(blocks);
    bytes[6..8].copy_from_slice(&sum.to_le_bytes());
    match codec {
        Codec::Plain => {
            bytes[BLOCKS..BOX_SIZE].copy_from_slice(blocks);
        }
        Codec::Encrypted => {
            let o = order(personality);
            for k in 0..4 {
                let at = BLOCKS + o[k] as usize * 32;
                bytes[at..at + 32].copy_from_slice(&blocks[k * 32..k * 32 + 32]);
            }
            if flags & 2 == 0 {
                crypt(&mut bytes[BLOCKS..BOX_SIZE], sum as u32);
            }
            if flags & 1 == 0 && !ext.is_empty() {
                crypt(&mut ext, personality);
            }
        }
    }
    if bytes.len() >= MON_SIZE && !ext.is_empty() {
        bytes[EXT..MON_SIZE].copy_from_slice(&ext);
    }
}

/// Make a Pokémon a `species` instead, in place: the species, `exp`, its first ability, the gender
/// its gender ratio gives this personality, form 0 and `nickname` (not marked as a nickname). The
/// rest stays, the personality (nature) included; the party stats are the caller's.
pub fn set_species(bytes: &mut [u8], codec: Codec, rom: &RomData, species: u16, exp: u32, nickname: [u16; 11]) {
    let personality = le32(bytes, 0);
    let info = rom.species_info(species, 0).cloned().unwrap_or_default();
    let (mut blocks, ext) = Mon::plain_parts(bytes, codec);
    blocks[0..2].copy_from_slice(&species.to_le_bytes());
    blocks[8..12].copy_from_slice(&exp.to_le_bytes());
    blocks[13] = info.abilities[0];
    let b = 32;
    let ivs = le32(&blocks, b + 16) & !(1 << 31);
    blocks[b + 16..b + 20].copy_from_slice(&ivs.to_le_bytes());
    blocks[b + 24] = (blocks[b + 24] & 1) | gender_of(info.gender_ratio, personality) << 1;
    let c = 64;
    for (k, &ch) in nickname.iter().enumerate() {
        blocks[c + k * 2..c + k * 2 + 2].copy_from_slice(&ch.to_le_bytes());
    }
    store(bytes, codec, &blocks, ext);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom::{MoveData, SpeciesInfo};

    #[test]
    fn rewritten_mons_read_back() {
        for (codec, pid) in [(Codec::Plain, 0x1234_5678), (Codec::Encrypted, 0x1234_5678), (Codec::Encrypted, 0x0002_6000)] {
            let mut bytes = sample(codec, pid);
            let e = MonEdit { item: 99, ability: 7, exp: 2000, evs: [252, 0, 4, 252, 0, 2], moves: [94, 33, 57, 0], pp: [10, 35, 15, 0], pp_ups: [3, 0, 0, 0], ivs: [31, 30, 29, 28, 27, 26], level: 14, hp: 40, stats: [41, 1, 2, 3, 4, 5] };
            rewrite(&mut bytes, codec, &e);
            let m = Mon::read(&bytes, codec);
            assert_eq!((m.species, m.item, m.ability, m.evs, m.moves, m.pp, m.ivs), (412, 99, 7, e.evs, e.moves, e.pp, e.ivs), "{codec:?} {pid:#x}");
            assert_eq!((m.hp, m.max_hp, m.stats, m.level, m.exp, m.nickname.as_str(), m.pp_ups), (40, 41, [1, 2, 3, 4, 5], 14, 2000, "A", e.pp_ups));
            let (blocks, _) = Mon::plain_parts(&bytes, codec);
            assert_eq!(checksum(&blocks), u16::from_le_bytes([bytes[6], bytes[7]]));
        }
    }

    #[test]
    fn a_new_species_reads_back() {
        for (codec, pid) in [(Codec::Plain, 0x1234_5678), (Codec::Encrypted, 0x1234_5678), (Codec::Encrypted, 0x0002_6000)] {
            let mut bytes = sample(codec, pid);
            let before = Mon::read(&bytes, codec);
            let rom = RomData::default();
            let mut nick = [0xFFFFu16; 11];
            nick[0] = 0x12C;
            set_species(&mut bytes, codec, &rom, 25, 9_000, nick);
            let m = Mon::read(&bytes, codec);
            assert_eq!((m.species, m.exp, m.moves, m.ivs, m.level, m.hp), (25, 9_000, before.moves, before.ivs, before.level, before.hp), "{codec:?} {pid:#x}");
            let (blocks, _) = Mon::plain_parts(&bytes, codec);
            assert_eq!(checksum(&blocks), u16::from_le_bytes([bytes[6], bytes[7]]));
        }
    }

    #[test]
    fn a_new_personality_reads_back() {
        for (codec, pid) in [(Codec::Plain, 0x1234_5678), (Codec::Encrypted, 0x1234_5678), (Codec::Encrypted, 0x0002_6000)] {
            let mut bytes = sample(codec, pid);
            let before = Mon::read(&bytes, codec);
            let p = (pid & 0xFFFF_FF00) + 0x0001_2300 + (pid & 0xFF);
            set_personality(&mut bytes, codec, p);
            let m = Mon::read(&bytes, codec);
            assert_eq!(m.personality, p);
            assert_eq!(Mon { personality: pid, ..m }, before, "{codec:?} {pid:#x}");
            let (blocks, _) = Mon::plain_parts(&bytes, codec);
            assert_eq!(checksum(&blocks), u16::from_le_bytes([bytes[6], bytes[7]]));
        }
    }

    fn sample(codec: Codec, personality: u32) -> Vec<u8> {
        // Blocks in A, B, C, D order: species 412 (A), Tackle in move slot 1 (B), nickname "A" (C).
        let mut blocks = vec![0u8; 128];
        blocks[0..2].copy_from_slice(&412u16.to_le_bytes());
        blocks[13] = 61; // ability
        blocks[32..34].copy_from_slice(&33u16.to_le_bytes());
        blocks[32 + 8] = 35;
        blocks[32 + 16..32 + 20].copy_from_slice(&(31u32 | 31 << 25).to_le_bytes());
        blocks[64..66].copy_from_slice(&0x12Bu16.to_le_bytes());
        blocks[66..68].copy_from_slice(&0xFFFFu16.to_le_bytes());
        let mut ext = vec![0u8; 100];
        ext[4] = 12;
        ext[6..8].copy_from_slice(&34u16.to_le_bytes());
        ext[8..10].copy_from_slice(&34u16.to_le_bytes());
        let sum = checksum(&blocks);
        let mut out = vec![0u8; MON_SIZE];
        out[0..4].copy_from_slice(&personality.to_le_bytes());
        out[6..8].copy_from_slice(&sum.to_le_bytes());
        match codec {
            Codec::Plain => {
                out[8..136].copy_from_slice(&blocks);
                out[136..].copy_from_slice(&ext);
            }
            Codec::Encrypted => {
                let o = order(personality);
                for b in 0..4 {
                    out[8 + o[b] as usize * 32..8 + o[b] as usize * 32 + 32].copy_from_slice(&blocks[b * 32..b * 32 + 32]);
                }
                crypt(&mut out[8..136], sum as u32);
                crypt(&mut ext, personality);
                out[136..].copy_from_slice(&ext);
            }
        }
        out
    }

    #[test]
    fn stats_follow_the_formula() {
        // Base 100, IV 31, EV 0, level 50: (200 + 31) * 50 / 100 = 115; HP 115 + 60, others 120.
        let s = calc_stats([100; 6], [31; 6], [0; 6], 50, 0, false);
        assert_eq!(s, [175, 120, 120, 120, 120, 120]);
        // Adamant (3): Attack x1.1, Sp.Atk x0.9, truncated.
        let s = calc_stats([100; 6], [31; 6], [0; 6], 50, 3, false);
        assert_eq!((s[1], s[4]), (132, 108));
        assert_eq!(calc_stats([1; 6], [31; 6], [0; 6], 50, 0, true)[0], 1);
        assert_eq!((gender_of(31, 30), gender_of(31, 31), gender_of(0, 0), gender_of(254, 255), gender_of(255, 0)), (1, 0, 0, 1, 2));
        assert_eq!(nature_of(neutral_personality(0)), 0);
    }

    #[test]
    fn built_mons_read_back() {
        let mut species = vec![SpeciesInfo::default(); 400];
        species[396] = SpeciesInfo { stats: [40, 55, 30, 60, 30, 30], gender_ratio: 127, growth_rate: 3, abilities: [51, 0], friendship: 70, ..Default::default() };
        let rom = RomData {
            species,
            moves: (0..400).map(|i| MoveData { id: i, pp: 35, ..Default::default() }).collect(),
            exp_tables: vec![(0..=100).map(|l| l * l * l).collect(); 6],
            ..Default::default()
        };
        let m = NewMon {
            species: 396,
            form: 0,
            level: 12,
            moves: [33, 45, 0, 0],
            item: 234,
            ivs: [31, 30, 29, 28, 27, 26],
            evs: [1, 2, 3, 4, 5, 6],
            friendship: 70,
            hp: Some(20),
            status: 0x40,
            ot_id: 0x1234_5678,
            ot_name: [0x13D, 0xFFFF, 0, 0, 0, 0, 0, 0],
            ot_gender: 0,
            nickname: [0x13D, 0x13E, 0xFFFF, 0, 0, 0, 0, 0, 0, 0, 0],
            language: 2,
            origin_game: 12,
            fateful_encounter: false,
        };
        for (codec, pid) in [(Codec::Plain, 75u32), (Codec::Encrypted, 75), (Codec::Encrypted, 0x0003_E001)] {
            let bytes = build(&rom, &m, pid, codec);
            let r = Mon::read(&bytes, codec);
            assert_eq!((r.personality, r.species, r.item, r.ot_id, r.exp, r.friendship, r.ability), (pid, 396, 234, 0x1234_5678, 1728, 70, 51), "{codec:?}");
            assert_eq!((r.moves, r.pp, r.ivs, r.evs, r.nickname.as_str()), ([33, 45, 0, 0], [35, 35, 0, 0], m.ivs, m.evs, "ST"));
            let want = calc_stats([40, 55, 30, 60, 30, 30], m.ivs, m.evs, 12, nature_of(pid), false);
            assert_eq!((r.level, r.status, r.hp, r.max_hp, r.stats), (12, 0x40, 20, want[0], [want[1], want[2], want[3], want[4], want[5]]));
            let (blocks, _) = Mon::plain_parts(&bytes, codec);
            assert_eq!(checksum(&blocks), u16::from_le_bytes([bytes[6], bytes[7]]));
        }
    }

    #[test]
    fn plain_and_encrypted_decode_alike() {
        for (codec, pid) in [(Codec::Plain, 0x1234_5678), (Codec::Encrypted, 0x1234_5678), (Codec::Encrypted, 0x0002_6000), (Codec::Encrypted, 0x3E000)] {
            let m = Mon::read(&sample(codec, pid), codec);
            assert_eq!((m.species, m.ability, m.moves[0], m.pp[0], m.level, m.hp), (412, 61, 33, 35, 12, 34), "{codec:?} {pid:#x}");
            assert_eq!((m.ivs[0], m.ivs[5], m.is_egg), (31, 31, false));
            assert_eq!(m.nickname, "A");
        }
    }
}
