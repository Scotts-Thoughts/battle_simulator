//! Port of `src/battle/battle_lib.c` (Platinum), lines 1-4100. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, non_upper_case_globals, clippy::all)]

use crate::prelude::*;

// --- Constants the generated `consts.rs` lacks ------------------------------------------------

/// `enum CountAbilityMode` (`battle/battle_lib.h`).
pub const COUNT_ALIVE_BATTLERS_OUR_SIDE: i32 = 1;
pub const COUNT_ALL_BATTLERS_THEIR_SIDE: i32 = 2;
pub const COUNT_ALIVE_BATTLERS_THEIR_SIDE: i32 = 3;
pub const COUNT_ALIVE_BATTLERS_THEIR_SIDE_FLAG: i32 = 4;
pub const COUNT_ALL_BATTLERS: i32 = 5;
pub const COUNT_ALL_BATTLERS_EXCEPT_ME: i32 = 6;
pub const COUNT_ALL_BATTLERS_EXCEPT_ME_RETURN_BATTLER: i32 = 7;
pub const COUNT_ALIVE_BATTLERS: i32 = 8;
pub const COUNT_ALIVE_BATTLERS_EXCEPT_ME: i32 = 9;

/// `battle/battle_system.h`.
pub const ENEMY_IN_SLOT_RIGHT: i32 = 0;
pub const ENEMY_IN_SLOT_LEFT: i32 = 2;

/// `battle/btlcmd.h`.
pub const MSGCOND_SLEEP: i32 = 0;
pub const MSGCOND_POISON: i32 = 1;
pub const MSGCOND_BURN: i32 = 2;
pub const MSGCOND_PARALYSIS: i32 = 3;
pub const MSGCOND_FREEZE: i32 = 4;
pub const MSGCOND_CONFUSION: i32 = 5;
pub const MSGCOND_INFATUATION: i32 = 6;

/// `constants/overworld_weather.h`.
pub const OVERWORLD_WEATHER_RAINING: i32 = 2;
pub const OVERWORLD_WEATHER_HEAVY_RAIN: i32 = 3;
pub const OVERWORLD_WEATHER_THUNDERSTORM: i32 = 4;
pub const OVERWORLD_WEATHER_SNOWING: i32 = 5;
pub const OVERWORLD_WEATHER_HEAVY_SNOW: i32 = 6;
pub const OVERWORLD_WEATHER_BLIZZARD: i32 = 7;
pub const OVERWORLD_WEATHER_SANDSTORM: i32 = 10;
pub const OVERWORLD_WEATHER_FOG: i32 = 14;
pub const OVERWORLD_WEATHER_DEEP_FOG: i32 = 15;
pub const OVERWORLD_WEATHER_HARSH_SUN: i32 = 1001;
pub const OVERWORLD_WEATHER_TRICK_ROOM: i32 = 1002;

/// battle_lib.c's `TRMSG_*_FLAG`.
const TRMSG_ACTIVE_BATTLER_HALF_HP_FLAG: u8 = 2;
const TRMSG_LAST_BATTLER_FLAG: u8 = 3;
const TRMSG_LAST_BATTLER_HALF_HP_FLAG: u8 = 4;

/// The `battle_strings` message ids used here (`res/text/battle_strings.json` order).
pub const BattleStrings_Text_PokemonPreventsEscapeWithAbility_Ally: u16 = 39;
pub const BattleStrings_Text_PokemonsMoveIsDisabled_Ally: u16 = 609;
pub const BattleStrings_Text_PokemonCantUseTheSameMoveTwiceInARowDueToTheTorment: u16 = 612;
pub const BattleStrings_Text_PokemonCantUseMoveAfterTheTaunt_Ally: u16 = 613;
pub const BattleStrings_Text_PokemonCantUseTheSealedMove_Ally: u16 = 616;
pub const BattleStrings_Text_CantEscape2: u16 = 794;
pub const BattleStrings_Text_TheresNoPPLeftForThisMove: u16 = 823;
pub const BattleStrings_Text_TheItemAllowsTheUseOfOnlyMove: u16 = 911;
pub const BattleStrings_Text_PokemonCantUseMoveBecauseOfGravity_Ally: u16 = 1001;
pub const BattleStrings_Text_PokemonCantUseMoveBecauseOfMove_Ally: u16 = 1057;

// --- Static tables ----------------------------------------------------------------------------

/// `sStatStageBoosts` (battle_lib.c:6550): numerator, denominator by stage.
const S_STAT_STAGE_BOOSTS: [(u8, u8); 13] = [
    (10, 40),
    (10, 35),
    (10, 30),
    (10, 25),
    (10, 20),
    (10, 15),
    (10, 10),
    (15, 10),
    (20, 10),
    (25, 10),
    (30, 10),
    (35, 10),
    (40, 10),
];

/// `sSpeedHalvingItemEffects` (battle_lib.c:1160).
const S_SPEED_HALVING_ITEM_EFFECTS: [i32; 8] = [
    HOLD_EFFECT_EVS_UP_SPEED_DOWN,
    HOLD_EFFECT_SPEED_DOWN_GROUNDED,
    HOLD_EFFECT_LVLUP_HP_EV_UP,
    HOLD_EFFECT_LVLUP_ATK_EV_UP,
    HOLD_EFFECT_LVLUP_DEF_EV_UP,
    HOLD_EFFECT_LVLUP_SPEED_EV_UP,
    HOLD_EFFECT_LVLUP_SPATK_EV_UP,
    HOLD_EFFECT_LVLUP_SPDEF_EV_UP,
];

/// `sMovesAffectedByGravity` (battle_lib.c:3385).
const S_MOVES_AFFECTED_BY_GRAVITY: [i32; 6] = [MOVE_FLY, MOVE_BOUNCE, MOVE_JUMP_KICK, MOVE_HI_JUMP_KICK, MOVE_SPLASH, MOVE_MAGNET_RISE];

/// `sMovesAffectedByHealBlock` (battle_lib.c:3410).
const S_MOVES_AFFECTED_BY_HEAL_BLOCK: [i32; 14] = [
    MOVE_RECOVER,
    MOVE_SOFTBOILED,
    MOVE_REST,
    MOVE_MILK_DRINK,
    MOVE_MORNING_SUN,
    MOVE_SYNTHESIS,
    MOVE_MOONLIGHT,
    MOVE_SWALLOW,
    MOVE_HEAL_ORDER,
    MOVE_SLACK_OFF,
    MOVE_ROOST,
    MOVE_LUNAR_DANCE,
    MOVE_HEALING_WISH,
    MOVE_WISH,
];

/// `sSoundMoves` (battle_lib.c:3473).
const S_SOUND_MOVES: [i32; 12] = [
    MOVE_GROWL,
    MOVE_ROAR,
    MOVE_SING,
    MOVE_SUPERSONIC,
    MOVE_SCREECH,
    MOVE_SNORE,
    MOVE_UPROAR,
    MOVE_METAL_SOUND,
    MOVE_GRASS_WHISTLE,
    MOVE_HYPER_VOICE,
    MOVE_BUG_BUZZ,
    MOVE_CHATTER,
];

/// `Item_IsMail` (item.c:326): the mail items are Grass Mail to Brick Mail.
pub fn item_is_mail(item: u16) -> bool {
    (ITEM_GRASS_MAIL..=ITEM_BRICK_MAIL).contains(&(item as i32))
}

/// `SpeciesData_GetGenderOf` / `Pokemon_GetGenderOf` (pokemon.c:2707).
pub fn pokemon_get_gender_of(engine: &Engine, species: u16, personality: u32) -> u8 {
    let ratio = engine.species_value(species as i32, 0, SPECIES_DATA_GENDER_RATIO) as u8;
    match ratio as i32 {
        GENDER_RATIO_MALE_ONLY => return GENDER_MALE as u8,
        GENDER_RATIO_FEMALE_ONLY => return GENDER_FEMALE as u8,
        GENDER_RATIO_NO_GENDER => return GENDER_NONE as u8,
        _ => {}
    }
    if ratio as u32 > (personality & 0xFF) {
        GENDER_FEMALE as u8
    } else {
        GENDER_MALE as u8
    }
}

impl Pokemon {
    /// `Pokemon_GetGender` (pokemon.c:2691).
    pub fn get_gender(&self, engine: &Engine) -> u8 {
        let species = self.get_value(engine, MON_DATA_SPECIES) as u16;
        let personality = self.get_value(engine, MON_DATA_PERSONALITY);
        pokemon_get_gender_of(engine, species, personality)
    }

    /// `Pokemon_IsShiny` (pokemon.c:2738).
    pub fn is_shiny(&self, engine: &Engine) -> u8 {
        let ot_id = self.get_value(engine, MON_DATA_OT_ID);
        let pid = self.get_value(engine, MON_DATA_PERSONALITY);
        ((((ot_id & 0xFFFF0000) >> 16) ^ (ot_id & 0xFFFF) ^ ((pid & 0xFFFF0000) >> 16) ^ (pid & 0xFFFF)) < 8) as u8
    }
}

impl<'e> Battle<'e> {
    // --- Helpers (not C functions of this range) ---------------------------------------------

    /// One row of the type chart (`sTypeMatchupMultipliers[i]`), from the ROM.
    #[inline]
    fn type_chart(&self, i: i32) -> [u8; 3] {
        self.engine.rom.type_chart[i as usize]
    }

    /// `MOVE_DATA(move)`.
    #[inline]
    fn l1_move_data(&self, mv: i32) -> MoveTable {
        self.ctx.ai_context.move_table[mv as usize]
    }

    /// `BattleSystem_GetItemData` without `&mut self` (for `BattleMon_Get`).
    fn item_data_ro(&self, item: u16, param: i32) -> i32 {
        crate::rom::item_get(self.engine.item_record(item as i32), param)
    }

    /// `Battler_MonType` (battle_lib.c:7618) without `&mut self`, for `BattleMon_Get`.
    fn battler_mon_type_ro(&self, battler: i32, param_id: i32) -> u8 {
        let m = &self.ctx.battle_mons[battler as usize];
        let mut type_ = if param_id == BATTLEMON_TYPE_1 { m.type1 } else { m.type2 };
        if m.species as i32 == SPECIES_ARCEUS && m.ability as i32 == ABILITY_MULTITYPE {
            type_ = match self.item_data_ro(m.held_item, ITEM_PARAM_HOLD_EFFECT) {
                HOLD_EFFECT_ARCEUS_FIRE => TYPE_FIRE,
                HOLD_EFFECT_ARCEUS_WATER => TYPE_WATER,
                HOLD_EFFECT_ARCEUS_ELECTRIC => TYPE_ELECTRIC,
                HOLD_EFFECT_ARCEUS_GRASS => TYPE_GRASS,
                HOLD_EFFECT_ARCEUS_ICE => TYPE_ICE,
                HOLD_EFFECT_ARCEUS_FIGHTING => TYPE_FIGHTING,
                HOLD_EFFECT_ARCEUS_POISON => TYPE_POISON,
                HOLD_EFFECT_ARCEUS_GROUND => TYPE_GROUND,
                HOLD_EFFECT_ARCEUS_FLYING => TYPE_FLYING,
                HOLD_EFFECT_ARCEUS_PSYCHIC => TYPE_PSYCHIC,
                HOLD_EFFECT_ARCEUS_BUG => TYPE_BUG,
                HOLD_EFFECT_ARCEUS_ROCK => TYPE_ROCK,
                HOLD_EFFECT_ARCEUS_GHOST => TYPE_GHOST,
                HOLD_EFFECT_ARCEUS_DRAGON => TYPE_DRAGON,
                HOLD_EFFECT_ARCEUS_DARK => TYPE_DARK,
                HOLD_EFFECT_ARCEUS_STEEL => TYPE_STEEL,
                _ => TYPE_NORMAL,
            } as u8;
        }
        type_
    }

    /// `MON_HAS_TYPE(mon, type)`.
    fn l1_mon_has_type(&self, mon: i32, type_: i32) -> bool {
        self.battle_mon_get(mon, BATTLEMON_TYPE_1) == type_ || self.battle_mon_get(mon, BATTLEMON_TYPE_2) == type_
    }

    /// `MON_IS_NOT_TYPE(mon, type)`.
    fn l1_mon_is_not_type(&self, mon: i32, type_: i32) -> bool {
        self.battle_mon_get(mon, BATTLEMON_TYPE_1) != type_ && self.battle_mon_get(mon, BATTLEMON_TYPE_2) != type_
    }

    /// `NO_CLOUD_NINE`.
    fn l1_no_cloud_nine(&self) -> bool {
        self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) == 0
            && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) == 0
    }

    /// `Trainer_HasMessageType` (trainer_data.c:98), from the ROM's trainer message table.
    fn trainer_has_message_type(&self, trainer_id: i32, msg_type: i32) -> bool {
        self.engine.rom.trainer_messages.contains(&(trainer_id as u16, msg_type as u16))
    }

    /// The Pokédex weight of a species (`Pokedex_HeightWeightData_Weight` after
    /// `Pokedex_SetupGiratina(formNum)`: form 0 reads the Giratina-variant table).
    fn pokedex_weight(&self, species: u16, form_num: u32) -> i32 {
        let table = &self.engine.rom.weights[(form_num == 0) as usize];
        match table.get(species as usize) {
            Some(&w) => w,
            None => self.unsupported(format!("the Pokédex weight of species {species}")),
        }
    }

    /// `BattleController_EmitUpdatePartyMon` (battle_controller.c:1462) and the client's
    /// `BtlIOCmd_UpdatePartyMon` (battle_io_command.c:575), which writes the battle mon back to its
    /// party Pokémon (done at once: the clients are always done).
    pub fn battle_controller_emit_update_party_mon(&mut self, battler: i32) {
        let b = battler as usize;
        let m = self.ctx.battle_mons[b];
        let party_slot = (self.ctx.selected_party_slot[b] & 0xF) as i32;
        let mimicked_move_slot = m.move_effects_data.mimicked_move_slot() & 0xF;
        let cur_hp = m.cur_hp as i16;
        let held_item = m.held_item;
        let knocked_off_items_mask = self.ctx.side_conditions[self.battle_system_get_battler_side(battler) as usize].knocked_off_items_mask();
        let form_num = m.form_num() as u16;
        let ability = m.ability as i32;
        let (status, status_volatile) = if cur_hp != 0 { (m.status & !u::MON_CONDITION_TOXIC_COUNTER, m.status_volatile) } else { (0, m.status_volatile) };
        let mut update_form = 0;
        if self.ctx.battle_status_mask2 & u::SYSCTL_FORM_CHANGE != 0 {
            update_form = 1;
            self.ctx.battle_status_mask2 &= !u::SYSCTL_FORM_CHANGE;
        }
        let mut update_stats = 0;
        if self.ctx.battle_status_mask2 & u::SYSCTL_RECALC_MON_STATS != 0 {
            update_stats = 1;
            update_form = 1;
            self.ctx.battle_status_mask2 &= !u::SYSCTL_RECALC_MON_STATS;
        }

        // BtlIOCmd_UpdatePartyMon
        let engine = self.engine;
        let mon = self.party_mon_mut(battler, party_slot);
        if status_volatile & u::VOLATILE_CONDITION_TRANSFORM == 0 {
            for i in 0..LEARNED_MOVES_MAX {
                if mimicked_move_slot & flag_index(i) == 0 {
                    mon.set_value(engine, MON_DATA_MOVE1 + i, m.moves[i as usize] as u32);
                    mon.set_value(engine, MON_DATA_MOVE1_PP + i, m.pp_cur[i as usize] as u32);
                }
            }
        }
        if knocked_off_items_mask & flag_index(party_slot) == 0 {
            mon.set_value(engine, MON_DATA_HELD_ITEM, held_item as u32);
        }
        mon.set_value(engine, MON_DATA_HP, cur_hp as u16 as u32);
        mon.set_value(engine, MON_DATA_STATUS, status);
        if update_form != 0 {
            mon.set_value(engine, MON_DATA_FORM, form_num as u8 as u32);
        }
        if update_stats != 0 {
            mon.set_value(engine, MON_DATA_ABILITY, ability as u8 as u32);
            self.unsupported("Pokemon_CalcLevelAndStats after a form change (BtlIOCmd_UpdatePartyMon)");
        }
    }

    // --- battle_lib.c ----------------------------------------------------------------------------

    /// `BattleSystem_InitBattleMon` (battle_lib.c:70).
    pub fn battle_system_init_battle_mon(&mut self, battler: i32, party_slot: i32) {
        let engine = self.engine;
        let mon = self.party_mon(battler, party_slot).clone();
        let b = battler as usize;
        let get = |p: i32| mon.get_value(engine, p);

        {
            let bm = &mut self.ctx.battle_mons[b];
            bm.species = get(MON_DATA_SPECIES) as u16;
            bm.attack = get(MON_DATA_ATK) as u16;
            bm.defense = get(MON_DATA_DEF) as u16;
            bm.speed = get(MON_DATA_SPEED) as u16;
            bm.sp_attack = get(MON_DATA_SP_ATK) as u16;
            bm.sp_defense = get(MON_DATA_SP_DEF) as u16;

            for i in 0..LEARNED_MOVES_MAX {
                bm.moves[i as usize] = get(MON_DATA_MOVE1 + i) as u16;
                bm.pp_cur[i as usize] = get(MON_DATA_MOVE1_PP + i) as u8;
                bm.pp_ups[i as usize] = get(MON_DATA_MOVE1_PP_UPS + i) as u8;
            }

            bm.set_hp_iv(get(MON_DATA_HP_IV));
            bm.set_attack_iv(get(MON_DATA_ATK_IV));
            bm.set_defense_iv(get(MON_DATA_DEF_IV));
            bm.set_speed_iv(get(MON_DATA_SPEED_IV));
            bm.set_sp_attack_iv(get(MON_DATA_SPATK_IV));
            bm.set_sp_defense_iv(get(MON_DATA_SPDEF_IV));
            bm.set_is_egg(get(MON_DATA_IS_EGG));
            bm.set_has_nickname(get(MON_DATA_HAS_NICKNAME));
        }

        if self.ctx.battle_status_mask & u::SYSCTL_BATON_PASS == 0 {
            for i in 0..BATTLE_STAT_MAX as usize {
                self.ctx.battle_mons[b].stat_boosts[i] = DEFAULT_STAT_STAGE as i8;
            }
        }

        let gender = mon.get_gender(engine);
        let is_shiny = mon.is_shiny(engine);
        let battle_type = self.battle_system_get_battle_type();
        let side = self.battle_system_get_battler_side(battler) as i32;
        {
            let bm = &mut self.ctx.battle_mons[b];
            bm.set_weather_ability_announced(0);
            bm.set_intimidate_announced(0);
            bm.set_trace_announced(0);
            bm.set_download_announced(0);
            bm.set_anticipation_announced(0);
            bm.set_forewarn_announced(0);
            bm.set_slow_start_announced(0);
            bm.set_slow_start_finished(0);
            bm.set_frisk_announced(0);
            bm.set_mold_breaker_announced(0);
            bm.set_pressure_announced(0);
            bm.type1 = get(MON_DATA_TYPE_1) as u8;
            bm.type2 = get(MON_DATA_TYPE_2) as u8;
            bm.set_gender(gender as u32);
            bm.set_is_shiny(is_shiny as u32);

            if battle_type & u::BATTLE_TYPE_NO_ABILITIES != 0 {
                bm.ability = ABILITY_NONE as u8;
                bm.status = MON_CONDITION_NONE as u32;
                bm.held_item = ITEM_NONE as u16;
            } else {
                bm.ability = get(MON_DATA_ABILITY) as u8;
                bm.status = get(MON_DATA_STATUS);
                bm.held_item = get(MON_DATA_HELD_ITEM) as u16;
            }

            if battle_type & u::BATTLE_TYPE_NO_ABILITIES != 0 && side == BATTLER_US {
                bm.set_form_num(0);
            } else {
                bm.set_form_num(get(MON_DATA_FORM));
            }

            bm.level = get(MON_DATA_LEVEL) as u8;
            bm.friendship = get(MON_DATA_FRIENDSHIP) as u8;
            bm.cur_hp = get(MON_DATA_HP) as i32;
            bm.max_hp = get(MON_DATA_MAX_HP);
            bm.exp = get(MON_DATA_EXPERIENCE);
            bm.personality = get(MON_DATA_PERSONALITY);
            bm.ot_id = get(MON_DATA_OT_ID);
            bm.set_ot_gender(get(MON_DATA_OT_GENDER));
            bm.captured_ball = get(MON_DATA_POKEBALL) as u8;
        }

        // Pokedex_SetupGiratina(formNum); Pokedex_HeightWeightData_Weight(..., species)
        let (species, form_num) = (self.ctx.battle_mons[b].species, self.ctx.battle_mons[b].form_num());
        let weight = self.pokedex_weight(species, form_num);
        {
            let bm = &mut self.ctx.battle_mons[b];
            bm.weight = weight;
            bm.nickname = mon.nickname();
            bm.ot_name = mon.ot_name();
            bm.times_damaged = 0;
            bm.trainer_message_flags = 0;
        }

        let side = side as usize;
        if self.ctx.side_conditions[side].knocked_off_items_mask() & flag_index(self.ctx.selected_party_slot[b] as i32) != 0 {
            self.ctx.battle_mons[b].held_item = ITEM_NONE as u16;
            self.ctx.battle_mons[b].move_effects_data.set_can_unburden(0);
        } else if self.ctx.battle_mons[b].held_item != 0 {
            self.ctx.battle_mons[b].move_effects_data.set_can_unburden(1);
        }
    }

    /// `BattleSystem_ReloadPokemon` (battle_lib.c:169).
    pub fn battle_system_reload_pokemon(&mut self, battler: i32, party_slot: i32) {
        let engine = self.engine;
        let mon = self.party_mon(battler, party_slot).clone();
        let get = |p: i32| mon.get_value(engine, p);
        let bm = &mut self.ctx.battle_mons[battler as usize];

        bm.attack = get(MON_DATA_ATK) as u16;
        bm.defense = get(MON_DATA_DEF) as u16;
        bm.speed = get(MON_DATA_SPEED) as u16;
        bm.sp_attack = get(MON_DATA_SP_ATK) as u16;
        bm.sp_defense = get(MON_DATA_SP_DEF) as u16;
        bm.level = get(MON_DATA_LEVEL) as u8;
        bm.friendship = get(MON_DATA_FRIENDSHIP) as u8;
        bm.cur_hp = get(MON_DATA_HP) as i32;
        bm.max_hp = get(MON_DATA_MAX_HP);

        if bm.status_volatile & u::VOLATILE_CONDITION_TRANSFORM == 0 {
            for i in 0..LEARNED_MOVES_MAX {
                if bm.move_effects_data.mimicked_move_slot() & flag_index(i) == 0 {
                    bm.moves[i as usize] = get(MON_DATA_MOVE1 + i) as u16;
                    bm.pp_cur[i as usize] = get(MON_DATA_MOVE1_PP + i) as u8;
                    bm.pp_ups[i as usize] = get(MON_DATA_MOVE1_PP_UPS + i) as u8;
                }
            }
            bm.exp = get(MON_DATA_EXPERIENCE);
        }
    }

    /// `BattleMon_Get` (battle_lib.c:301).
    /// Native signature: no destination buffer (the nickname and OT name are read from the fields).
    pub fn battle_mon_get(&self, battler: i32, param_id: i32) -> i32 {
        let m = &self.ctx.battle_mons[battler as usize];
        let d = &m.move_effects_data;
        match param_id {
            BATTLEMON_SPECIES => m.species as i32,
            BATTLEMON_ATTACK => m.attack as i32,
            BATTLEMON_DEFENSE => m.defense as i32,
            BATTLEMON_SPEED => m.speed as i32,
            BATTLEMON_SP_ATTACK => m.sp_attack as i32,
            BATTLEMON_SP_DEFENSE => m.sp_defense as i32,
            BATTLEMON_MOVE_1..=BATTLEMON_MOVE_4 => m.moves[(param_id - BATTLEMON_MOVE_1) as usize] as i32,
            BATTLEMON_HP_IV => m.hp_iv() as i32,
            BATTLEMON_ATTACK_IV => m.attack_iv() as i32,
            BATTLEMON_DEFENSE_IV => m.defense_iv() as i32,
            BATTLEMON_SPEED_IV => m.speed_iv() as i32,
            BATTLEMON_SP_ATTACK_IV => m.sp_attack_iv() as i32,
            BATTLEMON_SP_DEFENSE_IV => m.sp_defense_iv() as i32,
            BATTLEMON_IS_EGG => m.is_egg() as i32,
            BATTLEMON_HAS_NICKNAME => m.has_nickname() as i32,
            BATTLEMON_HP_STAGE..=BATTLEMON_EVASION_STAGE => m.stat_boosts[(param_id - BATTLEMON_HP_STAGE) as usize] as i32,
            BATTLEMON_ABILITY => m.ability as i32,
            BATTLEMON_TYPE_1 | BATTLEMON_TYPE_2 => self.battler_mon_type_ro(battler, param_id) as i32,
            BATTLEMON_GENDER => m.gender() as i32,
            BATTLEMON_IS_SHINY => m.is_shiny() as i32,
            BATTLEMON_CUR_PP_1..=BATTLEMON_CUR_PP_4 => m.pp_cur[(param_id - BATTLEMON_CUR_PP_1) as usize] as i32,
            BATTLEMON_PP_UPS_1..=BATTLEMON_PP_UPS_4 => m.pp_ups[(param_id - BATTLEMON_PP_UPS_1) as usize] as i32,
            BATTLEMON_MAX_PP_1..=BATTLEMON_MAX_PP_4 => {
                let k = (param_id - BATTLEMON_MAX_PP_1) as usize;
                self.engine.move_max_pp(m.moves[k], m.pp_ups[k]) as i32
            }
            BATTLEMON_LEVEL => m.level as i32,
            BATTLEMON_FRIENDSHIP => m.friendship as i32,
            // The buffer forms copy the name out and return 0.
            BATTLEMON_NICKNAME | BATTLEMON_NICKNAME_STRING | BATTLEMON_OT_NAME => 0,
            BATTLEMON_CUR_HP => m.cur_hp,
            BATTLEMON_MAX_HP => m.max_hp as i32,
            BATTLEMON_EXP => m.exp as i32,
            BATTLEMON_PERSONALITY => m.personality as i32,
            BATTLEMON_STATUS => m.status as i32,
            BATTLEMON_VOLATILE_STATUS => m.status_volatile as i32,
            BATTLEMON_OT_ID => m.ot_id as i32,
            BATTLEMON_HELD_ITEM => m.held_item as i32,
            BATTLEMON_TIMES_DAMAGED => m.times_damaged as i32,
            BATTLEMON_TRAINER_MESSAGE_FLAGS => m.trainer_message_flags as i32,
            BATTLEMON_OT_GENDER => m.ot_gender() as i32,
            BATTLEMON_MOVE_EFFECTS_MASK => m.move_effects_mask as i32,
            BATTLEMON_MOVE_EFFECTS_TEMP => m.move_effects_temp as i32,
            BATTLEMON_DISABLED_TURNS => d.disabled_turns() as i32,
            BATTLEMON_ENCORED_TURNS => d.encored_turns() as i32,
            BATTLEMON_CHARGED_TURNS => d.charged_turns() as i32,
            BATTLEMON_TAUNTED_TURNS => d.taunted_turns() as i32,
            BATTLEMON_SUCCESSFUL_PROTECT_TURNS => d.protect_success_turns() as i32,
            BATTLEMON_PERISH_SONG_TURNS => d.perish_song_turns() as i32,
            BATTLEMON_ROLLOUT_COUNT => d.rollout_count() as i32,
            BATTLEMON_FURY_CUTTER_COUNT => d.fury_cutter_count() as i32,
            BATTLEMON_STOCKPILE_COUNT => d.stockpile_count() as i32,
            BATTLEMON_STOCKPILE_DEF_BOOSTS => d.stockpile_def_boosts() as i32,
            BATTLEMON_STOCKPILE_SPDEF_BOOSTS => d.stockpile_sp_def_boosts() as i32,
            BATTLEMON_TRUANT => d.truant() as i32,
            BATTLEMON_FLASH_FIRE => d.flash_fire() as i32,
            BATTLEMON_LOCK_ON_TARGET => d.lock_on_target() as i32,
            BATTLEMON_MIMICKED_MOVE_SLOT => d.mimicked_move_slot() as i32,
            BATTLEMON_BIND_TARGET => d.bind_target() as i32,
            BATTLEMON_MEAN_LOOK_TARGET => d.mean_look_target() as i32,
            BATTLEMON_LAST_RESORT_COUNT => d.last_resort_count() as i32,
            BATTLEMON_MAGNET_RISE_TURNS => d.magnet_rise_turns() as i32,
            BATTLEMON_HEAL_BLOCK_TURNS => d.heal_block_turns() as i32,
            BATTLEMON_EMBARGO_TURNS => d.embargo_turns() as i32,
            BATTLEMON_CAN_UNBURDEN => d.can_unburden() as i32,
            BATTLEMON_METRONOME_TURNS => d.metronome_turns() as i32,
            BATTLEMON_MICLE_BERRY => d.micle_berry() as i32,
            BATTLEMON_CUSTAP_BERRY => d.custap_berry() as i32,
            BATTLEMON_QUICK_CLAW => d.quick_claw() as i32,
            BATTLEMON_RECHARGE_TURN_NUMBER => d.recharge_turn_number,
            BATTLEMON_FAKE_OUT_TURN_NUMBER => d.fake_out_turn_number,
            BATTLEMON_SLOW_START_TURN_NUMBER => d.slow_start_turn_number,
            BATTLEMON_SUBSTITUTE_HP => d.substitute_hp,
            BATTLEMON_TRANSFORMED_PERSONALITY => d.transformed_pid as i32,
            BATTLEMON_DISABLED_MOVE => d.disabled_move as i32,
            BATTLEMON_ENCORED_MOVE => d.encored_move as i32,
            BATTLEMON_BINDING_MOVE => d.binding_move as i32,
            BATTLEMON_ITEM_HP_RECOVERY => d.item_hp_recovery,
            BATTLEMON_SLOW_START_ANNOUNCED => m.slow_start_announced() as i32,
            BATTLEMON_SLOW_START_FINISHED => m.slow_start_finished() as i32,
            BATTLEMON_FORM_NUM => m.form_num() as i32,
            BATTLEMON_TEMP => self.battle_mon_get(battler, self.ctx.script_temp),
            // GF_ASSERT(FALSE)
            _ => 0,
        }
    }

    /// `BattleMon_Set` (battle_lib.c:587).
    /// Native signature: the value itself instead of a pointer to it (read at the field's width,
    /// as the C reads the pointer).
    pub fn battle_mon_set(&mut self, battler: i32, param_id: i32, value: i32) {
        if param_id == BATTLEMON_TEMP {
            let p = self.ctx.script_temp;
            self.battle_mon_set(battler, p, value);
            return;
        }
        if param_id == BATTLEMON_NICKNAME || param_id == BATTLEMON_OT_NAME {
            self.unsupported("BattleMon_Set of a name buffer");
        }
        let mon = &mut self.ctx.battle_mons[battler as usize];
        let v8 = value as u8 as u32;
        match param_id {
            BATTLEMON_SPECIES => mon.species = value as u16,
            BATTLEMON_ATTACK => mon.attack = value as u16,
            BATTLEMON_DEFENSE => mon.defense = value as u16,
            BATTLEMON_SPEED => mon.speed = value as u16,
            BATTLEMON_SP_ATTACK => mon.sp_attack = value as u16,
            BATTLEMON_SP_DEFENSE => mon.sp_defense = value as u16,
            BATTLEMON_MOVE_1..=BATTLEMON_MOVE_4 => mon.moves[(param_id - BATTLEMON_MOVE_1) as usize] = value as u16,
            BATTLEMON_HP_IV => mon.set_hp_iv(v8),
            BATTLEMON_ATTACK_IV => mon.set_attack_iv(v8),
            BATTLEMON_DEFENSE_IV => mon.set_defense_iv(v8),
            BATTLEMON_SPEED_IV => mon.set_speed_iv(v8),
            BATTLEMON_SP_ATTACK_IV => mon.set_sp_attack_iv(v8),
            BATTLEMON_SP_DEFENSE_IV => mon.set_sp_defense_iv(v8),
            BATTLEMON_IS_EGG => mon.set_is_egg(v8),
            BATTLEMON_HAS_NICKNAME => mon.set_has_nickname(v8),
            BATTLEMON_HP_STAGE..=BATTLEMON_EVASION_STAGE => mon.stat_boosts[(param_id - BATTLEMON_HP_STAGE) as usize] = value as i8,
            BATTLEMON_ABILITY => mon.ability = value as u8,
            BATTLEMON_TYPE_1 => mon.type1 = value as u8,
            BATTLEMON_TYPE_2 => mon.type2 = value as u8,
            BATTLEMON_GENDER => mon.set_gender(v8),
            BATTLEMON_IS_SHINY => mon.set_is_shiny(v8),
            BATTLEMON_CUR_PP_1..=BATTLEMON_CUR_PP_4 => mon.pp_cur[(param_id - BATTLEMON_CUR_PP_1) as usize] = value as u8,
            BATTLEMON_PP_UPS_1..=BATTLEMON_PP_UPS_4 => mon.pp_ups[(param_id - BATTLEMON_PP_UPS_1) as usize] = value as u8,
            BATTLEMON_MAX_PP_1..=BATTLEMON_MAX_PP_4 => {} // GF_ASSERT(FALSE)
            BATTLEMON_LEVEL => mon.level = value as u8,
            BATTLEMON_FRIENDSHIP => mon.friendship = value as u8,
            BATTLEMON_CUR_HP => mon.cur_hp = value as i16 as i32,
            BATTLEMON_MAX_HP => mon.max_hp = value as u16 as u32,
            BATTLEMON_EXP => mon.exp = value as u32,
            BATTLEMON_PERSONALITY => mon.personality = value as u32,
            BATTLEMON_STATUS => mon.status = value as u32,
            BATTLEMON_VOLATILE_STATUS => mon.status_volatile = value as u32,
            BATTLEMON_OT_ID => mon.ot_id = value as u32,
            BATTLEMON_HELD_ITEM => mon.held_item = value as u16,
            BATTLEMON_TIMES_DAMAGED => mon.times_damaged = value as u8,
            BATTLEMON_TRAINER_MESSAGE_FLAGS => mon.trainer_message_flags = value as u8,
            BATTLEMON_OT_GENDER => mon.set_ot_gender(v8),
            BATTLEMON_MOVE_EFFECTS_MASK => mon.move_effects_mask = value as u32,
            BATTLEMON_MOVE_EFFECTS_TEMP => mon.move_effects_temp = value as u32,
            BATTLEMON_DISABLED_TURNS => mon.move_effects_data.set_disabled_turns(v8),
            BATTLEMON_ENCORED_TURNS => mon.move_effects_data.set_encored_turns(v8),
            BATTLEMON_CHARGED_TURNS => mon.move_effects_data.set_charged_turns(v8),
            BATTLEMON_TAUNTED_TURNS => mon.move_effects_data.set_taunted_turns(v8),
            BATTLEMON_SUCCESSFUL_PROTECT_TURNS => mon.move_effects_data.set_protect_success_turns(v8),
            BATTLEMON_PERISH_SONG_TURNS => mon.move_effects_data.set_perish_song_turns(v8),
            BATTLEMON_ROLLOUT_COUNT => mon.move_effects_data.set_rollout_count(v8),
            BATTLEMON_FURY_CUTTER_COUNT => mon.move_effects_data.set_fury_cutter_count(v8),
            BATTLEMON_STOCKPILE_COUNT => mon.move_effects_data.set_stockpile_count(v8),
            BATTLEMON_STOCKPILE_DEF_BOOSTS => mon.move_effects_data.set_stockpile_def_boosts(v8),
            BATTLEMON_STOCKPILE_SPDEF_BOOSTS => mon.move_effects_data.set_stockpile_sp_def_boosts(v8),
            BATTLEMON_TRUANT => mon.move_effects_data.set_truant(v8),
            BATTLEMON_FLASH_FIRE => mon.move_effects_data.set_flash_fire(v8),
            BATTLEMON_LOCK_ON_TARGET => mon.move_effects_data.set_lock_on_target(v8),
            BATTLEMON_MIMICKED_MOVE_SLOT => mon.move_effects_data.set_mimicked_move_slot(v8),
            BATTLEMON_BIND_TARGET => mon.move_effects_data.set_bind_target(v8),
            BATTLEMON_MEAN_LOOK_TARGET => mon.move_effects_data.set_mean_look_target(v8),
            BATTLEMON_LAST_RESORT_COUNT => mon.move_effects_data.set_last_resort_count(v8),
            BATTLEMON_MAGNET_RISE_TURNS => mon.move_effects_data.set_magnet_rise_turns(v8),
            BATTLEMON_HEAL_BLOCK_TURNS => mon.move_effects_data.set_heal_block_turns(v8),
            BATTLEMON_EMBARGO_TURNS => mon.move_effects_data.set_embargo_turns(v8),
            BATTLEMON_CAN_UNBURDEN => mon.move_effects_data.set_can_unburden(v8),
            BATTLEMON_METRONOME_TURNS => mon.move_effects_data.set_metronome_turns(v8),
            BATTLEMON_MICLE_BERRY => mon.move_effects_data.set_micle_berry(v8),
            BATTLEMON_CUSTAP_BERRY => mon.move_effects_data.set_custap_berry(v8),
            BATTLEMON_QUICK_CLAW => mon.move_effects_data.set_quick_claw(v8),
            BATTLEMON_RECHARGE_TURN_NUMBER => mon.move_effects_data.recharge_turn_number = value,
            BATTLEMON_FAKE_OUT_TURN_NUMBER => mon.move_effects_data.fake_out_turn_number = value,
            BATTLEMON_SLOW_START_TURN_NUMBER => mon.move_effects_data.slow_start_turn_number = value,
            BATTLEMON_SUBSTITUTE_HP => mon.move_effects_data.substitute_hp = value,
            BATTLEMON_TRANSFORMED_PERSONALITY => mon.move_effects_data.transformed_pid = value as u32,
            BATTLEMON_DISABLED_MOVE => mon.move_effects_data.disabled_move = value as u16,
            BATTLEMON_ENCORED_MOVE => mon.move_effects_data.encored_move = value as u16,
            BATTLEMON_BINDING_MOVE => mon.move_effects_data.binding_move = value as u16,
            BATTLEMON_ITEM_HP_RECOVERY => mon.move_effects_data.item_hp_recovery = value,
            BATTLEMON_SLOW_START_ANNOUNCED => mon.set_slow_start_announced(v8),
            BATTLEMON_SLOW_START_FINISHED => mon.set_slow_start_finished(v8),
            BATTLEMON_FORM_NUM => mon.set_form_num(v8),
            // GF_ASSERT(FALSE)
            _ => {}
        }
    }

    /// `Battler_AddVal` (battle_lib.c:940).
    pub fn battler_add_val(&mut self, battler: i32, param_id: i32, val: i32) {
        let engine = self.engine;
        Self::battle_mon_add_val(engine, &mut self.ctx.battle_mons[battler as usize], param_id, val);
    }

    /// `BattleMon_AddVal` (battle_lib.c:945).
    /// Native signature: no `self` (it touches only the mon), but the engine for
    /// `MoveTable_CalcMaxPP`.
    pub fn battle_mon_add_val(engine: &Engine, mon: &mut BattleMon, param_id: i32, val: i32) {
        let v = val as u32;
        let d = &mut mon.move_effects_data;
        match param_id {
            BATTLEMON_ATTACK => mon.attack = mon.attack.wrapping_add(val as u16),
            BATTLEMON_DEFENSE => mon.defense = mon.defense.wrapping_add(val as u16),
            BATTLEMON_SPEED => mon.speed = mon.speed.wrapping_add(val as u16),
            BATTLEMON_SP_ATTACK => mon.sp_attack = mon.sp_attack.wrapping_add(val as u16),
            BATTLEMON_SP_DEFENSE => mon.sp_defense = mon.sp_defense.wrapping_add(val as u16),
            BATTLEMON_HP_IV => mon.set_hp_iv(mon.hp_iv().wrapping_add(v)),
            BATTLEMON_ATTACK_IV => mon.set_attack_iv(mon.attack_iv().wrapping_add(v)),
            BATTLEMON_DEFENSE_IV => mon.set_defense_iv(mon.defense_iv().wrapping_add(v)),
            BATTLEMON_SPEED_IV => mon.set_speed_iv(mon.speed_iv().wrapping_add(v)),
            BATTLEMON_SP_ATTACK_IV => mon.set_sp_attack_iv(mon.sp_attack_iv().wrapping_add(v)),
            BATTLEMON_SP_DEFENSE_IV => mon.set_sp_defense_iv(mon.sp_defense_iv().wrapping_add(v)),
            BATTLEMON_HP_STAGE..=BATTLEMON_EVASION_STAGE => {
                let k = (param_id - BATTLEMON_HP_STAGE) as usize;
                let s = mon.stat_boosts[k] as i32;
                if s + val < 0 {
                    mon.stat_boosts[k] = 0;
                } else if s + val > 12 {
                    mon.stat_boosts[k] = 12;
                } else {
                    mon.stat_boosts[k] = (s + val) as i8;
                }
            }
            BATTLEMON_CUR_PP_1..=BATTLEMON_CUR_PP_4 => {
                let k = (param_id - BATTLEMON_CUR_PP_1) as usize;
                let max_pp = engine.move_max_pp(mon.moves[k], mon.pp_ups[k]) as i32;
                if mon.pp_cur[k] as i32 + val > max_pp {
                    mon.pp_cur[k] = max_pp as u8;
                } else {
                    mon.pp_cur[k] = mon.pp_cur[k].wrapping_add(val as u8);
                }
            }
            BATTLEMON_PP_UPS_1..=BATTLEMON_PP_UPS_4 => {
                let k = (param_id - BATTLEMON_PP_UPS_1) as usize;
                mon.pp_ups[k] = mon.pp_ups[k].wrapping_add(val as u8);
            }
            BATTLEMON_LEVEL => mon.level = mon.level.wrapping_add(val as u8),
            BATTLEMON_FRIENDSHIP => {
                let mut friendship = mon.friendship as i32;
                if friendship + val > 255 {
                    friendship = 255;
                } else if friendship + val < 0 {
                    friendship = 0;
                } else {
                    friendship += val;
                }
                mon.friendship = friendship as u8;
            }
            BATTLEMON_CUR_HP => {
                // `curHP + val > maxHP` compares as unsigned (maxHP is u32).
                if (mon.cur_hp.wrapping_add(val) as u32) > mon.max_hp {
                    mon.cur_hp = mon.max_hp as i32;
                } else {
                    mon.cur_hp = mon.cur_hp.wrapping_add(val);
                }
            }
            BATTLEMON_MAX_HP => mon.max_hp = mon.max_hp.wrapping_add(v),
            BATTLEMON_EXP => mon.exp = mon.exp.wrapping_add(v),
            BATTLEMON_PERSONALITY => mon.personality = mon.personality.wrapping_add(v),
            BATTLEMON_DISABLED_TURNS => d.set_disabled_turns(d.disabled_turns().wrapping_add(v)),
            BATTLEMON_ENCORED_TURNS => d.set_encored_turns(d.encored_turns().wrapping_add(v)),
            BATTLEMON_CHARGED_TURNS => d.set_charged_turns(d.charged_turns().wrapping_add(v)),
            BATTLEMON_TAUNTED_TURNS => d.set_taunted_turns(d.taunted_turns().wrapping_add(v)),
            BATTLEMON_SUCCESSFUL_PROTECT_TURNS => d.set_protect_success_turns(d.protect_success_turns().wrapping_add(v)),
            BATTLEMON_PERISH_SONG_TURNS => d.set_perish_song_turns(d.perish_song_turns().wrapping_add(v)),
            BATTLEMON_ROLLOUT_COUNT => d.set_rollout_count(d.rollout_count().wrapping_add(v)),
            BATTLEMON_FURY_CUTTER_COUNT => d.set_fury_cutter_count(d.fury_cutter_count().wrapping_add(v)),
            BATTLEMON_STOCKPILE_COUNT => d.set_stockpile_count(d.stockpile_count().wrapping_add(v)),
            BATTLEMON_STOCKPILE_DEF_BOOSTS => d.set_stockpile_def_boosts(d.stockpile_def_boosts().wrapping_add(v)),
            BATTLEMON_STOCKPILE_SPDEF_BOOSTS => d.set_stockpile_sp_def_boosts(d.stockpile_sp_def_boosts().wrapping_add(v)),
            BATTLEMON_LAST_RESORT_COUNT => d.set_last_resort_count(d.last_resort_count().wrapping_add(v)),
            BATTLEMON_MAGNET_RISE_TURNS => d.set_magnet_rise_turns(d.magnet_rise_turns().wrapping_add(v)),
            BATTLEMON_HEAL_BLOCK_TURNS => d.set_heal_block_turns(d.heal_block_turns().wrapping_add(v)),
            BATTLEMON_RECHARGE_TURN_NUMBER => d.recharge_turn_number = d.recharge_turn_number.wrapping_add(val),
            BATTLEMON_FAKE_OUT_TURN_NUMBER => d.fake_out_turn_number = d.fake_out_turn_number.wrapping_add(val),
            BATTLEMON_SLOW_START_TURN_NUMBER => d.slow_start_turn_number = d.slow_start_turn_number.wrapping_add(val),
            BATTLEMON_SUBSTITUTE_HP => d.substitute_hp = d.substitute_hp.wrapping_add(val),
            BATTLEMON_ITEM_HP_RECOVERY => d.item_hp_recovery = d.item_hp_recovery.wrapping_add(val),
            BATTLEMON_SLOW_START_ANNOUNCED => mon.set_slow_start_announced(mon.slow_start_announced().wrapping_add(v)),
            BATTLEMON_SLOW_START_FINISHED => mon.set_slow_start_finished(mon.slow_start_finished().wrapping_add(v)),
            BATTLEMON_FORM_NUM => mon.set_form_num(mon.form_num().wrapping_add(v)),
            // GF_ASSERT(FALSE)
            _ => {}
        }
    }

    /// `CompareSpeed_ApplySimple` (battle_lib.c:1171).
    pub(crate) fn compare_speed_apply_simple(&self, battler: i32, mut stage: i32) -> i32 {
        if self.battler_ability(battler) as i32 == ABILITY_SIMPLE {
            stage = DEFAULT_STAT_STAGE + ((stage - DEFAULT_STAT_STAGE) * 2);
            if stage > MAX_STAT_STAGE {
                stage = MAX_STAT_STAGE;
            }
            if stage < MIN_STAT_STAGE {
                stage = MIN_STAT_STAGE;
            }
        }
        stage
    }

    /// `BattleSystem_CompareBattlerSpeed` (battle_lib.c:1188).
    pub fn battle_system_compare_battler_speed(&mut self, battler1: i32, battler2: i32, ignore_quick_claw: bool) -> u8 {
        const C: &str = "BattleSystem_CompareBattlerSpeed";
        let mut result = COMPARE_SPEED_FASTER as u8;
        let mut battler1_move: u16 = 0;
        let mut battler2_move: u16 = 0;
        let mut battler1_priority: i8 = 0;
        let mut battler2_priority: i8 = 0;
        let mut battler1_quick_claw: u8 = 0;
        let mut battler2_quick_claw: u8 = 0;
        let mut battler1_lagging_tail: u8 = 0;
        let mut battler2_lagging_tail: u8 = 0;
        let (b1, b2) = (battler1 as usize, battler2 as usize);

        // If either battler is dead, short-circuit to preferring the other
        if self.ctx.battle_mons[b1].cur_hp == 0 && self.ctx.battle_mons[b2].cur_hp != 0 {
            return 1;
        }
        if self.ctx.battle_mons[b1].cur_hp != 0 && self.ctx.battle_mons[b2].cur_hp == 0 {
            return 0;
        }

        let battler1_ability = self.battler_ability(battler1) as i32;
        let battler2_ability = self.battler_ability(battler2) as i32;
        let battler1_item_effect = self.battler_held_item_effect(battler1) as u8 as i32;
        let mut battler1_item_param = self.battler_held_item_power(battler1, ITEM_POWER_CHECK_ALL) as u8;
        let battler2_item_effect = self.battler_held_item_effect(battler2) as u8 as i32;
        let mut battler2_item_param = self.battler_held_item_power(battler2, ITEM_POWER_CHECK_ALL) as u8;
        let mut battler1_speed_stage = self.ctx.battle_mons[b1].stat_boosts[BATTLE_STAT_SPEED as usize] as i32;
        let mut battler2_speed_stage = self.ctx.battle_mons[b2].stat_boosts[BATTLE_STAT_SPEED as usize] as i32;

        battler1_speed_stage = self.compare_speed_apply_simple(battler1, battler1_speed_stage);
        battler2_speed_stage = self.compare_speed_apply_simple(battler2, battler2_speed_stage);

        let f1 = S_STAT_STAGE_BOOSTS[battler1_speed_stage as usize];
        let f2 = S_STAT_STAGE_BOOSTS[battler2_speed_stage as usize];
        let mut battler1_speed = (self.ctx.battle_mons[b1].speed as i32 * f1.0 as i32 / f1.1 as i32) as u32;
        let mut battler2_speed = (self.ctx.battle_mons[b2].speed as i32 * f2.0 as i32 / f2.1 as i32) as u32;

        if self.l1_no_cloud_nine() {
            let rain = self.ctx.field_conditions_mask & u::FIELD_CONDITION_RAINING != 0;
            let sun = self.ctx.field_conditions_mask & u::FIELD_CONDITION_SUNNY != 0;
            if (battler1_ability == ABILITY_SWIFT_SWIM && rain) || (battler1_ability == ABILITY_CHLOROPHYLL && sun) {
                battler1_speed = battler1_speed.wrapping_mul(2);
            }
            if (battler2_ability == ABILITY_SWIFT_SWIM && rain) || (battler2_ability == ABILITY_CHLOROPHYLL && sun) {
                battler2_speed = battler2_speed.wrapping_mul(2);
            }
        }

        // battler 1
        for e in S_SPEED_HALVING_ITEM_EFFECTS {
            // The speed-halving effect of these items are not ignored by any negation effect
            if self.battle_system_get_item_data(self.ctx.battle_mons[b1].held_item, ITEM_PARAM_HOLD_EFFECT) == e {
                battler1_speed /= 2;
                break;
            }
        }
        if battler1_item_effect == HOLD_EFFECT_CHOICE_SPEED {
            battler1_speed = battler1_speed.wrapping_mul(15) / 10;
        }
        if battler1_item_effect == HOLD_EFFECT_DITTO_SPEED_UP && self.ctx.battle_mons[b1].species as i32 == SPECIES_DITTO {
            battler1_speed = battler1_speed.wrapping_mul(2);
        }
        if battler1_ability == ABILITY_QUICK_FEET && (self.ctx.battle_mons[b1].status & u::MON_CONDITION_ANY) != 0 {
            battler1_speed = battler1_speed.wrapping_mul(15) / 10;
        } else if self.ctx.battle_mons[b1].status & u::MON_CONDITION_PARALYSIS != 0 {
            battler1_speed /= 4;
        }
        if battler1_ability == ABILITY_SLOW_START
            && self.ctx.total_turns.wrapping_sub(self.ctx.battle_mons[b1].move_effects_data.slow_start_turn_number) < 5
        {
            battler1_speed /= 2;
        }
        if battler1_ability == ABILITY_UNBURDEN
            && self.ctx.battle_mons[b1].move_effects_data.can_unburden() != 0
            && self.ctx.battle_mons[b1].held_item as i32 == ITEM_NONE
        {
            battler1_speed = battler1_speed.wrapping_mul(2);
        }
        if self.ctx.side_conditions_mask[self.battle_system_get_battler_side(battler1) as usize] & u::SIDE_CONDITION_TAILWIND != 0 {
            battler1_speed = battler1_speed.wrapping_mul(2);
        }
        if battler1_item_effect == HOLD_EFFECT_SOMETIMES_PRIORITY {
            if battler1_item_param == 0 || 100 / battler1_item_param as i32 == 0 {
                self.unsupported("Quick Claw with a zero or over-100 parameter (division by zero)");
            }
            if self.ctx.speed_rand[b1] as i32 % (100 / battler1_item_param as i32) == 0 {
                battler1_quick_claw = 1;
                if !ignore_quick_claw {
                    self.ctx.battle_mons[b1].move_effects_data.set_quick_claw(1);
                }
            }
        }
        if battler1_item_effect == HOLD_EFFECT_PINCH_PRIORITY {
            if self.battler_ability(battler1) as i32 == ABILITY_GLUTTONY {
                battler1_item_param /= 2;
            }
            if battler1_item_param == 0 {
                self.unsupported("a Custap Berry with a zero parameter (division by zero)");
            }
            // `curHP <= maxHP / param` compares as unsigned.
            if (self.ctx.battle_mons[b1].cur_hp as u32) <= self.ctx.battle_mons[b1].max_hp / battler1_item_param as u32 {
                battler1_quick_claw = 1;
                if !ignore_quick_claw {
                    self.ctx.battle_mons[b1].move_effects_data.set_custap_berry(1);
                }
            }
        }
        if battler1_item_effect == HOLD_EFFECT_PRIORITY_DOWN {
            battler1_lagging_tail = 1;
        }

        // battler 2
        for e in S_SPEED_HALVING_ITEM_EFFECTS {
            if self.battle_system_get_item_data(self.ctx.battle_mons[b2].held_item, ITEM_PARAM_HOLD_EFFECT) == e {
                battler2_speed /= 2;
                break;
            }
        }
        if battler2_item_effect == HOLD_EFFECT_CHOICE_SPEED {
            battler2_speed = battler2_speed.wrapping_mul(15) / 10;
        }
        if battler2_item_effect == HOLD_EFFECT_DITTO_SPEED_UP && self.ctx.battle_mons[b2].species as i32 == SPECIES_DITTO {
            battler2_speed = battler2_speed.wrapping_mul(2);
        }
        if battler2_ability == ABILITY_QUICK_FEET && (self.ctx.battle_mons[b2].status & u::MON_CONDITION_ANY) != 0 {
            battler2_speed = battler2_speed.wrapping_mul(15) / 10;
        } else if self.ctx.battle_mons[b2].status & u::MON_CONDITION_PARALYSIS != 0 {
            battler2_speed /= 4;
        }
        if battler2_ability == ABILITY_SLOW_START
            && self.ctx.total_turns.wrapping_sub(self.ctx.battle_mons[b2].move_effects_data.slow_start_turn_number) < 5
        {
            battler2_speed /= 2;
        }
        if battler2_ability == ABILITY_UNBURDEN
            && self.ctx.battle_mons[b2].move_effects_data.can_unburden() != 0
            && self.ctx.battle_mons[b2].held_item as i32 == ITEM_NONE
        {
            battler2_speed = battler2_speed.wrapping_mul(2);
        }
        if self.ctx.side_conditions_mask[self.battle_system_get_battler_side(battler2) as usize] & u::SIDE_CONDITION_TAILWIND != 0 {
            battler2_speed = battler2_speed.wrapping_mul(2);
        }
        if battler2_item_effect == HOLD_EFFECT_SOMETIMES_PRIORITY {
            if battler2_item_param == 0 || 100 / battler2_item_param as i32 == 0 {
                self.unsupported("Quick Claw with a zero or over-100 parameter (division by zero)");
            }
            if self.ctx.speed_rand[b2] as i32 % (100 / battler2_item_param as i32) == 0 {
                battler2_quick_claw = 1;
                if !ignore_quick_claw {
                    self.ctx.battle_mons[b2].move_effects_data.set_quick_claw(1);
                }
            }
        }
        if battler2_item_effect == HOLD_EFFECT_PINCH_PRIORITY {
            if self.battler_ability(battler2) as i32 == ABILITY_GLUTTONY {
                battler2_item_param /= 2;
            }
            if battler2_item_param == 0 {
                self.unsupported("a Custap Berry with a zero parameter (division by zero)");
            }
            if (self.ctx.battle_mons[b2].cur_hp as u32) <= self.ctx.battle_mons[b2].max_hp / battler2_item_param as u32 {
                battler2_quick_claw = 1;
                if !ignore_quick_claw {
                    self.ctx.battle_mons[b2].move_effects_data.set_custap_berry(1);
                }
            }
        }
        if battler2_item_effect == HOLD_EFFECT_PRIORITY_DOWN {
            battler2_lagging_tail = 1;
        }

        self.ctx.mon_speed_values[b1] = battler1_speed;
        self.ctx.mon_speed_values[b2] = battler2_speed;

        if !ignore_quick_claw {
            let battler1_action = self.ctx.battler_actions[b1][BATTLE_ACTION_SELECTED_COMMAND as usize] as i32;
            let battler2_action = self.ctx.battler_actions[b2][BATTLE_ACTION_SELECTED_COMMAND as usize] as i32;
            let battler1_move_slot = self.ctx.move_slot[b1] as i32;
            let battler2_move_slot = self.ctx.move_slot[b2] as i32;

            if battler1_action == PLAYER_INPUT_FIGHT {
                if self.ctx.turn_flags[b1].struggling() != 0 {
                    battler1_move = MOVE_STRUGGLE as u16;
                } else {
                    battler1_move = self.battle_mon_get(battler1, BATTLEMON_MOVE_1 + battler1_move_slot) as u16;
                }
            }
            if battler2_action == PLAYER_INPUT_FIGHT {
                if self.ctx.turn_flags[b2].struggling() != 0 {
                    battler2_move = MOVE_STRUGGLE as u16;
                } else {
                    battler2_move = self.battle_mon_get(battler2, BATTLEMON_MOVE_1 + battler2_move_slot) as u16;
                }
            }

            battler1_priority = self.l1_move_data(battler1_move as i32).priority;
            battler2_priority = self.l1_move_data(battler2_move as i32).priority;
        }

        if battler1_priority == battler2_priority {
            if battler1_quick_claw != 0 && battler2_quick_claw != 0 {
                if battler1_speed < battler2_speed {
                    result = COMPARE_SPEED_SLOWER as u8;
                } else if battler1_speed == battler2_speed && (self.rand_next(C) & 1) != 0 {
                    result = COMPARE_SPEED_TIE as u8;
                }
            } else if battler1_quick_claw == 0 && battler2_quick_claw != 0 {
                result = COMPARE_SPEED_SLOWER as u8;
            } else if battler1_quick_claw != 0 && battler2_quick_claw == 0 {
                result = COMPARE_SPEED_FASTER as u8;
            } else if battler1_lagging_tail != 0 && battler2_lagging_tail != 0 {
                if battler1_speed > battler2_speed {
                    result = COMPARE_SPEED_SLOWER as u8;
                } else if battler1_speed == battler2_speed && (self.rand_next(C) & 1) != 0 {
                    result = COMPARE_SPEED_TIE as u8;
                }
            } else if battler1_lagging_tail != 0 && battler2_lagging_tail == 0 {
                result = COMPARE_SPEED_SLOWER as u8;
            } else if battler1_lagging_tail == 0 && battler2_lagging_tail != 0 {
                result = COMPARE_SPEED_FASTER as u8;
            } else if battler1_ability == ABILITY_STALL && battler2_ability == ABILITY_STALL {
                if battler1_speed > battler2_speed {
                    result = COMPARE_SPEED_SLOWER as u8;
                } else if battler1_speed == battler2_speed && (self.rand_next(C) & 1) != 0 {
                    result = COMPARE_SPEED_TIE as u8;
                }
            } else if battler1_ability == ABILITY_STALL && battler2_ability != ABILITY_STALL {
                result = COMPARE_SPEED_SLOWER as u8;
            } else if battler1_ability != ABILITY_STALL && battler2_ability == ABILITY_STALL {
                result = COMPARE_SPEED_FASTER as u8;
            } else if self.ctx.field_conditions_mask & u::FIELD_CONDITION_TRICK_ROOM != 0 {
                if battler1_speed > battler2_speed {
                    result = COMPARE_SPEED_SLOWER as u8;
                }
                if battler1_speed == battler2_speed && (self.rand_next(C) & 1) != 0 {
                    result = COMPARE_SPEED_TIE as u8;
                }
            } else {
                if battler1_speed < battler2_speed {
                    result = COMPARE_SPEED_SLOWER as u8;
                }
                if battler1_speed == battler2_speed && (self.rand_next(C) & 1) != 0 {
                    result = COMPARE_SPEED_TIE as u8;
                }
            }
        } else if battler1_priority < battler2_priority {
            result = COMPARE_SPEED_SLOWER as u8;
        }

        result
    }

    /// `BattleSystem_ClearSideExpGain` (battle_lib.c:1456).
    pub fn battle_system_clear_side_exp_gain(&mut self, battler: i32) {
        self.ctx.side_get_exp_mask[((battler >> 1) & 1) as usize] = 0;
    }

    /// `BattleSystem_FlagBattlerExpGain` (battle_lib.c:1461).
    pub fn battle_system_flag_battler_exp_gain(&mut self, battler: i32) {
        let mut side = 0;
        let battle_type = self.battle_system_get_battle_type();

        while side <= 2 {
            if (self.ctx.battlers_switching_mask as u32 & flag_index(side)) == 0
                && (self.ctx.battlers_switching_mask as u32 & flag_index(battler)) == 0
                && self.ctx.battle_mons[battler as usize].cur_hp != 0
            {
                self.ctx.side_get_exp_mask[((battler >> 1) & 1) as usize] |= flag_index(self.ctx.selected_party_slot[side as usize] as i32);
            }

            side += 2;

            if battle_type == u::BATTLE_TYPE_AI_PARTNER || battle_type == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER {
                break;
            }
        }
    }

    /// `BattleSystem_TriggerPrimaryEffect` (battle_lib.c:1481).
    pub fn battle_system_trigger_primary_effect(&mut self, effect: &mut i32) -> bool {
        let mut result = false;

        if self.ctx.side_effect_direct_flags & u::MOVE_SIDE_EFFECT_ON_HIT != 0 {
            *effect = self.map_side_effect_to_subscript(1, self.ctx.side_effect_direct_flags);
            self.ctx.side_effect_direct_flags = 0;

            if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                result = true;
            }
        } else if self.ctx.side_effect_direct_flags != 0 {
            *effect = self.map_side_effect_to_subscript(1, self.ctx.side_effect_direct_flags);

            let flags = self.ctx.side_effect_direct_flags;
            let status = self.ctx.move_status_flags;
            if self.ctx.battle_mons[self.ctx.side_effect_mon as usize].cur_hp != 0
                && ((status & u::MOVE_STATUS_NO_EFFECTS) == 0
                    // Brick Break's effect still applies even if the target is immune.
                    || ((flags & u::MOVE_SIDE_EFFECT_BREAK_SCREENS) != 0 && (status & u::MOVE_STATUS_DID_NOT_AFFECT) != 0)
                    // Various other moves can still apply their effect even if the target
                    // is semi-invulnerable.
                    || ((flags & u::MOVE_SIDE_EFFECT_CHECK_HP) != 0 && (status & u::MOVE_STATUS_GENERAL_MISS) != 0))
            {
                result = true;
            }

            self.ctx.side_effect_direct_flags = 0;
        }

        result
    }

    /// `SetupSideEffect` (battle_lib.c:1513).
    pub(crate) fn setup_side_effect(&mut self, effect: &mut i32, source: i32) {
        *effect = self.map_side_effect_to_subscript(source, self.ctx.side_effect_indirect_flags);
        self.ctx.side_effect_indirect_flags = 0;
    }

    /// `Battler_SubstituteWasHit` guarded for the side-effect mon.
    fn side_effect_mon_alive(&self) -> bool {
        self.ctx.battle_mons[self.ctx.side_effect_mon as usize].cur_hp != 0
    }

    /// `BattleSystem_TriggerSecondaryEffect` (battle_lib.c:1519).
    pub fn battle_system_trigger_secondary_effect(&mut self, effect: &mut i32) -> bool {
        const C: &str = "BattleSystem_TriggerSecondaryEffect";
        let mut result = false;
        let flags = self.ctx.side_effect_indirect_flags;

        if flags & u::MOVE_SIDE_EFFECT_ON_HIT != 0 {
            self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
            if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                result = true;
            }
        } else if flags & u::MOVE_SIDE_EFFECT_CHECK_SUBSTITUTE != 0 {
            self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
            let mon = self.ctx.side_effect_mon;
            if !self.battler_substitute_was_hit(mon) && self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                result = true;
            }
        } else if flags & u::MOVE_SIDE_EFFECT_CHECK_HP_AND_SUBSTITUTE != 0 {
            self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
            let mon = self.ctx.side_effect_mon;
            if self.side_effect_mon_alive() && !self.battler_substitute_was_hit(mon) && self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                result = true;
            }
        } else if flags & u::MOVE_SIDE_EFFECT_CHECK_HP != 0 {
            self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
            if self.side_effect_mon_alive() {
                result = true;
            }
        } else if flags & u::MOVE_SIDE_EFFECT_PROBABILISTIC != 0 {
            let effect_chance: u16 = if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_SERENE_GRACE {
                (self.l1_move_data(self.ctx.move_cur as i32).effect_chance as i32 * 2) as u16
            } else {
                self.l1_move_data(self.ctx.move_cur as i32).effect_chance as u16
            };

            if self.rand_next(C) % 100 < effect_chance {
                self.ctx.battle_status_mask |= u::SYSCTL_APPLY_SECONDARY_EFFECT;
            }

            self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
            if !self.side_effect_mon_alive() {
                self.ctx.battle_status_mask &= !u::SYSCTL_APPLY_SECONDARY_EFFECT;
            }

            result = true;
        } else if flags != 0 {
            let effect_chance: u16 = if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_SERENE_GRACE {
                (self.l1_move_data(self.ctx.move_cur as i32).effect_chance as i32 * 2) as u16
            } else {
                self.l1_move_data(self.ctx.move_cur as i32).effect_chance as u16
            };

            if self.rand_next(C) % 100 < effect_chance {
                self.setup_side_effect(effect, SIDE_EFFECT_TYPE_INDIRECT);
                let mon = self.ctx.side_effect_mon;
                if self.side_effect_mon_alive() && !self.battler_substitute_was_hit(mon) && self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                    result = true;
                }
            }
        } else if self.ctx.side_effect_ability_flags != 0 {
            *effect = self.map_side_effect_to_subscript(SIDE_EFFECT_TYPE_ABILITY, self.ctx.side_effect_ability_flags);
            self.ctx.side_effect_ability_flags = 0;
            if self.side_effect_mon_alive() {
                result = true;
            }
        }

        result
    }

    /// `BattleSystem_Defender` (battle_lib.c:1600).
    pub fn battle_system_defender(&mut self, attacker: i32, move_: u16, randomize: bool, in_range: i32) -> i32 {
        const C: &str = "BattleSystem_Defender";
        let mut defender = BATTLER_NONE;

        let range = if move_ != 0 { self.l1_move_data(move_ as i32).range as i32 } else { in_range };

        if range == RANGE_ADJACENT_OPPONENTS {
            // e.g., Acid, Blizzard
            let max_battlers = self.battle_system_get_max_battlers();
            let attacker_type = self.battle_system_get_battler_type(attacker) as i32;

            // Assign the first possible living target based on speed order
            self.ctx.battler_counter = 0;
            while (self.ctx.battler_counter as i32) < max_battlers {
                let battler = self.ctx.mon_speed_order[self.ctx.battler_counter as usize] as i32;

                // Check that this battler is an enemy of the attacker
                if self.ctx.battle_mons[battler as usize].cur_hp != 0 {
                    let bt = self.battle_system_get_battler_type(battler) as i32;
                    if ((attacker_type & BATTLER_TYPE_SOLO_ENEMY) != 0 && (bt & BATTLER_TYPE_SOLO_ENEMY) == 0)
                        || ((attacker_type & BATTLER_TYPE_SOLO_ENEMY) == 0 && (bt & BATTLER_TYPE_SOLO_ENEMY) != 0)
                    {
                        defender = battler;
                        break;
                    }
                }
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
            }

            if self.ctx.battler_counter as i32 != max_battlers {
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
            }
        } else if range == RANGE_ALL_ADJACENT {
            // e.g., Earthquake, Surf
            let max_battlers = self.battle_system_get_max_battlers();

            self.ctx.battler_counter = 0;
            while (self.ctx.battler_counter as i32) < max_battlers {
                let battler = self.ctx.mon_speed_order[self.ctx.battler_counter as usize] as i32;

                // Only care that this battler is not the attacker
                if self.ctx.battle_mons[battler as usize].cur_hp != 0 && battler != attacker {
                    defender = battler;
                    break;
                }
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
            }

            if self.ctx.battler_counter as i32 != max_battlers {
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
            }
        } else if range == RANGE_USER_OR_ALLY && randomize {
            // e.g., Acupressure
            if (self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES) != 0 && self.rand_next(C) % 2 == 0 {
                defender = self.battle_system_get_partner(attacker);
                if self.ctx.battle_mons[defender as usize].cur_hp == 0 {
                    defender = attacker;
                }
            } else {
                defender = attacker;
            }
        } else if range == RANGE_SINGLE_TARGET_ME_FIRST && randomize {
            // e.g., Me First
            defender = self.battle_system_random_opponent(attacker);
        } else if range == RANGE_OPPONENT_SIDE {
            // e.g., Spikes, Stealth Rock
            defender = self.battle_system_random_opponent(attacker);
        } else if range == RANGE_USER || range == RANGE_USER_SIDE || range == RANGE_SINGLE_TARGET_SPECIAL || range == RANGE_FIELD {
            defender = attacker;
        } else if range == RANGE_ALLY {
            // e.g., Helping Hand
            if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
                defender = self.battle_system_get_partner(attacker);
            } else {
                defender = attacker;
            }
        } else if range == RANGE_USER_OR_ALLY {
            if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
                defender = self.ctx.battler_actions[attacker as usize][BATTLE_ACTION_CHOOSE_TARGET as usize] as i32;
                if self.ctx.battle_mons[defender as usize].cur_hp == 0 {
                    defender = attacker;
                }
            } else {
                defender = attacker;
            }
        } else if range == RANGE_RANDOM_OPPONENT || randomize {
            // e.g., Outrage, Thrash, any other reason the move should be randomly targeted
            let battle_type = self.battle_system_get_battle_type();
            let enemy_side = (self.battle_system_get_battler_side(attacker) ^ 1) as usize;
            let opponents = [
                self.battle_system_get_enemy_in_slot(attacker, ENEMY_IN_SLOT_RIGHT),
                self.battle_system_get_enemy_in_slot(attacker, ENEMY_IN_SLOT_LEFT),
            ];

            if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
                let sc = self.ctx.side_conditions[enemy_side];
                if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
                    // If Follow Me is active and the user is still alive, re-point all targets toward them
                    defender = sc.follow_me_user() as i32;
                } else if self.ctx.battle_mons[opponents[0] as usize].cur_hp != 0 && self.ctx.battle_mons[opponents[1] as usize].cur_hp != 0 {
                    defender = opponents[(self.rand_next(C) & 1) as usize];
                } else if self.ctx.battle_mons[opponents[0] as usize].cur_hp != 0 {
                    defender = opponents[0];
                } else if self.ctx.battle_mons[opponents[1] as usize].cur_hp != 0 {
                    defender = opponents[1];
                }
            } else if self.ctx.battle_mons[(attacker ^ 1) as usize].cur_hp != 0 {
                defender = attacker ^ 1;
            }
        } else {
            // the usual single-target moves, e.g., Flamethrower, Thunderbolt
            let enemy_side = (self.battle_system_get_battler_side(attacker) ^ 1) as usize;
            let mut target = self.ctx.battler_actions[attacker as usize][BATTLE_ACTION_CHOOSE_TARGET as usize] as i32;
            let sc = self.ctx.side_conditions[enemy_side];

            if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
                defender = sc.follow_me_user() as i32;
            } else if self.ctx.battle_mons[target as usize].cur_hp != 0 {
                defender = target;
            } else {
                // If the original target is no longer alive, try to target their partner instead
                target = self.battle_system_random_opponent(attacker);
                if self.ctx.battle_mons[target as usize].cur_hp != 0 {
                    defender = target;
                }
            }
        }

        defender
    }

    /// `BattleSystem_CheckRedirectionAbilities` (battle_lib.c:1732).
    pub fn battle_system_check_redirection_abilities(&mut self, attacker: i32, move_: u16) {
        let mut battler: i32 = 0;

        if self.ctx.defender == BATTLER_NONE
            || self.battler_ability(attacker) as i32 == ABILITY_NORMALIZE
            || self.battler_ability(attacker) as i32 == ABILITY_MOLD_BREAKER
        {
            return;
        }

        let def_side = (self.battle_system_get_battler_side(attacker) ^ 1) as usize;
        let sc = self.ctx.side_conditions[def_side];
        if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
            return;
        }

        // The C passes the attacker as CalcMoveType's item.
        let mut move_type = self.calc_move_type(attacker, move_ as i32);
        if move_type == TYPE_NORMAL {
            move_type = self.l1_move_data(move_ as i32).type_ as i32;
        }

        let max_battlers = self.battle_system_get_max_battlers();
        let range = self.l1_move_data(move_ as i32).range as i32;
        if move_type == TYPE_ELECTRIC
            && (range == RANGE_SINGLE_TARGET || range == RANGE_RANDOM_OPPONENT)
            && (self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN) == 0
            && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_EXCEPT_ME, attacker, ABILITY_LIGHTNING_ROD) != 0
        {
            for i in 0..max_battlers {
                battler = self.ctx.mon_speed_order[i as usize] as i32;
                if self.battler_ability(battler) as i32 == ABILITY_LIGHTNING_ROD && self.ctx.battle_mons[battler as usize].cur_hp != 0 && attacker != battler {
                    break;
                }
            }

            if battler != self.ctx.defender {
                self.ctx.self_turn_flags[battler as usize].set_lightning_rod_activated(1);
                self.ctx.defender = battler;
            }
        } else if move_type == TYPE_WATER
            && (range == RANGE_SINGLE_TARGET || range == RANGE_RANDOM_OPPONENT)
            && (self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN) == 0
            && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_EXCEPT_ME, attacker, ABILITY_STORM_DRAIN) != 0
        {
            for i in 0..max_battlers {
                battler = self.ctx.mon_speed_order[i as usize] as i32;
                if self.battler_ability(battler) as i32 == ABILITY_STORM_DRAIN && self.ctx.battle_mons[battler as usize].cur_hp != 0 && attacker != battler {
                    break;
                }
            }

            if battler != self.ctx.defender {
                self.ctx.self_turn_flags[battler as usize].set_storm_drain_activated(1);
                self.ctx.defender = battler;
            }
        }
    }

    /// `BattleSystem_TriggerRedirectionAbilities` (battle_lib.c:1792).
    pub fn battle_system_trigger_redirection_abilities(&mut self) -> bool {
        let mut result = false;
        let defender = self.ctx.defender as usize;

        if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 && self.ctx.self_turn_flags[defender].lightning_rod_activated() != 0 {
            self.ctx.self_turn_flags[defender].set_lightning_rod_activated(0);
            self.load_subseq(subscript_lightning_rod_redirected);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            result = true;
        }

        if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 && self.ctx.self_turn_flags[defender].storm_drain_activated() != 0 {
            self.ctx.self_turn_flags[defender].set_storm_drain_activated(0);
            self.load_subseq(subscript_lightning_rod_redirected);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            result = true;
        }

        result
    }

    /// `BattleMon_CopyToParty` (battle_lib.c:1819).
    pub fn battle_mon_copy_to_party(&mut self, battler: i32) {
        if self.ctx.battle_mons[battler as usize].held_item as i32 == ITEM_NONE {
            self.battle_ai_clear_known_item(battler as u8);
        }
        self.battle_controller_emit_update_party_mon(battler);
    }

    /// `Battler_LockMoveChoice` (battle_lib.c:1828).
    pub fn battler_lock_move_choice(&mut self, battler: i32) {
        let b = battler as usize;
        self.ctx.battle_mons[b].status_volatile |= u::VOLATILE_CONDITION_MOVE_LOCKED;
        self.ctx.move_locked_into[b] = self.ctx.move_cur;
    }

    /// `Battler_UnlockMoveChoice` (battle_lib.c:1834).
    pub fn battler_unlock_move_choice(&mut self, battler: i32) {
        let m = &mut self.ctx.battle_mons[battler as usize];
        m.status_volatile &= !u::VOLATILE_CONDITION_MOVE_LOCKED;
        m.status_volatile &= !u::VOLATILE_CONDITION_BIDE;
        m.move_effects_mask &= !u::MOVE_EFFECT_SEMI_INVULNERABLE;
        m.move_effects_data.set_rollout_count(0);
        m.move_effects_data.set_fury_cutter_count(0);
    }

    /// `Battler_StatusCondition` (battle_lib.c:1843).
    pub fn battler_status_condition(&self, battler: i32) -> i32 {
        let s = self.ctx.battle_mons[battler as usize].status;
        if s & u::MON_CONDITION_SLEEP != 0 {
            BATTLE_ANIMATION_ASLEEP
        } else if s & u::MON_CONDITION_POISON != 0 {
            BATTLE_ANIMATION_POISONED
        } else if s & u::MON_CONDITION_BURN != 0 {
            BATTLE_ANIMATION_BURNED
        } else if s & u::MON_CONDITION_FREEZE != 0 {
            BATTLE_ANIMATION_FROZEN
        } else if s & u::MON_CONDITION_PARALYSIS != 0 {
            BATTLE_ANIMATION_PARALYZED
        } else if s & u::MON_CONDITION_TOXIC != 0 {
            BATTLE_ANIMATION_POISONED
        } else {
            BATTLE_ANIMATION_NONE
        }
    }

    /// The count of party Pokémon of `BATTLER_THEM` with HP (`CheckTrainerMessage`'s loop).
    fn them_alive_count(&self) -> i32 {
        let mut alive = 0;
        let party = self.battle_system_get_party(BATTLER_THEM);
        for i in 0..party.count {
            if party.mons[i as usize].get_value(self.engine, MON_DATA_HP) != 0 {
                alive += 1;
            }
        }
        alive
    }

    /// `BattleSystem_CheckTrainerMessage` (battle_lib.c:1873).
    pub fn battle_system_check_trainer_message(&mut self) -> bool {
        // enum CheckTrainerMessageState
        const CHECK_TRMSG_FIRST_DAMAGE: i32 = 0;
        const CHECK_TRMSG_ACTIVE_BATTLER_HALF_HP: i32 = 1;
        const CHECK_TRMSG_LAST_BATTLER: i32 = 2;
        const CHECK_TRMSG_LAST_BATTLER_HALF_HP: i32 = 3;
        const CHECK_TRMSG_END: i32 = 4;

        let battle_type = self.battle_system_get_battle_type();
        if battle_type & u::BATTLE_TYPE_FRONTIER_LINK != 0 {
            return false;
        }
        if battle_type & u::BATTLE_TYPE_TRAINER == 0 {
            return false;
        }
        if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            return false;
        }

        let tr_id = self.battler_get_trainer_id(BATTLER_THEM) as i32;
        let mut state = CHECK_TRMSG_FIRST_DAMAGE;
        let them = BATTLER_THEM as usize;

        loop {
            match state {
                CHECK_TRMSG_FIRST_DAMAGE => {
                    if self.ctx.battle_mons[them].times_damaged == 1
                        && (self.ctx.battle_status_mask2 & u::SYSCTL_FIRST_DAMAGE_MSG_SHOWN) == 0
                        && self.trainer_has_message_type(tr_id, TRMSG_FIRST_DAMAGE)
                    {
                        self.ctx.battle_status_mask2 |= u::SYSCTL_FIRST_DAMAGE_MSG_SHOWN;
                        self.ctx.msg_temp = TRMSG_FIRST_DAMAGE;
                        return true;
                    }
                    state += 1;
                }
                CHECK_TRMSG_ACTIVE_BATTLER_HALF_HP => {
                    let m = &self.ctx.battle_mons[them];
                    if (m.trainer_message_flags & TRMSG_ACTIVE_BATTLER_HALF_HP_FLAG) == 0
                        && (m.cur_hp as u32) <= m.max_hp / 2
                        && self.trainer_has_message_type(tr_id, TRMSG_ACTIVE_BATTLER_HALF_HP)
                    {
                        self.ctx.battle_mons[them].trainer_message_flags |= TRMSG_ACTIVE_BATTLER_HALF_HP_FLAG;
                        self.ctx.msg_temp = TRMSG_ACTIVE_BATTLER_HALF_HP;
                        return true;
                    }
                    state += 1;
                }
                CHECK_TRMSG_LAST_BATTLER => {
                    if (self.ctx.battle_mons[them].trainer_message_flags & TRMSG_LAST_BATTLER_FLAG) == 0 {
                        let alive = self.them_alive_count();
                        if alive == 1 && self.trainer_has_message_type(tr_id, TRMSG_LAST_BATTLER) {
                            self.ctx.battle_mons[them].trainer_message_flags |= TRMSG_LAST_BATTLER_FLAG;
                            self.ctx.msg_temp = TRMSG_LAST_BATTLER;
                            return true;
                        }
                    }
                    state += 1;
                }
                CHECK_TRMSG_LAST_BATTLER_HALF_HP => {
                    if (self.ctx.battle_mons[them].trainer_message_flags & TRMSG_LAST_BATTLER_HALF_HP_FLAG) == 0 {
                        let alive = self.them_alive_count();
                        let m = &self.ctx.battle_mons[them];
                        if alive == 1 && (m.cur_hp as u32) <= m.max_hp / 2 && self.trainer_has_message_type(tr_id, TRMSG_LAST_BATTLER_HALF_HP) {
                            self.ctx.battle_mons[them].trainer_message_flags |= TRMSG_LAST_BATTLER_HALF_HP_FLAG;
                            self.ctx.msg_temp = TRMSG_LAST_BATTLER_HALF_HP;
                            return true;
                        }
                    }
                    state += 1;
                }
                _ => {}
            }
            if state == CHECK_TRMSG_END {
                break;
            }
        }

        false
    }

    /// `BattleContext_Init` (battle_lib.c:1974).
    pub fn battle_context_init(&mut self) {
        let c = &mut self.ctx;
        c.damage = 0;
        c.critical_mul = 1;
        c.critical_boosts = 0;
        c.move_power = 0;
        c.power_mul = 10;
        c.move_type = TYPE_NORMAL;
        c.move_effect_chance = 0;
        c.move_status_flags = 0;
        c.fainted_mon = BATTLER_NONE;
        c.side_effect_direct_flags = MOVE_SUBSCRIPT_PTR_NONE as u32;
        c.side_effect_indirect_flags = MOVE_SUBSCRIPT_PTR_NONE as u32;
        c.side_effect_ability_flags = MOVE_SUBSCRIPT_PTR_NONE as u32;
        c.side_effect_type = SIDE_EFFECT_TYPE_NONE;
        c.side_effect_param = MOVE_SUBSCRIPT_PTR_NONE;
        c.side_effect_mon = BATTLER_NONE;
        c.multi_hit_counter = 0;
        c.multi_hit_num_hits = 0;
        c.battler_counter = 0;
        c.multi_hit_loop = 0;
        c.after_move_message_type = 0;
        c.multi_hit_check_flags = 0;
        c.multi_hit_accuracy_check = 0;
        c.field_condition_check_state = 0;
        c.mon_condition_check_state = 0;
        c.side_condition_check_state = 0;
        c.turn_start_check_state = 0;
        c.after_move_hit_check_state = 0;
        c.after_move_message_state = 0;
        c.after_move_effect_state = 0;
        c.before_move_check_state = 0;
        c.try_move_check_state = 0;
        c.status_check_state = 0;
        c.ability_check_state = 0;
        c.battle_status_mask &= u::SYSCTL_INIT;
        c.battle_status_mask2 &= u::SYSCTL_INIT2;
        c.magnitude = 0;

        for i in 0..MAX_BATTLERS as usize {
            c.self_turn_flags[i] = SelfTurnFlags::default();
            c.ai_switched_party_slot[i] = 6;
        }
    }

    /// `BattleContext_InitCounters` (battle_lib.c:2019).
    pub fn battle_context_init_counters(&mut self) {
        for i in 0..MAX_BATTLERS as usize {
            self.ctx.move_hit_battler[i] = BATTLER_NONE as u16;
            self.ctx.switched_party_slot[i] = 6;
            self.ctx.speed_rand[i] = self.rand_next("BattleContext_InitCounters");
        }

        self.ctx.prize_money_mul = 1;
        self.ctx.me_first_turn_order = 1;

        let battle_type = self.battle_system_get_battle_type();
        if battle_type & u::BATTLE_TYPE_DOUBLES == 0 {
            self.ctx.battlers_switching_mask |= flag_index(BATTLER_PLAYER_2) as u8;
            self.ctx.battlers_switching_mask |= flag_index(BATTLER_ENEMY_2) as u8;
        }

        self.ctx.safari_catch_stage = 6;
        self.ctx.safari_escape_count = 6;
    }

    /// The tail shared by `UpdateAfterSwitch` and `CleanupFaintedMon`: turn numbers and move
    /// memories of the replaced battler.
    fn reset_battler_move_memory(&mut self, battler: i32) {
        let b = battler as usize;
        let c = &mut self.ctx;
        c.battle_mons[b].move_effects_data.fake_out_turn_number = c.total_turns.wrapping_add(1);
        c.battle_mons[b].move_effects_data.slow_start_turn_number = c.total_turns.wrapping_add(1);
        c.battle_mons[b].move_effects_data.set_truant((c.total_turns.wrapping_add(1) & 1) as u32);
        c.move_protect[b] = MOVE_NONE as u16;
        c.move_hit[b] = MOVE_NONE as u16;
        c.move_hit_battler[b] = BATTLER_NONE as u16;
        c.move_hit_type[b] = MOVE_NONE as u16;
        c.move_prev_by_battler[b] = MOVE_NONE as u16;
        c.move_copied[b] = MOVE_NONE as u16;
        c.move_copied_hit[b] = [MOVE_NONE as u16; 4];
        c.move_sketched[b] = MOVE_NONE as u16;
        c.conversion2_move[b] = MOVE_NONE as u16;
        c.conversion2_battler[b] = MOVE_NONE as u16;
        c.conversion2_type[b] = MOVE_NONE as u16;
        c.metronome_move[b] = MOVE_NONE as u16;
        c.field_conditions_mask &= (flag_index(battler) << FIELD_CONDITION_UPROAR_SHIFT) ^ 0xFFFFFFFF;
    }

    /// `BattleSystem_UpdateAfterSwitch` (battle_lib.c:2040).
    pub fn battle_system_update_after_switch(&mut self, battler: i32) {
        let b = battler as usize;
        let move_effects = self.ctx.battle_mons[b].move_effects_data;
        let max_battlers = self.battle_system_get_max_battlers();
        let battle_type = self.battle_system_get_battle_type();

        // Forcefully end the battler's turn after the replacement
        self.ctx.battler_actions[b][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;

        if self.ctx.battle_status_mask & u::SYSCTL_BATON_PASS == 0 {
            // Clear any Mean Look or Lock On effects from other active battlers
            for i in 0..max_battlers as usize {
                let m = &mut self.ctx.battle_mons[i];
                if (m.status_volatile & u::VOLATILE_CONDITION_MEAN_LOOK) != 0 && m.move_effects_data.mean_look_target() as i32 == battler {
                    m.status_volatile &= !u::VOLATILE_CONDITION_MEAN_LOOK;
                }
                if (m.move_effects_mask & u::MOVE_EFFECT_LOCK_ON) != 0 && m.move_effects_data.lock_on_target() as i32 == battler {
                    m.move_effects_mask &= !u::MOVE_EFFECT_LOCK_ON;
                    m.move_effects_data.set_lock_on_target(0);
                }
            }

            self.ctx.battle_mons[b].status_volatile = VOLATILE_CONDITION_NONE as u32;
            self.ctx.battle_mons[b].move_effects_mask = MOVE_EFFECT_NONE as u32;
        } else {
            // Baton Pass maintains Focus Energy, Mean Look, Confusion, Curse, Substitute,
            // and a variety of move effects (see constants/battle/moves.h)
            self.ctx.battle_mons[b].status_volatile &= u::VOLATILE_CONDITION_BATON_PASSED;
            self.ctx.battle_mons[b].move_effects_mask &= u::MOVE_EFFECT_BATON_PASSED;

            for i in 0..max_battlers as usize {
                let m = &mut self.ctx.battle_mons[i];
                if (m.move_effects_mask & u::MOVE_EFFECT_LOCK_ON) != 0 && m.move_effects_data.lock_on_target() as i32 == battler {
                    // When transferring Lock On due to Baton Pass, its effect timer is refreshed
                    m.move_effects_mask &= !u::MOVE_EFFECT_LOCK_ON;
                    m.move_effects_mask |= u::MOVE_EFFECT_LOCK_ON_INITIAL_DURATION;
                }
            }
        }

        // Clear the effects of Attract and Bind sourced from the replaced battler
        for i in 0..max_battlers as usize {
            let m = &mut self.ctx.battle_mons[i];
            let attract = flag_index(battler) << VOLATILE_CONDITION_ATTRACT_SHIFT;
            if m.status_volatile & attract != 0 {
                m.status_volatile &= attract ^ 0xFFFFFFFF;
            }
            if (m.status_volatile & u::VOLATILE_CONDITION_BIND) != 0 && m.move_effects_data.bind_target() as i32 == battler {
                m.status_volatile &= !u::VOLATILE_CONDITION_BIND;
            }
        }

        // Clear all move effects for the battler
        self.ctx.battle_mons[b].move_effects_data = MoveEffectsData::default();

        // Update the move effects for Baton Pass, if applicable
        if self.ctx.battle_status_mask & u::SYSCTL_BATON_PASS != 0 {
            let d = &mut self.ctx.battle_mons[b].move_effects_data;
            d.substitute_hp = move_effects.substitute_hp;
            d.set_lock_on_target(move_effects.lock_on_target());
            d.set_perish_song_turns(move_effects.perish_song_turns());
            d.set_mean_look_target(move_effects.mean_look_target());
            d.set_magnet_rise_turns(move_effects.magnet_rise_turns());
            d.set_embargo_turns(move_effects.embargo_turns());
            d.set_heal_block_turns(move_effects.heal_block_turns());
        }

        self.reset_battler_move_memory(battler);

        if self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_POWER_TRICK != 0 {
            let m = &mut self.ctx.battle_mons[b];
            let i = m.attack;
            m.attack = m.defense;
            m.defense = i;
        }

        for i in 0..max_battlers {
            if i != battler && self.battle_system_get_battler_side(i) != self.battle_system_get_battler_side(battler) {
                self.ctx.move_copied[i as usize] = MOVE_NONE as u16;
            }
            self.ctx.move_copied_hit[i as usize][b] = MOVE_NONE as u16;
        }

        self.battle_ai_clear_known_moves(battler as u8);
        self.battle_ai_clear_known_ability(battler as u8);
        self.battle_ai_clear_known_item(battler as u8);
    }

    /// `BattleSystem_CleanupFaintedMon` (battle_lib.c:2156).
    pub fn battle_system_cleanup_fainted_mon(&mut self, battler: i32) {
        let b = battler as usize;
        let max_battlers = self.battle_system_get_max_battlers();

        for i in BATTLE_STAT_HP..BATTLE_STAT_MAX {
            self.ctx.battle_mons[b].stat_boosts[i as usize] = DEFAULT_STAT_STAGE as i8;
        }

        self.ctx.battle_mons[b].status_volatile = 0;
        self.ctx.battle_mons[b].move_effects_mask = 0;

        // Negate Mean Look, Attract, and Bind flags
        for i in 0..max_battlers as usize {
            let m = &mut self.ctx.battle_mons[i];
            if (m.status_volatile & u::VOLATILE_CONDITION_MEAN_LOOK) != 0 && m.move_effects_data.mean_look_target() as i32 == battler {
                m.status_volatile &= !u::VOLATILE_CONDITION_MEAN_LOOK;
            }
            let attract = flag_index(battler) << VOLATILE_CONDITION_ATTRACT_SHIFT;
            if m.status_volatile & attract != 0 {
                m.status_volatile &= attract ^ 0xFFFFFFFF;
            }
            if (m.status_volatile & u::VOLATILE_CONDITION_BIND) != 0 && m.move_effects_data.bind_target() as i32 == battler {
                m.status_volatile &= !u::VOLATILE_CONDITION_BIND;
            }
        }

        self.ctx.battle_mons[b].move_effects_data = MoveEffectsData::default();
        self.ctx.turn_flags[b] = TurnFlags::default();

        self.reset_battler_move_memory(battler);

        for i in 0..max_battlers {
            if i != battler && self.battle_system_get_battler_side(i) != self.battle_system_get_battler_side(battler) {
                self.ctx.move_copied[i as usize] = MOVE_NONE as u16;
            }
            self.ctx.move_copied_hit[i as usize][b] = 0;
        }

        self.ctx.battler_status_flags[b] &= !u::BATTLER_STATUS_SWITCHING;
        self.battle_ai_clear_known_moves(battler as u8);
        self.battle_ai_clear_known_ability(battler as u8);
        self.battle_ai_clear_known_item(battler as u8);
    }

    /// `BattleSystem_SetupNextTurn` (battle_lib.c:2228).
    pub fn battle_system_setup_next_turn(&mut self) {
        for i in 0..MAX_BATTLERS {
            let b = i as usize;
            self.ctx.turn_flags[b] = TurnFlags::default();
            self.ctx.move_fail_flags[b] = MoveFailFlags::default();

            self.ctx.battle_mons[b].status_volatile &= !u::VOLATILE_CONDITION_FLINCH;

            if self.ctx.battle_mons[b].move_effects_data.recharge_turn_number.wrapping_add(1) < self.ctx.total_turns {
                self.ctx.battle_mons[b].status_volatile &= !u::VOLATILE_CONDITION_RECHARGING;
            }

            if (self.ctx.battle_mons[b].status & u::MON_CONDITION_SLEEP) != 0 && (self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED) != 0 {
                self.battler_unlock_move_choice(i);
            }

            if (self.ctx.battle_mons[b].status & u::MON_CONDITION_SLEEP) != 0 && (self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_THRASH) != 0 {
                self.ctx.battle_mons[b].status_volatile &= !u::VOLATILE_CONDITION_THRASH;
            }
        }

        self.ctx.side_conditions[BATTLER_US as usize].set_follow_me(0);
        self.ctx.side_conditions[BATTLER_THEM as usize].set_follow_me(0);
    }

    /// `BattleSystem_CheckInvalidMoves` (battle_lib.c:2255).
    pub fn battle_system_check_invalid_moves(&mut self, battler: i32, mut invalid_moves: i32, op_mask: i32) -> i32 {
        let b = battler as usize;
        let item_effect = self.battler_held_item_effect(battler);

        for i in 0..LEARNED_MOVES_MAX {
            let k = i as usize;
            let mv = self.ctx.battle_mons[b].moves[k];

            if mv as i32 == MOVE_NONE && (op_mask & CHECK_INVALID_NO_MOVE) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if self.ctx.battle_mons[b].pp_cur[k] == 0 && (op_mask & CHECK_INVALID_NO_PP) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if mv == self.ctx.battle_mons[b].move_effects_data.disabled_move && (op_mask & CHECK_INVALID_DISABLED) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if mv == self.ctx.move_prev_by_battler[b]
                && (op_mask & CHECK_INVALID_TORMENTED) != 0
                && (self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_TORMENT) != 0
            {
                invalid_moves |= flag_index(i) as i32;
            }

            if self.ctx.battle_mons[b].move_effects_data.taunted_turns() != 0 && (op_mask & CHECK_INVALID_TAUNTED) != 0 && self.l1_move_data(mv as i32).power == 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if self.move_imprisoned(battler, mv as i32) && (op_mask & CHECK_INVALID_IMPRISONED) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if self.move_fails_in_high_gravity(battler, mv as i32) && (op_mask & CHECK_INVALID_GRAVITY) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            if self.move_heal_blocked(battler, mv as i32) && (op_mask & CHECK_INVALID_HEAL_BLOCK) != 0 {
                invalid_moves |= flag_index(i) as i32;
            }

            let encored = self.ctx.battle_mons[b].move_effects_data.encored_move;
            if encored != 0 && encored != mv {
                invalid_moves |= flag_index(i) as i32;
            }

            if (item_effect == HOLD_EFFECT_CHOICE_ATK || item_effect == HOLD_EFFECT_CHOICE_SPEED || item_effect == HOLD_EFFECT_CHOICE_SPATK)
                && (op_mask & CHECK_INVALID_CHOICE_ITEM) != 0
            {
                let locked = self.ctx.battle_mons[b].move_effects_data.choice_locked_move;
                if Self::battler_slot_for_move(&self.ctx.battle_mons[b], locked) == LEARNED_MOVES_MAX {
                    self.ctx.battle_mons[b].move_effects_data.choice_locked_move = MOVE_NONE as u16;
                } else if locked != 0 && locked != mv {
                    invalid_moves |= flag_index(i) as i32;
                }
            }
        }

        invalid_moves
    }

    /// `BattleSystem_CanUseMove` (battle_lib.c:2321).
    pub fn battle_system_can_use_move(&mut self, battler: i32, move_slot: i32, msg_out: &mut BattleMessage) -> bool {
        let mut result = true;
        let b = battler as usize;
        let slot_flag = flag_index(move_slot) as i32;
        let the_move = |s: &Self| s.ctx.battle_mons[b].moves[move_slot as usize] as i32;

        if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_DISABLED) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME_MOVE as u8;
            msg_out.id = BattleStrings_Text_PokemonsMoveIsDisabled_Ally; // "{0}'s {1} is disabled!"
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            msg_out.params[1] = the_move(self);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_TORMENTED) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME as u8;
            msg_out.id = BattleStrings_Text_PokemonCantUseTheSameMoveTwiceInARowDueToTheTorment;
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_TAUNTED) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME_MOVE as u8;
            msg_out.id = BattleStrings_Text_PokemonCantUseMoveAfterTheTaunt_Ally;
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            msg_out.params[1] = the_move(self);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_IMPRISONED) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME_MOVE as u8;
            msg_out.id = BattleStrings_Text_PokemonCantUseTheSealedMove_Ally;
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            msg_out.params[1] = the_move(self);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_GRAVITY) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME_MOVE as u8;
            msg_out.id = BattleStrings_Text_PokemonCantUseMoveBecauseOfGravity_Ally;
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            msg_out.params[1] = the_move(self);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_HEAL_BLOCK) & slot_flag != 0 {
            msg_out.tags = TAG_NICKNAME_MOVE_MOVE as u8;
            msg_out.id = BattleStrings_Text_PokemonCantUseMoveBecauseOfMove_Ally;
            msg_out.params[0] = self.battle_system_nickname_tag(battler);
            msg_out.params[1] = MOVE_HEAL_BLOCK;
            msg_out.params[2] = the_move(self);
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_CHOICE_ITEM) & slot_flag != 0 {
            msg_out.tags = TAG_ITEM_MOVE as u8;
            msg_out.id = BattleStrings_Text_TheItemAllowsTheUseOfOnlyMove;
            msg_out.params[0] = self.ctx.battle_mons[b].held_item as i32;
            msg_out.params[1] = self.ctx.battle_mons[b].move_effects_data.choice_locked_move as i32;
            result = false;
        } else if self.battle_system_check_invalid_moves(battler, 0, CHECK_INVALID_NO_PP) & slot_flag != 0 {
            msg_out.tags = TAG_NONE as u8;
            msg_out.id = BattleStrings_Text_TheresNoPPLeftForThisMove;
            result = false;
        }

        result
    }

    /// `Battler_SlotForMove` (battle_lib.c:2376).
    /// Native signature: no `self`.
    pub fn battler_slot_for_move(mon: &BattleMon, move_: u16) -> i32 {
        let mut i = 0;
        while i < LEARNED_MOVES_MAX {
            if mon.moves[i as usize] == move_ {
                break;
            }
            i += 1;
        }
        i
    }

    /// `BasicTypeMulApplies` (battle_lib.c:2529).
    pub(crate) fn basic_type_mul_applies(&mut self, attacker: i32, defender: i32, chart_entry: i32) -> bool {
        let item_effect = self.battler_held_item_effect(defender);
        let mut result = true;
        let e = self.type_chart(chart_entry);
        let d = &self.ctx.battle_mons[defender as usize];

        if (item_effect == HOLD_EFFECT_SPEED_DOWN_GROUNDED || (d.move_effects_mask & u::MOVE_EFFECT_INGRAIN) != 0)
            && e[1] as i32 == TYPE_FLYING
            && e[2] as i32 == TYPE_MULTI_IMMUNE
        {
            result = false;
        }

        if self.ctx.turn_flags[defender as usize].roosting() != 0 && e[1] as i32 == TYPE_FLYING {
            result = false;
        }

        if (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) != 0 && e[1] as i32 == TYPE_FLYING && e[2] as i32 == TYPE_MULTI_IMMUNE {
            result = false;
        }

        if (d.move_effects_mask & u::MOVE_EFFECT_MIRACLE_EYE) != 0 && e[1] as i32 == TYPE_DARK && e[2] as i32 == TYPE_MULTI_IMMUNE {
            result = false;
        }

        result
    }

    /// `BattleSystem_ApplyTypeChart` (battle_lib.c:2560).
    pub fn battle_system_apply_type_chart(&mut self, move_: i32, in_type: i32, attacker: i32, defender: i32, mut damage: i32, move_status_mask: &mut u32) -> i32 {
        let mut total_mul = 1;

        if move_ == MOVE_STRUGGLE {
            return damage;
        }

        let attacker_item_effect = self.battler_held_item_effect(attacker) as u8 as i32;
        let attacker_item_power = self.battler_held_item_power(attacker, ITEM_POWER_CHECK_ALL) as u8;
        let defender_item_effect = self.battler_held_item_effect(defender) as u8 as i32;
        let defender_item_power = self.battler_held_item_power(defender, ITEM_POWER_CHECK_ALL) as u8;

        let move_type: u8 = if self.battler_ability(attacker) as i32 == ABILITY_NORMALIZE {
            TYPE_NORMAL as u8
        } else if in_type != 0 {
            in_type as u8
        } else {
            self.l1_move_data(move_).type_
        };

        let move_power: u32 = self.l1_move_data(move_).power as u32;

        if (self.ctx.battle_status_mask & u::SYSCTL_IGNORE_TYPE_CHECKS) == 0 && self.l1_mon_has_type(attacker, move_type as i32) {
            if self.battler_ability(attacker) as i32 == ABILITY_ADAPTABILITY {
                damage = damage.wrapping_mul(2);
            } else {
                damage = damage.wrapping_mul(15) / 10;
            }
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_LEVITATE) && move_type as i32 == TYPE_GROUND && defender_item_effect != HOLD_EFFECT_SPEED_DOWN_GROUNDED {
            *move_status_mask |= u::MOVE_STATUS_LEVITATED;
        } else if self.ctx.battle_mons[defender as usize].move_effects_data.magnet_rise_turns() != 0
            && (self.ctx.battle_mons[defender as usize].move_effects_mask & u::MOVE_EFFECT_INGRAIN) == 0
            && move_type as i32 == TYPE_GROUND
            && defender_item_effect != HOLD_EFFECT_SPEED_DOWN_GROUNDED
        {
            *move_status_mask |= u::MOVE_STATUS_MAGNET_RISE;
        } else {
            let mut chart_entry = 0;

            while self.type_chart(chart_entry)[0] != 0xFF {
                let e = self.type_chart(chart_entry);
                if e[0] == 0xFE {
                    // The Ghost-type immunities are listed separately and ignored as a batch
                    if (self.ctx.battle_mons[defender as usize].status_volatile & u::VOLATILE_CONDITION_FORESIGHT) != 0
                        || self.battler_ability(attacker) as i32 == ABILITY_SCRAPPY
                    {
                        break;
                    } else {
                        chart_entry += 1;
                        continue;
                    }
                }

                if e[0] == move_type {
                    if e[1] as i32 == self.battle_mon_get(defender, BATTLEMON_TYPE_1) && self.basic_type_mul_applies(attacker, defender, chart_entry) {
                        damage = self.apply_type_multiplier(attacker, e[2] as i32, damage, move_power != 0, move_status_mask);
                        if e[2] as i32 == TYPE_MULTI_SUPER_EFF {
                            total_mul *= 2;
                        }
                    }

                    if e[1] as i32 == self.battle_mon_get(defender, BATTLEMON_TYPE_2)
                        && self.battle_mon_get(defender, BATTLEMON_TYPE_1) != self.battle_mon_get(defender, BATTLEMON_TYPE_2)
                        && self.basic_type_mul_applies(attacker, defender, chart_entry)
                    {
                        damage = self.apply_type_multiplier(attacker, e[2] as i32, damage, move_power != 0, move_status_mask);
                        if e[2] as i32 == TYPE_MULTI_SUPER_EFF {
                            total_mul *= 2;
                        }
                    }
                }

                chart_entry += 1;
            }
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_WONDER_GUARD)
            && self.move_is_on_damaging_turn(move_)
            && ((*move_status_mask & u::MOVE_STATUS_SUPER_EFFECTIVE) == 0 || (*move_status_mask & u::MOVE_STATUS_BASIC_EFFECTIVENESS) == u::MOVE_STATUS_BASIC_EFFECTIVENESS)
            && move_power != 0
        {
            *move_status_mask |= u::MOVE_STATUS_WONDER_GUARD;
        } else if (self.ctx.battle_status_mask & u::SYSCTL_IGNORE_TYPE_CHECKS) == 0 && (self.ctx.battle_status_mask & u::SYSCTL_IGNORE_IMMUNITIES) == 0 {
            if (*move_status_mask & u::MOVE_STATUS_SUPER_EFFECTIVE) != 0 && move_power != 0 {
                if self.battler_ignorable_ability(attacker, defender, ABILITY_FILTER) || self.battler_ignorable_ability(attacker, defender, ABILITY_SOLID_ROCK) {
                    damage = self.battle_system_divide(damage.wrapping_mul(3), 4);
                }

                if attacker_item_effect == HOLD_EFFECT_POWER_UP_SE {
                    damage = damage.wrapping_mul(100 + attacker_item_power as i32) / 100;
                }
            }

            if (*move_status_mask & u::MOVE_STATUS_NOT_VERY_EFFECTIVE) != 0 && move_power != 0 {
                if self.battler_ability(attacker) as i32 == ABILITY_TINTED_LENS {
                    damage = damage.wrapping_mul(2);
                }
            }
        } else {
            *move_status_mask &= !u::MOVE_STATUS_SUPER_EFFECTIVE;
            *move_status_mask &= !u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
        }

        damage
    }

    /// `BattleSystem_CalcEffectiveness` (battle_lib.c:2681).
    pub fn battle_system_calc_effectiveness(&mut self, move_: i32, in_type: i32, attacker_ability: i32, defender_ability: i32, defender_item_effect: i32, defender_type1: i32, defender_type2: i32, move_status_mask: &mut u32) {
        if move_ == MOVE_STRUGGLE {
            return;
        }

        let move_type: u8 = if attacker_ability == ABILITY_NORMALIZE {
            TYPE_NORMAL as u8
        } else if in_type != 0 {
            in_type as u8
        } else {
            self.l1_move_data(move_).type_
        };

        if attacker_ability != ABILITY_MOLD_BREAKER
            && defender_ability == ABILITY_LEVITATE
            && move_type as i32 == TYPE_GROUND
            && (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) == 0
            && defender_item_effect != HOLD_EFFECT_SPEED_DOWN_GROUNDED
        {
            *move_status_mask |= u::MOVE_STATUS_INEFFECTIVE;
        } else {
            let mut chart_entry = 0;

            while self.type_chart(chart_entry)[0] != 0xFF {
                let e = self.type_chart(chart_entry);
                if e[0] == 0xFE {
                    if attacker_ability == ABILITY_SCRAPPY {
                        break;
                    } else {
                        chart_entry += 1;
                        continue;
                    }
                }

                if e[0] == move_type {
                    if e[1] as i32 == defender_type1 && self.no_immunity_overrides(defender_item_effect, chart_entry) {
                        self.upate_move_status_for_type_mul(e[2] as i32, move_status_mask);
                    }

                    if e[1] as i32 == defender_type2 && defender_type1 != defender_type2 && self.no_immunity_overrides(defender_item_effect, chart_entry) {
                        self.upate_move_status_for_type_mul(e[2] as i32, move_status_mask);
                    }
                }

                chart_entry += 1;
            }
        }

        if attacker_ability != ABILITY_MOLD_BREAKER
            && defender_ability == ABILITY_WONDER_GUARD
            && self.move_is_on_damaging_turn(move_)
            && ((*move_status_mask & u::MOVE_STATUS_SUPER_EFFECTIVE) == 0 || (*move_status_mask & u::MOVE_STATUS_BASIC_EFFECTIVENESS) == u::MOVE_STATUS_BASIC_EFFECTIVENESS)
        {
            *move_status_mask |= u::MOVE_STATUS_INEFFECTIVE;
        }
    }

    /// `NoImmunityOverrides` (battle_lib.c:2756).
    pub(crate) fn no_immunity_overrides(&self, item_effect: i32, chart_entry: i32) -> bool {
        let mut result = true;
        let e = self.type_chart(chart_entry);

        if item_effect == HOLD_EFFECT_SPEED_DOWN_GROUNDED && e[1] as i32 == TYPE_FLYING && e[2] as i32 == TYPE_MULTI_IMMUNE {
            result = false;
        }

        if (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) != 0 && e[1] as i32 == TYPE_FLYING && e[2] as i32 == TYPE_MULTI_IMMUNE {
            result = false;
        }

        result
    }

    /// `UpateMoveStatusForTypeMul` (battle_lib.c:2781).
    pub(crate) fn upate_move_status_for_type_mul(&self, mul: i32, move_status_mask: &mut u32) {
        match mul {
            TYPE_MULTI_IMMUNE => {
                *move_status_mask |= u::MOVE_STATUS_INEFFECTIVE;
                *move_status_mask &= !u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                *move_status_mask &= !u::MOVE_STATUS_SUPER_EFFECTIVE;
            }
            TYPE_MULTI_NOT_VERY_EFF => {
                if *move_status_mask & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                    *move_status_mask &= !u::MOVE_STATUS_SUPER_EFFECTIVE;
                } else {
                    *move_status_mask |= u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                }
            }
            TYPE_MULTI_SUPER_EFF => {
                if *move_status_mask & u::MOVE_STATUS_NOT_VERY_EFFECTIVE != 0 {
                    *move_status_mask &= !u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                } else {
                    *move_status_mask |= u::MOVE_STATUS_SUPER_EFFECTIVE;
                }
            }
            _ => {}
        }
    }

    /// `BattleContext_MoveFailed` (battle_lib.c:2808).
    pub fn battle_context_move_failed(&self, battler: i32) -> bool {
        let f = &self.ctx.move_fail_flags[battler as usize];
        f.paralyzed() != 0
            || f.no_effect() != 0
            || f.imprisoned() != 0
            || f.infatuated() != 0
            || f.disabled() != 0
            || f.taunted() != 0
            || f.flinched() != 0
            || f.gravity() != 0
            || f.confused() != 0
    }

    /// `BattleSystem_CountAliveBattlers` (battle_lib.c:2825).
    pub fn battle_system_count_alive_battlers(&self, same_side: bool, defender: i32) -> u8 {
        let mut count: u8 = 0;
        let max_battlers = self.battle_system_get_max_battlers();

        if !same_side {
            for i in 0..max_battlers {
                if i != defender && self.ctx.battle_mons[i as usize].cur_hp != 0 {
                    count = count.wrapping_add(1);
                }
            }
        } else {
            for i in 0..max_battlers {
                if self.battle_system_get_battler_side(i) == self.battle_system_get_battler_side(defender) && self.ctx.battle_mons[i as usize].cur_hp != 0 {
                    count = count.wrapping_add(1);
                }
            }
        }

        count
    }

    /// `BattleSystem_NicknameTag` (battle_lib.c:2853).
    pub fn battle_system_nickname_tag(&self, battler: i32) -> i32 {
        battler | ((self.ctx.selected_party_slot[battler as usize] as i32) << 8)
    }

    /// `Battler_SelectedMove` (battle_lib.c:2858).
    pub fn battler_selected_move(&self, battler: i32) -> u16 {
        let mut move_ = MOVE_NONE as u16;
        let a = &self.ctx.battler_actions[battler as usize];

        if a[BATTLE_ACTION_SELECTED_COMMAND as usize] == PLAYER_INPUT_FIGHT as u32 && a[BATTLE_ACTION_TEMP_VALUE as usize] != 0 {
            move_ = self.ctx.battle_mons[battler as usize].moves[(a[BATTLE_ACTION_TEMP_VALUE as usize] - 1) as usize];
        }

        move_
    }

    /// `BattleSystem_CountAbility` (battle_lib.c:2870).
    pub fn battle_system_count_ability(&self, mode: i32, battler: i32, ability: i32) -> i32 {
        let mut result = 0;
        let max_battlers = self.battle_system_get_max_battlers();
        let alive = |i: i32| self.ctx.battle_mons[i as usize].cur_hp != 0;
        let side = |i: i32| self.battle_system_get_battler_side(i);
        let has = |i: i32| self.battler_ability(i) as i32 == ability;

        match mode {
            COUNT_ALL_BATTLERS_OUR_SIDE => {
                for i in 0..max_battlers {
                    if side(i) == side(battler) && has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALIVE_BATTLERS_OUR_SIDE => {
                for i in 0..max_battlers {
                    if side(i) == side(battler) && alive(i) && has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALL_BATTLERS_THEIR_SIDE => {
                for i in 0..max_battlers {
                    if side(i) != side(battler) && has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALIVE_BATTLERS_THEIR_SIDE => {
                for i in 0..max_battlers {
                    if side(i) != side(battler) && alive(i) && has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALIVE_BATTLERS_THEIR_SIDE_FLAG => {
                for i in 0..max_battlers {
                    if side(i) != side(battler) && alive(i) && has(i) {
                        result |= flag_index(i) as i32;
                    }
                }
            }
            COUNT_ALL_BATTLERS => {
                for i in 0..max_battlers {
                    if has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALL_BATTLERS_EXCEPT_ME => {
                for i in 0..max_battlers {
                    if i != battler && has(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALL_BATTLERS_EXCEPT_ME_RETURN_BATTLER => {
                for i in 0..max_battlers {
                    if i != battler && has(i) {
                        result = i + 1;
                        break;
                    }
                }
            }
            COUNT_ALIVE_BATTLERS => {
                for i in 0..max_battlers {
                    if has(i) && alive(i) {
                        result += 1;
                    }
                }
            }
            COUNT_ALIVE_BATTLERS_EXCEPT_ME => {
                for i in 0..max_battlers {
                    if i != battler && has(i) && alive(i) {
                        result += 1;
                    }
                }
            }
            _ => {}
        }

        result
    }

    /// `Move_IsMultiTurn` (battle_lib.c:2975).
    pub fn move_is_multi_turn(&self, move_: i32) -> bool {
        matches!(
            self.l1_move_data(move_).effect as i32,
            BATTLE_EFFECT_BIDE
                | BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT
                | BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT_FLINCH
                | BATTLE_EFFECT_CHARGE_TURN_DEF_UP
                | BATTLE_EFFECT_SKIP_CHARGE_TURN_IN_SUN
                | BATTLE_EFFECT_FLY
                | BATTLE_EFFECT_DIVE
                | BATTLE_EFFECT_DIG
                | BATTLE_EFFECT_BOUNCE
                | BATTLE_EFFECT_SHADOW_FORCE
        )
    }

    /// `BattleSystem_TypeMatchup` (battle_lib.c:2994).
    pub fn battle_system_type_matchup(&mut self, mut idx: i32, move_type: &mut u8, vs_type: &mut u8, multi: &mut u8) -> bool {
        let mut result = true;
        let n = self.engine.rom.type_chart.len() as u32;
        // `idx >= NELEMS(...)` compares as unsigned.
        if idx as u32 >= n {
            idx = (self.rand_next("BattleSystem_TypeMatchup") as u32 % n) as i32;
            result = false;
        }

        let e = self.type_chart(idx);
        *move_type = e[0];
        *vs_type = e[1];
        *multi = e[2];

        result
    }

    /// `BattleSystem_TypeMatchupMultiplier` (battle_lib.c:3009).
    pub fn battle_system_type_matchup_multiplier(&self, attacking_type: u8, defending_type1: u8, defending_type2: u8) -> i32 {
        let mut i = 0;
        let mut mul = 40;

        while self.type_chart(i)[0] != 0xFF {
            let e = self.type_chart(i);
            if e[0] == attacking_type {
                if e[1] == defending_type1 {
                    mul = mul * e[2] as i32 / 10;
                }
                if e[1] == defending_type2 && defending_type1 != defending_type2 {
                    mul = mul * e[2] as i32 / 10;
                }
            }
            i += 1;
        }

        mul
    }

    /// `Move_IsInvoker` (battle_lib.c:3032).
    pub fn move_is_invoker(&self, move_: u16) -> bool {
        let m = move_ as i32;
        m == MOVE_NONE || m == MOVE_SLEEP_TALK || m == MOVE_COPYCAT || m == MOVE_ASSIST || m == MOVE_ME_FIRST || m == MOVE_MIRROR_MOVE || m == MOVE_METRONOME
    }

    /// `Move_IsGhostCurse` (battle_lib.c:3048).
    pub fn move_is_ghost_curse(&self, move_: u16, battler: i32) -> bool {
        move_ as i32 == MOVE_CURSE && self.l1_mon_has_type(battler, TYPE_GHOST)
    }

    /// `BattleSystem_CanStealItem` (battle_lib.c:3053).
    pub fn battle_system_can_steal_item(&self, battler: i32) -> bool {
        let side = self.battle_system_get_battler_side(battler) as usize;
        let b = battler as usize;
        let item = self.ctx.battle_mons[b].held_item;

        item != 0
            && (self.ctx.side_conditions[side].knocked_off_items_mask() & flag_index(self.ctx.selected_party_slot[b] as i32)) == 0
            && !item_is_mail(item)
    }

    /// `BattleSystem_NotHoldingMail` (battle_lib.c:3067).
    pub fn battle_system_not_holding_mail(&self, battler: i32) -> bool {
        !item_is_mail(self.ctx.battle_mons[battler as usize].held_item)
    }

    /// `BattleSystem_CanWhirlwind` (battle_lib.c:3072).
    pub fn battle_system_can_whirlwind(&mut self) -> bool {
        let mut result = false;
        let a_level = self.ctx.battle_mons[self.ctx.attacker as usize].level as i32;
        let d_level = self.ctx.battle_mons[self.ctx.defender as usize].level as i32;

        if a_level >= d_level {
            result = true;
        } else {
            let tmp = (((self.rand_next("BattleSystem_CanWhirlwind") as i32 & 0xFF) * (a_level + d_level)) >> 8) + 1;
            if tmp > self.ctx.battle_mons[self.ctx.defender as usize].level as i32 / 4 {
                result = true;
            }
        }

        result
    }

    /// `Battler_Ability` (battle_lib.c:3088).
    pub fn battler_ability(&self, battler: i32) -> u8 {
        let m = &self.ctx.battle_mons[battler as usize];

        if (m.move_effects_mask & u::MOVE_EFFECT_ABILITY_SUPPRESSED) != 0 && m.ability as i32 != ABILITY_MULTITYPE {
            return ABILITY_NONE as u8;
        }
        if (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) != 0 && m.ability as i32 == ABILITY_LEVITATE {
            return ABILITY_NONE as u8;
        }
        if (m.move_effects_mask & u::MOVE_EFFECT_INGRAIN) != 0 && m.ability as i32 == ABILITY_LEVITATE {
            return ABILITY_NONE as u8;
        }

        m.ability
    }

    /// `Battler_IgnorableAbility` (battle_lib.c:3108).
    pub fn battler_ignorable_ability(&mut self, attacker: i32, defender: i32, ability: i32) -> bool {
        let mut result = false;

        if self.battler_ability(attacker) as i32 != ABILITY_MOLD_BREAKER {
            if self.battler_ability(defender) as i32 == ability {
                result = true;
            }
        } else if self.battler_ability(defender) as i32 == ability && self.ctx.self_turn_flags[attacker as usize].mold_breaker_activated() == 0 {
            self.ctx.self_turn_flags[attacker as usize].set_mold_breaker_activated(1);
            self.ctx.battle_status_mask |= u::SYSCTL_APPLY_MOLD_BREAKER;
        }

        result
    }

    /// `BattleSystem_AnyReplacementMons` (battle_lib.c:3125).
    pub fn battle_system_any_replacement_mons(&self, battler: i32) -> bool {
        let battle_type = self.battle_system_get_battle_type();
        let party_size = self.battle_system_get_party_count(battler);
        let b = battler as usize;
        let needed_alive_mons = 1;
        let mut alive_mons = 0;

        let (start, end, selected_slot1, selected_slot2) = if (battle_type & u::BATTLE_TYPE_2vs2) != 0
            || ((battle_type & u::BATTLE_TYPE_TAG) != 0 && (self.battle_system_get_battler_type(battler) as i32 & BATTLER_THEM) != 0)
        {
            (0, party_size, self.ctx.selected_party_slot[b] as i32, self.ctx.selected_party_slot[b] as i32)
        } else if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            let partner = self.battle_system_get_partner(battler) as usize;
            (0, party_size, self.ctx.selected_party_slot[b] as i32, self.ctx.selected_party_slot[partner] as i32)
        } else {
            (0, party_size, self.ctx.selected_party_slot[b] as i32, self.ctx.selected_party_slot[b] as i32)
        };

        let party = self.battle_system_get_party(battler);
        for i in start..end {
            let mon = &party.mons[i as usize];
            if mon.get_value(self.engine, MON_DATA_SPECIES) != 0
                && mon.get_value(self.engine, MON_DATA_IS_EGG) == 0
                && mon.get_value(self.engine, MON_DATA_HP) != 0
                && selected_slot1 != i
                && selected_slot2 != i
            {
                alive_mons += 1;
            }
        }

        alive_mons >= needed_alive_mons
    }

    /// `Battler_IsTrappedMsg` (battle_lib.c:3183). A C caller passing `msgOut == NULL` passes a
    /// scratch message here: the result and every other effect are the same.
    pub fn battler_is_trapped_msg(&mut self, battler: i32, msg_out: &mut BattleMessage) -> bool {
        let battle_type = self.battle_system_get_battle_type();
        let item_effect = self.battler_held_item_effect(battler);

        if item_effect == HOLD_EFFECT_FLEE || (battle_type & u::BATTLE_TYPE_NO_EXPERIENCE) != 0 || self.battler_ability(battler) as i32 == ABILITY_RUN_AWAY {
            return false;
        }

        let side = self.battle_system_get_battler_side(battler);
        let max_battlers = self.battle_system_get_max_battlers();

        let tmp = self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_EXCEPT_ME, battler, ABILITY_SHADOW_TAG);
        if tmp != 0 && self.battler_ability(battler) as i32 != ABILITY_SHADOW_TAG {
            msg_out.tags = TAG_NICKNAME_ABILITY as u8;
            msg_out.id = BattleStrings_Text_PokemonPreventsEscapeWithAbility_Ally; // "{0} prevents escape with {1}!"
            // The C tags the count, not a battler.
            msg_out.params[0] = self.battle_system_nickname_tag(tmp);
            msg_out.params[1] = ABILITY_SHADOW_TAG;
            return true;
        }

        let tmp = self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE, battler, ABILITY_ARENA_TRAP);
        if tmp != 0 {
            if (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) == 0 && item_effect != HOLD_EFFECT_SPEED_DOWN_GROUNDED {
                if self.battler_ability(battler) as i32 != ABILITY_LEVITATE
                    && self.ctx.battle_mons[battler as usize].move_effects_data.magnet_rise_turns() == 0
                    && self.l1_mon_is_not_type(battler, TYPE_FLYING)
                {
                    msg_out.tags = TAG_NICKNAME_ABILITY as u8;
                    msg_out.id = BattleStrings_Text_PokemonPreventsEscapeWithAbility_Ally;
                    msg_out.params[0] = self.battle_system_nickname_tag(tmp);
                    msg_out.params[1] = ABILITY_ARENA_TRAP;
                    return true;
                }
            } else {
                msg_out.tags = TAG_NICKNAME_ABILITY as u8;
                msg_out.id = BattleStrings_Text_PokemonPreventsEscapeWithAbility_Ally;
                msg_out.params[0] = self.battle_system_nickname_tag(tmp);
                msg_out.params[1] = ABILITY_ARENA_TRAP;
                return true;
            }
        }

        let tmp = self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE, battler, ABILITY_MAGNET_PULL);
        if tmp != 0 && self.l1_mon_has_type(battler, TYPE_STEEL) {
            msg_out.tags = TAG_NICKNAME_ABILITY as u8;
            msg_out.id = BattleStrings_Text_PokemonPreventsEscapeWithAbility_Ally;
            msg_out.params[0] = self.battle_system_nickname_tag(tmp);
            msg_out.params[1] = ABILITY_MAGNET_PULL;
            return true;
        }

        if (self.ctx.battle_mons[battler as usize].status_volatile & u::VOLATILE_CONDITION_TRAPPED) != 0
            || (self.ctx.battle_mons[battler as usize].move_effects_mask & u::MOVE_EFFECT_INGRAIN) != 0
        {
            msg_out.tags = TAG_NONE as u8;
            msg_out.id = BattleStrings_Text_CantEscape2; // "Can't escape!"
            return true;
        }

        false
    }

    /// `Battler_CanEscape` (battle_lib.c:3269).
    pub fn battler_can_escape(&mut self, battler: i32) -> bool {
        let battle_type = self.battle_system_get_battle_type();
        let item_effect = self.battler_held_item_effect(battler);
        let mut result = false;
        let b = battler as usize;

        if item_effect == HOLD_EFFECT_FLEE {
            self.ctx.turn_flags[b].set_fleeing(1);
            result = true;
        } else if battle_type & u::BATTLE_TYPE_NO_EXPERIENCE != 0 {
            result = true;
        } else if self.battler_ability(battler) as i32 == ABILITY_RUN_AWAY {
            self.ctx.turn_flags[b].set_fleeing(2);
            result = true;
        } else {
            let speed = self.ctx.battle_mons[b].speed as i32;
            let other_speed = self.ctx.battle_mons[b ^ 1].speed as i32;
            if speed < other_speed {
                let escape = (speed * 128 / other_speed + self.ctx.run_attempts as i32 * 30) as u8;
                if escape as u32 > self.rand_next("Battler_CanEscape") as u32 % 256 {
                    result = true;
                }
            } else {
                result = true;
            }

            // BattleController_EmitIncrementRecord(RECORD_FAILED_ESCAPE): game record, left out

            self.ctx.run_attempts = self.ctx.run_attempts.wrapping_add(1);
        }

        result
    }

    /// `Battler_CheckTruant` (battle_lib.c:3304).
    pub fn battler_check_truant(&self, battler: i32) -> bool {
        self.battler_ability(battler) as i32 == ABILITY_TRUANT
            && self.ctx.battle_mons[battler as usize].move_effects_data.truant() as i32 != (self.ctx.total_turns & 1)
    }

    /// `Move_Imprisoned` (battle_lib.c:3316).
    pub fn move_imprisoned(&self, battler: i32, move_: i32) -> bool {
        let mut result = false;
        let max_battlers = self.battle_system_get_max_battlers();
        let side = self.battle_system_get_battler_side(battler);

        for i in 0..max_battlers {
            let m = &self.ctx.battle_mons[i as usize];
            if side != self.battle_system_get_battler_side(i) && (m.move_effects_mask & u::MOVE_EFFECT_IMPRISON) != 0 {
                let mut j = 0;
                while j < LEARNED_MOVES_MAX {
                    if move_ == m.moves[j as usize] as i32 {
                        break;
                    }
                    j += 1;
                }
                if j != LEARNED_MOVES_MAX {
                    result = true;
                }
            }
        }

        result
    }

    /// `BattleSystem_AnyBattlersWithMoveEffect` (battle_lib.c:3342).
    pub fn battle_system_any_battlers_with_move_effect(&self, effect_mask: i32) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();
        (0..max_battlers).any(|i| self.ctx.battle_mons[i as usize].move_effects_mask & effect_mask as u32 != 0)
    }

    /// `BattleSystem_SetupLoop` (battle_lib.c:3357).
    pub fn battle_system_setup_loop(&mut self) {
        self.ctx.move_status_flags = 0;
        self.ctx.critical_mul = 1;
        self.ctx.battle_status_mask &= !u::SYSCTL_REUSE_LAST_MOVE;
    }

    /// `BattleSystem_SortMonSpeedOrder` (battle_lib.c:3364).
    pub fn battle_system_sort_mon_speed_order(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        for i in 0..max_battlers {
            self.ctx.mon_speed_order[i as usize] = i as u8;
        }

        for j in 0..max_battlers - 1 {
            for k in j + 1..max_battlers {
                let mon1 = self.ctx.mon_speed_order[j as usize] as i32;
                let mon2 = self.ctx.mon_speed_order[k as usize] as i32;

                if self.battle_system_compare_battler_speed(mon1, mon2, true) != 0 {
                    self.ctx.mon_speed_order[j as usize] = mon2 as u8;
                    self.ctx.mon_speed_order[k as usize] = mon1 as u8;
                }
            }
        }
    }

    /// `Move_FailsInHighGravity` (battle_lib.c:3394).
    pub fn move_fails_in_high_gravity(&self, battler: i32, move_: i32) -> bool {
        (self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY) != 0 && S_MOVES_AFFECTED_BY_GRAVITY.contains(&move_)
    }

    /// `Move_HealBlocked` (battle_lib.c:3427).
    pub fn move_heal_blocked(&self, battler: i32, move_: i32) -> bool {
        self.ctx.battle_mons[battler as usize].move_effects_data.heal_block_turns() != 0 && S_MOVES_AFFECTED_BY_HEAL_BLOCK.contains(&move_)
    }

    /// `BattleSystem_UpdateLastResort` (battle_lib.c:3443).
    pub fn battle_system_update_last_resort(&mut self) {
        let move_temp = self.ctx.move_temp;
        let a = self.ctx.attacker as usize;
        let d = &mut self.ctx.battle_mons[a].move_effects_data;

        if move_temp as i32 == MOVE_LAST_RESORT || d.last_resort_count() == 4 {
            return;
        }

        let mut i = 0;
        while i < d.last_resort_count() {
            if d.last_resort_moves[i as usize] as u32 == move_temp {
                return;
            }
            i += 1;
        }

        // `i` is at most 3 here (the count is below 4).
        d.last_resort_moves[i as usize] = move_temp as u16;
        d.set_last_resort_count(d.last_resort_count() + 1);
    }

    /// `Battler_CountMoves` (battle_lib.c:3461).
    pub fn battler_count_moves(&self, battler: i32) -> i32 {
        let mut i = 0;
        while i < LEARNED_MOVES_MAX {
            if self.ctx.battle_mons[battler as usize].moves[i as usize] as i32 == MOVE_NONE {
                break;
            }
            i += 1;
        }
        i
    }

    /// `BattleSystem_TriggerImmunityAbility` (battle_lib.c:3488).
    pub fn battle_system_trigger_immunity_ability(&mut self, attacker: i32, defender: i32) -> i32 {
        let mut subscript = 0;
        let cur = self.l1_move_data(self.ctx.move_cur as i32);

        let move_type = if self.battler_ability(attacker) as i32 == ABILITY_NORMALIZE {
            TYPE_NORMAL
        } else if self.ctx.move_type != 0 {
            self.ctx.move_type
        } else {
            cur.type_ as i32
        };
        let first_of_multi_turn = (self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN) != 0;
        let max_hp = self.ctx.battle_mons[defender as usize].max_hp as i32;

        if self.battler_ignorable_ability(attacker, defender, ABILITY_VOLT_ABSORB) && move_type == TYPE_ELECTRIC && attacker != defender {
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 4);
            subscript = subscript_ability_restores_hp;
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_WATER_ABSORB)
            && move_type == TYPE_WATER
            && !first_of_multi_turn // do not proc on first turn of Dive
            && cur.power != 0
        {
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 4);
            subscript = subscript_ability_restores_hp;
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_FLASH_FIRE)
            && move_type == TYPE_FIRE
            && (self.ctx.battle_mons[defender as usize].status & u::MON_CONDITION_FREEZE) == 0
            && !first_of_multi_turn
            && (cur.power != 0 || self.ctx.move_cur as i32 == MOVE_WILL_O_WISP)
        {
            subscript = subscript_absorb_and_boost_fire_type_moves;
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_SOUNDPROOF) {
            for m in S_SOUND_MOVES {
                if m as u32 == self.ctx.move_cur {
                    subscript = subscript_blocked_by_soundproof;
                    break;
                }
            }
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_MOTOR_DRIVE) && move_type == TYPE_ELECTRIC && attacker != defender {
            subscript = subscript_absorb_and_speed_up_1_stage;
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_DRY_SKIN) && move_type == TYPE_WATER && !first_of_multi_turn && cur.power != 0 {
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 4);
            subscript = subscript_ability_restores_hp;
        }

        subscript
    }

    /// `BattleSystem_TriggerTurnEndAbility` (battle_lib.c:3549).
    pub fn battle_system_trigger_turn_end_ability(&mut self, battler: i32) -> bool {
        let mut result = false;
        let mut subscript = 0;
        let b = battler as usize;

        match self.battler_ability(battler) as i32 {
            ABILITY_SPEED_BOOST => {
                let m = &self.ctx.battle_mons[b];
                if m.cur_hp != 0
                    && (m.stat_boosts[BATTLE_STAT_SPEED as usize] as i32) < MAX_STAT_STAGE
                    && m.move_effects_data.fake_out_turn_number != self.ctx.total_turns.wrapping_add(1)
                {
                    self.ctx.side_effect_param = MOVE_SUBSCRIPT_PTR_SPEED_UP_1_STAGE;
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = battler;
                    subscript = subscript_update_stat_stage;
                    result = true;
                }
            }
            ABILITY_SHED_SKIN => {
                if (self.ctx.battle_mons[b].status & u::MON_CONDITION_ANY) != 0
                    && self.ctx.battle_mons[b].cur_hp != 0
                    && self.rand_next("BattleSystem_TriggerTurnEndAbility") % 10 < 3
                {
                    let s = self.ctx.battle_mons[b].status;
                    self.ctx.msg_temp = if s & u::MON_CONDITION_SLEEP != 0 {
                        MSGCOND_SLEEP
                    } else if s & u::MON_CONDITION_ANY_POISON != 0 {
                        MSGCOND_POISON
                    } else if s & u::MON_CONDITION_BURN != 0 {
                        MSGCOND_BURN
                    } else if s & u::MON_CONDITION_PARALYSIS != 0 {
                        MSGCOND_PARALYSIS
                    } else {
                        MSGCOND_FREEZE
                    };

                    self.ctx.msg_battler_temp = battler;
                    subscript = subscript_ability_restore_status;
                    result = true;
                }
            }
            _ => {}
        }

        if result {
            self.load_subseq(subscript);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        }

        result
    }

    /// `BattleSystem_Divide` (battle_lib.c:3599).
    pub fn battle_system_divide(&self, mut dividend: i32, divisor: i32) -> i32 {
        if dividend == 0 {
            return dividend;
        }

        let signed_floor = if dividend < 0 { -1 } else { 1 };

        if divisor == 0 {
            self.unsupported("BattleSystem_Divide by zero");
        }
        dividend = dividend.wrapping_div(divisor);

        if dividend == 0 {
            dividend = signed_floor;
        }

        dividend
    }

    /// `BattleSystem_TriggerEffectOnSwitch` (battle_lib.c:3649).
    pub fn battle_system_trigger_effect_on_switch(&mut self) -> i32 {
        // enum SwitchInCheckState
        const SWITCH_IN_CHECK_STATE_FIELD_WEATHER: i32 = 0;
        const SWITCH_IN_CHECK_STATE_TRACE: i32 = 1;
        const SWITCH_IN_CHECK_STATE_WEATHER_ABILITIES: i32 = 2;
        const SWITCH_IN_CHECK_STATE_INTIMIDATE: i32 = 3;
        const SWITCH_IN_CHECK_STATE_DOWNLOAD: i32 = 4;
        const SWITCH_IN_CHECK_STATE_ANTICIPATION: i32 = 5;
        const SWITCH_IN_CHECK_STATE_FOREWARN: i32 = 6;
        const SWITCH_IN_CHECK_STATE_FRISK: i32 = 7;
        const SWITCH_IN_CHECK_STATE_SLOW_START: i32 = 8;
        const SWITCH_IN_CHECK_STATE_MOLD_BREAKER: i32 = 9;
        const SWITCH_IN_CHECK_STATE_PRESSURE: i32 = 10;
        const SWITCH_IN_CHECK_STATE_FORM_CHANGE: i32 = 11;
        const SWITCH_IN_CHECK_STATE_AMULET_COIN: i32 = 12;
        const SWITCH_IN_CHECK_STATE_FORBIDDEN_STATUS: i32 = 13;
        const SWITCH_IN_CHECK_STATE_HELD_ITEM_STATUS: i32 = 14;
        const SWITCH_IN_CHECK_STATE_DONE: i32 = 15;
        // enum SwitchInCheckResult
        const SWITCH_IN_CHECK_RESULT_CONTINUE: i32 = 0;
        const SWITCH_IN_CHECK_RESULT_BREAK: i32 = 1;
        const SWITCH_IN_CHECK_RESULT_DONE: i32 = 2;
        const C: &str = "BattleSystem_TriggerEffectOnSwitch";

        let mut i: i32;
        let mut battler: i32;
        let max_battlers = self.battle_system_get_max_battlers();
        let mut subscript: i32 = 0;
        let mut result = SWITCH_IN_CHECK_RESULT_CONTINUE;

        loop {
            match self.ctx.switch_in_check_state {
                SWITCH_IN_CHECK_STATE_FIELD_WEATHER => {
                    if self.ctx.field_weather_checked == 0 {
                        // HeartGold/SoulSilver number the overworld weather differently
                        // (TryAbilityOnEntry): 1-3 rain, 4-6 hail, 7 sand, 9-10 fog.
                        let weather = match (self.engine.rom.game.hgss(), self.battle_system_get_field_weather()) {
                            (true, 1..=3) => OVERWORLD_WEATHER_RAINING,
                            (true, 4..=6) => OVERWORLD_WEATHER_SNOWING,
                            (true, 7) => OVERWORLD_WEATHER_SANDSTORM,
                            (true, 9 | 10) => OVERWORLD_WEATHER_FOG,
                            (true, w @ (1001 | 1002)) => w,
                            (true, _) => 0,
                            (false, w) => w,
                        };
                        match weather {
                            OVERWORLD_WEATHER_RAINING | OVERWORLD_WEATHER_HEAVY_RAIN | OVERWORLD_WEATHER_THUNDERSTORM => {
                                subscript = subscript_overworld_rain;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            OVERWORLD_WEATHER_SNOWING | OVERWORLD_WEATHER_HEAVY_SNOW | OVERWORLD_WEATHER_BLIZZARD => {
                                subscript = subscript_overworld_hail;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            OVERWORLD_WEATHER_SANDSTORM => {
                                subscript = subscript_overworld_sand;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            OVERWORLD_WEATHER_FOG | OVERWORLD_WEATHER_DEEP_FOG => {
                                subscript = subscript_overworld_fog;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            OVERWORLD_WEATHER_HARSH_SUN => {
                                subscript = subscript_overworld_sun;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            OVERWORLD_WEATHER_TRICK_ROOM => {
                                subscript = subscript_overworld_trick_room;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            _ => {}
                        }

                        if result == SWITCH_IN_CHECK_RESULT_BREAK {
                            self.ctx.field_weather_checked = 1;
                        }
                    }

                    self.ctx.switch_in_check_state += 1;
                }

                SWITCH_IN_CHECK_STATE_TRACE => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let defender1 = self.battle_system_get_enemy_in_slot(battler, ENEMY_IN_SLOT_RIGHT);
                        let defender2 = self.battle_system_get_enemy_in_slot(battler, ENEMY_IN_SLOT_LEFT);

                        self.ctx.msg_defender = self.choose_trace_target(defender1, defender2);

                        let b = battler as usize;
                        if self.ctx.battle_mons[b].trace_announced() == 0
                            && self.ctx.msg_defender != BATTLER_NONE
                            && self.ctx.battle_mons[b].cur_hp != 0
                            && self.ctx.battle_mons[b].held_item as i32 != ITEM_GRISEOUS_ORB
                            && self.ctx.battle_mons[self.ctx.msg_defender as usize].cur_hp != 0
                            && self.battler_ability(battler) as i32 == ABILITY_TRACE
                        {
                            self.ctx.battle_mons[b].set_trace_announced(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_trace;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_WEATHER_ABILITIES => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].weather_ability_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 {
                            let fc = self.ctx.field_conditions_mask;
                            match self.battler_ability(battler) as i32 {
                                ABILITY_DRIZZLE => {
                                    self.ctx.battle_mons[b].set_weather_ability_announced(1);
                                    if fc & u::FIELD_CONDITION_RAINING_PERM == 0 {
                                        subscript = subscript_drizzle;
                                        result = SWITCH_IN_CHECK_RESULT_BREAK;
                                    }
                                }
                                ABILITY_SAND_STREAM => {
                                    self.ctx.battle_mons[b].set_weather_ability_announced(1);
                                    if fc & u::FIELD_CONDITION_SANDSTORM_PERM == 0 {
                                        subscript = subscript_sand_stream;
                                        result = SWITCH_IN_CHECK_RESULT_BREAK;
                                    }
                                }
                                ABILITY_DROUGHT => {
                                    self.ctx.battle_mons[b].set_weather_ability_announced(1);
                                    if fc & u::FIELD_CONDITION_SUNNY_PERM == 0 {
                                        subscript = subscript_drought;
                                        result = SWITCH_IN_CHECK_RESULT_BREAK;
                                    }
                                }
                                ABILITY_SNOW_WARNING => {
                                    self.ctx.battle_mons[b].set_weather_ability_announced(1);
                                    if fc & u::FIELD_CONDITION_HAILING_PERM == 0 {
                                        subscript = subscript_snow_warning;
                                        result = SWITCH_IN_CHECK_RESULT_BREAK;
                                    }
                                }
                                _ => {}
                            }
                        }

                        if result == SWITCH_IN_CHECK_RESULT_BREAK {
                            self.ctx.msg_battler_temp = battler;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_INTIMIDATE => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].intimidate_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_INTIMIDATE {
                            self.ctx.battle_mons[b].set_intimidate_announced(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_intimidate;
                            result = 1; // TRUE
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_DOWNLOAD => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].download_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_DOWNLOAD {
                            let mut sum_def: i32 = 0;
                            let mut sum_sp_def: i32 = 0;

                            for j in 0..max_battlers {
                                let m = &self.ctx.battle_mons[j as usize];
                                if self.battle_system_get_battler_side(battler) != self.battle_system_get_battler_side(j)
                                    && (m.status_volatile & u::VOLATILE_CONDITION_SUBSTITUTE) == 0
                                    && m.cur_hp != 0
                                {
                                    let fd = S_STAT_STAGE_BOOSTS[m.stat_boosts[BATTLE_STAT_DEFENSE as usize] as usize];
                                    let fs = S_STAT_STAGE_BOOSTS[m.stat_boosts[BATTLE_STAT_SP_DEFENSE as usize] as usize];
                                    sum_def = sum_def.wrapping_add(m.defense as i32 * fd.0 as i32 / fd.1 as i32);
                                    sum_sp_def = sum_sp_def.wrapping_add(m.sp_defense as i32 * fs.0 as i32 / fs.1 as i32);
                                }
                            }

                            self.ctx.battle_mons[b].set_download_announced(1);

                            if sum_def.wrapping_add(sum_sp_def) != 0 {
                                if sum_def >= sum_sp_def {
                                    self.ctx.side_effect_param = MOVE_SUBSCRIPT_PTR_SP_ATTACK_UP_1_STAGE;
                                } else {
                                    self.ctx.side_effect_param = MOVE_SUBSCRIPT_PTR_ATTACK_UP_1_STAGE;
                                }

                                self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                                self.ctx.side_effect_mon = battler;
                                subscript = subscript_update_stat_stage;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                                break;
                            }
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_ANTICIPATION => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].anticipation_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_ANTICIPATION {
                            self.ctx.battle_mons[b].set_anticipation_announced(1);

                            for j in 0..max_battlers {
                                if self.battle_system_get_battler_side(battler) != self.battle_system_get_battler_side(j) && self.ctx.battle_mons[j as usize].cur_hp != 0 {
                                    for k in 0..LEARNED_MOVES_MAX {
                                        let mv = self.ctx.battle_mons[j as usize].moves[k as usize];

                                        if mv != 0 {
                                            let mut effectiveness: u32 = 0;
                                            let damage = self.ctx.damage;
                                            self.ctx.damage = self.battle_system_apply_type_chart(mv as i32, 0, j, battler, damage, &mut effectiveness);

                                            if (effectiveness & u::MOVE_STATUS_INEFFECTIVE) == 0
                                                && !self.move_cannot_trigger_anticipation(mv as i32)
                                                && ((effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE) != 0
                                                    || (self.l1_move_data(mv as i32).effect as i32 == BATTLE_EFFECT_ONE_HIT_KO
                                                        && self.ctx.battle_mons[b].level <= self.ctx.battle_mons[j as usize].level))
                                            {
                                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                                                break;
                                            }
                                        }
                                    }

                                    if result == SWITCH_IN_CHECK_RESULT_BREAK {
                                        break;
                                    }
                                }
                            }

                            if result == SWITCH_IN_CHECK_RESULT_BREAK {
                                self.ctx.msg_battler_temp = battler;
                                subscript = subscript_anticipation;
                            }
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_FOREWARN => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].forewarn_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_FOREWARN {
                            self.ctx.battle_mons[b].set_forewarn_announced(1);
                            let mut max_power: u32 = 0;
                            let mut sum_enemy_hp: i32 = 0;

                            for j in 0..max_battlers {
                                if self.battle_system_get_battler_side(battler) != self.battle_system_get_battler_side(j) && self.ctx.battle_mons[j as usize].cur_hp != 0 {
                                    sum_enemy_hp = sum_enemy_hp.wrapping_add(self.ctx.battle_mons[j as usize].cur_hp);

                                    for k in 0..LEARNED_MOVES_MAX {
                                        let mv = self.ctx.battle_mons[j as usize].moves[k as usize];
                                        let md = self.l1_move_data(mv as i32);
                                        let move_power = md.power as u32;

                                        if move_power == 1 {
                                            match md.effect as i32 {
                                                BATTLE_EFFECT_ONE_HIT_KO => {
                                                    if max_power < 150 || (max_power == 150 && (self.rand_next(C) & 1) != 0) {
                                                        max_power = 150;
                                                        self.ctx.msg_move_temp = mv as i32;
                                                    }
                                                }
                                                BATTLE_EFFECT_COUNTER | BATTLE_EFFECT_MIRROR_COAT | BATTLE_EFFECT_METAL_BURST => {
                                                    if max_power < 120 || (max_power == 120 && (self.rand_next(C) & 1) != 0) {
                                                        max_power = 120;
                                                        self.ctx.msg_move_temp = mv as i32;
                                                    }
                                                }
                                                _ => {
                                                    if max_power < 80 || (max_power == 80 && (self.rand_next(C) & 1) != 0) {
                                                        max_power = 80;
                                                        self.ctx.msg_move_temp = mv as i32;
                                                    }
                                                }
                                            }
                                        } else if max_power < move_power || (max_power == move_power && (self.rand_next(C) & 1) != 0) {
                                            max_power = move_power;
                                            self.ctx.msg_move_temp = mv as i32;
                                        }
                                    }
                                }
                            }

                            if max_power != 0 {
                                self.ctx.msg_battler_temp = battler;
                                subscript = subscript_forewarn;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            } else if sum_enemy_hp != 0 {
                                let j = self.battle_system_random_opponent(battler);
                                let k = self.battler_count_moves(j);
                                if k == 0 {
                                    self.unsupported("Forewarn on an opponent with no moves (division by zero)");
                                }
                                let r = self.rand_next(C) as i32 % k;
                                self.ctx.msg_move_temp = self.ctx.battle_mons[j as usize].moves[r as usize] as i32;
                                self.ctx.msg_battler_temp = battler;
                                subscript = subscript_forewarn;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_FRISK => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].frisk_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_FRISK {
                            self.ctx.battle_mons[b].set_frisk_announced(1);

                            if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
                                let enemies = [
                                    self.battle_system_get_enemy_in_slot(battler, ENEMY_IN_SLOT_RIGHT) as usize,
                                    self.battle_system_get_enemy_in_slot(battler, ENEMY_IN_SLOT_LEFT) as usize,
                                ];
                                let m = &self.ctx.battle_mons;

                                if m[enemies[0]].cur_hp != 0 && m[enemies[0]].held_item != 0 && m[enemies[1]].cur_hp != 0 && m[enemies[1]].held_item != 0 {
                                    let r = (self.rand_next(C) & 1) as usize;
                                    self.ctx.msg_item_temp = self.ctx.battle_mons[enemies[r]].held_item as i32;
                                    result = SWITCH_IN_CHECK_RESULT_BREAK;
                                } else if m[enemies[0]].cur_hp != 0 && m[enemies[0]].held_item != 0 {
                                    self.ctx.msg_item_temp = m[enemies[0]].held_item as i32;
                                    result = SWITCH_IN_CHECK_RESULT_BREAK;
                                } else if m[enemies[1]].cur_hp != 0 && m[enemies[1]].held_item != 0 {
                                    self.ctx.msg_item_temp = m[enemies[1]].held_item as i32;
                                    result = SWITCH_IN_CHECK_RESULT_BREAK;
                                }
                            } else if self.ctx.battle_mons[b ^ 1].cur_hp != 0 && self.ctx.battle_mons[b ^ 1].held_item != 0 {
                                self.ctx.msg_item_temp = self.ctx.battle_mons[b ^ 1].held_item as i32;
                                result = SWITCH_IN_CHECK_RESULT_BREAK;
                            }
                        }

                        if result == SWITCH_IN_CHECK_RESULT_BREAK {
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_frisk;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_SLOW_START => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].slow_start_announced() == 0
                            && self.ctx.battle_mons[b].cur_hp != 0
                            && self.battler_ability(battler) as i32 == ABILITY_SLOW_START
                            && self.ctx.total_turns <= self.ctx.battle_mons[b].move_effects_data.slow_start_turn_number
                        {
                            self.ctx.battle_mons[b].set_slow_start_announced(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_slow_start;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }

                        if self.ctx.battle_mons[b].slow_start_finished() == 0
                            && self.ctx.battle_mons[b].cur_hp != 0
                            && self.battler_ability(battler) as i32 == ABILITY_SLOW_START
                            && self.ctx.total_turns.wrapping_sub(self.ctx.battle_mons[b].move_effects_data.slow_start_turn_number) == 5
                        {
                            self.ctx.battle_mons[b].set_slow_start_finished(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_slow_start_end;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_MOLD_BREAKER => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].mold_breaker_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_MOLD_BREAKER {
                            self.ctx.battle_mons[b].set_mold_breaker_announced(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_mold_breaker;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_PRESSURE => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        let b = battler as usize;

                        if self.ctx.battle_mons[b].pressure_announced() == 0 && self.ctx.battle_mons[b].cur_hp != 0 && self.battler_ability(battler) as i32 == ABILITY_PRESSURE {
                            self.ctx.battle_mons[b].set_pressure_announced(1);
                            self.ctx.msg_battler_temp = battler;
                            subscript = subscript_pressure;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_FORM_CHANGE => {
                    if self.battle_system_trigger_form_change(&mut subscript) {
                        result = SWITCH_IN_CHECK_RESULT_BREAK;
                    } else {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_AMULET_COIN => {
                    for i in 0..max_battlers {
                        let battler = self.ctx.mon_speed_order[i as usize] as usize;
                        if self.battle_system_get_item_data(self.ctx.battle_mons[battler].held_item, ITEM_PARAM_HOLD_EFFECT) == HOLD_EFFECT_MONEY_UP {
                            self.ctx.prize_money_mul = 2;
                        }
                    }

                    self.ctx.switch_in_check_state += 1;
                }

                SWITCH_IN_CHECK_STATE_FORBIDDEN_STATUS => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        if self.battle_system_recover_status_by_ability(battler, 1) {
                            subscript = subscript_ability_forbids_status;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_HELD_ITEM_STATUS => {
                    i = 0;
                    while i < max_battlers {
                        battler = self.ctx.mon_speed_order[i as usize] as i32;
                        if self.battle_system_trigger_held_item_on_status(battler, &mut subscript) {
                            self.ctx.msg_battler_temp = battler;
                            result = SWITCH_IN_CHECK_RESULT_BREAK;
                            break;
                        }
                        i += 1;
                    }

                    if i == max_battlers {
                        self.ctx.switch_in_check_state += 1;
                    }
                }

                SWITCH_IN_CHECK_STATE_DONE => {
                    self.ctx.switch_in_check_state = 0;
                    result = SWITCH_IN_CHECK_RESULT_DONE;
                }

                // An unknown state: the C's do-while spins on it forever.
                s => self.unsupported(format!("BattleSystem_TriggerEffectOnSwitch state {s}")),
            }

            if result != SWITCH_IN_CHECK_RESULT_CONTINUE {
                break;
            }
        }

        subscript
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_items() {
        assert!(item_is_mail(ITEM_GRASS_MAIL as u16));
        assert!(item_is_mail(ITEM_BRICK_MAIL as u16));
        assert!(!item_is_mail((ITEM_BRICK_MAIL + 1) as u16));
        assert!(!item_is_mail(ITEM_NONE as u16));
    }

    #[test]
    fn slot_for_move() {
        let mut m = BattleMon::default();
        m.moves = [1, 2, 3, 0];
        assert_eq!(Battle::battler_slot_for_move(&m, 3), 2);
        assert_eq!(Battle::battler_slot_for_move(&m, 9), 4);
    }
}
