//! Port of `src/battle/battle_script.c` (Platinum), lines 4051-8100. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

/// Constants the generated `consts.rs` lacks (C headers named on each).
mod c2 {
    /// `include/battle/battle_lib.h`, enum CountAbilityMode.
    pub const COUNT_ALIVE_BATTLERS: i32 = 8;
    /// `include/battle/battle_system.h`.
    pub const ENEMY_IN_SLOT_RIGHT: i32 = 0;
    pub const ENEMY_IN_SLOT_LEFT: i32 = 2;
    /// `include/battle/btlcmd.h`.
    pub const CHECK_HAVE: i32 = 0;
    pub const MSGCOND_SLEEP: i32 = 0;
    pub const MSGCOND_POISON: i32 = 1;
    pub const MSGCOND_BURN: i32 = 2;
    pub const MSGCOND_PARALYSIS: i32 = 3;
    pub const MSGCOND_FREEZE: i32 = 4;
    pub const WEATHER_EFFECT_HYDRATION: i32 = 1;
    pub const WEATHER_EFFECT_SOLAR_POWER: i32 = 2;
    /// `include/constants/moves.h`.
    pub const NUM_VALID_MOVES: i32 = super::MAX_MOVES - 1;
    /// `include/constants/battle/terrain.h`.
    pub const TERRAIN_SPECIAL: i32 = super::TERRAIN_AARON;
    /// `src/trainer_info.c`.
    pub const MONEY_MAX: u32 = 999_999;
    /// `include/data/pickup.h`.
    pub const COMMON_PICKUP_ENTRIES: i32 = 9;
}

/// `BattleStrings_Text_*` ids used in this part (the index in Platinum's
/// `res/text/battle_strings.json`; HeartGold/SoulSilver's bank may number them differently).
mod msg {
    pub const MOVE_RAISED_YOUR_TEAMS_SPECIAL_DEFENSE: u16 = 190;
    pub const MOVE_RAISED_YOUR_TEAMS_SPECIAL_DEFENSE_SLIGHTLY: u16 = 192;
    pub const MOVE_RAISED_YOUR_TEAMS_DEFENSE: u16 = 194;
    pub const MOVE_RAISED_YOUR_TEAMS_DEFENSE_SLIGHTLY: u16 = 196;
    pub const YOUR_TEAM_BECAME_CLOAKED_IN_A_MYSTICAL_VEIL: u16 = 198;
    pub const POKEMON_PROTECTED_ITSELF2_ALLY: u16 = 282;
    pub const POKEMON_BRACED_ITSELF_ALLY: u16 = 442;
    pub const POKEMONS_BEAT_UP_ATTACK_ALLY: u16 = 481;
    pub const POKEMON_KNOCKED_OFF_POKEMONS_ITEM_ALLY_ALLY: u16 = 552;
    pub const POKEMONS_ABILITY_MADE_MOVE_INEFFECTIVE_ALLY: u16 = 714;
}

/// `sHPPixelsToFlailPower`.
const S_HP_PIXELS_TO_FLAIL_POWER: [[u8; 2]; 6] = [[1, 200], [5, 150], [12, 100], [21, 80], [42, 40], [64, 20]];

/// `sProtectSuccessRate`.
const S_PROTECT_SUCCESS_RATE: [u16; 4] = [0xFFFF, 0x7FFF, 0x3FFF, 0x1FFF];

/// `sWeightToPower` (`data/battle/weight_to_power.h`).
const S_WEIGHT_TO_POWER: [[u16; 2]; 6] = [[100, 20], [250, 40], [500, 60], [1000, 80], [2000, 100], [0xFFFF, 0xFFFF]];

/// `sCurrentPPScaledPower`.
const S_CURRENT_PP_SCALED_POWER: [u8; 5] = [200, 80, 60, 50, 40];

/// `sCommonPickupItems` (`data/pickup.h`).
const S_COMMON_PICKUP_ITEMS: [u16; 18] = [
    ITEM_POTION as u16,
    ITEM_ANTIDOTE as u16,
    ITEM_SUPER_POTION as u16,
    ITEM_GREAT_BALL as u16,
    ITEM_REPEL as u16,
    ITEM_ESCAPE_ROPE as u16,
    ITEM_FULL_HEAL as u16,
    ITEM_HYPER_POTION as u16,
    ITEM_ULTRA_BALL as u16,
    ITEM_REVIVE as u16,
    ITEM_RARE_CANDY as u16,
    ITEM_DUSK_STONE as u16,
    ITEM_SHINY_STONE as u16,
    ITEM_DAWN_STONE as u16,
    ITEM_FULL_RESTORE as u16,
    ITEM_MAX_REVIVE as u16,
    ITEM_PP_UP as u16,
    ITEM_MAX_ELIXIR as u16,
];

/// `sRarePickupItems` (`data/pickup.h`).
const S_RARE_PICKUP_ITEMS: [u16; 11] = [
    ITEM_HYPER_POTION as u16,
    ITEM_NUGGET as u16,
    ITEM_KINGS_ROCK as u16,
    ITEM_FULL_RESTORE as u16,
    ITEM_ETHER as u16,
    ITEM_WHITE_HERB as u16,
    ITEM_TM44 as u16,
    ITEM_ELIXIR as u16,
    ITEM_TM01 as u16,
    ITEM_LEFTOVERS as u16,
    ITEM_TM26 as u16,
];

/// `sCommonPickupRate` (`data/pickup.h`).
const S_COMMON_PICKUP_RATE: [u8; 9] = [30, 40, 50, 60, 70, 80, 90, 94, 98];

/// `sHoneyGatherRate` (`data/pickup.h`).
const S_HONEY_GATHER_RATE: [u8; 10] = [5, 10, 15, 20, 25, 30, 35, 40, 45, 50];

/// `sTerrainCamouflageType` (`data/terrain/to_type.h`), indexed by terrain up to TERRAIN_SPECIAL.
const S_TERRAIN_CAMOUFLAGE_TYPE: [u8; 13] = [
    TYPE_GROUND as u8,
    TYPE_GROUND as u8,
    TYPE_GRASS as u8,
    TYPE_GRASS as u8,
    TYPE_ROCK as u8,
    TYPE_ROCK as u8,
    TYPE_ICE as u8,
    TYPE_WATER as u8,
    TYPE_ICE as u8,
    TYPE_NORMAL as u8,
    TYPE_GROUND as u8,
    TYPE_FLYING as u8,
    TYPE_NORMAL as u8,
];

/// `sTerrainMove` (`data/terrain/to_move.h`).
const S_TERRAIN_MOVE: [u16; 13] = [
    MOVE_EARTHQUAKE as u16,
    MOVE_EARTHQUAKE as u16,
    MOVE_SEED_BOMB as u16,
    MOVE_SEED_BOMB as u16,
    MOVE_ROCK_SLIDE as u16,
    MOVE_ROCK_SLIDE as u16,
    MOVE_BLIZZARD as u16,
    MOVE_HYDRO_PUMP as u16,
    MOVE_ICE_BEAM as u16,
    MOVE_TRI_ATTACK as u16,
    MOVE_MUD_BOMB as u16,
    MOVE_AIR_SLASH as u16,
    MOVE_TRI_ATTACK as u16,
];

/// `sTerrainSideEffect` (`data/terrain/to_secondary_effect.h`).
const S_TERRAIN_SIDE_EFFECT: [u32; 13] = {
    const D: u32 = MOVE_SIDE_EFFECT_TO_DEFENDER as u32;
    [
        D | MOVE_SUBSCRIPT_PTR_ACCURACY_DOWN_1_STAGE as u32,
        D | MOVE_SUBSCRIPT_PTR_ACCURACY_DOWN_1_STAGE as u32,
        D | MOVE_SUBSCRIPT_PTR_SLEEP as u32,
        D | MOVE_SUBSCRIPT_PTR_SLEEP as u32,
        D | MOVE_SUBSCRIPT_PTR_FLINCH as u32,
        D | MOVE_SUBSCRIPT_PTR_FLINCH as u32,
        D | MOVE_SUBSCRIPT_PTR_FREEZE as u32,
        D | MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_1_STAGE as u32,
        D | MOVE_SUBSCRIPT_PTR_FREEZE as u32,
        D | MOVE_SUBSCRIPT_PTR_PARALYZE as u32,
        D | MOVE_SUBSCRIPT_PTR_SPEED_DOWN_1_STAGE as u32,
        D | MOVE_SUBSCRIPT_PTR_EVASION_DOWN_1_STAGE as u32,
        D | MOVE_SUBSCRIPT_PTR_PARALYZE as u32,
    ]
};

/// `FlagIndex` (pokemon.c) exactly: a loop, so a negative index gives 1 (the framework's
/// `flag_index` masks the shift instead).
fn flag_index_c(num: i32) -> u32 {
    let mut flag: u32 = 1;
    let mut i = 0;
    while i < num {
        flag <<= 1;
        i += 1;
        if i >= 32 {
            return 0;
        }
    }
    flag
}

/// `App_PixelCount` (unk_0208C098.c).
fn app_pixel_count(cur: u32, max: u32, max_pixels: u8) -> u8 {
    let mut pixels = (cur.wrapping_mul(max_pixels as u32) / max) as u8;
    if pixels == 0 && cur > 0 {
        pixels = 1;
    }
    pixels
}

const PP_CUR_OFFSET: usize = std::mem::offset_of!(BattleMon, pp_cur);
const MOVES_OFFSET: usize = std::mem::offset_of!(BattleMon, moves);

impl<'e> Battle<'e> {
    // --- Helpers -----------------------------------------------------------------------------

    /// `battleCtx->battleMons[battler].moves[slot]`, reading the struct's bytes as the C does for
    /// an index outside 0-3.
    fn c2_mon_move(&self, battler: i32, slot: i32) -> u16 {
        let mon = &self.ctx.battle_mons[battler as usize];
        let off = MOVES_OFFSET as i64 + 2 * slot as i64;
        if !(0..0xBF).contains(&off) {
            self.unsupported(format!("BattleMon.moves[{slot}]"));
        }
        let b = mon.as_bytes();
        u16::from_le_bytes([b[off as usize], b[off as usize + 1]])
    }

    /// `battleCtx->battleMons[battler].ppCur[slot]`, reading past the array (into `ppUps`) as
    /// the C does.
    fn c2_mon_pp(&self, battler: i32, slot: i32) -> u8 {
        let mon = &self.ctx.battle_mons[battler as usize];
        let off = PP_CUR_OFFSET as i64 + slot as i64;
        if !(0..0xC0).contains(&off) {
            self.unsupported(format!("BattleMon.ppCur[{slot}]"));
        }
        mon.as_bytes()[off as usize]
    }

    /// `battleCtx->battleMons[battler].ppCur[slot] = v`, for slot -1 (the top byte of the
    /// announced flags) to 7 (`ppUps`).
    fn c2_set_mon_pp(&mut self, battler: i32, slot: i32, v: u8) {
        let mon = &mut self.ctx.battle_mons[battler as usize];
        match slot {
            -1 => mon.announced_bits = (mon.announced_bits & 0x00FF_FFFF) | ((v as u32) << 24),
            0..=3 => mon.pp_cur[slot as usize] = v,
            4..=7 => mon.pp_ups[slot as usize - 4] = v,
            _ => self.unsupported(format!("BattleMon.ppCur[{slot}] write")),
        }
    }

    /// `battleCtx->battleMons[battler].moves[slot] = v`, for slot -1 (`spDefense`) to 3.
    fn c2_set_mon_move(&mut self, battler: i32, slot: i32, v: u16) {
        let mon = &mut self.ctx.battle_mons[battler as usize];
        match slot {
            -1 => mon.sp_defense = v,
            0..=3 => mon.moves[slot as usize] = v,
            _ => self.unsupported(format!("BattleMon.moves[{slot}] write")),
        }
    }

    /// `NO_CLOUD_NINE`.
    fn c2_no_cloud_nine(&mut self) -> bool {
        self.battle_system_count_ability(c2::COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) == 0
            && self.battle_system_count_ability(c2::COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) == 0
    }

    /// `MON_IS_NOT_TYPE(mon, type)`.
    fn c2_mon_is_not_type(&mut self, battler: i32, type_: i32) -> bool {
        self.battle_mon_get(battler, BATTLEMON_TYPE_1) != type_ && self.battle_mon_get(battler, BATTLEMON_TYPE_2) != type_
    }

    /// `MON_HAS_TYPE(mon, type)`.
    fn c2_mon_has_type(&mut self, battler: i32, type_: i32) -> bool {
        self.battle_mon_get(battler, BATTLEMON_TYPE_1) == type_ || self.battle_mon_get(battler, BATTLEMON_TYPE_2) == type_
    }

    /// `BattleController_EmitUpdatePartyMon` plus what the client does with it
    /// (`BtlIOCmd_UpdatePartyMon`): the battle mon's moves, PP, item, HP and status go back to the
    /// party Pokémon.
    pub(crate) fn cmds2_emit_update_party_mon(&mut self, battler: i32) {
        let b = battler as usize;
        let party_slot = (self.ctx.selected_party_slot[b] & 0xF) as i32;
        let mon = self.ctx.battle_mons[b];
        let mimicked_move_slot = mon.move_effects_data.mimicked_move_slot() & 0xF;
        let cur_hp = mon.cur_hp as i16;
        let held_item = mon.held_item;
        let side = self.battle_system_get_battler_side(battler) as usize;
        let knocked_off_items_mask = self.ctx.side_conditions[side].knocked_off_items_mask();
        let form_num = mon.form_num() as u16;
        let ability = mon.ability as i32;
        let status = if cur_hp != 0 { mon.status & !u::MON_CONDITION_TOXIC_COUNTER } else { 0 };
        let status_volatile = mon.status_volatile;
        let mut update_form = false;
        let mut update_stats = false;
        if self.ctx.battle_status_mask2 & u::SYSCTL_FORM_CHANGE != 0 {
            update_form = true;
            self.ctx.battle_status_mask2 &= !u::SYSCTL_FORM_CHANGE;
        }
        if self.ctx.battle_status_mask2 & u::SYSCTL_RECALC_MON_STATS != 0 {
            update_stats = true;
            update_form = true;
            self.ctx.battle_status_mask2 &= !u::SYSCTL_RECALC_MON_STATS;
        }

        // BtlIOCmd_UpdatePartyMon
        if status_volatile & u::VOLATILE_CONDITION_TRANSFORM == 0 {
            for i in 0..LEARNED_MOVES_MAX {
                if mimicked_move_slot & flag_index_c(i) == 0 {
                    self.party_mon_set(battler, party_slot, MON_DATA_MOVE1 + i, mon.moves[i as usize] as u32);
                    self.party_mon_set(battler, party_slot, MON_DATA_MOVE1_PP + i, mon.pp_cur[i as usize] as u32);
                }
            }
        }
        if knocked_off_items_mask & flag_index_c(party_slot) == 0 {
            self.party_mon_set(battler, party_slot, MON_DATA_HELD_ITEM, held_item as u32);
        }
        self.party_mon_set(battler, party_slot, MON_DATA_HP, cur_hp as u16 as u32);
        self.party_mon_set(battler, party_slot, MON_DATA_STATUS, status);
        if update_form {
            self.party_mon_set(battler, party_slot, MON_DATA_FORM, form_num as u8 as u32);
        }
        if update_stats {
            self.party_mon_set(battler, party_slot, MON_DATA_ABILITY, ability as u32);
            self.unsupported("UpdatePartyMon with Pokemon_CalcLevelAndStats");
        }
    }

    /// `BattleController_EmitRefreshPartyStatus` plus what the client does with it
    /// (`BtlIOCmd_RefreshPartyStatus`).
    pub(crate) fn cmds2_emit_refresh_party_status(&mut self, battler: i32, move_: i32) {
        let msg_ability = self.ctx.battle_mons[battler as usize].ability as i32;
        let party_count = self.battle_system_get_party_count(battler);
        for i in 0..party_count {
            let ability = if msg_ability == ABILITY_MOLD_BREAKER { ABILITY_NONE } else { self.party_mon_get(battler, i, MON_DATA_ABILITY) as i32 };
            if move_ != MOVE_HEAL_BELL || (move_ == MOVE_HEAL_BELL && ability != ABILITY_SOUNDPROOF) {
                self.party_mon_set(battler, i, MON_DATA_STATUS, 0);
            }
        }
    }

    /// `TrainerInfo_GiveMoney(BattleSystem_GetTrainerInfo(battleSys, battler), money)`.
    fn c2_give_money(&mut self, battler: i32, money: u32) {
        let t = self.bs.battle_type;
        let b = battler as usize & 3;
        let i = if t & u::BATTLE_TYPE_2vs2 != 0 || (t & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_TYPE_SOLO_ENEMY != 0) {
            b
        } else if t & u::BATTLE_TYPE_DOUBLES != 0 {
            b & 1
        } else {
            b
        };
        let info = &mut self.bs.trainer_info[i];
        if money > c2::MONEY_MAX {
            info.money = c2::MONEY_MAX;
        } else {
            info.money = info.money.wrapping_add(money);
        }
        if info.money > c2::MONEY_MAX {
            info.money = c2::MONEY_MAX;
        }
    }

    /// The comparison of `BtlCmd_CompareMonDataToVar` (unsigned, as the C's u32s).
    fn c2_compare(op: i32, lhs: u32, rhs: u32) -> bool {
        match op {
            OPCODE_EQU => lhs == rhs,
            OPCODE_NEQ => lhs != rhs,
            OPCODE_GT => lhs > rhs,
            OPCODE_LTE => lhs <= rhs,
            OPCODE_FLAG_SET => lhs & rhs != 0,
            OPCODE_FLAG_NOT => lhs & rhs == 0,
            OPCODE_AND => lhs & rhs == rhs,
            _ => true,
        }
    }

    // --- Commands ----------------------------------------------------------------------------

    /// `BtlCmd_CompareMonDataToVar` (battle_script.c:4116).
    pub(crate) fn btl_cmd_compare_mon_data_to_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let battler = self.battle_script_read();
        let param_id = self.battle_script_read();
        let rhs_var = self.battle_script_read();
        let mut jump = self.battle_script_read();

        let b = self.battle_script_battler(battler);
        let lhs = self.battle_mon_get(b, param_id) as u32;
        let rhs = self.script_var(rhs_var) as u32;

        if !Self::c2_compare(op, lhs, rhs) {
            jump = 0;
        }
        if jump != 0 {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_AddPayDayMoney` (battle_script.c:4190).
    pub(crate) fn btl_cmd_add_pay_day_money(&mut self) -> bool {
        self.battle_script_iter(1);
        self.ctx.msg_temp = self.ctx.pay_day_count.wrapping_mul(self.ctx.prize_money_mul as u32) as i32;
        if self.ctx.msg_temp > PAYDAY_MAX {
            self.ctx.msg_temp = PAYDAY_MAX;
        }
        let money = self.ctx.msg_temp as u32;
        self.c2_give_money(BATTLER_US, money);
        false
    }

    /// `BtlCmd_TryLightScreen` (battle_script.c:4214).
    pub(crate) fn btl_cmd_try_light_screen(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let side = self.battle_system_get_battler_side(attacker) as usize;

        if self.ctx.side_conditions_mask[side] & u::SIDE_CONDITION_LIGHT_SCREEN != 0 {
            self.battle_script_iter(jump);
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
        } else {
            self.ctx.side_conditions_mask[side] |= u::SIDE_CONDITION_LIGHT_SCREEN;
            self.ctx.side_conditions[side].set_light_screen_turns(NUM_SCREEN_TURNS as u32);
            self.ctx.side_conditions[side].set_light_screen_user(attacker as u32);
            if self.battler_held_item_effect(attacker) == HOLD_EFFECT_EXTEND_SCREENS {
                let p = self.battler_held_item_power(attacker, 0);
                let t = self.ctx.side_conditions[side].light_screen_turns();
                self.ctx.side_conditions[side].set_light_screen_turns(t.wrapping_add(p as u32));
            }
            self.ctx.msg_buffer.tags = TAG_MOVE_SIDE as u8;
            self.ctx.msg_buffer.params[0] = self.ctx.move_cur as i32;
            self.ctx.msg_buffer.params[1] = attacker;
            if self.battle_system_count_alive_battlers(true, attacker) == 2 {
                self.ctx.msg_buffer.id = msg::MOVE_RAISED_YOUR_TEAMS_SPECIAL_DEFENSE_SLIGHTLY;
            } else {
                self.ctx.msg_buffer.id = msg::MOVE_RAISED_YOUR_TEAMS_SPECIAL_DEFENSE;
            }
        }
        false
    }

    /// `BtlCmd_TryReflect` (battle_script.c:4257).
    pub(crate) fn btl_cmd_try_reflect(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let side = self.battle_system_get_battler_side(attacker) as usize;

        if self.ctx.side_conditions_mask[side] & u::SIDE_CONDITION_REFLECT != 0 {
            self.battle_script_iter(jump);
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
        } else {
            self.ctx.side_conditions_mask[side] |= u::SIDE_CONDITION_REFLECT;
            self.ctx.side_conditions[side].set_reflect_turns(NUM_SCREEN_TURNS as u32);
            self.ctx.side_conditions[side].set_reflect_user(attacker as u32);
            if self.battler_held_item_effect(attacker) == HOLD_EFFECT_EXTEND_SCREENS {
                let p = self.battler_held_item_power(attacker, 0);
                let t = self.ctx.side_conditions[side].reflect_turns();
                self.ctx.side_conditions[side].set_reflect_turns(t.wrapping_add(p as u32));
            }
            self.ctx.msg_buffer.tags = TAG_MOVE_SIDE as u8;
            self.ctx.msg_buffer.params[0] = self.ctx.move_cur as i32;
            self.ctx.msg_buffer.params[1] = attacker;
            if self.battle_system_count_alive_battlers(true, attacker) == 2 {
                self.ctx.msg_buffer.id = msg::MOVE_RAISED_YOUR_TEAMS_DEFENSE_SLIGHTLY;
            } else {
                self.ctx.msg_buffer.id = msg::MOVE_RAISED_YOUR_TEAMS_DEFENSE;
            }
        }
        false
    }

    /// `BtlCmd_TryMist` (battle_script.c:4300).
    pub(crate) fn btl_cmd_try_mist(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let side = self.battle_system_get_battler_side(attacker) as usize;

        if self.ctx.side_conditions_mask[side] & u::SIDE_CONDITION_MIST != 0 {
            self.battle_script_iter(jump);
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
        } else {
            self.ctx.side_conditions_mask[side] |= u::SIDE_CONDITION_MIST;
            self.ctx.side_conditions[side].set_mist_turns(NUM_SCREEN_TURNS as u32);
            self.ctx.side_conditions[side].set_mist_user(attacker as u32);
        }
        false
    }

    /// `BtlCmd_TryOHKOMove` (battle_script.c:4334).
    pub(crate) fn btl_cmd_try_ohko_move(&mut self) -> bool {
        let mut hit: u16;
        self.battle_script_iter(1);
        self.ctx.battle_status_mask |= u::SYSCTL_NONSTANDARD_ACC_CHECK;
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let (a, d) = (attacker as usize, defender as usize);

        if self.battler_ignorable_ability(attacker, defender, ABILITY_STURDY) {
            self.ctx.move_status_flags |= u::MOVE_STATUS_STURDY;
        } else {
            let acc = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].accuracy as i32;
            let atk_level = self.ctx.battle_mons[a].level as i32;
            let def_level = self.ctx.battle_mons[d].level as i32;
            if self.ctx.battle_mons[d].move_effects_mask & u::MOVE_EFFECT_LOCK_ON == 0
                && self.battler_ability(attacker) as i32 != ABILITY_NO_GUARD
                && self.battler_ability(defender) as i32 != ABILITY_NO_GUARD
            {
                hit = (acc + (atk_level - def_level)) as u16;
                let r = (self.rand_next("BtlCmd_TryOHKOMove") % 100) as i32;
                hit = if r < hit as i32 && atk_level >= def_level { 1 } else { 0 };
            } else {
                let lock_on = self.ctx.battle_mons[d].move_effects_data.lock_on_target() as i32 == attacker
                    && self.ctx.battle_mons[d].move_effects_mask & u::MOVE_EFFECT_LOCK_ON != 0;
                if (lock_on || self.battler_ability(attacker) as i32 == ABILITY_NO_GUARD || self.battler_ability(defender) as i32 == ABILITY_NO_GUARD)
                    && atk_level >= def_level
                {
                    hit = 1;
                } else {
                    hit = (acc + (atk_level - def_level)) as u16;
                    let r = (self.rand_next("BtlCmd_TryOHKOMove") % 100) as i32;
                    hit = if r < hit as i32 && atk_level >= def_level { 1 } else { 0 };
                }
                self.ctx.move_status_flags |= u::MOVE_STATUS_BYPASSED_ACCURACY;
            }

            if hit != 0 {
                self.ctx.damage = self.ctx.battle_mons[d].cur_hp.wrapping_neg();
                self.ctx.move_status_flags |= u::MOVE_STATUS_ONE_HIT_KO;
            } else if atk_level >= def_level {
                self.ctx.move_status_flags |= u::MOVE_STATUS_MISSED;
            } else {
                self.ctx.move_status_flags |= u::MOVE_STATUS_ONE_HIT_KO_FAILED;
            }
        }
        false
    }

    /// `BtlCmd_DivideVarByValue` (battle_script.c:4406).
    pub(crate) fn btl_cmd_divide_var_by_value(&mut self) -> bool {
        self.battle_script_iter(1);
        let src_var = self.battle_script_read();
        let div_by = self.battle_script_read();
        let v = self.script_var(src_var);
        let r = self.battle_system_divide(v, div_by);
        self.set_script_var(src_var, r);
        false
    }

    /// `BtlCmd_DivideVarByVar` (battle_script.c:4434).
    pub(crate) fn btl_cmd_divide_var_by_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let src_var = self.battle_script_read();
        let div_var = self.battle_script_read();
        let src = self.script_var(src_var);
        let div = self.script_var(div_var);
        let signed_floor = if src < 0 { -1 } else { 1 };
        if div == 0 {
            self.unsupported("BtlCmd_DivideVarByVar by zero");
        }
        let mut r = src.wrapping_div(div);
        if r == 0 {
            r = signed_floor;
        }
        self.set_script_var(src_var, r);
        false
    }

    /// `BtlCmd_TryMimic` (battle_script.c:4476).
    pub(crate) fn btl_cmd_try_mimic(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;
        let d = self.ctx.defender as usize;
        let defender_last_move = self.ctx.move_prev_by_battler[d];

        if !self.move_can_be_mimicked(defender_last_move)
            || self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_TRANSFORM != 0
            || self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_SUBSTITUTE != 0
            || defender_last_move == MOVE_NONE as u16
        {
            self.battle_script_iter(jump_on_fail);
        } else {
            let mut i = 0;
            let mut j: i32 = -1;
            while i < LEARNED_MOVES_MAX {
                if self.ctx.battle_mons[a].moves[i as usize] == defender_last_move {
                    break;
                }
                if self.ctx.battle_mons[a].moves[i as usize] == MOVE_MIMIC as u16 && j == -1 {
                    j = i;
                }
                i += 1;
            }

            if i == LEARNED_MOVES_MAX {
                self.ctx.msg_move_temp = defender_last_move as i32;
                // j is -1 when the attacker does not know Mimic (it was called by another move):
                // the C writes before the arrays (spDefense, the announced flags' top byte).
                self.c2_set_mon_move(a as i32, j, self.ctx.msg_move_temp as u16);
                let pp = self.ctx.ai_context.move_table[self.ctx.msg_move_temp as u16 as usize].pp;
                let v = if pp < 5 { pp } else { 5 };
                self.c2_set_mon_pp(a as i32, j, v);
                let m = self.ctx.battle_mons[a].move_effects_data.mimicked_move_slot();
                self.ctx.battle_mons[a].move_effects_data.set_mimicked_move_slot(m | flag_index_c(j));
                if self.ctx.msg_move_temp == MOVE_LAST_RESORT {
                    self.ctx.battle_mons[a].move_effects_data.set_last_resort_count(0);
                }
            } else {
                self.battle_script_iter(jump_on_fail);
            }
        }
        false
    }

    /// `BtlCmd_Metronome` (battle_script.c:4535).
    pub(crate) fn btl_cmd_metronome(&mut self) -> bool {
        self.battle_script_iter(1);
        let a = self.ctx.attacker as usize;
        loop {
            let mv = ((self.rand_next("BtlCmd_Metronome") as i32 % c2::NUM_VALID_MOVES) + 1) as u16;
            if self.ctx.battle_mons[a].moves.iter().any(|&m| m == mv) {
                continue;
            }
            if !self.move_can_be_metronomed(a as i32, mv) {
                continue;
            }
            self.ctx.msg_move_temp = mv as i32;
            break;
        }
        false
    }

    /// `BtlCmd_TryDisable` (battle_script.c:4581).
    pub(crate) fn btl_cmd_try_disable(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let d = self.ctx.defender as usize;
        let last = self.ctx.move_prev_by_battler[d];
        let move_slot = Self::battler_slot_for_move(&self.ctx.battle_mons[d], last);

        if self.ctx.battle_mons[d].move_effects_data.disabled_move == MOVE_NONE as u16
            && move_slot != LEARNED_MOVES_MAX
            && self.c2_mon_pp(d as i32, move_slot) != 0
            && last != 0
        {
            self.ctx.msg_move_temp = last as i32;
            self.ctx.battle_mons[d].move_effects_data.disabled_move = self.ctx.msg_move_temp as u16;
            let t = self.rand_next("BtlCmd_TryDisable") % 4 + 3;
            self.ctx.battle_mons[d].move_effects_data.set_disabled_turns(t as u32);
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// The shared body of Counter and Mirror Coat.
    fn c2_counter(&mut self, special: bool) {
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let tf = self.ctx.turn_flags[a];
        let last_attacker = if special { tf.special_damage_last_attacker } else { tf.physical_damage_last_attacker };
        let attacking_side = self.battle_system_get_battler_side(attacker);
        let defending_side = self.battle_system_get_battler_side(last_attacker);
        let taken = if special { tf.special_damage_taken_from[last_attacker as usize] } else { tf.physical_damage_taken_from[last_attacker as usize] };

        if taken != 0 && attacking_side != defending_side && self.ctx.battle_mons[last_attacker as usize].cur_hp != 0 {
            self.ctx.damage = taken.wrapping_mul(2);
            let sc = self.ctx.side_conditions[defending_side as usize];
            if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
                self.ctx.defender = sc.follow_me_user() as i32;
            } else {
                self.ctx.defender = last_attacker;
            }
            if self.ctx.battle_mons[self.ctx.defender as usize].cur_hp == 0 {
                self.ctx.defender = self.battle_system_random_opponent(attacker);
                if self.ctx.battle_mons[self.ctx.defender as usize].cur_hp == 0 {
                    self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
                    self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_no_target);
                }
            }
            let defender = self.ctx.defender;
            self.battle_system_dec_pp_for_pressure(attacker, defender);
        } else {
            self.ctx.self_turn_flags[a].set_skip_pressure_check(1);
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
        }
    }

    /// `BtlCmd_Counter` (battle_script.c:4615).
    pub(crate) fn btl_cmd_counter(&mut self) -> bool {
        self.c2_counter(false);
        false
    }

    /// `BtlCmd_MirrorCoat` (battle_script.c:4668).
    pub(crate) fn btl_cmd_mirror_coat(&mut self) -> bool {
        self.c2_counter(true);
        false
    }

    /// `BtlCmd_TryEncore` (battle_script.c:4725).
    pub(crate) fn btl_cmd_try_encore(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let d = self.ctx.defender as usize;
        let last = self.ctx.move_prev_by_battler[d];
        let mut move_slot = Self::battler_slot_for_move(&self.ctx.battle_mons[d], last);
        if !self.move_can_be_encored(last) {
            move_slot = LEARNED_MOVES_MAX;
        }

        if self.ctx.battle_mons[d].move_effects_data.encored_move == MOVE_NONE as u16
            && move_slot != LEARNED_MOVES_MAX
            && self.c2_mon_pp(d as i32, move_slot) != 0
            && last != 0
        {
            self.ctx.msg_move_temp = last as i32;
            self.ctx.battle_mons[d].move_effects_data.encored_move = self.ctx.msg_move_temp as u16;
            self.ctx.battle_mons[d].move_effects_data.encored_move_slot = move_slot as u16;
            let t = self.rand_next("BtlCmd_TryEncore") % 5 + 3;
            self.ctx.battle_mons[d].move_effects_data.set_encored_turns(t as u32);
        } else {
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryConversion2` (battle_script.c:4765).
    pub(crate) fn btl_cmd_try_conversion2(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        if self.battler_ability(attacker) as i32 == ABILITY_MULTITYPE {
            self.battle_script_iter(jump_on_fail);
            return false;
        }

        if self.ctx.conversion2_move[a] != 0 && self.ctx.conversion2_battler[a] as i32 != BATTLER_NONE {
            if self.move_is_multi_turn(self.ctx.conversion2_move[a] as i32)
                && self.ctx.battle_mons[self.ctx.conversion2_battler[a] as usize].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED != 0
            {
                self.battle_script_iter(jump_on_fail);
                return false;
            }

            let (mut atk_type, mut def_type, mut type_multi) = (0u8, 0u8, 0u8);
            let move_type = self.ctx.conversion2_type[a] as i32;
            for _ in 0..1000 {
                self.battle_system_type_matchup(0xFFFF, &mut atk_type, &mut def_type, &mut type_multi);
                if atk_type as i32 == move_type && type_multi as i32 <= TYPE_MULTI_NOT_VERY_EFF && self.c2_mon_is_not_type(attacker, def_type as i32) {
                    self.ctx.battle_mons[a].type1 = def_type;
                    self.ctx.battle_mons[a].type2 = def_type;
                    self.ctx.msg_temp = def_type as i32;
                    return false;
                }
            }

            let mut i = 0;
            while self.battle_system_type_matchup(i, &mut atk_type, &mut def_type, &mut type_multi) {
                if atk_type as i32 == move_type && type_multi as i32 <= TYPE_MULTI_NOT_VERY_EFF && self.c2_mon_is_not_type(attacker, def_type as i32) {
                    self.ctx.battle_mons[a].type1 = def_type;
                    self.ctx.battle_mons[a].type2 = def_type;
                    self.ctx.msg_temp = def_type as i32;
                    return false;
                }
                i += 1;
            }
        }

        self.battle_script_iter(jump_on_fail);
        false
    }

    /// `BtlCmd_TrySketch` (battle_script.c:4839).
    pub(crate) fn btl_cmd_try_sketch(&mut self) -> bool {
        let mut move_slot: i32 = -1;
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;
        let sketched = self.ctx.move_sketched[self.ctx.defender as usize];

        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_TRANSFORM != 0
            || sketched == MOVE_STRUGGLE as u16
            || sketched == MOVE_SKETCH as u16
            || sketched == MOVE_CHATTER as u16
            || sketched == MOVE_NONE as u16
        {
            self.battle_script_iter(jump_on_fail);
        } else {
            let mut i = 0;
            while i < LEARNED_MOVES_MAX {
                let m = self.ctx.battle_mons[a].moves[i as usize];
                if m != MOVE_SKETCH as u16 && m == sketched {
                    break;
                }
                if m == MOVE_SKETCH as u16 && move_slot == -1 {
                    move_slot = i;
                }
                i += 1;
            }

            if i == LEARNED_MOVES_MAX {
                self.c2_set_mon_move(a as i32, move_slot, sketched);
                let pp = self.ctx.ai_context.move_table[sketched as usize].pp;
                self.c2_set_mon_pp(a as i32, move_slot, pp);
                self.cmds2_emit_update_party_mon(a as i32);
                self.ctx.msg_move_temp = sketched as i32;
                if self.ctx.msg_move_temp == MOVE_LAST_RESORT {
                    self.ctx.battle_mons[a].move_effects_data.set_last_resort_count(0);
                }
            } else {
                self.battle_script_iter(jump_on_fail);
            }
        }
        false
    }

    /// `BtlCmd_TrySleepTalk` (battle_script.c:4907).
    pub(crate) fn btl_cmd_try_sleep_talk(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let mut invalid_moves_mask = 0;
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        for i in 0..LEARNED_MOVES_MAX {
            let m = self.ctx.battle_mons[a].moves[i as usize];
            if self.move_is_invoker(m)
                || m == MOVE_FOCUS_PUNCH as u16
                || m == MOVE_UPROAR as u16
                || m == MOVE_CHATTER as u16
                || self.move_is_multi_turn(m as i32)
            {
                invalid_moves_mask |= flag_index_c(i) as i32;
            }
        }

        invalid_moves_mask = self.battle_system_check_invalid_moves(attacker, invalid_moves_mask, !CHECK_INVALID_NO_PP);
        if invalid_moves_mask == STRUGGLING_ALL {
            self.battle_script_iter(jump_on_fail);
        } else {
            let mut i;
            loop {
                i = (self.rand_next("BtlCmd_TrySleepTalk") % LEARNED_MOVES_MAX as u16) as i32;
                if invalid_moves_mask as u32 & flag_index_c(i) == 0 {
                    break;
                }
            }
            self.ctx.msg_move_temp = self.ctx.battle_mons[a].moves[i as usize] as i32;
        }
        false
    }

    /// `BtlCmd_CalcFlailPower` (battle_script.c:4958).
    pub(crate) fn btl_cmd_calc_flail_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let a = self.ctx.attacker as usize;
        let cur_hp_pixels = app_pixel_count(self.ctx.battle_mons[a].cur_hp as u32, self.ctx.battle_mons[a].max_hp, 64) as i32;
        let mut i = 0;
        while i < S_HP_PIXELS_TO_FLAIL_POWER.len() {
            if cur_hp_pixels <= S_HP_PIXELS_TO_FLAIL_POWER[i][0] as i32 {
                break;
            }
            i += 1;
        }
        if i == S_HP_PIXELS_TO_FLAIL_POWER.len() {
            // Only when curHP > maxHP; the C reads past the table.
            self.unsupported("BtlCmd_CalcFlailPower past its table");
        }
        self.ctx.move_power = S_HP_PIXELS_TO_FLAIL_POWER[i][1] as i32;
        false
    }

    /// `BtlCmd_TrySpite` (battle_script.c:4990).
    pub(crate) fn btl_cmd_try_spite(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let defender = self.ctx.defender;
        let d = defender as usize;
        let last = self.ctx.move_prev_by_battler[d];

        if last != 0 {
            let move_slot = Self::battler_slot_for_move(&self.ctx.battle_mons[d], last);
            if move_slot == LEARNED_MOVES_MAX || self.c2_mon_pp(defender, move_slot) == 0 {
                self.battle_script_iter(jump_on_fail);
            } else {
                let mut dec = 4;
                let pp = self.c2_mon_pp(defender, move_slot) as i32;
                if pp < dec {
                    dec = pp;
                }
                self.ctx.msg_move_temp = last as i32;
                self.ctx.msg_temp = dec;
                self.c2_set_mon_pp(defender, move_slot, (pp - dec) as u8);
                self.battle_mon_copy_to_party(defender);
            }
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryPartyStatusRefresh` (battle_script.c:5030).
    pub(crate) fn btl_cmd_try_party_status_refresh(&mut self) -> bool {
        let battle_type = self.battle_system_get_battle_type();
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        self.ctx.calc_temp = 0;
        if self.ctx.move_cur == MOVE_HEAL_BELL as u32 {
            self.ctx.msg_move_temp = self.ctx.move_cur as i32;
            if self.battler_ability(attacker) as i32 != ABILITY_SOUNDPROOF {
                self.ctx.battle_mons[a].status = MON_CONDITION_NONE as u32;
                self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_NIGHTMARE;
            } else {
                self.ctx.calc_temp |= SOUNDPROOF_SLOT_1 | NO_PARTNER_SLOT_1;
            }

            if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
                let partner = self.battle_script_battler(BTLSCR_ATTACKER_PARTNER);
                if self.ctx.battlers_switching_mask as u32 & flag_index_c(partner) == 0 {
                    if !self.battler_ignorable_ability(attacker, partner, ABILITY_SOUNDPROOF) {
                        self.ctx.battle_mons[partner as usize].status = MON_CONDITION_NONE as u32;
                        self.ctx.battle_mons[partner as usize].status_volatile &= !u::VOLATILE_CONDITION_NIGHTMARE;
                    } else {
                        self.ctx.msg_battler_temp = partner;
                        self.ctx.calc_temp |= SOUNDPROOF_SLOT_2 | NO_PARTNER_SLOT_2;
                    }
                }
            } else {
                self.ctx.calc_temp |= NO_PARTNER_SLOT_2;
            }
        } else {
            self.ctx.battle_mons[a].status = MON_CONDITION_NONE as u32;
            self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_NIGHTMARE;

            if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
                let partner = self.battle_script_battler(BTLSCR_ATTACKER_PARTNER);
                if self.ctx.battlers_switching_mask as u32 & flag_index_c(partner) == 0 {
                    self.ctx.battle_mons[partner as usize].status = MON_CONDITION_NONE as u32;
                    self.ctx.battle_mons[partner as usize].status_volatile &= !u::VOLATILE_CONDITION_NIGHTMARE;
                }
            } else {
                self.ctx.calc_temp |= NO_PARTNER_SLOT_2;
            }
        }

        let move_cur = self.ctx.move_cur as i32;
        self.cmds2_emit_refresh_party_status(attacker, move_cur);
        false
    }

    /// `BtlCmd_TryStealItem` (battle_script.c:5093).
    pub(crate) fn btl_cmd_try_steal_item(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let jump_sticky_hold = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let (a, d) = (attacker as usize, defender as usize);

        let battle_type = self.battle_system_get_battle_type();
        let attacking_side = self.battle_system_get_battler_side(attacker) as usize;

        if self.battle_system_get_battler_side(attacker) != 0 && battle_type & u::BATTLE_TYPE_FRONTIER_LINK == 0 {
            self.battle_script_iter(jump_on_fail);
        } else if self.ctx.side_conditions[attacking_side].knocked_off_items_mask() & flag_index_c(self.ctx.selected_party_slot[a] as i32) != 0 {
            self.battle_script_iter(jump_on_fail);
        } else if self.battler_ability(attacker) as i32 == ABILITY_MULTITYPE || self.battler_ability(defender) as i32 == ABILITY_MULTITYPE {
            self.battle_script_iter(jump_on_fail);
        } else if self.ctx.battle_mons[d].held_item == ITEM_GRISEOUS_ORB as u16 {
            self.battle_script_iter(jump_on_fail);
        } else if self.ctx.battle_mons[d].move_effects_data.custap_berry() != 0 || self.ctx.battle_mons[d].move_effects_data.quick_claw() != 0 {
            self.battle_script_iter(jump_on_fail);
        } else if self.ctx.battle_mons[d].held_item != 0 && self.battler_ignorable_ability(attacker, defender, ABILITY_STICKY_HOLD) {
            self.battle_script_iter(jump_sticky_hold);
        } else if self.ctx.battle_mons[a].held_item != 0 || !self.battle_system_can_steal_item(defender) {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryProtection` (battle_script.c:5149).
    pub(crate) fn btl_cmd_try_protection(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        let mp = self.ctx.move_protect[a];
        if mp != MOVE_PROTECT as u16 && mp != MOVE_DETECT as u16 && mp != MOVE_ENDURE as u16 {
            self.ctx.battle_mons[a].move_effects_data.set_protect_success_turns(0);
        }

        let more_battlers_this_turn = self.ctx.waiting_battlers != 1;

        let rate = S_PROTECT_SUCCESS_RATE[self.ctx.battle_mons[a].move_effects_data.protect_success_turns() as usize];
        if rate >= self.rand_next("BtlCmd_TryProtection") && more_battlers_this_turn {
            let effect = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].effect as i32;
            if effect == BATTLE_EFFECT_PROTECT {
                self.ctx.turn_flags[a].set_protecting(1);
                self.ctx.msg_buffer.id = msg::POKEMON_PROTECTED_ITSELF2_ALLY;
            }
            if effect == BATTLE_EFFECT_SURVIVE_WITH_1_HP {
                self.ctx.turn_flags[a].set_enduring(1);
                self.ctx.msg_buffer.id = msg::POKEMON_BRACED_ITSELF_ALLY;
            }
            self.ctx.msg_buffer.tags = TAG_NICKNAME as u8;
            self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(attacker);

            let t = self.ctx.battle_mons[a].move_effects_data.protect_success_turns();
            if (t as usize) < S_PROTECT_SUCCESS_RATE.len() - 1 {
                self.ctx.battle_mons[a].move_effects_data.set_protect_success_turns(t + 1);
            }
        } else {
            self.ctx.battle_mons[a].move_effects_data.set_protect_success_turns(0);
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TrySubstitute` (battle_script.c:5211).
    pub(crate) fn btl_cmd_try_substitute(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;
        let sub_hp = self.battle_system_divide(self.ctx.battle_mons[a].max_hp as i32, 4);

        if self.ctx.battle_mons[a].cur_hp <= sub_hp {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.hp_calc_temp = sub_hp.wrapping_neg();
            self.ctx.battle_mons[a].move_effects_data.substitute_hp = sub_hp;
            self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_BIND;
        }
        false
    }

    /// `Pokemon_GetValue(mon, SPECIES) && !IS_EGG && HP` for a defender's party slot.
    fn c2_whirlwind_eligible(&self, defender: i32, slot: i32) -> bool {
        let mon = &self.battle_system_get_party(defender).mons[slot as usize];
        mon.get_value(self.engine, MON_DATA_SPECIES) != 0 && mon.get_value(self.engine, MON_DATA_IS_EGG) == 0 && mon.get_value(self.engine, MON_DATA_HP) != 0
    }

    /// `BtlCmd_TryWhirlwind` (battle_script.c:5241).
    pub(crate) fn btl_cmd_try_whirlwind(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let battle_type = self.battle_system_get_battle_type();
        let defender = self.ctx.defender;
        let d = defender as usize;

        if battle_type & u::BATTLE_TYPE_TRAINER != 0 {
            let defender_party_count = self.battle_system_get_party_count(defender);
            let mut eligible_mons = 0;
            let (max_active_mons, party_start, party_end, max, selected_slot1, selected_slot2);

            if battle_type & u::BATTLE_TYPE_2vs2 != 0 || (battle_type & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_side(defender) != 0) {
                party_start = 0;
                party_end = defender_party_count;
                max = defender_party_count;
                max_active_mons = 1;
                selected_slot1 = self.ctx.selected_party_slot[d] as i32;
                selected_slot2 = self.ctx.selected_party_slot[d] as i32;
            } else if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
                party_start = 0;
                party_end = defender_party_count;
                max = defender_party_count;
                max_active_mons = 2;
                selected_slot1 = self.ctx.selected_party_slot[d] as i32;
                selected_slot2 = self.ctx.selected_party_slot[self.battle_system_get_partner(defender) as usize] as i32;
            } else {
                party_start = 0;
                party_end = defender_party_count;
                max = defender_party_count;
                max_active_mons = 1;
                selected_slot1 = self.ctx.selected_party_slot[d] as i32;
                selected_slot2 = self.ctx.selected_party_slot[d] as i32;
            }

            for i in party_start..party_end {
                if self.c2_whirlwind_eligible(defender, i) {
                    eligible_mons += 1;
                }
            }

            if eligible_mons <= max_active_mons {
                self.battle_script_iter(jump_on_fail);
            } else if self.battle_system_can_whirlwind() {
                let mut i;
                loop {
                    loop {
                        i = (self.rand_next("BtlCmd_TryWhirlwind") as i32) % max;
                        i += party_start;
                        if !(i == selected_slot1 || i == selected_slot2) {
                            break;
                        }
                    }
                    if self.c2_whirlwind_eligible(defender, i) {
                        break;
                    }
                }
                self.ctx.switched_party_slot[d] = i as u8;
            } else {
                self.battle_script_iter(jump_on_fail);
            }
        } else if !self.battle_system_can_whirlwind() {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_Transform` (battle_script.c:5330).
    pub(crate) fn btl_cmd_transform(&mut self) -> bool {
        self.battle_script_iter(1);
        let a = self.ctx.attacker as usize;
        let d = self.ctx.defender as usize;
        let def = self.ctx.battle_mons[d];
        let total_turns = self.ctx.total_turns;
        let atk = &mut self.ctx.battle_mons[a];

        atk.status_volatile |= u::VOLATILE_CONDITION_TRANSFORM;
        atk.move_effects_data.disabled_move = MOVE_NONE as u16;
        atk.move_effects_data.set_disabled_turns(0);
        atk.move_effects_data.transformed_pid = def.personality;
        atk.move_effects_data.transformed_gender = def.gender() as u16;
        atk.move_effects_data.set_mimicked_move_slot(0);
        atk.move_effects_data.set_last_resort_count(0);

        // The bytes up to and including `ability` (offset 0x27; no padding before it).
        atk.species = def.species;
        atk.attack = def.attack;
        atk.defense = def.defense;
        atk.speed = def.speed;
        atk.sp_attack = def.sp_attack;
        atk.sp_defense = def.sp_defense;
        atk.moves = def.moves;
        atk.iv_bits = def.iv_bits;
        atk.stat_boosts = def.stat_boosts;
        atk.weight = def.weight;
        atk.type1 = def.type1;
        atk.type2 = def.type2;
        atk.form_bits = def.form_bits;
        atk.ability = def.ability;

        atk.set_weather_ability_announced(0);
        atk.set_intimidate_announced(0);
        atk.set_trace_announced(0);
        atk.set_download_announced(0);
        atk.set_anticipation_announced(0);
        atk.set_forewarn_announced(0);
        atk.set_frisk_announced(0);
        atk.set_mold_breaker_announced(0);
        atk.set_pressure_announced(0);
        atk.move_effects_data.set_truant((total_turns & 1) as u32);
        atk.move_effects_data.slow_start_turn_number = total_turns.wrapping_add(1);
        atk.set_slow_start_announced(0);
        atk.set_slow_start_finished(0);

        for i in 0..LEARNED_MOVES_MAX as usize {
            let pp = self.ctx.ai_context.move_table[self.ctx.battle_mons[a].moves[i] as usize].pp;
            self.ctx.battle_mons[a].pp_cur[i] = if pp < 5 { pp } else { 5 };
        }
        false
    }

    /// `BtlCmd_TrySpikes` (battle_script.c:5388).
    pub(crate) fn btl_cmd_try_spikes(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;
        let defending_side = (self.battle_system_get_battler_side(a as i32) ^ 1) as usize;

        if self.ctx.side_conditions[defending_side].spikes_layers() == 3 {
            self.ctx.self_turn_flags[a].set_skip_pressure_check(1);
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.side_conditions_mask[defending_side] |= u::SIDE_CONDITION_SPIKES;
            let l = self.ctx.side_conditions[defending_side].spikes_layers();
            self.ctx.side_conditions[defending_side].set_spikes_layers(l + 1);
        }
        false
    }

    /// `BtlCmd_CheckSpikes` (battle_script.c:5425).
    pub(crate) fn btl_cmd_check_spikes(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_on_fail = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        let side = self.battle_system_get_battler_side(battler) as usize;
        let b = battler as usize;

        let layers = self.ctx.side_conditions[side].spikes_layers() as i32;
        if layers != 0 && self.ctx.battle_mons[b].cur_hp != 0 {
            self.ctx.hp_calc_temp = (5 - layers) * 2;
            let max_hp = self.ctx.battle_mons[b].max_hp.wrapping_neg() as i32;
            let div = self.ctx.hp_calc_temp;
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, div);
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryPerishSong` (battle_script.c:5462).
    pub(crate) fn btl_cmd_try_perish_song(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let max_battlers = self.battle_system_get_max_battlers();
        self.ctx.calc_temp = max_battlers;
        let attacker = self.ctx.attacker;

        let mut ineligible_battlers = 0;
        for i in 0..max_battlers {
            let (mask, hp) = (self.ctx.battle_mons[i as usize].move_effects_mask, self.ctx.battle_mons[i as usize].cur_hp);
            if mask & u::MOVE_EFFECT_PERISH_SONG != 0 || hp == 0 || self.battler_ignorable_ability(attacker, i, ABILITY_SOUNDPROOF) {
                ineligible_battlers += 1;
            } else {
                let m = &mut self.ctx.battle_mons[i as usize];
                m.move_effects_mask |= u::MOVE_EFFECT_PERISH_SONG;
                m.move_effects_data.set_perish_song_turns(3);
            }
        }

        if ineligible_battlers == max_battlers {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_GetMonBySpeedOrder` (battle_script.c:5503).
    pub(crate) fn btl_cmd_get_mon_by_speed_order(&mut self) -> bool {
        self.battle_script_iter(1);
        let dst_var = self.battle_script_read();
        let v = self.ctx.mon_speed_order[self.ctx.battler_speed_temp as usize];
        self.set_script_var(dst_var, v as i32);
        false
    }

    /// `BtlCmd_GoToIfValidMon` (battle_script.c:5526).
    pub(crate) fn btl_cmd_go_to_if_valid_mon(&mut self) -> bool {
        self.battle_script_iter(1);
        let src_var = self.battle_script_read();
        let jump = self.battle_script_read();
        let var = self.script_var(src_var) as u32;
        let max_battlers = self.battle_system_get_max_battlers();
        // u32 < int: an unsigned comparison.
        if var < max_battlers as u32 {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_EndOfTurnWeatherEffect` (battle_script.c:5561).
    pub(crate) fn btl_cmd_end_of_turn_weather_effect(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        let b = battler as usize;

        self.ctx.script_temp = 0;
        self.ctx.hp_calc_temp = 0;

        let type1 = self.battle_mon_get(battler, BATTLEMON_TYPE_1);
        let type2 = self.battle_mon_get(battler, BATTLEMON_TYPE_2);

        if self.c2_no_cloud_nine() {
            let fc = self.ctx.field_conditions_mask;
            if fc & u::FIELD_CONDITION_SANDSTORM != 0
                && type1 != TYPE_ROCK
                && type2 != TYPE_ROCK
                && type1 != TYPE_STEEL
                && type2 != TYPE_STEEL
                && type1 != TYPE_GROUND
                && type2 != TYPE_GROUND
                && self.ctx.battle_mons[b].cur_hp != 0
                && self.battler_ability(battler) as i32 != ABILITY_SAND_VEIL
                && self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_NO_WEATHER_DAMAGE == 0
            {
                self.ctx.msg_move_temp = MOVE_SANDSTORM;
                let v = self.ctx.battle_mons[b].max_hp.wrapping_neg() as i32;
                self.ctx.hp_calc_temp = self.battle_system_divide(v, 16);
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_SUNNY != 0
                && self.ctx.battle_mons[b].cur_hp != 0
                && self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_NO_WEATHER_DAMAGE == 0
            {
                if self.battler_ability(battler) as i32 == ABILITY_DRY_SKIN || self.battler_ability(battler) as i32 == ABILITY_SOLAR_POWER {
                    let v = self.ctx.battle_mons[b].max_hp.wrapping_neg() as i32;
                    self.ctx.hp_calc_temp = self.battle_system_divide(v, 8);
                }
                if self.battler_ability(battler) as i32 == ABILITY_SOLAR_POWER {
                    self.ctx.script_temp = c2::WEATHER_EFFECT_SOLAR_POWER;
                }
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_HAILING != 0
                && self.ctx.battle_mons[b].cur_hp != 0
                && self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_NO_WEATHER_DAMAGE == 0
            {
                if self.battler_ability(battler) as i32 == ABILITY_ICE_BODY {
                    if (self.ctx.battle_mons[b].cur_hp as u32) < self.ctx.battle_mons[b].max_hp {
                        let v = self.ctx.battle_mons[b].max_hp as i32;
                        self.ctx.hp_calc_temp = self.battle_system_divide(v, 16);
                    }
                } else if type1 != TYPE_ICE && type2 != TYPE_ICE && self.battler_ability(battler) as i32 != ABILITY_SNOW_CLOAK {
                    self.ctx.msg_move_temp = MOVE_HAIL;
                    let v = self.ctx.battle_mons[b].max_hp.wrapping_neg() as i32;
                    self.ctx.hp_calc_temp = self.battle_system_divide(v, 16);
                }
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_RAINING != 0 {
                // curHP (int) < maxHP (u32): an unsigned comparison.
                let below_max = |s: &Self| s.ctx.battle_mons[b].cur_hp != 0 && (s.ctx.battle_mons[b].cur_hp as u32) < s.ctx.battle_mons[b].max_hp;
                if below_max(self) && self.battler_ability(battler) as i32 == ABILITY_RAIN_DISH {
                    let v = self.ctx.battle_mons[b].max_hp as i32;
                    self.ctx.hp_calc_temp = self.battle_system_divide(v, 16);
                }
                if below_max(self) && self.battler_ability(battler) as i32 == ABILITY_DRY_SKIN {
                    let v = self.ctx.battle_mons[b].max_hp as i32;
                    self.ctx.hp_calc_temp = self.battle_system_divide(v, 8);
                }
                if self.ctx.battle_mons[b].cur_hp != 0
                    && self.ctx.battle_mons[b].status & u::MON_CONDITION_ANY != 0
                    && self.battler_ability(battler) as i32 == ABILITY_HYDRATION
                {
                    let st = self.ctx.battle_mons[b].status;
                    self.ctx.msg_temp = if st & u::MON_CONDITION_SLEEP != 0 {
                        c2::MSGCOND_SLEEP
                    } else if st & u::MON_CONDITION_ANY_POISON != 0 {
                        c2::MSGCOND_POISON
                    } else if st & u::MON_CONDITION_BURN != 0 {
                        c2::MSGCOND_BURN
                    } else if st & u::MON_CONDITION_PARALYSIS != 0 {
                        c2::MSGCOND_PARALYSIS
                    } else {
                        c2::MSGCOND_FREEZE
                    };
                    self.ctx.script_temp = c2::WEATHER_EFFECT_HYDRATION;
                }
            }
        }
        false
    }

    /// `BtlCmd_CalcRolloutPower` (battle_script.c:5661).
    pub(crate) fn btl_cmd_calc_rollout_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        let rc = self.ctx.battle_mons[a].move_effects_data.rollout_count();
        self.ctx.self_turn_flags[a].set_repeated_move_count(rc);

        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED == 0 {
            self.battler_lock_move_choice(attacker);
            self.ctx.battle_mons[a].move_effects_data.set_rollout_count(5);
        }

        let rc = self.ctx.battle_mons[a].move_effects_data.rollout_count().wrapping_sub(1) & 7;
        self.ctx.battle_mons[a].move_effects_data.set_rollout_count(rc);
        if rc == 0 {
            self.battler_unlock_move_choice(attacker);
        }

        self.ctx.move_power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;

        let exponent = 5 - self.ctx.battle_mons[a].move_effects_data.rollout_count() as i32;
        let mut i = 1;
        while i < exponent {
            self.ctx.move_power = self.ctx.move_power.wrapping_mul(2);
            i += 1;
        }

        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_DEFENSE_CURL != 0 {
            self.ctx.move_power = self.ctx.move_power.wrapping_mul(2);
        }
        false
    }

    /// `BtlCmd_CalcFuryCutterPower` (battle_script.c:5700).
    pub(crate) fn btl_cmd_calc_fury_cutter_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let a = self.ctx.attacker as usize;
        let c = self.ctx.battle_mons[a].move_effects_data.fury_cutter_count();
        if c < 5 {
            self.ctx.battle_mons[a].move_effects_data.set_fury_cutter_count(c + 1);
        }

        self.ctx.move_power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;
        let mut i = 1;
        while i < self.ctx.battle_mons[a].move_effects_data.fury_cutter_count() as i32 {
            self.ctx.move_power = self.ctx.move_power.wrapping_mul(2);
            i += 1;
        }
        false
    }

    /// `BtlCmd_TryAttract` (battle_script.c:5727).
    pub(crate) fn btl_cmd_try_attract(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let mbt = self.ctx.msg_battler_temp;
        let sem = self.ctx.side_effect_mon as usize;
        let g1 = self.ctx.battle_mons[mbt as usize].gender() as i32;
        let g2 = self.ctx.battle_mons[sem].gender() as i32;

        if g1 == g2 || self.ctx.battle_mons[sem].status_volatile & u::VOLATILE_CONDITION_ATTRACT != 0 || g1 == GENDER_NONE || g2 == GENDER_NONE {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.battle_mons[sem].status_volatile |= flag_index_c(mbt) << VOLATILE_CONDITION_ATTRACT_SHIFT;
        }
        false
    }

    /// `BtlCmd_TrySafeguard` (battle_script.c:5754).
    pub(crate) fn btl_cmd_try_safeguard(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let side = self.battle_system_get_battler_side(attacker) as usize;

        if self.ctx.side_conditions_mask[side] & u::SIDE_CONDITION_SAFEGUARD != 0 {
            self.battle_script_iter(jump_on_fail);
            self.ctx.move_status_flags |= u::MOVE_STATUS_FAILED;
        } else {
            self.ctx.side_conditions_mask[side] |= u::SIDE_CONDITION_SAFEGUARD;
            self.ctx.side_conditions[side].set_safeguard_turns(5);
            self.ctx.side_conditions[side].set_safeguard_user(attacker as u32);
            self.ctx.msg_buffer.tags = TAG_NONE_SIDE_CONSCIOUS as u8;
            self.ctx.msg_buffer.params[0] = attacker;
            self.ctx.msg_buffer.id = msg::YOUR_TEAM_BECAME_CLOAKED_IN_A_MYSTICAL_VEIL;
        }
        false
    }

    /// `BtlCmd_Present` (battle_script.c:5789).
    pub(crate) fn btl_cmd_present(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_if_heal = self.battle_script_read();
        let rnd = (self.rand_next("BtlCmd_Present") & 0xFF) as i32;

        if rnd < 255 * 40 / 100 {
            self.ctx.move_power = 40;
        } else if rnd < 255 * 70 / 100 {
            self.ctx.move_power = 80;
        } else if rnd < 255 * 80 / 100 {
            self.ctx.move_power = 120;
        } else {
            let v = self.ctx.battle_mons[self.ctx.defender as usize].max_hp as i32;
            self.ctx.hp_calc_temp = self.battle_system_divide(v, 4);
            self.battle_script_iter(jump_if_heal);
        }
        false
    }

    /// `BtlCmd_CalcMagnitudePower` (battle_script.c:5820).
    pub(crate) fn btl_cmd_calc_magnitude_power(&mut self) -> bool {
        self.battle_script_iter(1);

        if self.ctx.magnitude == 0 {
            self.ctx.magnitude = (self.rand_next("BtlCmd_CalcMagnitudePower") % 100) as u8;
            let (power, magnitude) = match self.ctx.magnitude {
                0..=4 => (10, 4),
                5..=14 => (30, 5),
                15..=34 => (50, 6),
                35..=64 => (70, 7),
                65..=84 => (90, 8),
                85..=94 => (110, 9),
                _ => (150, 10),
            };
            self.ctx.move_power = power;
            self.ctx.magnitude = magnitude;
        }

        self.ctx.msg_temp = self.ctx.magnitude as i32;
        false
    }

    /// `BtlCmd_TryReplaceFaintedMon` (battle_script.c:5867).
    pub(crate) fn btl_cmd_try_replace_fainted_mon(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let open_party_list = self.battle_script_read();
        let jump_on_fail = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);

        if !self.battle_system_any_replacement_mons(battler) {
            self.battle_script_iter(jump_on_fail);
        } else if open_party_list == 1 {
            self.ctx.battler_status_flags[battler as usize] |= u::BATTLER_STATUS_SWITCHING;
        }
        false
    }

    /// `BtlCmd_RapidSpin` (battle_script.c:5901).
    pub(crate) fn btl_cmd_rapid_spin(&mut self) -> bool {
        let a = self.ctx.attacker as usize;
        let side = self.battle_system_get_battler_side(a as i32) as usize;

        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_BIND != 0 {
            self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_BIND;
            self.ctx.msg_battler_temp = self.ctx.battle_mons[a].move_effects_data.bind_target() as i32;
            self.ctx.msg_move_temp = self.ctx.battle_mons[a].move_effects_data.binding_move as i32;
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_break_bind_effect);
            return false;
        }

        if self.ctx.battle_mons[a].move_effects_mask & u::MOVE_EFFECT_LEECH_SEED != 0 {
            self.ctx.battle_mons[a].move_effects_mask &= !u::MOVE_EFFECT_LEECH_SEED;
            self.ctx.battle_mons[a].move_effects_mask &= !u::MOVE_EFFECT_LEECH_SEED_RECIPIENT;
            self.ctx.msg_move_temp = MOVE_LEECH_SEED;
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_blow_away_hazards);
            return false;
        }

        if self.ctx.side_conditions[side].spikes_layers() != 0 {
            self.ctx.side_conditions_mask[side] &= !u::SIDE_CONDITION_SPIKES;
            self.ctx.side_conditions[side].set_spikes_layers(0);
            self.ctx.msg_move_temp = MOVE_SPIKES;
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_blow_away_hazards);
            return false;
        }

        if self.ctx.side_conditions[side].toxic_spikes_layers() != 0 {
            self.ctx.side_conditions_mask[side] &= !u::SIDE_CONDITION_TOXIC_SPIKES;
            self.ctx.side_conditions[side].set_toxic_spikes_layers(0);
            self.ctx.msg_move_temp = MOVE_TOXIC_SPIKES;
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_blow_away_hazards);
            return false;
        }

        if self.ctx.side_conditions_mask[side] & u::SIDE_CONDITION_STEALTH_ROCK != 0 {
            self.ctx.side_conditions_mask[side] &= !u::SIDE_CONDITION_STEALTH_ROCK;
            self.ctx.msg_move_temp = MOVE_STEALTH_ROCK;
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_blow_away_hazards);
            return false;
        }

        self.battle_script_iter(1);
        false
    }

    /// `BtlCmd_WeatherHPRecovery` (battle_script.c:5966).
    pub(crate) fn btl_cmd_weather_hp_recovery(&mut self) -> bool {
        self.battle_script_iter(1);
        let max_hp = self.ctx.battle_mons[self.ctx.attacker as usize].max_hp;

        // NO_WEATHER
        let no_weather = self.ctx.field_conditions_mask & u::FIELD_CONDITION_WEATHER == 0
            || self.battle_system_count_ability(c2::COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) != 0
            || self.battle_system_count_ability(c2::COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) != 0;
        if no_weather {
            self.ctx.hp_calc_temp = (max_hp / 2) as i32;
        } else if self.ctx.field_conditions_mask & u::FIELD_CONDITION_SUNNY != 0 {
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_mul(20) as i32, 30);
        } else {
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, 4);
        }
        false
    }

    /// `BtlCmd_CalcHiddenPowerParams` (battle_script.c:6007).
    pub(crate) fn btl_cmd_calc_hidden_power_params(&mut self) -> bool {
        self.battle_script_iter(1);
        let m = self.ctx.battle_mons[self.ctx.attacker as usize];

        self.ctx.move_power = (((m.hp_iv() & 2) >> 1)
            | (m.attack_iv() & 2)
            | ((m.defense_iv() & 2) << 1)
            | ((m.speed_iv() & 2) << 2)
            | ((m.sp_attack_iv() & 2) << 3)
            | ((m.sp_defense_iv() & 2) << 4)) as i32;

        self.ctx.move_type = ((m.hp_iv() & 1)
            | ((m.attack_iv() & 1) << 1)
            | ((m.defense_iv() & 1) << 2)
            | ((m.speed_iv() & 1) << 3)
            | ((m.sp_attack_iv() & 1) << 4)
            | ((m.sp_defense_iv() & 1) << 5)) as i32;

        self.ctx.move_power = self.ctx.move_power * 40 / 63 + 30;
        self.ctx.move_type = self.ctx.move_type * 15 / 63 + 1;

        if self.ctx.move_type >= TYPE_MYSTERY {
            self.ctx.move_type += 1;
        }
        false
    }

    /// `BtlCmd_CopyStatStages` (battle_script.c:6042).
    pub(crate) fn btl_cmd_copy_stat_stages(&mut self) -> bool {
        self.battle_script_iter(1);
        let a = self.ctx.attacker as usize;
        let d = self.ctx.defender as usize;
        for i in BATTLE_STAT_HP..BATTLE_STAT_MAX {
            self.ctx.battle_mons[a].stat_boosts[i as usize] = self.ctx.battle_mons[d].stat_boosts[i as usize];
        }
        let fe = self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_FOCUS_ENERGY;
        self.ctx.battle_mons[a].status_volatile |= fe;
        false
    }

    /// `BtlCmd_TryFutureSight` (battle_script.c:6065).
    pub(crate) fn btl_cmd_try_future_sight(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let d = defender as usize;

        if self.ctx.field_conditions.future_sight_turns[d] == 0 {
            let side = self.battle_system_get_battler_side(defender) as usize;
            self.ctx.side_conditions_mask[side] |= u::SIDE_CONDITION_FUTURE_SIGHT;
            self.ctx.field_conditions.future_sight_turns[d] = 3;
            self.ctx.field_conditions.future_sight_move[d] = self.ctx.move_cur as u16;
            self.ctx.field_conditions.future_sight_attacker[d] = attacker;

            let (mv, scm, fcm) = (self.ctx.move_cur as i32, self.ctx.side_conditions_mask[side], self.ctx.field_conditions_mask);
            let damage = self.battle_system_calc_move_damage(mv, scm, fcm, 0, 0, attacker as u8, defender as u8, 1).wrapping_mul(-1);
            self.ctx.field_conditions.future_sight_damage[d] = self.battle_system_calc_damage_variance(damage);

            if self.ctx.turn_flags[attacker as usize].helping_hand() != 0 {
                self.ctx.field_conditions.future_sight_damage[d] = self.ctx.field_conditions.future_sight_damage[d].wrapping_mul(15) / 10;
            }
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CheckMoveHit` (battle_script.c:6115).
    pub(crate) fn btl_cmd_check_move_hit(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_attacker = self.battle_script_read();
        let in_defender = self.battle_script_read();
        let in_move_src = self.battle_script_read();
        let jump_on_miss = self.battle_script_read();

        let attacker = self.battle_script_battler(in_attacker);
        let defender = self.battle_script_battler(in_defender);
        let mv = self.battle_message_move_tag(in_move_src);

        self.battle_controller_player_check_move_hit(attacker, defender, mv);
        if self.ctx.move_status_flags & u::MOVE_STATUS_DID_NOT_HIT != 0 {
            self.battle_script_iter(jump_on_miss);
        }
        false
    }

    /// `BtlCmd_TryTeleport` (battle_script.c:6145).
    pub(crate) fn btl_cmd_try_teleport(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_if_trapped = self.battle_script_read();
        // The C passes NULL for the message: a scratch one stands in (only written, never kept).
        let mut scratch = BattleMessage::default();
        let attacker = self.ctx.attacker;
        if self.battler_is_trapped_msg(attacker, &mut scratch) {
            self.battle_script_iter(jump_if_trapped);
        }
        false
    }

    /// `BeatUpEligibleMon` (battle_script.c:6157).
    pub(crate) fn beat_up_eligible_mon(&mut self, mon: &Pokemon) -> bool {
        let e = self.engine;
        self.ctx.beat_up_counter == self.ctx.selected_party_slot[self.ctx.attacker as usize]
            || (mon.get_value(e, MON_DATA_HP) != 0
                && mon.get_value(e, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE as u32
                && mon.get_value(e, MON_DATA_SPECIES_OR_EGG) != SPECIES_EGG as u32
                && mon.get_value(e, MON_DATA_STATUS) == MON_CONDITION_NONE as u32)
    }

    /// `BattleSystem_GetPartyPokemon(battleSys, attacker, battleCtx->beatUpCounter)`, copied.
    fn c2_beat_up_mon(&self, attacker: i32) -> Pokemon {
        let slot = self.ctx.beat_up_counter as usize;
        if slot >= 6 {
            self.unsupported("BtlCmd_BeatUp past the party");
        }
        self.battle_system_get_party(attacker).mons[slot].clone()
    }

    /// `BtlCmd_BeatUp` (battle_script.c:6173).
    pub(crate) fn btl_cmd_beat_up(&mut self) -> bool {
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let party_count = self.battle_system_get_party_count(attacker);

        if self.ctx.multi_hit_num_hits == 0 {
            self.ctx.multi_hit_num_hits = 2;
            self.ctx.multi_hit_accuracy_check = SYSCTL_MULTI_HIT_MOVE as u32;
            self.ctx.beat_up_counter = 0;
            loop {
                let mon = self.c2_beat_up_mon(attacker);
                if self.beat_up_eligible_mon(&mon) {
                    break;
                }
                self.ctx.beat_up_counter = self.ctx.beat_up_counter.wrapping_add(1);
            }
        }

        let mon = self.c2_beat_up_mon(attacker);
        let species = mon.get_value(self.engine, MON_DATA_SPECIES) as i32;
        let form = mon.get_value(self.engine, MON_DATA_FORM) as i32;
        let level = mon.get_value(self.engine, MON_DATA_LEVEL) as i32;

        let d = self.ctx.defender as usize;
        let power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;
        let base_def = self.species_data_get_form_value(self.ctx.battle_mons[d].species as i32, self.ctx.battle_mons[d].form_num() as i32, SPECIES_DATA_BASE_DEF);
        let mut damage = self.species_data_get_form_value(species, form, SPECIES_DATA_BASE_ATK);
        damage = damage.wrapping_mul(power);
        damage = damage.wrapping_mul((level * 2 / 5) + 2);
        if base_def == 0 {
            self.unsupported("BtlCmd_BeatUp: defender base Defense 0");
        }
        damage /= base_def;
        damage /= 50;
        damage += 2;
        damage = damage.wrapping_mul(self.ctx.critical_mul);
        self.ctx.damage = damage;

        if self.ctx.turn_flags[a].helping_hand() != 0 {
            self.ctx.damage = self.ctx.damage.wrapping_mul(15) / 10;
        }

        let dmg = self.ctx.damage;
        self.ctx.damage = self.battle_system_calc_damage_variance(dmg);
        self.ctx.damage = self.ctx.damage.wrapping_mul(-1);

        self.ctx.msg_buffer.id = msg::POKEMONS_BEAT_UP_ATTACK_ALLY;
        self.ctx.msg_buffer.tags = TAG_NICKNAME as u8;
        self.ctx.msg_buffer.params[0] = attacker | ((self.ctx.beat_up_counter as i32) << 8);

        self.ctx.beat_up_counter = self.ctx.beat_up_counter.wrapping_add(1);
        self.ctx.multi_hit_counter = 2;

        if (self.ctx.beat_up_counter as i32) < party_count {
            loop {
                let mon = self.c2_beat_up_mon(attacker);
                if self.beat_up_eligible_mon(&mon) {
                    break;
                }
                self.ctx.beat_up_counter = self.ctx.beat_up_counter.wrapping_add(1);
                if self.ctx.beat_up_counter as i32 >= party_count {
                    self.ctx.multi_hit_counter = 1;
                    break;
                }
            }
        } else {
            self.ctx.multi_hit_counter = 1;
        }
        false
    }

    /// `BtlCmd_FollowMe` (battle_script.c:6261).
    pub(crate) fn btl_cmd_follow_me(&mut self) -> bool {
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let side = self.battle_system_get_battler_side(attacker) as usize;
        self.ctx.side_conditions[side].set_follow_me(1);
        self.ctx.side_conditions[side].set_follow_me_user(attacker as u32);
        false
    }

    /// `BtlCmd_TryHelpingHand` (battle_script.c:6291).
    pub(crate) fn btl_cmd_try_helping_hand(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let battle_type = self.battle_system_get_battle_type() as i32;
        let a = self.ctx.attacker as usize;

        if battle_type & BATTLE_TYPE_DOUBLES != 0 {
            let partner = self.battle_script_battler(BTLSCR_ATTACKER_PARTNER);
            let p = partner as usize;
            if self.ctx.battlers_switching_mask as u32 & flag_index_c(partner) == 0
                && self.ctx.battler_actions[p][BATTLE_ACTION_PICK_COMMAND as usize] != BATTLE_CONTROL_MOVE_END as u32
                && self.ctx.battle_mons[p].cur_hp != 0
                && self.ctx.turn_flags[a].helping_hand() == 0
                && self.ctx.turn_flags[p].helping_hand() == 0
            {
                self.ctx.msg_battler_temp = partner;
                self.ctx.turn_flags[p].set_helping_hand(1);
            } else {
                self.battle_script_iter(jump_on_fail);
            }
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TrySwapItems` (battle_script.c:6336).
    pub(crate) fn btl_cmd_try_swap_items(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let jump_sticky_hold = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let (a, d) = (attacker as usize, defender as usize);

        let battle_type = self.battle_system_get_battle_type();
        let attacking = self.battle_system_get_battler_side(attacker) as usize;
        let defending = self.battle_system_get_battler_side(defender) as usize;

        if self.battle_system_get_battler_side(attacker) != 0 && battle_type & u::BATTLE_TYPE_FRONTIER_LINK == 0 {
            self.battle_script_iter(jump_on_fail);
        } else if self.ctx.side_conditions[attacking].knocked_off_items_mask() & flag_index_c(self.ctx.selected_party_slot[a] as i32) != 0
            || self.ctx.side_conditions[defending].knocked_off_items_mask() & flag_index_c(self.ctx.selected_party_slot[d] as i32) != 0
        {
            self.battle_script_iter(jump_on_fail);
        } else if (self.ctx.battle_mons[a].held_item == ITEM_NONE as u16 && self.ctx.battle_mons[d].held_item == ITEM_NONE as u16)
            || !self.battle_system_not_holding_mail(attacker)
            || !self.battle_system_not_holding_mail(defender)
        {
            self.battle_script_iter(jump_on_fail);
        } else if self.battler_ignorable_ability(attacker, defender, ABILITY_STICKY_HOLD) {
            self.battle_script_iter(jump_sticky_hold);
        }
        false
    }

    /// `BtlCmd_TryWish` (battle_script.c:6373).
    pub(crate) fn btl_cmd_try_wish(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;

        if self.ctx.field_conditions.wish_turns[a] != 0 {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.field_conditions.wish_turns[a] = 2;
            self.ctx.field_conditions.wish_target[a] = self.ctx.selected_party_slot[a];
        }
        false
    }

    /// `BtlCmd_TryAssist` (battle_script.c:6405).
    pub(crate) fn btl_cmd_try_assist(&mut self) -> bool {
        let mut moves = [0u16; (MAX_PARTY_SIZE * LEARNED_MOVES_MAX) as usize];
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let mut num_moves = 0usize;
        let attacker = self.ctx.attacker;
        let party_count = self.battle_system_get_party_count(attacker);

        for i in 0..party_count {
            if i == self.ctx.selected_party_slot[attacker as usize] as i32 {
                continue;
            }
            let soe = self.party_mon_get(attacker, i, MON_DATA_SPECIES_OR_EGG);
            if soe != SPECIES_NONE as u32 && soe != SPECIES_EGG as u32 {
                for j in 0..LEARNED_MOVES_MAX {
                    let mv = self.party_mon_get(attacker, i, MON_DATA_MOVE1 + j) as u16;
                    if !self.move_is_invoker(mv) && self.move_can_be_metronomed(attacker, mv) {
                        moves[num_moves] = mv;
                        num_moves += 1;
                    }
                }
            }
        }

        if num_moves != 0 {
            let r = self.rand_next("BtlCmd_TryAssist") as usize % num_moves;
            self.ctx.msg_move_temp = moves[r] as i32;
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TrySetMagicCoat` (battle_script.c:6459).
    pub(crate) fn btl_cmd_try_set_magic_coat(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        // numBattlers is counted and not used.
        if self.ctx.waiting_battlers == 1 {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.turn_flags[self.ctx.attacker as usize].set_magic_coat(1);
        }
        false
    }

    /// `BtlCmd_MagicCoat` (battle_script.c:6487).
    pub(crate) fn btl_cmd_magic_coat(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut target = self.battle_system_get_battler_side(self.ctx.attacker) as i32;
        let attacker = self.ctx.attacker;

        self.ctx.magic_coat_mon = attacker;
        self.ctx.attacker = self.ctx.defender;

        let sc = self.ctx.side_conditions[target as usize];
        let range = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].range as i32;
        if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
            self.ctx.defender = sc.follow_me_user() as i32;
        } else if range == RANGE_ADJACENT_OPPONENTS || range == RANGE_ALL_ADJACENT {
            self.ctx.defender = attacker;
        } else {
            let (new_attacker, mv) = (self.ctx.attacker, self.ctx.move_cur as u16);
            target = self.battle_system_defender(new_attacker, mv, true, RANGE_SINGLE_TARGET);
            let stf = self.ctx.self_turn_flags[target as usize];
            if stf.lightning_rod_activated() != 0 || stf.storm_drain_activated() != 0 {
                self.ctx.defender = target;
            } else {
                self.ctx.defender = attacker;
            }
        }

        self.ctx.battle_status_mask2 |= u::SYSCTL_MAGIC_COAT_REFLECTED;
        false
    }

    /// `BtlCmd_CalcRevengePowerMul` (battle_script.c:6525).
    pub(crate) fn btl_cmd_calc_revenge_power_mul(&mut self) -> bool {
        self.battle_script_iter(1);
        let tf = self.ctx.turn_flags[self.ctx.attacker as usize];
        let d = self.ctx.defender;
        let f = flag_index_c(d) as i32;

        if (tf.physical_damage_taken_from[d as usize] != 0 && tf.physical_damage_attacker_mask & f != 0)
            || (tf.special_damage_taken_from[d as usize] != 0 && tf.special_damage_attacker_mask & f != 0)
        {
            self.ctx.power_mul = 20;
        } else {
            self.ctx.power_mul = 10;
        }
        false
    }

    /// `BtlCmd_TryBreakScreens` (battle_script.c:6550).
    pub(crate) fn btl_cmd_try_break_screens(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_if_no_screens = self.battle_script_read();
        let defending = self.battle_system_get_battler_side(self.ctx.defender) as usize;

        if self.ctx.side_conditions_mask[defending] & u::SIDE_CONDITION_REFLECT != 0 || self.ctx.side_conditions_mask[defending] & u::SIDE_CONDITION_LIGHT_SCREEN != 0 {
            self.ctx.side_conditions_mask[defending] &= !u::SIDE_CONDITION_REFLECT;
            self.ctx.side_conditions_mask[defending] &= !u::SIDE_CONDITION_LIGHT_SCREEN;
            self.ctx.side_conditions[defending].set_reflect_turns(0);
            self.ctx.side_conditions[defending].set_light_screen_turns(0);
        } else {
            self.battle_script_iter(jump_if_no_screens);
        }
        false
    }

    /// `BtlCmd_TryYawn` (battle_script.c:6579).
    pub(crate) fn btl_cmd_try_yawn(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let d = self.ctx.defender as usize;

        if self.ctx.battle_mons[d].move_effects_mask & u::MOVE_EFFECT_YAWN != 0 {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.battle_mons[d].move_effects_mask |= 1u32 << (MOVE_EFFECT_YAWN_SHIFT + 1);
        }
        false
    }

    /// `BtlCmd_TryKnockOff` (battle_script.c:6608).
    pub(crate) fn btl_cmd_try_knock_off(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let d = defender as usize;
        let defending = self.battle_system_get_battler_side(defender) as usize;

        if self.ctx.battle_mons[d].held_item != 0 && self.battler_ignorable_ability(attacker, defender, ABILITY_STICKY_HOLD) {
            self.ctx.msg_buffer.id = msg::POKEMONS_ABILITY_MADE_MOVE_INEFFECTIVE_ALLY;
            self.ctx.msg_buffer.tags = TAG_NICKNAME_ABILITY_MOVE as u8;
            self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(defender);
            self.ctx.msg_buffer.params[1] = self.ctx.battle_mons[d].ability as i32;
            self.ctx.msg_buffer.params[2] = self.ctx.move_cur as i32;
        } else if self.ctx.battle_mons[d].held_item != 0 {
            self.ctx.msg_buffer.id = msg::POKEMON_KNOCKED_OFF_POKEMONS_ITEM_ALLY_ALLY;
            self.ctx.msg_buffer.tags = TAG_NICKNAME_NICKNAME_ITEM as u8;
            self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(attacker);
            self.ctx.msg_buffer.params[1] = self.battle_system_nickname_tag(defender);
            self.ctx.msg_buffer.params[2] = self.ctx.battle_mons[d].held_item as i32;

            self.ctx.battle_mons[d].held_item = ITEM_NONE as u16;
            let m = self.ctx.side_conditions[defending].knocked_off_items_mask();
            let f = flag_index_c(self.ctx.selected_party_slot[d] as i32);
            self.ctx.side_conditions[defending].set_knocked_off_items_mask(m | f);
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CalcHPFalloffPower` (battle_script.c:6645).
    pub(crate) fn btl_cmd_calc_hp_falloff_power(&mut self) -> bool {
        self.battle_script_iter(1);
        if self.ctx.move_power == 0 {
            let m = self.ctx.battle_mons[self.ctx.attacker as usize];
            let power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;
            if m.max_hp == 0 {
                self.unsupported("BtlCmd_CalcHPFalloffPower: max HP 0");
            }
            // (int) / (u32): an unsigned division.
            self.ctx.move_power = ((power.wrapping_mul(m.cur_hp) as u32) / m.max_hp) as i32;
            if self.ctx.move_power == 0 {
                self.ctx.move_power = 1;
            }
        }
        false
    }

    /// `BtlCmd_TryImprison` (battle_script.c:6674).
    pub(crate) fn btl_cmd_try_imprison(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        let defender1 = self.battle_system_get_enemy_in_slot(attacker, c2::ENEMY_IN_SLOT_RIGHT);
        let defender2 = self.battle_system_get_enemy_in_slot(attacker, c2::ENEMY_IN_SLOT_LEFT);

        self.ctx.battle_mons[defender1 as usize].move_effects_mask |= u::MOVE_EFFECT_IMPRISONED;
        self.ctx.battle_mons[defender2 as usize].move_effects_mask |= u::MOVE_EFFECT_IMPRISONED;

        if self.ctx.battle_mons[a].move_effects_mask & u::MOVE_EFFECT_IMPRISON != 0 {
            self.battle_script_iter(jump_on_fail);
        } else {
            let attacking_side = self.battle_system_get_battler_side(attacker);
            let max_battlers = self.battle_system_get_max_battlers();
            let mut battler = 0;
            while battler < max_battlers {
                if attacking_side != self.battle_system_get_battler_side(battler) {
                    let mut i = 0;
                    let mut j = 0;
                    while i < LEARNED_MOVES_MAX as usize {
                        j = 0;
                        while j < LEARNED_MOVES_MAX as usize {
                            let am = self.ctx.battle_mons[a].moves[i];
                            let bm = self.ctx.battle_mons[battler as usize].moves[j];
                            if am == bm && am != 0 && bm != 0 {
                                break;
                            }
                            j += 1;
                        }
                        if j != LEARNED_MOVES_MAX as usize {
                            break;
                        }
                        i += 1;
                    }
                    if j != LEARNED_MOVES_MAX as usize {
                        break;
                    }
                }
                battler += 1;
            }

            if battler == max_battlers {
                self.battle_script_iter(jump_on_fail);
            } else {
                self.ctx.battle_mons[a].move_effects_mask |= u::MOVE_EFFECT_IMPRISON;
            }
        }
        false
    }

    /// `BtlCmd_TryGrudge` (battle_script.c:6743).
    pub(crate) fn btl_cmd_try_grudge(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let defending = self.battle_system_get_battler_side(self.ctx.defender);

        if self.ctx.battle_mons[self.ctx.fainted_mon as usize].move_effects_mask & u::MOVE_EFFECT_GRUDGE != 0
            && self.battle_system_get_battler_side(attacker) != self.battle_system_get_battler_side(self.ctx.fainted_mon)
            && self.ctx.battle_mons[a].cur_hp != 0
            && self.ctx.move_temp != MOVE_STRUGGLE as u32
        {
            let move_slot = self.ctx.move_slot[a] as i32;
            self.c2_set_mon_pp(attacker, move_slot, 0);
            self.ctx.msg_move_temp = self.c2_mon_move(attacker, move_slot) as i32;
            self.battle_mon_copy_to_party(attacker);
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TrySnatch` (battle_script.c:6777).
    pub(crate) fn btl_cmd_try_snatch(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        // numBattlers is counted and not used.
        if self.ctx.waiting_battlers == 1 {
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.turn_flags[self.ctx.attacker as usize].set_snatching(1);
        }
        false
    }

    /// `BtlCmd_CalcWeightBasedPower` (battle_script.c:6808).
    pub(crate) fn btl_cmd_calc_weight_based_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut i = 0;
        let mon_weight = self.ctx.battle_mons[self.ctx.defender as usize].weight;
        while S_WEIGHT_TO_POWER[i][0] != 0xFFFF {
            if S_WEIGHT_TO_POWER[i][0] as i32 >= mon_weight {
                break;
            }
            i += 1;
        }
        if S_WEIGHT_TO_POWER[i][0] != 0xFFFF {
            self.ctx.move_power = S_WEIGHT_TO_POWER[i][1] as i32;
        } else {
            self.ctx.move_power = 120;
        }
        false
    }

    /// `BtlCmd_CalcWeatherBallParams` (battle_script.c:6843).
    pub(crate) fn btl_cmd_calc_weather_ball_params(&mut self) -> bool {
        self.battle_script_iter(1);
        if self.c2_no_cloud_nine() {
            let power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;
            let fc = self.ctx.field_conditions_mask;
            if fc & u::FIELD_CONDITION_WEATHER != 0 {
                self.ctx.move_power = power * 2;
                if fc & u::FIELD_CONDITION_RAINING != 0 {
                    self.ctx.move_type = TYPE_WATER;
                }
                if fc & u::FIELD_CONDITION_SANDSTORM != 0 {
                    self.ctx.move_type = TYPE_ROCK;
                }
                if fc & u::FIELD_CONDITION_SUNNY != 0 {
                    self.ctx.move_type = TYPE_FIRE;
                }
                if fc & u::FIELD_CONDITION_HAILING != 0 {
                    self.ctx.move_type = TYPE_ICE;
                }
            } else {
                self.ctx.move_power = power;
            }
        }
        false
    }

    /// The move a battler is about to use: its Encore move if that is still in its slot, else
    /// its selected move (Pursuit, Me First, Sucker Punch).
    fn c2_upcoming_move(&mut self, battler: i32) -> i32 {
        let m = self.ctx.battle_mons[battler as usize];
        let enc = m.move_effects_data.encored_move;
        if enc != 0 && enc == self.c2_mon_move(battler, m.move_effects_data.encored_move_slot as i32) {
            enc as i32
        } else {
            self.battler_selected_move(battler) as i32
        }
    }

    /// `BtlCmd_TryPursuit` (battle_script.c:6884).
    pub(crate) fn btl_cmd_try_pursuit(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_if_no_trigger = self.battle_script_read();
        let max_battlers = self.battle_system_get_max_battlers();
        let mut mv: i32 = 0;
        let mut i = 0;

        while i < max_battlers {
            let iu = i as usize;
            let switched_mon = self.ctx.switched_mon;
            if self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] != BATTLE_CONTROL_MOVE_END as u32
                && self.ctx.battle_mons[iu].cur_hp != 0
                && self.ctx.battle_mons[iu].status & (u::MON_CONDITION_SLEEP | u::MON_CONDITION_FREEZE) == 0
                && !self.battler_check_truant(i)
                && self.battle_system_get_battler_side(i) != self.battle_system_get_battler_side(switched_mon)
            {
                mv = self.c2_upcoming_move(i);
                if mv != 0 {
                    let move_slot = Self::battler_slot_for_move(&self.ctx.battle_mons[iu], mv as u16);
                    if self.ctx.ai_context.move_table[mv as usize].effect as i32 == BATTLE_EFFECT_HIT_BEFORE_SWITCH && self.c2_mon_pp(i, move_slot) != 0 {
                        let pp = self.c2_mon_pp(i, move_slot);
                        self.c2_set_mon_pp(i, move_slot, pp.wrapping_sub(1));

                        if self.battler_ability(switched_mon) as i32 == ABILITY_PRESSURE && self.c2_mon_pp(i, move_slot) != 0 {
                            let pp = self.c2_mon_pp(i, move_slot);
                            self.c2_set_mon_pp(i, move_slot, pp.wrapping_sub(1));
                        }

                        self.battle_system_setup_loop();
                        self.ctx.attacker = i;
                        self.ctx.defender = self.ctx.switched_mon;
                        self.ctx.power_mul = 20;
                        self.ctx.move_cur = mv as u32;
                        self.ctx.move_prev_by_battler[iu] = mv as u16;
                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;
                        self.battle_mon_copy_to_party(i);
                        break;
                    }
                }
            }
            i += 1;
        }

        if i == max_battlers {
            self.battle_script_iter(jump_if_no_trigger);
        } else {
            let attacker = self.ctx.attacker;
            let effect = self.battler_held_item_effect(attacker);
            let power = self.battler_held_item_power(attacker, 0);
            if effect == HOLD_EFFECT_CHOICE_ATK || effect == HOLD_EFFECT_CHOICE_SPEED || effect == HOLD_EFFECT_CHOICE_SPATK {
                self.ctx.battle_mons[attacker as usize].move_effects_data.choice_locked_move = mv as u16;
            }
        }
        false
    }

    /// `BtlCmd_ApplyTypeEffectiveness` (battle_script.c:6963).
    pub(crate) fn btl_cmd_apply_type_effectiveness(&mut self) -> bool {
        self.battle_script_iter(1);
        let (mv, ty, atk, def, dmg) = (self.ctx.move_cur as i32, self.ctx.move_type, self.ctx.attacker, self.ctx.defender, self.ctx.damage);
        // &battleCtx->moveStatusFlags: passed as a copy and written back.
        let mut flags = self.ctx.move_status_flags;
        let r = self.battle_system_apply_type_chart(mv, ty, atk, def, dmg, &mut flags);
        self.ctx.move_status_flags = flags;
        self.ctx.damage = r;
        false
    }

    /// A turn flag's value (`TURN_FLAG_*`), or `None` for an unknown id.
    fn c2_turn_flag(&self, battler: i32, flag_id: i32) -> Option<u32> {
        let tf = &self.ctx.turn_flags[battler as usize];
        Some(match flag_id {
            TURN_FLAG_STRUGGLING => tf.struggling(),
            TURN_FLAG_PP_DECREMENTED => tf.pp_decremented(),
            TURN_FLAG_PROTECTING => tf.protecting(),
            TURN_FLAG_HELPING_HAND => tf.helping_hand(),
            TURN_FLAG_MAGIC_COAT => tf.magic_coat(),
            TURN_FLAG_SNATCHING => tf.snatching(),
            TURN_FLAG_ROOSTING => tf.roosting(),
            _ => return None,
        })
    }

    /// `BtlCmd_IfTurnFlag` (battle_script.c:6992).
    pub(crate) fn btl_cmd_if_turn_flag(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let flag_id = self.battle_script_read();
        let compare_to = self.battle_script_read();
        let jump_if_true = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);

        let result = matches!(self.c2_turn_flag(battler, flag_id), Some(v) if v as i32 == compare_to);
        if result {
            self.battle_script_iter(jump_if_true);
        }
        false
    }

    /// `BtlCmd_SetTurnFlag` (battle_script.c:7067).
    pub(crate) fn btl_cmd_set_turn_flag(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let flag_id = self.battle_script_read();
        let val = self.battle_script_read() as u32;
        let battler = self.battle_script_battler(in_battler);
        let tf = &mut self.ctx.turn_flags[battler as usize];
        match flag_id {
            TURN_FLAG_STRUGGLING => tf.set_struggling(val),
            TURN_FLAG_PP_DECREMENTED => tf.set_pp_decremented(val),
            TURN_FLAG_PROTECTING => tf.set_protecting(val),
            TURN_FLAG_HELPING_HAND => tf.set_helping_hand(val),
            TURN_FLAG_MAGIC_COAT => tf.set_magic_coat(val),
            TURN_FLAG_SNATCHING => tf.set_snatching(val),
            TURN_FLAG_ROOSTING => tf.set_roosting(val),
            _ => {}
        }
        false
    }

    /// `BtlCmd_CalcGyroBallPower` (battle_script.c:7123).
    pub(crate) fn btl_cmd_calc_gyro_ball_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let def_speed = self.ctx.mon_speed_values[self.ctx.defender as usize];
        let atk_speed = self.ctx.mon_speed_values[self.ctx.attacker as usize];
        if atk_speed == 0 {
            self.unsupported("BtlCmd_CalcGyroBallPower: attacker speed 0");
        }
        // u32 arithmetic.
        self.ctx.move_power = 1u32.wrapping_add(25u32.wrapping_mul(def_speed) / atk_speed) as i32;
        if self.ctx.move_power > 150 {
            self.ctx.move_power = 150;
        }
        false
    }

    /// `BtlCmd_TryMetalBurst` (battle_script.c:7153).
    pub(crate) fn btl_cmd_try_metal_burst(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let tf = self.ctx.turn_flags[attacker as usize];
        let attacking = self.battle_system_get_battler_side(attacker);
        let defending = self.battle_system_get_battler_side(tf.last_attacker);

        if tf.last_damage_taken != 0 && attacking != defending && self.ctx.battle_mons[tf.last_attacker as usize].cur_hp != 0 {
            self.ctx.damage = tf.last_damage_taken.wrapping_mul(15) / 10;
            let sc = self.ctx.side_conditions[defending as usize];
            if sc.follow_me() != 0 && self.ctx.battle_mons[sc.follow_me_user() as usize].cur_hp != 0 {
                self.ctx.defender = sc.follow_me_user() as i32;
            } else {
                self.ctx.defender = tf.last_attacker;
            }

            if self.ctx.battle_mons[self.ctx.defender as usize].cur_hp == 0 {
                self.ctx.defender = self.battle_system_random_opponent(attacker);
                if self.ctx.battle_mons[self.ctx.defender as usize].cur_hp == 0 {
                    self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
                    self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_no_target);
                }
            }
            let defender = self.ctx.defender;
            self.battle_system_dec_pp_for_pressure(attacker, defender);
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CalcPaybackPower` (battle_script.c:7198).
    pub(crate) fn btl_cmd_calc_payback_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let power = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power as i32;
        if self.ctx.battler_actions[self.ctx.defender as usize][BATTLE_ACTION_PICK_COMMAND as usize] == BATTLE_CONTROL_MOVE_END as u32 {
            self.ctx.move_power = power * 2;
        } else {
            self.ctx.move_power = power;
        }
        false
    }

    /// `BtlCmd_CalcTrumpCardPower` (battle_script.c:7233).
    pub(crate) fn btl_cmd_calc_trump_card_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let attacker = self.ctx.attacker;
        let slot = self.ctx.move_slot[attacker as usize] as i32;
        let mut pp_cur = self.c2_mon_pp(attacker, slot);
        if pp_cur > 4 {
            pp_cur = 4;
        }
        self.ctx.move_power = S_CURRENT_PP_SCALED_POWER[pp_cur as usize] as i32;
        false
    }

    /// `BtlCmd_CalcWringOutPower` (battle_script.c:7261).
    pub(crate) fn btl_cmd_calc_wring_out_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let m = self.ctx.battle_mons[self.ctx.defender as usize];
        if m.max_hp == 0 {
            self.unsupported("BtlCmd_CalcWringOutPower: max HP 0");
        }
        // (int) / (u32): an unsigned division.
        self.ctx.move_power = 1u32.wrapping_add((120i32.wrapping_mul(m.cur_hp) as u32) / m.max_hp) as i32;
        false
    }

    /// `BtlCmd_TryMeFirst` (battle_script.c:7286).
    pub(crate) fn btl_cmd_try_me_first(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let defender = self.ctx.defender;
        let d = defender as usize;
        let mv = self.c2_upcoming_move(defender) as u16;

        if self.ctx.battler_actions[d][BATTLE_ACTION_PICK_COMMAND as usize] != BATTLE_CONTROL_MOVE_END as u32
            && self.ctx.turn_flags[d].struggling() == 0
            && self.move_me_first_can_copy(mv)
            && self.ctx.ai_context.move_table[mv as usize].power != 0
        {
            let a = self.ctx.attacker as usize;
            self.ctx.battle_mons[a].move_effects_data.set_me_first(1);
            self.ctx.battle_mons[a].move_effects_data.me_first_turn_number = self.ctx.me_first_turn_order;
            self.ctx.msg_move_temp = mv as i32;
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryCopycat` (battle_script.c:7328).
    pub(crate) fn btl_cmd_try_copycat(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let prev = self.ctx.move_prev as u16;
        let attacker = self.ctx.attacker;

        if !self.move_is_invoker(prev) && self.ctx.move_prev != 0 && self.move_can_be_metronomed(attacker, prev) {
            self.ctx.msg_move_temp = self.ctx.move_prev as i32;
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CalcPunishmentPower` (battle_script.c:7354).
    pub(crate) fn btl_cmd_calc_punishment_power(&mut self) -> bool {
        self.battle_script_iter(1);
        let d = self.ctx.defender as usize;
        let mut sum_boosts = 0;
        for i in BATTLE_STAT_HP..BATTLE_STAT_MAX {
            let s = self.ctx.battle_mons[d].stat_boosts[i as usize] as i32;
            if s > DEFAULT_STAT_STAGE {
                sum_boosts += s - DEFAULT_STAT_STAGE;
            }
        }
        self.ctx.move_power = 60 + 20 * sum_boosts;
        if self.ctx.move_power > 200 {
            self.ctx.move_power = 200;
        }
        false
    }

    /// `BtlCmd_TrySuckerPunch` (battle_script.c:7385).
    pub(crate) fn btl_cmd_try_sucker_punch(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let defender = self.ctx.defender;
        let d = defender as usize;
        let mv = self.c2_upcoming_move(defender);

        if self.ctx.battler_actions[d][BATTLE_ACTION_PICK_COMMAND as usize] == BATTLE_CONTROL_MOVE_END as u32
            || (self.ctx.ai_context.move_table[mv as usize].power == 0 && self.ctx.turn_flags[d].struggling() == 0)
        {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CheckSideCondition` (battle_script.c:7420).
    pub(crate) fn btl_cmd_check_side_condition(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let op = self.battle_script_read();
        let sidecond = self.battle_script_read();
        let jump = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let side = self.battle_system_get_battler_side(battler) as usize;
        let mut val: Option<u32> = None;

        match op {
            CHECK_SIDE_COND_VAL_ZERO | CHECK_SIDE_COND_VAL_NOT_ZERO => {
                let sc = &self.ctx.side_conditions[side];
                val = match sidecond {
                    SIDE_COND_REFLECT_TURNS => Some(sc.reflect_turns()),
                    SIDE_COND_LIGHT_SCREEN_TURNS => Some(sc.light_screen_turns()),
                    SIDE_COND_MIST_TURNS => Some(sc.mist_turns()),
                    SIDE_COND_SAFEGUARD_TURNS => Some(sc.safeguard_turns()),
                    SIDE_COND_SPIKES_LAYERS => Some(sc.spikes_layers()),
                    SIDE_COND_TOXIC_SPIKES_LAYERS => Some(sc.toxic_spikes_layers()),
                    _ => None,
                };
            }
            CHECK_SIDE_COND_CLEAR => {
                let (sc, mask) = (&mut self.ctx.side_conditions[side], &mut self.ctx.side_conditions_mask[side]);
                match sidecond {
                    SIDE_COND_REFLECT_TURNS => {
                        sc.set_reflect_turns(0);
                        *mask &= !u::SIDE_CONDITION_REFLECT;
                    }
                    SIDE_COND_LIGHT_SCREEN_TURNS => {
                        sc.set_light_screen_turns(0);
                        *mask &= !u::SIDE_CONDITION_LIGHT_SCREEN;
                    }
                    SIDE_COND_MIST_TURNS => {
                        sc.set_mist_turns(0);
                        *mask &= !u::SIDE_CONDITION_MIST;
                    }
                    SIDE_COND_SAFEGUARD_TURNS => {
                        sc.set_safeguard_turns(0);
                        *mask &= !u::SIDE_CONDITION_SAFEGUARD;
                    }
                    SIDE_COND_SPIKES_LAYERS => {
                        sc.set_spikes_layers(0);
                        *mask &= !u::SIDE_CONDITION_SPIKES;
                    }
                    SIDE_COND_TOXIC_SPIKES_LAYERS => {
                        sc.set_toxic_spikes_layers(0);
                        *mask &= !u::SIDE_CONDITION_TOXIC_SPIKES;
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        if op == CHECK_SIDE_COND_VAL_ZERO || op == CHECK_SIDE_COND_VAL_NOT_ZERO {
            // An unknown side condition leaves `val` uninitialised in the C.
            let Some(val) = val else {
                self.unsupported(format!("BtlCmd_CheckSideCondition: side condition {sidecond}"));
            };
            if op == CHECK_SIDE_COND_VAL_ZERO && val == 0 {
                self.battle_script_iter(jump);
            }
            if op == CHECK_SIDE_COND_VAL_NOT_ZERO && val != 0 {
                self.battle_script_iter(jump);
            }
        }
        false
    }

    /// `BtlCmd_TryFeint` (battle_script.c:7518).
    pub(crate) fn btl_cmd_try_feint(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        if self.ctx.turn_flags[self.ctx.defender as usize].protecting() == 0 {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_CheckCanShareStatus` (battle_script.c:7542).
    pub(crate) fn btl_cmd_check_can_share_status(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let d = self.ctx.defender as usize;
        let a = self.ctx.attacker as usize;
        if self.ctx.battle_mons[d].status != 0
            || self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_SUBSTITUTE != 0
            || self.ctx.battle_mons[a].status == MON_CONDITION_NONE as u32
        {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryLastResort` (battle_script.c:7567).
    pub(crate) fn btl_cmd_try_last_resort(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let num_moves = self.battler_count_moves(attacker);
        let count = self.ctx.battle_mons[attacker as usize].move_effects_data.last_resort_count() as i32;
        if count < num_moves - 1 || num_moves < 2 {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_TryToxicSpikes` (battle_script.c:7592).
    pub(crate) fn btl_cmd_try_toxic_spikes(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let a = self.ctx.attacker as usize;
        let defending = (self.battle_system_get_battler_side(a as i32) ^ 1) as usize;

        if self.ctx.side_conditions[defending].toxic_spikes_layers() == 2 {
            self.ctx.self_turn_flags[a].set_skip_pressure_check(1);
            self.battle_script_iter(jump_on_fail);
        } else {
            self.ctx.side_conditions_mask[defending] |= u::SIDE_CONDITION_TOXIC_SPIKES;
            let l = self.ctx.side_conditions[defending].toxic_spikes_layers();
            self.ctx.side_conditions[defending].set_toxic_spikes_layers(l + 1);
        }
        false
    }

    /// `BtlCmd_CheckToxicSpikes` (battle_script.c:7629).
    pub(crate) fn btl_cmd_check_toxic_spikes(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_if_no_toxic_spikes = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        let side = self.battle_system_get_battler_side(battler) as usize;

        let layers = self.ctx.side_conditions[side].toxic_spikes_layers();
        if layers != 0 {
            self.ctx.calc_temp = layers as i32;
            self.ctx.side_effect_type = SIDE_EFFECT_TYPE_TOXIC_SPIKES;
            self.ctx.side_effect_mon = battler;

            // The C checks switchedMon's types, not the input battler's.
            let switched_mon = self.ctx.switched_mon;
            if self.c2_mon_has_type(switched_mon, TYPE_POISON) {
                self.ctx.side_conditions_mask[side] &= !u::SIDE_CONDITION_TOXIC_SPIKES;
                self.ctx.side_conditions[side].set_toxic_spikes_layers(0);
                self.ctx.calc_temp = 0;
            }
        } else {
            self.battle_script_iter(jump_if_no_toxic_spikes);
        }
        false
    }

    /// `BtlCmd_CheckIgnorableAbility` (battle_script.c:7673).
    pub(crate) fn btl_cmd_check_ignorable_ability(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let ability = self.battle_script_read();
        let jump = self.battle_script_read();
        let attacker = self.ctx.attacker;

        if in_battler == BTLSCR_ALL_BATTLERS {
            let max_battlers = self.battle_system_get_max_battlers();
            for i in 0..max_battlers {
                let battler = self.ctx.mon_speed_order[i as usize] as i32;
                if op == c2::CHECK_HAVE {
                    if self.battler_ignorable_ability(attacker, battler, ability) && self.ctx.battle_mons[battler as usize].cur_hp != 0 {
                        self.battle_script_iter(jump);
                        self.ctx.ability_mon = battler;
                        break;
                    }
                } else if !self.battler_ignorable_ability(attacker, battler, ability) || self.ctx.battle_mons[battler as usize].cur_hp == 0 {
                    self.battle_script_iter(jump);
                    self.ctx.ability_mon = battler;
                    break;
                }
            }
        } else {
            let battler = self.battle_script_battler(in_battler);
            if op == c2::CHECK_HAVE {
                if self.battler_ignorable_ability(attacker, battler, ability) && self.ctx.battle_mons[battler as usize].cur_hp != 0 {
                    self.battle_script_iter(jump);
                    self.ctx.ability_mon = battler;
                }
            } else if !self.battler_ignorable_ability(attacker, battler, ability) || self.ctx.battle_mons[battler as usize].cur_hp == 0 {
                self.battle_script_iter(jump);
                self.ctx.ability_mon = battler;
            }
        }
        false
    }

    /// `BtlCmd_IfSameSide` (battle_script.c:7734).
    pub(crate) fn btl_cmd_if_same_side(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler1 = self.battle_script_read();
        let in_battler2 = self.battle_script_read();
        let jump_if_same_side = self.battle_script_read();
        let battler1 = self.battle_script_battler(in_battler1);
        let battler2 = self.battle_script_battler(in_battler2);
        if self.battle_system_get_battler_side(battler1) == self.battle_system_get_battler_side(battler2) {
            self.battle_script_iter(jump_if_same_side);
        }
        false
    }

    /// `BtlCmd_GenerateEndOfBattleItem` (battle_script.c:7781).
    pub(crate) fn btl_cmd_generate_end_of_battle_item(&mut self) -> bool {
        self.battle_script_iter(1);

        let mut i = 0;
        while i < self.battle_system_get_party_count(BATTLER_US) {
            let species = self.party_mon_get(BATTLER_US, i, MON_DATA_SPECIES_OR_EGG) as u16;
            let item = self.party_mon_get(BATTLER_US, i, MON_DATA_HELD_ITEM) as u16;
            let ability = self.party_mon_get(BATTLER_US, i, MON_DATA_ABILITY) as u8;

            if ability as i32 == ABILITY_PICKUP
                && species != SPECIES_NONE as u16
                && species != SPECIES_EGG as u16
                && item == ITEM_NONE as u16
                && self.rand_next("BtlCmd_GenerateEndOfBattleItem") % 10 == 0
            {
                let rnd = (self.rand_next("BtlCmd_GenerateEndOfBattleItem") % 100) as i32;
                // (u32 level - 1) / 10, truncated to u8.
                let mut level = (self.party_mon_get(BATTLER_US, i, MON_DATA_LEVEL).wrapping_sub(1) / 10) as u8;
                if level as i32 >= c2::COMMON_PICKUP_ENTRIES + 1 {
                    level = c2::COMMON_PICKUP_ENTRIES as u8;
                }
                for j in 0..c2::COMMON_PICKUP_ENTRIES {
                    if S_COMMON_PICKUP_RATE[j as usize] as i32 > rnd {
                        let it = S_COMMON_PICKUP_ITEMS[level as usize + j as usize];
                        self.party_mon_set(BATTLER_US, i, MON_DATA_HELD_ITEM, it as u32);
                        break;
                    }
                    if (98..=99).contains(&rnd) {
                        let it = S_RARE_PICKUP_ITEMS[level as usize + (99 - rnd) as usize];
                        self.party_mon_set(BATTLER_US, i, MON_DATA_HELD_ITEM, it as u32);
                        break;
                    }
                }
            }

            if ability as i32 == ABILITY_HONEY_GATHER && species != SPECIES_NONE as u16 && species != SPECIES_EGG as u16 && item == ITEM_NONE as u16 {
                let mut j = 0usize;
                let mut max = 10;
                let level = self.party_mon_get(BATTLER_US, i, MON_DATA_LEVEL) as u8;
                while level as i32 > max {
                    j += 1;
                    max += 10;
                }
                if j >= S_HONEY_GATHER_RATE.len() {
                    self.unsupported("BtlCmd_GenerateEndOfBattleItem: Honey Gather past its table");
                }
                if self.rand_next("BtlCmd_GenerateEndOfBattleItem") % 100 < S_HONEY_GATHER_RATE[j] as u16 {
                    self.party_mon_set(BATTLER_US, i, MON_DATA_HELD_ITEM, ITEM_HONEY as u32);
                }
            }
            i += 1;
        }
        false
    }

    /// `BtlCmd_TrickRoom` (battle_script.c:7859).
    pub(crate) fn btl_cmd_trick_room(&mut self) -> bool {
        self.battle_script_iter(1);
        self.ctx.self_turn_flags[self.ctx.attacker as usize].set_trick_room_activated(1);
        false
    }

    /// `BtlCmd_IfMovedThisTurn` (battle_script.c:7879).
    pub(crate) fn btl_cmd_if_moved_this_turn(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        if self.battler_moved_this_turn(battler) {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_CheckItemHoldEffect` (battle_script.c:7908).
    pub(crate) fn btl_cmd_check_item_hold_effect(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let effect = self.battle_script_read();
        let jump_if_true = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);

        if op == c2::CHECK_HAVE {
            if self.battler_held_item_effect(battler) == effect {
                self.battle_script_iter(jump_if_true);
            }
        } else if self.battler_held_item_effect(battler) != effect {
            self.battle_script_iter(jump_if_true);
        }
        false
    }

    /// `BtlCmd_GetItemHoldEffect` (battle_script.c:7941).
    pub(crate) fn btl_cmd_get_item_hold_effect(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let dst_var = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        let item = self.battler_held_item(battler);
        let v = self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT);
        self.set_script_var(dst_var, v);
        false
    }

    /// `BtlCmd_GetItemEffectParam` (battle_script.c:7968).
    pub(crate) fn btl_cmd_get_item_effect_param(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let dst_var = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        let item = self.battler_held_item(battler);
        let v = self.battle_system_get_item_data(item, ITEM_PARAM_EFFECT_PARAM);
        self.set_script_var(dst_var, v);
        false
    }

    /// `BattleSystem_GetTerrain`, capped at TERRAIN_SPECIAL.
    fn c2_terrain(&self) -> usize {
        let mut terrain = self.battle_system_get_terrain();
        if terrain > c2::TERRAIN_SPECIAL {
            terrain = c2::TERRAIN_SPECIAL;
        }
        terrain as usize
    }

    /// `BtlCmd_TryCamouflage` (battle_script.c:7997).
    pub(crate) fn btl_cmd_try_camouflage(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();
        let attacker = self.ctx.attacker;

        if self.battler_ability(attacker) as i32 == ABILITY_MULTITYPE {
            self.battle_script_iter(jump_on_fail);
            return false;
        }

        let type_ = S_TERRAIN_CAMOUFLAGE_TYPE[self.c2_terrain()] as i32;
        if self.c2_mon_is_not_type(attacker, type_) {
            let a = attacker as usize;
            self.ctx.battle_mons[a].type1 = type_ as u8;
            self.ctx.battle_mons[a].type2 = type_ as u8;
            self.ctx.msg_temp = type_;
        } else {
            self.battle_script_iter(jump_on_fail);
        }
        false
    }

    /// `BtlCmd_GetTerrainMove` (battle_script.c:8036).
    pub(crate) fn btl_cmd_get_terrain_move(&mut self) -> bool {
        self.battle_script_iter(1);
        self.ctx.msg_move_temp = S_TERRAIN_MOVE[self.c2_terrain()] as i32;
        false
    }

    /// `BtlCmd_GetTerrainSecondaryEffect` (battle_script.c:8063).
    pub(crate) fn btl_cmd_get_terrain_secondary_effect(&mut self) -> bool {
        self.battle_script_iter(1);
        self.ctx.side_effect_indirect_flags = S_TERRAIN_SIDE_EFFECT[self.c2_terrain()];
        false
    }

    /// `BtlCmd_CalcNaturalGiftParams` (battle_script.c:8088).
    pub(crate) fn btl_cmd_calc_natural_gift_params(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_invalid_item = self.battle_script_read();
        let attacker = self.ctx.attacker;
        let power = self.battler_natural_gift_power(attacker);
        if power != 0 {
            self.ctx.move_power = power;
            self.ctx.move_type = self.battler_natural_gift_type(attacker);
        } else {
            self.battle_script_iter(jump_invalid_item);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_index_matches_c() {
        assert_eq!(flag_index_c(-1), 1);
        assert_eq!(flag_index_c(0), 1);
        assert_eq!(flag_index_c(3), 8);
        assert_eq!(flag_index_c(31), 1 << 31);
        assert_eq!(flag_index_c(32), 0);
    }

    #[test]
    fn pixel_count() {
        assert_eq!(app_pixel_count(1, 300, 64), 1);
        assert_eq!(app_pixel_count(0, 300, 64), 0);
        assert_eq!(app_pixel_count(150, 300, 64), 32);
        assert_eq!(app_pixel_count(300, 300, 64), 64);
    }
}
