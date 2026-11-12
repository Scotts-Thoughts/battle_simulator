//! Party Pokémon (`Pokemon`, 236 bytes), kept decrypted with the blocks in A, B, C, D order, and
//! `Party`. `Pokemon_GetValue` / `Pokemon_SetValue` cover the fields a battle reads and writes;
//! anything else is unsupported. [`Pokemon::from_game`] / [`Pokemon::plain_bytes`] convert from
//! and to the game's bytes (encrypted and shuffled in the original games, plain in stp builds).

use crate::consts::*;
use crate::rom::Engine;

pub const MON_SIZE: usize = 0xEC;

/// A party Pokémon, decrypted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pokemon {
    pub personality: u32,
    /// partyDecrypted:1 boxDecrypted:1 checksumFailed:1.
    pub flags: u16,
    pub checksum: u16,
    /// Blocks A, B, C, D (32 bytes each), in that order.
    pub blocks: [u8; 128],
    /// `PartyPokemon` (100 bytes).
    pub party: [u8; 100],
}

impl Default for Pokemon {
    fn default() -> Self {
        Pokemon { personality: 0, flags: 0, checksum: 0, blocks: [0; 128], party: [0; 100] }
    }
}

/// `Party`: capacity, count, six Pokémon.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Party {
    pub capacity: i32,
    pub count: i32,
    pub mons: [Pokemon; 6],
}

/// Where blocks A-D sit, by `((personality & 0x3E000) >> 13) % 24`.
const ORDER: [[u8; 4]; 24] = [
    [0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [0, 3, 1, 2], [0, 2, 3, 1], [0, 3, 2, 1],
    [1, 0, 2, 3], [1, 0, 3, 2], [2, 0, 1, 3], [3, 0, 1, 2], [2, 0, 3, 1], [3, 0, 2, 1],
    [1, 2, 0, 3], [1, 3, 0, 2], [2, 1, 0, 3], [3, 1, 0, 2], [2, 3, 0, 1], [3, 2, 0, 1],
    [1, 2, 3, 0], [1, 3, 2, 0], [2, 1, 3, 0], [3, 1, 2, 0], [2, 3, 1, 0], [3, 2, 1, 0],
];

fn crypt(data: &mut [u8], seed: u32) {
    let mut s = seed;
    for hw in data.chunks_exact_mut(2) {
        s = s.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        let v = u16::from_le_bytes([hw[0], hw[1]]) ^ (s >> 16) as u16;
        hw.copy_from_slice(&v.to_le_bytes());
    }
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

impl Pokemon {
    /// From the game's 236 bytes.
    pub fn from_game(bytes: &[u8], encrypted: bool) -> Pokemon {
        let personality = le32(bytes, 0);
        let flags = le16(bytes, 4);
        let checksum = le16(bytes, 6);
        let mut blocks = [0u8; 128];
        blocks.copy_from_slice(&bytes[8..0x88]);
        let mut party = [0u8; 100];
        party.copy_from_slice(&bytes[0x88..MON_SIZE]);
        if encrypted {
            if flags & 2 == 0 {
                crypt(&mut blocks, checksum as u32);
            }
            if flags & 1 == 0 {
                crypt(&mut party, personality);
            }
            let o = ORDER[(((personality & 0x3E000) >> 13) % 24) as usize];
            let mut ordered = [0u8; 128];
            for b in 0..4 {
                let at = o[b] as usize * 32;
                ordered[b * 32..b * 32 + 32].copy_from_slice(&blocks[at..at + 32]);
            }
            blocks = ordered;
        }
        Pokemon { personality, flags, checksum, blocks, party }
    }

    /// The decrypted 236 bytes, blocks in A-D order (what [`Pokemon::from_game`] makes of the
    /// game's bytes, for comparing). The checksum and decryption flags are left out (zero).
    pub fn plain_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(MON_SIZE);
        v.extend_from_slice(&self.personality.to_le_bytes());
        v.extend_from_slice(&[0; 4]);
        v.extend_from_slice(&self.blocks);
        v.extend_from_slice(&self.party);
        v
    }

    fn a(&self, i: usize) -> u8 {
        self.blocks[i]
    }

    fn b(&self, i: usize) -> u8 {
        self.blocks[32 + i]
    }

    fn a16(&self, i: usize) -> u16 {
        le16(&self.blocks, i)
    }

    fn b16(&self, i: usize) -> u16 {
        le16(&self.blocks, 32 + i)
    }

    fn set8(&mut self, at: usize, v: u32) {
        self.blocks[at] = v as u8;
    }

    fn set16(&mut self, at: usize, v: u32) {
        self.blocks[at..at + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }

    fn set32(&mut self, at: usize, v: u32) {
        self.blocks[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn p16(&self, i: usize) -> u16 {
        le16(&self.party, i)
    }

    fn set_p16(&mut self, i: usize, v: u32) {
        self.party[i..i + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }

    fn ivs(&self) -> u32 {
        le32(&self.blocks, 32 + 0x10)
    }

    /// `Pokemon_GetValue` (without a destination buffer).
    pub fn get_value(&self, engine: &Engine, param: i32) -> u32 {
        let checksum_failed = self.flags & 4 != 0;
        let species = self.a16(0) as u32;
        let iv = |k: u32| (self.ivs() >> (5 * k)) & 31;
        match param {
            MON_DATA_STATUS => le32(&self.party, 0),
            MON_DATA_LEVEL => self.party[4] as u32,
            MON_DATA_BALL_CAPSULE_ID => self.party[5] as u32,
            MON_DATA_HP => self.p16(6) as u32,
            MON_DATA_MAX_HP => self.p16(8) as u32,
            MON_DATA_ATK => self.p16(10) as u32,
            MON_DATA_DEF => self.p16(12) as u32,
            MON_DATA_SPEED => self.p16(14) as u32,
            MON_DATA_SP_ATK => self.p16(16) as u32,
            MON_DATA_SP_DEF => self.p16(18) as u32,
            MON_DATA_PERSONALITY => self.personality,
            MON_DATA_IS_PARTY_DECRYPTED => (self.flags & 1) as u32,
            MON_DATA_IS_BOX_DECRYPTED => ((self.flags >> 1) & 1) as u32,
            MON_DATA_CHECKSUM_FAILED => ((self.flags >> 2) & 1) as u32,
            MON_DATA_CHECKSUM => self.checksum as u32,
            MON_DATA_SPECIES_EXISTS => (species != 0) as u32,
            MON_DATA_SANITY_IS_EGG | MON_DATA_IS_EGG => {
                if checksum_failed {
                    1
                } else {
                    (self.ivs() >> 30) & 1
                }
            }
            MON_DATA_SPECIES_OR_EGG => {
                if species != 0 && ((self.ivs() >> 30) & 1 != 0 || checksum_failed) {
                    SPECIES_EGG as u32
                } else {
                    species
                }
            }
            MON_DATA_SPECIES => {
                if checksum_failed {
                    SPECIES_EGG as u32
                } else {
                    species
                }
            }
            MON_DATA_HELD_ITEM => self.a16(2) as u32,
            MON_DATA_OT_ID => le32(&self.blocks, 4),
            MON_DATA_EXPERIENCE => le32(&self.blocks, 8),
            MON_DATA_FRIENDSHIP => self.a(12) as u32,
            MON_DATA_ABILITY => self.a(13) as u32,
            MON_DATA_MARKINGS => self.a(14) as u32,
            MON_DATA_LANGUAGE => self.a(15) as u32,
            MON_DATA_HP_EV..=MON_DATA_SHEEN => self.a(16 + (param - MON_DATA_HP_EV) as usize) as u32,
            MON_DATA_MOVE1..=MON_DATA_MOVE4 => self.b16(2 * (param - MON_DATA_MOVE1) as usize) as u32,
            MON_DATA_MOVE1_PP..=MON_DATA_MOVE4_PP => self.b(8 + (param - MON_DATA_MOVE1_PP) as usize) as u32,
            MON_DATA_MOVE1_PP_UPS..=MON_DATA_MOVE4_PP_UPS => self.b(12 + (param - MON_DATA_MOVE1_PP_UPS) as usize) as u32,
            MON_DATA_MOVE1_MAX_PP..=MON_DATA_MOVE4_MAX_PP => {
                let k = (param - MON_DATA_MOVE1_MAX_PP) as usize;
                engine.move_max_pp(self.b16(2 * k), self.b(12 + k)) as u32
            }
            MON_DATA_HP_IV..=MON_DATA_SPDEF_IV => iv((param - MON_DATA_HP_IV) as u32),
            MON_DATA_HAS_NICKNAME => (self.ivs() >> 31) & 1,
            MON_DATA_COMBINED_IVS => self.ivs() & 0x3FFF_FFFF,
            MON_DATA_FATEFUL_ENCOUNTER => (self.b(0x18) & 1) as u32,
            MON_DATA_GENDER => ((self.b(0x18) >> 1) & 3) as u32,
            MON_DATA_FORM => (self.b(0x18) >> 3) as u32,
            MON_DATA_MET_GAME => self.blocks[64 + 0x17] as u32,
            MON_DATA_POKERUS => self.blocks[96 + 0x1A] as u32,
            MON_DATA_POKEBALL => self.blocks[96 + 0x1B] as u32,
            MON_DATA_MET_LEVEL => (self.blocks[96 + 0x1C] & 0x7F) as u32,
            MON_DATA_OT_GENDER => (self.blocks[96 + 0x1C] >> 7) as u32,
            MON_DATA_MET_TERRAIN => self.blocks[96 + 0x1D] as u32,
            MON_DATA_TYPE_1 | MON_DATA_TYPE_2 => {
                let form = (self.b(0x18) >> 3) as i32;
                let which = if param == MON_DATA_TYPE_1 { SPECIES_DATA_TYPE_1 } else { SPECIES_DATA_TYPE_2 };
                // The Arceus types come from the held plate; the port does not cover it.
                if species as i32 == SPECIES_ARCEUS {
                    std::panic::panic_any(crate::battle::UnsupportedPanic("Arceus's type from its plate".into()));
                }
                engine.species_value(species as i32, form, which) as u32
            }
            _ => std::panic::panic_any(crate::battle::UnsupportedPanic(format!("Pokemon_GetValue({param})"))),
        }
    }

    /// `Pokemon_SetValue` for a number.
    pub fn set_value(&mut self, _engine: &Engine, param: i32, v: u32) {
        match param {
            MON_DATA_STATUS => self.party[0..4].copy_from_slice(&v.to_le_bytes()),
            MON_DATA_LEVEL => self.party[4] = v as u8,
            MON_DATA_BALL_CAPSULE_ID => self.party[5] = v as u8,
            MON_DATA_HP => self.set_p16(6, v),
            MON_DATA_MAX_HP => self.set_p16(8, v),
            MON_DATA_ATK => self.set_p16(10, v),
            MON_DATA_DEF => self.set_p16(12, v),
            MON_DATA_SPEED => self.set_p16(14, v),
            MON_DATA_SP_ATK => self.set_p16(16, v),
            MON_DATA_SP_DEF => self.set_p16(18, v),
            MON_DATA_SPECIES => self.set16(0, v),
            MON_DATA_HELD_ITEM => self.set16(2, v),
            MON_DATA_OT_ID => self.set32(4, v),
            MON_DATA_EXPERIENCE => self.set32(8, v),
            MON_DATA_FRIENDSHIP => self.set8(12, v),
            MON_DATA_ABILITY => self.set8(13, v),
            MON_DATA_HP_EV..=MON_DATA_SHEEN => self.set8(16 + (param - MON_DATA_HP_EV) as usize, v),
            MON_DATA_MOVE1..=MON_DATA_MOVE4 => self.set16(32 + 2 * (param - MON_DATA_MOVE1) as usize, v),
            MON_DATA_MOVE1_PP..=MON_DATA_MOVE4_PP => self.set8(32 + 8 + (param - MON_DATA_MOVE1_PP) as usize, v),
            MON_DATA_MOVE1_PP_UPS..=MON_DATA_MOVE4_PP_UPS => self.set8(32 + 12 + (param - MON_DATA_MOVE1_PP_UPS) as usize, v),
            MON_DATA_HP_IV..=MON_DATA_SPDEF_IV => {
                let k = 5 * (param - MON_DATA_HP_IV) as u32;
                let w = (self.ivs() & !(31 << k)) | ((v & 31) << k);
                self.set32(32 + 0x10, w);
            }
            MON_DATA_IS_EGG => {
                let w = (self.ivs() & !(1 << 30)) | ((v & 1) << 30);
                self.set32(32 + 0x10, w);
            }
            MON_DATA_FORM => {
                let b = self.blocks[32 + 0x18];
                self.blocks[32 + 0x18] = (b & 0x07) | ((v as u8 & 0x1F) << 3);
            }
            MON_DATA_POKERUS => self.blocks[96 + 0x1A] = v as u8,
            _ => std::panic::panic_any(crate::battle::UnsupportedPanic(format!("Pokemon_SetValue({param})"))),
        }
    }

    /// The nickname (`MON_DATA_NICKNAME`), 11 characters.
    pub fn nickname(&self) -> [u16; 11] {
        std::array::from_fn(|i| if i == 10 { 0xFFFF } else { le16(&self.blocks, 64 + 2 * i) })
    }

    /// The original trainer's name (`MON_DATA_OT_NAME`), 8 characters.
    pub fn ot_name(&self) -> [u16; 8] {
        std::array::from_fn(|i| if i == 7 { 0xFFFF } else { le16(&self.blocks, 96 + 2 * i) })
    }

    /// HeartGold/SoulSilver's `ApplyMonMoodModifier`: the mood (block D 0x1F, s8) moves by `by`
    /// within -127..127, for a Pokémon that is not an egg.
    pub fn apply_mood_modifier(&mut self, engine: &Engine, by: i32) {
        let species = self.get_value(engine, MON_DATA_SPECIES_OR_EGG) as i32;
        if species != SPECIES_NONE && species != SPECIES_EGG {
            let mood = self.blocks[96 + 0x1F] as i8 as i32;
            self.blocks[96 + 0x1F] = (mood + by).clamp(-127, 127) as i8 as u8;
        }
    }

    /// `Pokemon_GetNature`.
    pub fn nature(&self) -> u8 {
        (self.personality % 25) as u8
    }
}

/// HeartGold/SoulSilver's `ResolveMonForm`: the same mapping as Platinum's.
pub fn hgss_form_index(species: i32, form: i32) -> i32 {
    let base = match species {
        SPECIES_DEOXYS if form != 0 && form <= DEOXYS_FORM_COUNT - 1 => 496 - 1,
        SPECIES_WORMADAM if form != 0 && form <= WORMADAM_FORM_COUNT - 1 => 499 - 1,
        SPECIES_GIRATINA if form != 0 && form <= GIRATINA_FORM_COUNT - 1 => 501 - 1,
        SPECIES_SHAYMIN if form != 0 && form <= SHAYMIN_FORM_COUNT - 1 => 502 - 1,
        SPECIES_ROTOM if form != 0 && form <= ROTOM_FORM_COUNT - 1 => 503 - 1,
        _ => return species,
    };
    base + form
}
