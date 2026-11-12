//! What the engine reads from the ROM, handed in by the simulator (which reads the ROM through the
//! `gen4` crate): the move table, item data, species data, experience tables, learnsets, the type
//! chart, the battle scripts, the AI script and the names of the battle and AI command tables.

use crate::consts::*;
use crate::ctx::MoveTable;
use std::collections::HashMap;

/// Which game the ROM is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Game {
    Platinum,
    HeartGold,
    SoulSilver,
}

impl Game {
    pub fn hgss(self) -> bool {
        self != Game::Platinum
    }
}

/// The ROM's data, as the engine uses it.
pub struct Rom {
    pub game: Game,
    /// The move table (`MoveTable` records by move id).
    pub moves: Vec<MoveTable>,
    /// Item data records (`ItemData`, in NARC order), and each item id's record.
    pub item_records: Vec<Vec<u8>>,
    pub item_record_of: Vec<u16>,
    /// Species data (`SpeciesData`, 0x2C bytes) by personal-NARC index.
    pub personal: Vec<Vec<u8>>,
    /// Experience tables by growth rate (101 entries, level 0 to 100).
    pub exp_tables: Vec<Vec<u32>>,
    /// Level-up learnsets by personal-NARC index: `(level << 9) | move`, without the 0xFFFF end.
    pub learnsets: Vec<Vec<u16>>,
    /// The type chart (`sTypeMatchupMultipliers`), three bytes a row, through the 0xFF row.
    pub type_chart: Vec<[u8; 3]>,
    /// Battle script NARCs by NARC id: each file's 32-bit words.
    pub scripts: HashMap<i32, Vec<Vec<i32>>>,
    /// The battle script command table (`sBattleCommands`): each opcode's C function name.
    pub battle_command_names: Vec<String>,
    /// The AI script (`gTrainerAITable`) as 32-bit words, and its address in RAM.
    pub ai_script: Vec<u32>,
    pub ai_script_base: u32,
    /// The AI command table (`sAICommandTable`): each opcode's C function name.
    pub ai_command_names: Vec<String>,
    /// Trainers with mid-battle messages: (trainer id, message type) pairs (`TrainerMessage` table).
    pub trainer_messages: Vec<(u16, u16)>,
    /// Pokédex weights (0.1 kg) by species: `[zukan_data, zukan_data_gira]` (member 1 of each), the
    /// second read for battlers in form 0 (`Pokedex_SetupGiratina`).
    pub weights: [Vec<i32>; 2],
    /// Party Pokémon are stored encrypted (the original games) rather than plain (the stp builds).
    pub encrypted_mons: bool,
}

/// The engine: the ROM's data and the battle command and AI command dispatch tables built from it.
pub struct Engine {
    pub rom: Rom,
    pub(crate) battle_commands: Vec<crate::script::CmdFn>,
    pub(crate) ai_commands: Vec<u16>,
}

impl Engine {
    /// Build the engine; fails when the ROM's command tables name a command the port lacks.
    pub fn new(rom: Rom) -> Result<Engine, String> {
        let battle_commands = crate::script::dispatch_table(&rom.battle_command_names)?;
        let ai_commands = rom.ai_command_names.iter().map(|n| crate::ai_table::index_of(n).ok_or_else(|| format!("the port has no AI command {n}"))).collect::<Result<_, _>>()?;
        Ok(Engine { rom, battle_commands, ai_commands })
    }

    /// `MoveTable_LoadParam`.
    pub fn move_param(&self, mv: i32, param: i32) -> u32 {
        let Some(m) = self.rom.moves.get(mv.max(0) as usize) else { return 0 };
        match param {
            MOVEATTRIBUTE_EFFECT => m.effect as u32,
            MOVEATTRIBUTE_CLASS => m.class as u32,
            MOVEATTRIBUTE_POWER => m.power as u32,
            MOVEATTRIBUTE_TYPE => m.type_ as u32,
            MOVEATTRIBUTE_ACCURACY => m.accuracy as u32,
            MOVEATTRIBUTE_PP => m.pp as u32,
            MOVEATTRIBUTE_EFFECT_CHANCE => m.effect_chance as u32,
            MOVEATTRIBUTE_RANGE => m.range as u32,
            MOVEATTRIBUTE_PRIORTY => m.priority as i32 as u32,
            MOVEATTRIBUTE_FLAGS => m.flags as u32,
            MOVEATTRIBUTE_CONTEST_EFFECT => m.contest[0] as u32,
            MOVEATTRIBUTE_CONTEST_TYPE => m.contest[1] as u32,
            _ => 0,
        }
    }

    /// `MoveTable_CalcMaxPP`.
    pub fn move_max_pp(&self, mv: u16, pp_ups: u8) -> u8 {
        let ups = pp_ups.min(3) as u32;
        let pp = self.move_param(mv as i32, MOVEATTRIBUTE_PP) as u8;
        pp.wrapping_add(((pp as u32 * 20 * ups) / 100) as u8)
    }

    /// The `ItemData` record of an item (`Item_Load(item, ITEM_FILE_TYPE_DATA)`; ids past the
    /// table read as no item).
    pub fn item_record(&self, item: i32) -> &[u8] {
        let item = if item < 0 || item as usize >= self.rom.item_record_of.len() { 0 } else { item as usize };
        let rec = self.rom.item_record_of[item] as usize;
        self.rom.item_records.get(rec).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// `Item_LoadParam`.
    pub fn item_param(&self, item: i32, param: i32) -> i32 {
        item_get(self.item_record(item), param)
    }

    /// `Pokemon_GetFormNarcIndex`: the personal-NARC index of a species' form.
    pub fn form_index(&self, species: i32, form: i32) -> i32 {
        if self.rom.game.hgss() {
            // HeartGold/SoulSilver's alternate forms follow its own table.
            return crate::pokemon::hgss_form_index(species, form);
        }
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

    /// `SpeciesData_GetFormValue` (form 0: `SpeciesData_GetSpeciesValue`).
    pub fn species_value(&self, species: i32, form: i32, param: i32) -> i32 {
        let i = self.form_index(species, form);
        let Some(d) = self.rom.personal.get(i.max(0) as usize) else { return 0 };
        let b = |k: usize| d.get(k).copied().unwrap_or(0) as i32;
        let ev = |k: u32| ((b(0x0A) | b(0x0B) << 8) >> (2 * k)) & 3;
        match param {
            SPECIES_DATA_BASE_HP => b(0),
            SPECIES_DATA_BASE_ATK => b(1),
            SPECIES_DATA_BASE_DEF => b(2),
            SPECIES_DATA_BASE_SPEED => b(3),
            SPECIES_DATA_BASE_SP_ATK => b(4),
            SPECIES_DATA_BASE_SP_DEF => b(5),
            SPECIES_DATA_TYPE_1 => b(6),
            SPECIES_DATA_TYPE_2 => b(7),
            SPECIES_DATA_CATCH_RATE => b(8),
            SPECIES_DATA_BASE_EXP_REWARD => b(9),
            SPECIES_DATA_EV_HP_YIELD => ev(0),
            SPECIES_DATA_EV_ATK_YIELD => ev(1),
            SPECIES_DATA_EV_DEF_YIELD => ev(2),
            SPECIES_DATA_EV_SPEED_YIELD => ev(3),
            SPECIES_DATA_EV_SP_ATK_YIELD => ev(4),
            SPECIES_DATA_EV_SP_DEF_YIELD => ev(5),
            SPECIES_DATA_HELD_ITEM_COMMON => b(0x0C) | b(0x0D) << 8,
            SPECIES_DATA_HELD_ITEM_RARE => b(0x0E) | b(0x0F) << 8,
            SPECIES_DATA_GENDER_RATIO => b(0x10),
            SPECIES_DATA_HATCH_CYCLES => b(0x11),
            SPECIES_DATA_BASE_FRIENDSHIP => b(0x12),
            SPECIES_DATA_EXP_RATE => b(0x13),
            SPECIES_DATA_EGG_GROUP_1 => b(0x14),
            SPECIES_DATA_EGG_GROUP_2 => b(0x15),
            SPECIES_DATA_ABILITY_1 => b(0x16),
            SPECIES_DATA_ABILITY_2 => b(0x17),
            SPECIES_DATA_SAFARI_FLEE_RATE => b(0x18),
            SPECIES_DATA_BODY_COLOR => b(0x19) & 0x7F,
            SPECIES_DATA_FLIP_SPRITE => b(0x19) >> 7,
            _ => 0,
        }
    }

    /// `Pokemon_GetSpeciesBaseExpAt` by growth rate.
    pub fn exp_at(&self, exp_rate: i32, level: i32) -> u32 {
        self.rom.exp_tables.get(exp_rate.max(0) as usize).and_then(|t| t.get(level.clamp(0, 100) as usize)).copied().unwrap_or(0)
    }

    /// `Pokemon_GetSpeciesBaseExpAt`.
    pub fn species_exp_at(&self, species: i32, level: i32) -> u32 {
        self.exp_at(self.species_value(species, 0, SPECIES_DATA_EXP_RATE), level)
    }

    /// `Pokemon_GetSpeciesLevelAt`.
    pub fn species_level_at(&self, species: i32, exp: u32) -> u32 {
        let rate = self.species_value(species, 0, SPECIES_DATA_EXP_RATE);
        let mut level = 1;
        while level <= 100 && self.exp_at(rate, level) <= exp {
            level += 1;
        }
        (level - 1) as u32
    }

    /// The level-up learnset of a species' form (`Pokemon_LoadLevelUpMovesOf`).
    pub fn learnset(&self, species: i32, form: i32) -> &[u16] {
        let i = self.form_index(species, form);
        self.rom.learnsets.get(i.max(0) as usize).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// A battle script NARC member.
    pub fn script(&self, narc: i32, file: i32) -> Option<&[i32]> {
        self.rom.scripts.get(&narc)?.get(file.max(0) as usize).map(|v| v.as_slice())
    }
}

/// `Item_Get` on an `ItemData` record.
pub fn item_get(d: &[u8], param: i32) -> i32 {
    let b = |k: usize| d.get(k).copied().unwrap_or(0) as i32;
    let w = |k: usize| b(k) | b(k + 1) << 8;
    let bits16 = w(8);
    match param {
        ITEM_PARAM_PRICE => w(0),
        ITEM_PARAM_HOLD_EFFECT => b(2),
        ITEM_PARAM_EFFECT_PARAM => b(3),
        ITEM_PARAM_PLUCK_EFFECT => b(4),
        ITEM_PARAM_FLING_EFFECT => b(5),
        ITEM_PARAM_FLING_POWER => b(6),
        ITEM_PARAM_NATURAL_GIFT_POWER => b(7),
        ITEM_PARAM_NATURAL_GIFT_TYPE => bits16 & 0x1F,
        ITEM_PARAM_PREVENT_TOSS => (bits16 >> 5) & 1,
        ITEM_PARAM_CAN_REGISTER => (bits16 >> 6) & 1,
        ITEM_PARAM_FIELD_POCKET => (bits16 >> 7) & 0xF,
        ITEM_PARAM_BATTLE_POCKET => (bits16 >> 11) & 0x1F,
        ITEM_PARAM_FIELD_USE_FUNC => b(10),
        ITEM_PARAM_BATTLE_USE_CATEGORY => b(11),
        ITEM_PARAM_PARTY_USE => b(12),
        _ => match b(12) {
            0 => b(14),
            1 => item_party_param(&d[d.len().min(14)..], param),
            _ => 0,
        },
    }
}

/// `ItemPartyParam_Get`.
fn item_party_param(p: &[u8], param: i32) -> i32 {
    let b = |k: usize| p.get(k).copied().unwrap_or(0) as i32;
    let bit = |byte: usize, k: u32| (b(byte) >> k) & 1;
    let nib = |byte: usize, hi: bool| if hi { b(byte) >> 4 } else { b(byte) & 0xF };
    let s = |k: usize| p.get(k).copied().unwrap_or(0) as i8 as i32;
    match param {
        ITEM_PARAM_HEAL_SLEEP => bit(0, 0),
        ITEM_PARAM_HEAL_POISON => bit(0, 1),
        ITEM_PARAM_HEAL_BURN => bit(0, 2),
        ITEM_PARAM_HEAL_FREEZE => bit(0, 3),
        ITEM_PARAM_HEAL_PARALYSIS => bit(0, 4),
        ITEM_PARAM_HEAL_CONFUSION => bit(0, 5),
        ITEM_PARAM_HEAL_ATTRACT => bit(0, 6),
        ITEM_PARAM_GUARD_SPEC => bit(0, 7),
        ITEM_PARAM_REVIVE => bit(1, 0),
        ITEM_PARAM_REVIVE_ALL => bit(1, 1),
        ITEM_PARAM_LEVEL_UP => bit(1, 2),
        ITEM_PARAM_EVOLVE => bit(1, 3),
        ITEM_PARAM_ATK_STAGES => nib(1, true),
        ITEM_PARAM_DEF_STAGES => nib(2, false),
        ITEM_PARAM_SPATK_STAGES => nib(2, true),
        ITEM_PARAM_SPDEF_STAGES => nib(3, false),
        ITEM_PARAM_SPEED_STAGES => nib(3, true),
        ITEM_PARAM_ACC_STAGES => nib(4, false),
        ITEM_PARAM_CRIT_STAGES => (b(4) >> 4) & 3,
        ITEM_PARAM_PP_UP => bit(4, 6),
        ITEM_PARAM_PP_MAX => bit(4, 7),
        ITEM_PARAM_PP_RESTORE => bit(5, 0),
        ITEM_PARAM_PP_RESTORE_ALL => bit(5, 1),
        ITEM_PARAM_HP_RESTORE => bit(5, 2),
        ITEM_PARAM_GIVE_HP_EVS => bit(5, 3),
        ITEM_PARAM_GIVE_ATK_EVS => bit(5, 4),
        ITEM_PARAM_GIVE_DEF_EVS => bit(5, 5),
        ITEM_PARAM_GIVE_SPEED_EVS => bit(5, 6),
        ITEM_PARAM_GIVE_SPATK_EVS => bit(5, 7),
        ITEM_PARAM_GIVE_SPDEF_EVS => bit(6, 0),
        ITEM_PARAM_GIVE_FRIENDSHIP_LOW => bit(6, 1),
        ITEM_PARAM_GIVE_FRIENDSHIP_MED => bit(6, 2),
        ITEM_PARAM_GIVE_FRIENDSHIP_HIGH => bit(6, 3),
        ITEM_PARAM_HP_EVS => s(7),
        ITEM_PARAM_ATK_EVS => s(8),
        ITEM_PARAM_DEF_EVS => s(9),
        ITEM_PARAM_SPEED_EVS => s(10),
        ITEM_PARAM_SPATK_EVS => s(11),
        ITEM_PARAM_SPDEF_EVS => s(12),
        ITEM_PARAM_HP_RESTORED => b(13),
        ITEM_PARAM_PP_RESTORED => b(14),
        ITEM_PARAM_FRIENDSHIP_LOW => s(15),
        ITEM_PARAM_FRIENDSHIP_MED => s(16),
        ITEM_PARAM_FRIENDSHIP_HIGH => s(17),
        _ => 0,
    }
}
