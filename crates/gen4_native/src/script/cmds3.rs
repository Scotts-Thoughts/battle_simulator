//! Port of `src/battle/battle_script.c` (Platinum), lines 8101-12123. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
//!
//! Also here: `BattleScript_CalcMoveDamage` and `BattleScript_CalcPrizeMoney` (static helpers of
//! the same file, earlier in it), `BattleSystem_UseBagItem` (battle_system.c), and the pokemon.c
//! functions the experience task needs (level-ups, stats, friendship, level-up moves), as free
//! functions at the end of the file.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

/// `BattleMessageParams`.
#[derive(Clone, Debug, Default)]
pub struct BattleMessageParams {
    pub id: i32,
    pub tags: i32,
    pub params: [i32; 6],
}

/// `sTrainerClassPrizeMul` (include/data/trainer_class_prize_mul.h), by trainer class.
pub(crate) const S_TRAINER_CLASS_PRIZE_MUL: [u8; 105] = [
    0, 0, 4, 4, 4, 4, 4, 8, 4, 8, 4, 8, 8, 8, 6, 12, 12, 12, 4, 8, 16, 16, 2, 16, 15, 15, 8, 20, 2, 8, 8, 30, 40, 40, 50, 50, 14, 16, 10, 15, 15, 12, 4, 4, 1, 1, 8,
    5, 12, 8, 8, 30, 6, 15, 15, 8, 8, 6, 6, 10, 5, 5, 30, 25, 30, 30, 30, 30, 30, 50, 14, 10, 20, 10, 30, 30, 30, 30, 30, 30, 8, 8, 18, 8, 10, 18, 45, 20, 20, 10,
    30, 30, 30, 30, 30, 25, 25, 0, 10, 0, 0, 0, 0, 0, 0,
];

/// `BTLSCR_MSG_TEMP` (include/battle/btlcmd.h).
const BTLSCR_MSG_TEMP: i32 = 0xFF;
/// `COUNT_ALIVE_BATTLERS` (enum CountAbilityMode, include/battle/battle_lib.h).
const COUNT_ALIVE_BATTLERS: i32 = 8;
/// `LEARNSET_*` (include/struct_defs/species.h).
const LEARNSET_NO_MOVE_TO_LEARN: u16 = 0;
const LEARNSET_MOVE_ALREADY_KNOWN: u16 = 0xFFFE;
const LEARNSET_ALL_SLOTS_FILLED: u16 = 0xFFFF;
const LEARNSET_SENTINEL_ENTRY: u16 = 0xFFFF;
/// `FATEFUL_ENCOUNTER_LOCATION` (src/pokemon.c).
const FATEFUL_ENCOUNTER_LOCATION: u32 = 3002;
/// `gGameLanguage`: the ROM's language, `GAME_LANGUAGE` of the build (LANGUAGE_ENGLISH for the
/// US Platinum the decomp builds).
const G_GAME_LANGUAGE: u32 = 2;
/// `MAX_PC_BOXES` (include/pc_boxes.h).
const MAX_PC_BOXES: i32 = 18;

// enum GetExpTaskState
const SEQ_GET_EXP_START: i32 = 0;
const SEQ_GET_EXP_WAIT_MESSAGE_PRINT: i32 = 1;
const SEQ_GET_EXP_WAIT_MESSAGE_DELAY: i32 = 2;
const SEQ_GET_EXP_GAUGE: i32 = 3;
const SEQ_GET_EXP_WAIT_GAUGE: i32 = 4;
const SEQ_GET_EXP_CHECK_LEVEL_UP: i32 = 5;
const SEQ_GET_EXP_WAIT_LEVEL_UP_EFFECT: i32 = 6;
const SEQ_GET_EXP_WAIT_LEVEL_UP_MESSAGE_PRINT: i32 = 7;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_LOAD_ICON: i32 = 8;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_INIT: i32 = 9;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF: i32 = 10;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF_WAIT: i32 = 11;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_TRUE: i32 = 12;
const SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_TRUE_WAIT: i32 = 13;
const SEQ_GET_EXP_LEVEL_UP_CLEAR: i32 = 14;
const SEQ_GET_EXP_CHECK_LEARN_MOVE: i32 = 15;
const SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT: i32 = 16;
const SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT_WAIT: i32 = 17;
const SEQ_GET_EXP_CANT_LEARN_MORE_MOVES_PRINT: i32 = 18;
const SEQ_GET_EXP_CANT_LEARN_MORE_MOVES_PRINT_WAIT: i32 = 19;
const SEQ_GET_EXP_MAKE_IT_FORGET_PROMPT: i32 = 20;
const SEQ_GET_EXP_MAKE_IT_FORGET_ANSWER: i32 = 21;
const SEQ_GET_EXP_MAKE_IT_FORGET_WAIT: i32 = 22;
const SEQ_GET_EXP_MAKE_IT_FORGET_INPUT_TAKEN: i32 = 23;
const SEQ_GET_EXP_ONE_TWO_POOF: i32 = 24;
const SEQ_GET_EXP_ONE_TWO_POOF_WAIT: i32 = 25;
const SEQ_GET_EXP_FORGOT_HOW_TO_USE: i32 = 26;
const SEQ_GET_EXP_FORGOT_HOW_TO_USE_WAIT: i32 = 27;
const SEQ_GET_EXP_AND_DOTDOTDOT: i32 = 28;
const SEQ_GET_EXP_AND_DOTDOTDOT_WAIT: i32 = 29;
const SEQ_GET_EXP_LEARNED_MOVE: i32 = 30;
const SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED: i32 = 31;
const SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED_WAIT: i32 = 32;
const SEQ_GET_EXP_GIVE_UP_LEARNING_PROMPT: i32 = 33;
const SEQ_GET_EXP_GIVE_UP_LEARNING_ANSWER: i32 = 34;
const SEQ_GET_EXP_GIVE_UP_LEARNING_WAIT: i32 = 35;
const SEQ_GET_EXP_LEARNED_MOVE_WAIT: i32 = 36;
const SEQ_GET_EXP_CHECK_DONE: i32 = 37;
const SEQ_GET_EXP_DONE: i32 = 38;

// enum GetExpTaskDataIndex
const GET_EXP_MSG_INDEX: usize = 0;
const GET_EXP_MSG_DELAY: usize = 1;
const GET_EXP_LEARNSET_INDEX: usize = 2;
const GET_EXP_NEW_EXP: usize = 3;
const GET_EXP_MOVE: usize = 4;
const GET_EXP_MOVE_SLOT: usize = 5;
const GET_EXP_PARTY_SLOT: usize = 6;

/// What `BattleMessage_Make` puts in a message parameter.
#[derive(Copy, Clone)]
enum Tag {
    Battler,
    Name,
    Move,
    Stat,
    Item,
    Num,
    TrName,
    TrClass,
    Ability,
    Type,
    Poke,
    Poffin,
    Status,
    Flavor,
    Raw,
}

impl<'e> Battle<'e> {
    /// `BtlCmd_TryPluck` (battle_script.c:8116).
    pub(crate) fn btl_cmd_try_pluck(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_sticky_hold = self.battle_script_read();
        let jump_no_effect = self.battle_script_read();

        let def = self.ctx.defender as usize;
        if self.ctx.battle_mons[def].held_item != 0 && self.battler_ignorable_ability(self.ctx.attacker, self.ctx.defender, ABILITY_STICKY_HOLD) {
            self.battle_script_iter(jump_sticky_hold);
        } else if (self.ctx.battle_mons[def].held_item != 0 && self.ctx.battle_mons[def].move_effects_data.custap_berry() != 0)
            || !self.battle_system_pluck_berry(self.ctx.defender)
        {
            self.battle_script_iter(jump_no_effect);
        }

        false
    }

    /// `BtlCmd_TryFling` (battle_script.c:8144).
    pub(crate) fn btl_cmd_try_fling(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effect = self.battle_script_read();

        if !self.battle_system_fling_item(self.ctx.attacker) {
            self.battle_script_iter(jump_no_effect);
        }

        false
    }

    /// `BtlCmd_YesNoMenu` (battle_script.c:8166).
    pub(crate) fn btl_cmd_yes_no_menu(&mut self) -> bool {
        self.battle_script_iter(1);
        let type_ = self.battle_script_read();

        self.client_show_yes_no_menu(BATTLER_US, 0, type_, 0, 0);

        false
    }

    /// `BtlCmd_WaitYesNoResult` (battle_script.c:8192).
    pub(crate) fn btl_cmd_wait_yes_no_result(&mut self) -> bool {
        let input = self.battle_context_io_buffer_val(0);

        if input != 0 {
            self.battle_script_iter(1);
            let jump_if_yes = self.battle_script_read();
            let jump_if_no = self.battle_script_read();

            if input as i32 == PLAYER_INPUT_CANCEL {
                self.battle_script_iter(jump_if_no);
            } else {
                self.battle_script_iter(jump_if_yes);
            }

            // BattleSystem_Record: recording
        }

        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_ChoosePokemonMenu` (battle_script.c:8221).
    pub(crate) fn btl_cmd_choose_pokemon_menu(&mut self) -> bool {
        self.battle_system_get_max_battlers(); // must stay to match
        self.battle_script_iter(1);

        self.client_show_party_menu(BATTLER_US, 0, 0, 6);
        self.ctx.switched_mon = BATTLER_US;

        false
    }

    /// `BtlCmd_WaitPokemonMenuResult` (battle_script.c:8249).
    pub(crate) fn btl_cmd_wait_pokemon_menu_result(&mut self) -> bool {
        let input = self.battle_context_io_buffer_val(0);

        if input != 0 {
            self.battle_script_iter(1);
            let jump_if_cancel = self.battle_script_read();

            if input as i32 == PLAYER_INPUT_CANCEL {
                self.battle_script_iter(jump_if_cancel);
            } else {
                self.ctx.switched_party_slot[BATTLER_US as usize] = input.wrapping_sub(1);
            }
        }

        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_SetLinkBattleResult` (battle_script.c:8276).
    pub(crate) fn btl_cmd_set_link_battle_result(&mut self) -> bool {
        self.battle_script_iter(1);

        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_LINK != 0 {
            // BattleController_EmitSubmitResult: link
        }

        false
    }

    /// `BtlCmd_CheckStealthRock` (battle_script.c:8302).
    pub(crate) fn btl_cmd_check_stealth_rock(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_no_effect = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let side = self.battle_system_get_battler_side(battler) as usize;
        let type1 = self.battle_mon_get(battler, BATTLEMON_TYPE_1);
        let type2 = self.battle_mon_get(battler, BATTLEMON_TYPE_2);

        if self.ctx.side_conditions_mask[side] & SIDE_CONDITION_STEALTH_ROCK as u32 != 0 && self.ctx.battle_mons[battler as usize].cur_hp != 0 {
            match self.battle_system_type_matchup_multiplier(TYPE_ROCK as u8, type1 as u8, type2 as u8) {
                TYPE_MULTI_QUADRUPLE_DAMAGE => self.ctx.hp_calc_temp = 2,
                TYPE_MULTI_DOUBLE_DAMAGE => self.ctx.hp_calc_temp = 4,
                TYPE_MULTI_BASE_DAMAGE => self.ctx.hp_calc_temp = 8,
                TYPE_MULTI_HALF_DAMAGE => self.ctx.hp_calc_temp = 16,
                TYPE_MULTI_QUARTER_DAMAGE => self.ctx.hp_calc_temp = 32,
                TYPE_MULTI_IMMUNE => {
                    self.battle_script_iter(jump_no_effect);
                    return false;
                }
                _ => {} // GF_ASSERT(FALSE)
            }

            let max_hp = self.ctx.battle_mons[battler as usize].max_hp;
            let divisor = self.ctx.hp_calc_temp;
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_mul(u32::MAX) as i32, divisor);
        } else {
            self.battle_script_iter(jump_no_effect);
        }

        false
    }

    /// `BtlCmd_CheckEffectActivation` (battle_script.c:8363).
    pub(crate) fn btl_cmd_check_effect_activation(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effect = self.battle_script_read();

        let chance = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].effect_chance as u16;
        let effect_chance: u16 = if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_SERENE_GRACE { chance * 2 } else { chance };

        // GF_ASSERT(effectChance != 0)

        if self.rand_next("BtlCmd_CheckEffectActivation") % 100 < effect_chance && self.ctx.battle_mons[self.ctx.side_effect_mon as usize].cur_hp != 0 {
            return false;
        }

        self.battle_script_iter(jump_no_effect);
        false
    }

    /// `BtlCmd_CheckChatterActivation` (battle_script.c:8397).
    pub(crate) fn btl_cmd_check_chatter_activation(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effect = self.battle_script_read();

        let atk = self.ctx.attacker as usize;
        let def = self.ctx.defender as usize;
        if self.ctx.battle_mons[atk].species as i32 == SPECIES_CHATOT
            && self.ctx.battle_mons[def].cur_hp != 0
            && self.ctx.battle_mons[atk].status_volatile & VOLATILE_CONDITION_TRANSFORM as u32 == 0
        {
            let chatter: i32;
            if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING == 0 {
                // Sound_GetChatterActivationParameter(BattleSystem_GetChatotCry(...)): the
                // recorded cry's sound data is not in the port.
                self.unsupported("Chatter's effect chance from Chatot's recorded cry");
            } else {
                chatter = self.battle_system_get_recorded_chatter(self.ctx.attacker) as i32;
            }

            let effect_chance: u16 = match chatter {
                1 => 10,
                2 => 30,
                _ => 0,
            };

            if self.rand_next("BtlCmd_CheckChatterActivation") % 100 > effect_chance {
                self.battle_script_iter(jump_no_effect);
            }
        } else {
            self.battle_script_iter(jump_no_effect);
        }

        false
    }

    /// `BattleSystem_GetRecordedChatter` (battle_system.c).
    fn battle_system_get_recorded_chatter(&self, battler: i32) -> u8 {
        let t = self.bs.battle_type;
        let b = battler as usize & 3;
        if t & u::BATTLE_TYPE_2vs2 != 0 || (t & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_THEM != 0) {
            self.bs.tail.recorded_chatter[b]
        } else if t & u::BATTLE_TYPE_DOUBLES != 0 {
            self.bs.tail.recorded_chatter[b & 1]
        } else {
            self.bs.tail.recorded_chatter[b]
        }
    }

    /// `BtlCmd_GetCurrentMoveData` (battle_script.c:8451).
    pub(crate) fn btl_cmd_get_current_move_data(&mut self) -> bool {
        self.battle_script_iter(1);
        let param = self.battle_script_read();

        let entry = self.ctx.ai_context.move_table[self.ctx.move_cur as usize];
        self.ctx.calc_temp = move_table_get(&entry, param, self) as i32;

        false
    }

    /// `BtlCmd_SetMosaic` (battle_script.c:8473).
    pub(crate) fn btl_cmd_set_mosaic(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let param = self.battle_script_read();
        let wait = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitSetMosaic

        false
    }

    /// `BtlCmd_ChangeForm` (battle_script.c:8496).
    pub(crate) fn btl_cmd_change_form(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitChangeWeatherForm

        false
    }

    /// `BtlCmd_SetBattleBackground` (battle_script.c:8514).
    pub(crate) fn btl_cmd_set_battle_background(&mut self) -> bool {
        self.battle_script_iter(1);

        // display: BattleController_EmitUpdateBG

        false
    }

    /// `BtlCmd_UseBagItem` (battle_script.c:8533).
    pub(crate) fn btl_cmd_use_bag_item(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let slot = self.ctx.selected_party_slot[battler as usize] as i32;
        let item = self.ctx.msg_item_temp;
        self.battle_system_use_bag_item(battler, slot, 0, item);

        false
    }

    /// `BtlCmd_TryEscape` (battle_script.c:8555).
    pub(crate) fn btl_cmd_try_escape(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_on_fail = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);

        if self.battler_can_escape(battler) {
            self.battle_script_iter(jump_on_fail);
        }

        false
    }

    /// `BtlCmd_ShowBattleStartPartyGauge` (battle_script.c:8580).
    pub(crate) fn btl_cmd_show_battle_start_party_gauge(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitShowBattleStartPartyGauge

        false
    }

    /// `BtlCmd_HideBattleStartPartyGauge` (battle_script.c:8601).
    pub(crate) fn btl_cmd_hide_battle_start_party_gauge(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitHideBattleStartPartyGauge

        false
    }

    /// `BtlCmd_ShowPartyGauge` (battle_script.c:8622).
    pub(crate) fn btl_cmd_show_party_gauge(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitShowPartyGauge

        false
    }

    /// `BtlCmd_HidePartyGauge` (battle_script.c:8643).
    pub(crate) fn btl_cmd_hide_party_gauge(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitHidePartyGauge

        false
    }

    /// `BtlCmd_LoadPartyGaugeGraphics` (battle_script.c:8661).
    pub(crate) fn btl_cmd_load_party_gauge_graphics(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitLoadPartyGaugeGraphics

        false
    }

    /// `BtlCmd_FreePartyGaugeGraphics` (battle_script.c:8676).
    pub(crate) fn btl_cmd_free_party_gauge_graphics(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitFreePartyGaugeGraphics

        false
    }

    /// `BtlCmd_IncrementGameRecord` (battle_script.c:8684).
    pub(crate) fn btl_cmd_increment_game_record(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let battler_type = self.battle_script_read();
        let record = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // game record: BattleController_EmitIncrementRecord

        false
    }

    /// `BtlCmd_RestoreSprite` (battle_script.c:8708).
    pub(crate) fn btl_cmd_restore_sprite(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitRestoreSprite

        false
    }

    /// `BtlCmd_TriggerAbilityOnHit` (battle_script.c:8733).
    pub(crate) fn btl_cmd_trigger_ability_on_hit(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effect = self.battle_script_read();

        let mut script_temp = self.ctx.script_temp;
        let triggered = self.battle_system_trigger_ability_on_hit(&mut script_temp);
        self.ctx.script_temp = script_temp;
        if !triggered {
            self.battle_script_iter(jump_no_effect);
        }

        false
    }

    /// `BtlCmd_SpriteToOAM` (battle_script.c:8755).
    pub(crate) fn btl_cmd_sprite_to_oam(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();

        self.battle_script_iter(1);
        let battler = self.battle_script_read();

        match battler {
            BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display: BattleController_EmitSpriteToOAM for each
            _ => {
                let i = self.battle_script_battler(battler);
                // display: BattleController_EmitSpriteToOAM
            }
        }

        false
    }

    /// `BtlCmd_OAMToSprite` (battle_script.c:8800).
    pub(crate) fn btl_cmd_oam_to_sprite(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();

        self.battle_script_iter(1);
        let battler = self.battle_script_read();

        match battler {
            BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display: BattleController_EmitOAMToSprite for each
            _ => {
                let i = self.battle_script_battler(battler);
                // display: BattleController_EmitOAMToSprite
            }
        }

        false
    }

    /// The `aliveMons` sum of `BtlCmd_CheckBlackOut` over one party.
    fn black_out_alive_mons(&self, party: usize) -> u32 {
        let mut alive_mons = 0u32;
        let p = &self.parties[party];
        for i in 0..p.count.clamp(0, 6) as usize {
            let mon = &p.mons[i];
            let species = mon.get_value(self.engine, MON_DATA_SPECIES_OR_EGG) as i32;
            if species != SPECIES_NONE && species != SPECIES_EGG {
                alive_mons = alive_mons.wrapping_add(mon.get_value(self.engine, MON_DATA_HP));
            }
        }
        alive_mons
    }

    /// `BtlCmd_CheckBlackOut` (battle_script.c:8846).
    pub(crate) fn btl_cmd_check_black_out(&mut self) -> bool {
        let mut alive_mons = 0u32;

        self.battle_script_iter(1);

        let in_battler = self.battle_script_read();
        let jump_if_white_out = self.battle_script_read();
        let battle_type = self.battle_system_get_battle_type();
        let battler = self.battle_script_battler(in_battler);

        if battle_type & u::BATTLE_TYPE_2vs2 != 0 || (battle_type & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_side(battler) != 0) {
            let party1 = self.party_index(battler);
            let partner = self.battle_system_get_partner(battler);
            let party2 = self.party_index(partner);

            alive_mons = alive_mons.wrapping_add(self.black_out_alive_mons(party1));

            // Don't consider the second slot if we have a partner
            if !(battle_type == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER || battle_type == u::BATTLE_TYPE_AI_PARTNER)
                || self.battle_system_get_battler_side(battler) as i32 != BATTLER_US
                || self.battle_system_get_battler_type(battler) as i32 != BATTLER_PLAYER_2
            {
                alive_mons = alive_mons.wrapping_add(self.black_out_alive_mons(party2));
            }

            if alive_mons == 0 {
                self.battle_script_iter(jump_if_white_out);
            }
        } else {
            let party = self.party_index(battler);
            alive_mons = alive_mons.wrapping_add(self.black_out_alive_mons(party));

            if alive_mons == 0 {
                self.battle_script_iter(jump_if_white_out);
            }
        }

        false
    }

    /// `BtlCmd_BoostRandomStatBy2` (battle_script.c:8932).
    pub(crate) fn btl_cmd_boost_random_stat_by2(&mut self) -> bool {
        let mut stats = [0i32; BATTLE_STAT_MAX as usize];

        self.battle_script_iter(1);
        let jump_no_valid_boosts = self.battle_script_read();
        let mut valid_stats = 0i32;

        let def = self.ctx.defender as usize;
        for i in BATTLE_STAT_ATTACK..BATTLE_STAT_MAX {
            if (self.ctx.battle_mons[def].stat_boosts[i as usize] as i32) < MAX_STAT_STAGE {
                stats[valid_stats as usize] = i - 1;
                valid_stats += 1;
            }
        }

        if valid_stats != 0 {
            let r = self.rand_next("BtlCmd_BoostRandomStatBy2") as i32 % valid_stats;
            self.ctx.side_effect_direct_flags = (MOVE_SUBSCRIPT_PTR_ATTACK_UP_2_STAGES + stats[r as usize]) as u32;
            self.ctx.side_effect_direct_flags |= MOVE_SIDE_EFFECT_TO_DEFENDER as u32;
        } else {
            self.battle_script_iter(jump_no_valid_boosts);
        }

        false
    }

    /// `BtlCmd_RemoveItem` (battle_script.c:8972).
    pub(crate) fn btl_cmd_remove_item(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let b = battler as usize;
        self.ctx.recycle_item[b] = self.ctx.battle_mons[b].held_item;
        self.ctx.battle_mons[b].held_item = ITEM_NONE as u16;

        self.battle_mon_copy_to_party(battler);

        false
    }

    /// `BtlCmd_TryRecycle` (battle_script.c:9000).
    pub(crate) fn btl_cmd_try_recycle(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_recyclable_item = self.battle_script_read();

        let atk = self.ctx.attacker as usize;
        if self.ctx.recycle_item[atk] != 0 {
            self.ctx.msg_item_temp = self.ctx.recycle_item[atk] as i32;
            self.ctx.recycle_item[atk] = ITEM_NONE as u16;
        } else {
            self.battle_script_iter(jump_no_recyclable_item);
        }

        false
    }

    /// `BtlCmd_TriggerHeldItemOnHit` (battle_script.c:9025).
    pub(crate) fn btl_cmd_trigger_held_item_on_hit(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effects = self.battle_script_read();

        let mut script_temp = self.ctx.script_temp;
        let triggered = self.battle_system_trigger_held_item_on_hit(&mut script_temp);
        self.ctx.script_temp = script_temp;
        if !triggered {
            self.battle_script_iter(jump_no_effects);
        }

        false
    }

    /// `BtlCmd_PrintBattleResultMessage` (battle_script.c:9044).
    pub(crate) fn btl_cmd_print_battle_result_message(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitResultMessage

        false
    }

    /// `BtlCmd_PrintEscapeMessage` (battle_script.c:9059).
    pub(crate) fn btl_cmd_print_escape_message(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitEscapeMessage

        false
    }

    /// `BtlCmd_PrintForfeitMessage` (battle_script.c:9074).
    pub(crate) fn btl_cmd_print_forfeit_message(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitForfeitMessage

        false
    }

    /// `BtlCmd_CheckHoldOnWith1HP` (battle_script.c:9098).
    pub(crate) fn btl_cmd_check_hold_on_with1_hp(&mut self) -> bool {
        let mut endure = false;

        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let item_effect = self.battler_held_item_effect(battler);
        let item_power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_ALL);

        if item_effect == HOLD_EFFECT_MAYBE_ENDURE && (self.rand_next("BtlCmd_CheckHoldOnWith1HP") as i32 % 100) < item_power {
            endure = true;
        }

        let b = battler as usize;
        if item_effect == HOLD_EFFECT_ENDURE && self.ctx.battle_mons[b].cur_hp as u32 == self.ctx.battle_mons[b].max_hp {
            endure = true;
        }

        if endure && self.ctx.battle_mons[b].cur_hp.wrapping_add(self.ctx.hp_calc_temp) <= 0 {
            self.ctx.hp_calc_temp = self.ctx.battle_mons[b].cur_hp.wrapping_sub(1).wrapping_mul(-1);
            self.ctx.move_status_flags |= MOVE_STATUS_ENDURED_ITEM as u32;
        }

        false
    }

    /// `BtlCmd_TryRestoreStatusOnSwitch` (battle_script.c:9139).
    pub(crate) fn btl_cmd_try_restore_status_on_switch(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_no_status_restore = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let b = battler as usize;
        if self.ctx.battle_mons[b].cur_hp != 0 && self.ctx.selected_party_slot[b] != 6 {
            let slot = self.ctx.selected_party_slot[b] as i32;
            let ability = self.party_mon_get(battler, slot, MON_DATA_ABILITY) as i32;
            let status = self.party_mon_get(battler, slot, MON_DATA_STATUS) as i32;

            if self.ctx.battle_mons[b].ability as i32 != ABILITY_NATURAL_CURE && !self.ability_forbids_status(ability, status) {
                self.battle_script_iter(jump_no_status_restore);
            }
        } else {
            self.battle_script_iter(jump_no_status_restore);
        }

        false
    }

    /// `BtlCmd_CheckSubstitute` (battle_script.c:9173).
    pub(crate) fn btl_cmd_check_substitute(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let jump_sub_active = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler) as usize;
        if self.ctx.battle_mons[battler].status_volatile & VOLATILE_CONDITION_SUBSTITUTE as u32 != 0
            || self.ctx.self_turn_flags[battler].status_flags & SELF_TURN_FLAG_SUBSTITUTE_HIT != 0
        {
            self.battle_script_iter(jump_sub_active);
        }

        false
    }

    /// `BtlCmd_CheckIgnoreWeather` (battle_script.c:9195).
    pub(crate) fn btl_cmd_check_ignore_weather(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_if_active = self.battle_script_read();

        if self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) != 0
            || self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) != 0
        {
            self.battle_script_iter(jump_if_active);
        }

        false
    }

    /// `BtlCmd_SetRandomTarget` (battle_script.c:9218).
    pub(crate) fn btl_cmd_set_random_target(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        self.ctx.defender = self.battle_system_random_opponent(battler);

        false
    }

    /// `BtlCmd_TriggerHeldItemOnPivotMove` (battle_script.c:9239).
    pub(crate) fn btl_cmd_trigger_held_item_on_pivot_move(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_no_effects = self.battle_script_read();

        let mut script_temp = self.ctx.script_temp;
        let triggered = self.battle_system_trigger_held_item_on_pivot_move(&mut script_temp);
        self.ctx.script_temp = script_temp;
        if !triggered {
            self.battle_script_iter(jump_no_effects);
        }

        false
    }

    /// `BtlCmd_RefreshSprite` (battle_script.c:9262).
    pub(crate) fn btl_cmd_refresh_sprite(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitRefreshSprite

        false
    }

    /// `BtlCmd_PlayMoveHitSound` (battle_script.c:9283).
    pub(crate) fn btl_cmd_play_move_hit_sound(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // sound: BattleController_EmitPlayMoveHitSoundEffect

        false
    }

    /// `BtlCmd_PlayBGM` (battle_script.c:9305).
    pub(crate) fn btl_cmd_play_bgm(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let bgm_id = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        // sound: BattleController_EmitPlayMusic

        false
    }

    /// `BtlCmd_CheckSafariGameDone` (battle_script.c:9327).
    pub(crate) fn btl_cmd_check_safari_game_done(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_not_over = self.battle_script_read();

        let not_full = if self.battle_system_get_party_count(BATTLER_US) != MAX_PARTY_SIZE {
            true
        } else {
            // PCBoxes_FirstEmptyBox(battleSys->pcBoxes) != MAX_PC_BOXES
            self.unsupported("the Safari Zone with a full party (the PC boxes)");
        };
        if not_full && self.bs.tail.safari_balls != 0 {
            self.battle_script_iter(jump_not_over);
        }

        false
    }

    /// `BtlCmd_WaitTime` (battle_script.c:9353). The wait is over at once: the game repeats the
    /// command (cursor back two words) once a frame until `waitCounter` reaches the wait, then
    /// clears the counter and goes on; nothing else of the battle runs in the meantime.
    pub(crate) fn btl_cmd_wait_time(&mut self) -> bool {
        self.battle_script_iter(1);
        let wait = self.battle_script_read();

        let inc = if self.bs.battle_type & u::BATTLE_TYPE_LINK != 0 && self.bs.tail.battle_status_mask & u::BATTLE_STATUS_RECORDING == 0 { 2 } else { 1 };

        // if (wait > waitCounter) { Iter(-2); waitCounter += inc; } else { waitCounter = 0; }
        self.ctx.wait_counter = 0;

        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_CheckCurMoveIsType` (battle_script.c:9388).
    pub(crate) fn btl_cmd_check_cur_move_is_type(&mut self) -> bool {
        self.battle_script_iter(1);
        let type_ = self.battle_script_read();
        let jump_if_type = self.battle_script_read();

        if self.ctx.ai_context.move_table[self.ctx.move_cur as usize].type_ as i32 == type_ {
            self.battle_script_iter(jump_if_type);
        }

        false
    }

    /// `BtlCmd_LoadArchivedMonData` (battle_script.c:9414).
    pub(crate) fn btl_cmd_load_archived_mon_data(&mut self) -> bool {
        self.battle_script_iter(1);
        let species = self.battle_script_read();
        let form_var = self.battle_script_read();
        let personal_param = self.battle_script_read();

        let form = self.script_var(form_var);
        self.ctx.calc_temp = self.species_data_get_form_value(species, form, personal_param);

        false
    }

    /// `BtlCmd_RefreshMonData` (battle_script.c:9438).
    pub(crate) fn btl_cmd_refresh_mon_data(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let slot = self.ctx.selected_party_slot[battler as usize] as i32;
        self.battle_system_reload_pokemon(battler, slot);

        false
    }

    /// `BtlCmd_End` (battle_script.c:9459).
    pub(crate) fn btl_cmd_end(&mut self) -> bool {
        self.ctx.set_battle_progress_flag(1);
        self.battle_system_pop_script()
    }

    // BattleScript_Read, _Iter, _Jump, _Call and _VarAddress are in script/mod.rs.

    /// The client's answer to the server (`SendMessage(COMM_RECIPIENT_SERVER, ...)` of an int):
    /// four bytes into the battler's I/O buffer, when it is empty.
    fn exp_task_io_answer(&mut self, battler: i32, value: i32) {
        let b = battler as usize & 3;
        if self.ctx.io_buffer[b][0] == 0 {
            self.ctx.io_buffer[b][..4].copy_from_slice(&value.to_le_bytes());
        }
    }

    /// `BattleScript_GetExpTask` (battle_script.c:9685), run to the end where it is started:
    /// `BtlCmd_StartGetExpTask` starts it at `SEQ_GET_EXP_START` with
    /// `tmpData[GET_EXP_PARTY_SLOT] = 0`; this runs every state in turn (a wait on a message, a
    /// key press or the clients is over at once) to `SEQ_GET_EXP_DONE`, which sets
    /// `battleCtx->taskData` to NULL. The player's answers to "Make it forget another move?" and
    /// the forget-move menu come from the controller ([`Battle::controller_learn_move`]): a slot
    /// is "yes" then that slot; `None` is "no", then "yes" to giving up on the move.
    pub(crate) fn battle_script_get_exp_task(&mut self) {
        let mut seq_num = SEQ_GET_EXP_START;
        let mut tmp_data = [0i32; 7];
        tmp_data[GET_EXP_PARTY_SLOT] = 0;
        // The controller's answer for the move being asked about.
        let mut learn_answer: Option<u8> = None;
        let battle_type = self.battle_system_get_battle_type();
        let engine = self.engine;

        loop {
            let battler = (self.ctx.fainted_mon >> 1 & 1) as usize; // init to the side with the fainted mon
            let mut exp_battler = 0i32;
            // `mon` is BattleSystem_GetPartyPokemon(battleSys, expBattler = 0, slot).
            let mon_party = self.party_index(0);

            // Figure out which mon we're working on
            let mut slot = tmp_data[GET_EXP_PARTY_SLOT];
            while slot < self.battle_system_get_party_count(exp_battler) {
                let item = self.parties[mon_party].mons[slot as usize].get_value(engine, MON_DATA_HELD_ITEM) as i32;
                let item_effect = self.item_load_param(item, ITEM_PARAM_HOLD_EFFECT);

                if item_effect == HOLD_EFFECT_EXP_SHARE || self.ctx.side_get_exp_mask[battler] & flag_index(slot) != 0 {
                    break;
                }
                slot += 1;
            }

            if slot == self.battle_system_get_party_count(exp_battler) {
                seq_num = SEQ_GET_EXP_DONE;
            } else if battle_type & u::BATTLE_TYPE_DOUBLES != 0 && battle_type & u::BATTLE_TYPE_AI == 0 && self.ctx.selected_party_slot[2] as i32 == slot {
                exp_battler = 2;
            }

            let s = slot.clamp(0, 5) as usize;
            let active = self.ctx.selected_party_slot[exp_battler as usize] as i32 == slot;

            match seq_num {
                SEQ_GET_EXP_START => {
                    let item = self.parties[mon_party].mons[s].get_value(engine, MON_DATA_HELD_ITEM) as i32;
                    let item_effect = self.item_load_param(item, ITEM_PARAM_HOLD_EFFECT);
                    let mon_hp = self.parties[mon_party].mons[s].get_value(engine, MON_DATA_HP);

                    // Declare victory if all wild mons have been defeated
                    if battle_type & u::BATTLE_TYPE_TRAINER == 0
                        && self.ctx.battle_mons[BATTLER_ENEMY_1 as usize].cur_hp.wrapping_add(self.ctx.battle_mons[BATTLER_ENEMY_2 as usize].cur_hp) == 0
                        && mon_hp != 0
                        && self.ctx.exp_jingle_played == 0
                    {
                        // sound: Sound_PlayBGM(VICTORY_WILD_POKEMON_sseq)
                        self.ctx.exp_jingle_played = 1;
                        // sound: BattleSystem_SetRedHPSoundFlag(battleSys, 2)
                    }

                    let mut total_exp: u32 = 0;
                    // display: msg.id = BattleStrings_Text_PokemonGainedExpPoints

                    if mon_hp != 0 && self.parties[mon_party].mons[s].get_value(engine, MON_DATA_LEVEL) as i32 != MAX_POKEMON_LEVEL {
                        if self.ctx.side_get_exp_mask[battler] & flag_index(slot) != 0 {
                            total_exp = self.ctx.gained_exp as u32;
                        }

                        if item_effect == HOLD_EFFECT_EXP_SHARE {
                            total_exp = total_exp.wrapping_add(self.ctx.shared_exp as u32);
                        }

                        if item_effect == HOLD_EFFECT_EXP_UP {
                            total_exp = total_exp.wrapping_mul(150) / 100;
                        }

                        if battle_type & u::BATTLE_TYPE_TRAINER != 0 {
                            total_exp = total_exp.wrapping_mul(150) / 100;
                        }

                        if !self.battle_system_pokemon_is_ot(&self.parties[mon_party].mons[s]) {
                            if self.parties[mon_party].mons[s].get_value(engine, MON_DATA_LANGUAGE) != G_GAME_LANGUAGE {
                                total_exp = total_exp.wrapping_mul(170) / 100;
                            } else {
                                total_exp = total_exp.wrapping_mul(150) / 100;
                            }
                            // display: msg.id = BattleStrings_Text_PokemonGainedABoostedExpPoints
                        }

                        let mut new_exp = self.parties[mon_party].mons[s].get_value(engine, MON_DATA_EXPERIENCE);
                        // tmpData[GET_EXP_NEW_EXP] = newExp - Pokemon_GetCurrentLevelBaseExp(mon): for the gauge (display)
                        new_exp = new_exp.wrapping_add(total_exp);

                        if active {
                            self.ctx.battle_mons[exp_battler as usize].exp = new_exp;
                        }

                        self.parties[mon_party].mons[s].set_value(engine, MON_DATA_EXPERIENCE, new_exp);
                        let fainted = self.ctx.fainted_mon as usize;
                        let species = self.ctx.battle_mons[fainted].species as i32;
                        let form = self.ctx.battle_mons[fainted].form_num() as i32;
                        let party = self.party_index(exp_battler);
                        self.battle_script_calc_effort_values(party, slot, species, form);
                    }

                    if total_exp != 0 {
                        // display: BattleMessage_Print "{0} gained {1} Exp. Points!"
                        tmp_data[GET_EXP_MSG_DELAY] = 30 / 4;
                        seq_num += 1;
                    } else {
                        seq_num = SEQ_GET_EXP_CHECK_DONE;
                    }
                }

                // Waits on the message printer and the delay counter: over at once.
                SEQ_GET_EXP_WAIT_MESSAGE_PRINT => seq_num += 1,
                SEQ_GET_EXP_WAIT_MESSAGE_DELAY => {
                    tmp_data[GET_EXP_MSG_DELAY] = 0;
                    seq_num += 1;
                }

                SEQ_GET_EXP_GAUGE => {
                    // Only animate the gauge for an active battler
                    if active {
                        // display: BattleController_EmitUpdateExpGauge
                        tmp_data[GET_EXP_NEW_EXP] = 0;
                        seq_num += 1;
                    } else {
                        seq_num = SEQ_GET_EXP_CHECK_LEVEL_UP;
                    }
                }

                SEQ_GET_EXP_WAIT_GAUGE => {
                    if self.battle_io_queue_is_empty() {
                        seq_num += 1;
                    }
                }

                SEQ_GET_EXP_CHECK_LEVEL_UP => {
                    if pokemon_should_level_up(engine, &mut self.parties[mon_party].mons[s]) {
                        // Only play the special level-up animation for an active battler
                        // display: BattleController_EmitPlayStatusEffect, EmitPlayLevelUpAnimation
                        seq_num = SEQ_GET_EXP_WAIT_LEVEL_UP_EFFECT;
                    } else {
                        seq_num = SEQ_GET_EXP_CHECK_DONE;
                    }
                }

                SEQ_GET_EXP_WAIT_LEVEL_UP_EFFECT => {
                    if self.battle_io_queue_is_empty() {
                        let level = self.parties[mon_party].mons[s].get_value(engine, MON_DATA_LEVEL);

                        // Cache the stats from the previous level for later: display (the level-up
                        // summary). The game also leaves battleCtx->tmpData pointing at that freed
                        // heap block.

                        let map_id = self.battle_system_get_map_header() as u16;
                        pokemon_update_friendship(engine, &mut self.parties[mon_party].mons[s], FRIENDSHIP_EVENT_LEVEL_UP as u8, map_id);
                        if engine.rom.game.hgss() {
                            // HeartGold/SoulSilver: ApplyMonMoodModifier(mon, 0), +40 mood.
                            self.parties[mon_party].mons[s].apply_mood_modifier(engine, 40);
                        }
                        pokemon_calc_stats(engine, &mut self.parties[mon_party].mons[s]);

                        if active {
                            let sel = self.ctx.selected_party_slot[exp_battler as usize] as i32;
                            self.battle_system_reload_pokemon(exp_battler, sel);
                        }

                        self.ctx.level_up_mons |= flag_index(slot) as u8;
                        // display: BattleController_EmitRefreshHPGauge, "{0} grew to Lv. {1}!"
                        self.emit(native_core::Event::LevelUp { level: level as u8 });
                        seq_num = SEQ_GET_EXP_WAIT_LEVEL_UP_MESSAGE_PRINT;
                    }
                }

                SEQ_GET_EXP_WAIT_LEVEL_UP_MESSAGE_PRINT => {
                    seq_num = SEQ_GET_EXP_LEVEL_UP_SUMMARY_LOAD_ICON;
                    tmp_data[GET_EXP_LEARNSET_INDEX] = 0;
                }

                // display: the level-up summary window (party icon, stat differences, new stats),
                // closed by a key press.
                SEQ_GET_EXP_LEVEL_UP_SUMMARY_LOAD_ICON => {
                    if !active {
                        self.battle_script_load_party_level_up_icon((), &Pokemon::default());
                    }
                    seq_num = SEQ_GET_EXP_LEVEL_UP_SUMMARY_INIT;
                }
                SEQ_GET_EXP_LEVEL_UP_SUMMARY_INIT => seq_num = SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF,
                SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF => seq_num = SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF_WAIT,
                SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_TRUE => seq_num = SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_TRUE_WAIT,
                SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_DIFF_WAIT | SEQ_GET_EXP_LEVEL_UP_SUMMARY_PRINT_TRUE_WAIT => seq_num += 1,
                SEQ_GET_EXP_LEVEL_UP_CLEAR => {
                    if !active {
                        self.battle_script_free_party_level_up_icon(());
                    }
                    seq_num = SEQ_GET_EXP_CHECK_LEARN_MOVE;
                }

                SEQ_GET_EXP_CHECK_LEARN_MOVE => {
                    let mut move_: u16 = 0;
                    let r = pokemon_level_up_move(engine, &mut self.parties[mon_party].mons[s], &mut tmp_data[GET_EXP_LEARNSET_INDEX], &mut move_);
                    match r {
                        // go to the next move possibly learnable for a given level
                        LEARNSET_MOVE_ALREADY_KNOWN => {}
                        LEARNSET_NO_MOVE_TO_LEARN => seq_num = SEQ_GET_EXP_GAUGE,
                        LEARNSET_ALL_SLOTS_FILLED => {
                            tmp_data[GET_EXP_MOVE] = move_ as i32;
                            seq_num = SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT;
                        }
                        _ => {
                            if active {
                                let sel = self.ctx.selected_party_slot[exp_battler as usize] as i32;
                                self.battle_system_reload_pokemon(exp_battler, sel);
                            }
                            // display: "{0} learned {1}!"
                            seq_num = SEQ_GET_EXP_LEARNED_MOVE_WAIT;
                        }
                    }
                }

                // display: the messages
                SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT | SEQ_GET_EXP_CANT_LEARN_MORE_MOVES_PRINT => seq_num += 1,
                SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT_WAIT
                | SEQ_GET_EXP_CANT_LEARN_MORE_MOVES_PRINT_WAIT
                | SEQ_GET_EXP_ONE_TWO_POOF_WAIT
                | SEQ_GET_EXP_FORGOT_HOW_TO_USE_WAIT
                | SEQ_GET_EXP_AND_DOTDOTDOT_WAIT
                | SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED_WAIT => seq_num += 1,

                SEQ_GET_EXP_MAKE_IT_FORGET_PROMPT => {
                    // "Make it forget another move?": BattleController_EmitShowYesNoMenu clears the buffer
                    self.battle_io_clear_buffer(exp_battler);
                    let answer = self.controller_learn_move(tmp_data[GET_EXP_MOVE] as u16);
                    if let Some(k) = answer {
                        if k >= 4 {
                            self.unsupported(format!("forget move slot {k}"));
                        }
                    }
                    learn_answer = answer;
                    // Task_PlayerShowYesNoMenu: Yes is 1, No is PLAYER_INPUT_CANCEL
                    let input = if learn_answer.is_some() { 1 } else { PLAYER_INPUT_CANCEL };
                    self.exp_task_io_answer(exp_battler, input);
                    seq_num += 1;
                }

                SEQ_GET_EXP_MAKE_IT_FORGET_ANSWER => {
                    if self.battle_context_io_buffer_val(exp_battler) != 0 {
                        if self.battle_context_io_buffer_val(exp_battler) as i32 == PLAYER_INPUT_CANCEL {
                            seq_num = SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED;
                        } else {
                            // display: "Which move should be forgotten?"
                            seq_num = SEQ_GET_EXP_MAKE_IT_FORGET_WAIT;
                        }
                    } else {
                        self.unsupported("no answer to \"Make it forget another move?\"");
                    }
                }

                SEQ_GET_EXP_MAKE_IT_FORGET_WAIT => {
                    // BattleController_EmitForgetMove clears the buffer; Task_ForgetMove answers
                    // the slot + 1 (BattleController_EmitPartyMenuResult)
                    self.battle_io_clear_buffer(exp_battler);
                    let k = learn_answer.unwrap_or(4);
                    let input = if k == 4 { PLAYER_INPUT_CANCEL } else { k as i32 + 1 };
                    self.exp_task_io_answer(exp_battler, input);
                    seq_num += 1;
                }

                SEQ_GET_EXP_MAKE_IT_FORGET_INPUT_TAKEN => {
                    if self.battle_context_io_buffer_val(exp_battler) as i32 == PLAYER_INPUT_CANCEL {
                        seq_num = SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED;
                    } else if self.battle_context_io_buffer_val(exp_battler) != 0 {
                        tmp_data[GET_EXP_MOVE_SLOT] = self.ctx.io_buffer[exp_battler as usize][0] as i32 - 1;
                        seq_num = SEQ_GET_EXP_ONE_TWO_POOF;
                    } else {
                        self.unsupported("no answer from the forget-move menu");
                    }
                }

                SEQ_GET_EXP_MAKE_IT_FORGET_CANCELLED => seq_num += 1, // display: "Well, then..."

                SEQ_GET_EXP_GIVE_UP_LEARNING_PROMPT => {
                    // "Should this Pokémon give up on learning this new move?": the player says yes
                    self.battle_io_clear_buffer(exp_battler);
                    self.exp_task_io_answer(exp_battler, 1);
                    seq_num += 1;
                }

                SEQ_GET_EXP_GIVE_UP_LEARNING_ANSWER => {
                    if self.battle_context_io_buffer_val(exp_battler) != 0 {
                        if self.battle_context_io_buffer_val(exp_battler) as i32 == PLAYER_INPUT_CANCEL {
                            seq_num = SEQ_GET_EXP_WANTS_TO_LEARN_MOVE_PRINT;
                        } else {
                            // display: "{0} did not learn {1}."
                            seq_num = SEQ_GET_EXP_GIVE_UP_LEARNING_WAIT;
                        }
                    } else {
                        self.unsupported("no answer to giving up on a move");
                    }
                }

                SEQ_GET_EXP_GIVE_UP_LEARNING_WAIT => {
                    // Check for another move to learn
                    seq_num = SEQ_GET_EXP_CHECK_LEARN_MOVE;
                }

                // display: "1, 2, and... ... Poof!", "{0} forgot how to use {1}.", "And..."
                SEQ_GET_EXP_ONE_TWO_POOF | SEQ_GET_EXP_FORGOT_HOW_TO_USE | SEQ_GET_EXP_AND_DOTDOTDOT => seq_num += 1,

                SEQ_GET_EXP_LEARNED_MOVE => {
                    // display: "{0} learned {1}!"
                    let move_slot = tmp_data[GET_EXP_MOVE_SLOT];
                    let mon = &mut self.parties[mon_party].mons[s];
                    mon.set_value(engine, MON_DATA_MOVE1_PP_UPS + move_slot, 0);
                    pokemon_set_move_slot(engine, mon, tmp_data[GET_EXP_MOVE] as u16, move_slot as u8);

                    if active {
                        let sel = self.ctx.selected_party_slot[exp_battler as usize] as i32;
                        self.battle_system_reload_pokemon(exp_battler, sel);
                    }

                    seq_num = SEQ_GET_EXP_LEARNED_MOVE_WAIT;
                }

                SEQ_GET_EXP_LEARNED_MOVE_WAIT => {
                    // Check for another move to learn
                    seq_num = SEQ_GET_EXP_CHECK_LEARN_MOVE;
                }

                SEQ_GET_EXP_CHECK_DONE => {
                    self.ctx.side_get_exp_mask[battler] &= flag_index(slot) ^ 0xFFFF_FFFF; // this mon is done
                    tmp_data[GET_EXP_PARTY_SLOT] = slot + 1;
                    seq_num = SEQ_GET_EXP_START; // go back to the top and get the next mon
                }

                SEQ_GET_EXP_DONE => {
                    self.ctx.task_data = 0;
                    return;
                }

                _ => self.unsupported(format!("experience task state {seq_num}")),
            }
        }
    }

    /// `BattleScript_CalcEffortValues` (battle_script.c:10214). `party` is the index into
    /// `parties` (`BattleSystem_GetParty`'s party: see [`Battle::party_index`]).
    pub(crate) fn battle_script_calc_effort_values(&mut self, party: usize, slot: i32, species: i32, form: i32) {
        let engine = self.engine;
        let mut tmp: i16 = 0;
        let mut cur_evs = [0u8; STAT_MAX as usize];
        let mut sum_evs: u16;
        let item = self.parties[party].mons[slot as usize].get_value(engine, MON_DATA_HELD_ITEM) as u16;
        let item_effect = self.item_load_param(item as i32, ITEM_PARAM_HOLD_EFFECT);
        let item_power = self.item_load_param(item as i32, ITEM_PARAM_EFFECT_PARAM);
        sum_evs = 0;

        for stat in 0..STAT_MAX {
            cur_evs[stat as usize] = self.parties[party].mons[slot as usize].get_value(engine, MON_DATA_HP_EV + stat) as u8;
            sum_evs = sum_evs.wrapping_add(cur_evs[stat as usize] as u16);
        }

        for stat in 0..STAT_MAX {
            if sum_evs as i32 >= MAX_EVS_ALL_STATS {
                break;
            }

            let (yield_param, lvlup_effect) = match stat {
                STAT_HP => (SPECIES_DATA_EV_HP_YIELD, HOLD_EFFECT_LVLUP_HP_EV_UP),
                STAT_ATTACK => (SPECIES_DATA_EV_ATK_YIELD, HOLD_EFFECT_LVLUP_ATK_EV_UP),
                STAT_DEFENSE => (SPECIES_DATA_EV_DEF_YIELD, HOLD_EFFECT_LVLUP_DEF_EV_UP),
                STAT_SPEED => (SPECIES_DATA_EV_SPEED_YIELD, HOLD_EFFECT_LVLUP_SPEED_EV_UP),
                STAT_SPECIAL_ATTACK => (SPECIES_DATA_EV_SP_ATK_YIELD, HOLD_EFFECT_LVLUP_SPATK_EV_UP),
                _ => (SPECIES_DATA_EV_SP_DEF_YIELD, HOLD_EFFECT_LVLUP_SPDEF_EV_UP),
            };
            tmp = engine.species_value(species, form, yield_param) as i16;
            if item_effect == lvlup_effect {
                tmp = tmp.wrapping_add(item_power as i16);
            }

            if pokemon_has_pokerus(engine, &self.parties[party], flag_index(slot) as u8) != 0 {
                tmp = tmp.wrapping_mul(2);
            }

            if item_effect == HOLD_EFFECT_EVS_UP_SPEED_DOWN {
                tmp = tmp.wrapping_mul(2);
            }

            // Don't let the sum of all EVs exceed the sum max
            if sum_evs as i32 + tmp as i32 > MAX_EVS_ALL_STATS {
                tmp = (tmp as i32 - (sum_evs as i32 + tmp as i32 - MAX_EVS_ALL_STATS)) as i16;
            }

            // Don't let the sum of EVs for this stat exceed the stat-local max
            if cur_evs[stat as usize] as i32 + tmp as i32 > MAX_EVS_SINGLE_STAT {
                tmp = (tmp as i32 - (cur_evs[stat as usize] as i32 + tmp as i32 - MAX_EVS_SINGLE_STAT)) as i16;
            }

            cur_evs[stat as usize] = cur_evs[stat as usize].wrapping_add(tmp as u8);
            sum_evs = sum_evs.wrapping_add(tmp as u16);
            self.parties[party].mons[slot as usize].set_value(engine, MON_DATA_HP_EV + stat, cur_evs[stat as usize] as u32);
        }
    }

    /// `BattleScript_CatchMonTask` (battle_script.c:10354): catching a wild Pokémon is not
    /// ported.
    pub(crate) fn battle_script_catch_mon_task(&mut self) {
        self.unsupported("catching");
    }

    /// `BattleScript_CalcCatchShakes` (battle_script.c:10904).
    pub(crate) fn battle_script_calc_catch_shakes(&mut self) -> i32 {
        self.unsupported("catching");
    }

    /// `BattleScript_Battler` (battle_script.c:11030).
    pub(crate) fn battle_script_battler(&mut self, battler_in: i32) -> i32 {
        let mut battler_out: i32;
        match battler_in {
            BTLSCR_DEFENDER => battler_out = self.ctx.defender,
            BTLSCR_FAINTED_MON => battler_out = self.ctx.fainted_mon,
            BTLSCR_SWITCHED_MON | BTLSCR_SWITCHED_MON_AFTER => battler_out = self.ctx.switched_mon,
            BTLSCR_SIDE_EFFECT_MON => battler_out = self.ctx.side_effect_mon,
            BTLSCR_ABILITY_MON => battler_out = self.ctx.ability_mon,
            BTLSCR_ENEMY => {
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    if self.battle_system_get_battler_type(battler_out) as i32 & BATTLER_TYPE_SOLO_ENEMY != 0 {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_ENEMY_SLOT_1 => {
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    let t = self.battle_system_get_battler_type(battler_out) as i32;
                    if t == BATTLER_TYPE_ENEMY_SIDE_SLOT_1 || t == BATTLER_TYPE_SOLO_ENEMY {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_ENEMY_SLOT_2 => {
                let expected_battler_type =
                    if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 { BATTLER_TYPE_ENEMY_SIDE_SLOT_2 } else { BATTLER_TYPE_SOLO_ENEMY };
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    if self.battle_system_get_battler_type(battler_out) as i32 == expected_battler_type {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_PLAYER => {
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    if self.battle_system_get_battler_type(battler_out) as i32 & BATTLER_TYPE_SOLO_ENEMY == 0 {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_PLAYER_SLOT_1 => {
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    let t = self.battle_system_get_battler_type(battler_out) as i32;
                    if t == BATTLER_TYPE_PLAYER_SIDE_SLOT_1 || t == BATTLER_TYPE_SOLO_PLAYER {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_PLAYER_SLOT_2 => {
                let expected_battler_type =
                    if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 { BATTLER_TYPE_PLAYER_SIDE_SLOT_2 } else { BATTLER_TYPE_SOLO_PLAYER };
                let max_battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < max_battlers {
                    if self.battle_system_get_battler_type(battler_out) as i32 == expected_battler_type {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_MSG_ATTACKER => battler_out = self.ctx.msg_attacker,
            BTLSCR_MSG_DEFENDER => battler_out = self.ctx.msg_defender,
            BTLSCR_ATTACKER_PARTNER | BTLSCR_DEFENDER_PARTNER => {
                let of = if battler_in == BTLSCR_ATTACKER_PARTNER { self.ctx.attacker } else { self.ctx.defender };
                let battlers = self.battle_system_get_max_battlers();
                battler_out = 0;
                while battler_out < battlers {
                    if battler_out != of && self.battle_system_get_battler_side(battler_out) == self.battle_system_get_battler_side(of) {
                        break;
                    }
                    battler_out += 1;
                }
                if battler_out == battlers {
                    battler_out = 0;
                }
            }
            BTLSCR_ATTACKER_ENEMY | BTLSCR_DEFENDER_ENEMY => {
                let of = if battler_in == BTLSCR_ATTACKER_ENEMY { self.ctx.attacker } else { self.ctx.defender };
                let max_battlers = self.battle_system_get_max_battlers();
                let side = self.battle_system_get_battler_side(of);
                battler_out = 0;
                while battler_out < max_battlers {
                    if side != self.battle_system_get_battler_side(battler_out) {
                        break;
                    }
                    battler_out += 1;
                }
            }
            BTLSCR_MSG_TEMP | BTLSCR_MSG_BATTLER_TEMP => battler_out = self.ctx.msg_battler_temp,
            // default, BTLSCR_ATTACKER
            _ => battler_out = self.ctx.attacker,
        }
        battler_out
    }

    /// `BattleScript_CalcMoveDamage` (battle_script.c:1323; moved here from cmds1.rs).
    pub(crate) fn battle_script_calc_move_damage(&mut self) {
        let move_type: i32;
        if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_NORMALIZE {
            move_type = TYPE_NORMAL;
        } else if self.ctx.move_type != 0 {
            move_type = self.ctx.move_type;
        } else {
            move_type = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].type_ as i32;
        }

        let side = self.battle_system_get_battler_side(self.ctx.defender) as usize;
        let c = &self.ctx;
        let (mv, sc, fc, power, atk, def, crit) =
            (c.move_cur as i32, c.side_conditions_mask[side], c.field_conditions_mask, c.move_power as u16, c.attacker as u8, c.defender as u8, c.critical_mul as u8);
        self.ctx.damage = self.battle_system_calc_move_damage(mv, sc, fc, power, move_type as u8, atk, def, crit);
        self.ctx.damage = self.ctx.damage.wrapping_mul(self.ctx.critical_mul);

        if self.battler_held_item_effect(self.ctx.attacker) == HOLD_EFFECT_HP_DRAIN_ON_ATK {
            let power = self.battler_held_item_power(self.ctx.attacker, 0);
            self.ctx.damage = self.ctx.damage.wrapping_mul(100 + power) / 100;
        }

        if self.battler_held_item_effect(self.ctx.attacker) == HOLD_EFFECT_BOOST_REPEATED {
            let turns = self.ctx.battle_mons[self.ctx.attacker as usize].move_effects_data.metronome_turns() as i32;
            self.ctx.damage = self.ctx.damage.wrapping_mul(10 + turns) / 10;
        }

        let a = self.ctx.attacker as usize;
        if self.ctx.battle_mons[a].move_effects_data.me_first() != 0 {
            if self.ctx.me_first_turn_order == self.ctx.battle_mons[a].move_effects_data.me_first_turn_number {
                self.ctx.battle_mons[a].move_effects_data.me_first_turn_number -= 1;
            }

            if self.ctx.me_first_turn_order.wrapping_sub(self.ctx.battle_mons[a].move_effects_data.me_first_turn_number) < 2 {
                self.ctx.damage = self.ctx.damage.wrapping_mul(15) / 10;
            } else {
                self.ctx.battle_mons[a].move_effects_data.set_me_first(0);
            }
        }
    }

    /// `BattleScript_CalcPrizeMoney` (battle_script.c:3646; moved here from cmds1.rs).
    /// `Trainer_Load` / `Trainer_LoadParty` reread the trainer's ROM data: here the header is
    /// `battleSys->trainers[battler]` (loaded from the same record) and the last Pokémon's level is
    /// the battle party's (built from that party in its order; an opponent's levels do not change).
    pub(crate) fn battle_script_calc_prize_money(&mut self, battler: i32) -> u32 {
        let trainer = self.bs.trainers[battler as usize & 3];
        let party_size = trainer.party_size as i32;
        if party_size == 0 || party_size > 6 || self.parties[battler as usize & 3].count < party_size {
            self.unsupported("prize money: the trainer's party is not the battle party");
        }
        let last_level = self.parties[battler as usize & 3].mons[(party_size - 1) as usize].get_value(self.engine, MON_DATA_LEVEL) as u8;
        let Some(&mul) = S_TRAINER_CLASS_PRIZE_MUL.get(trainer.trainer_type as usize) else {
            self.unsupported("prize money: a trainer class past sTrainerClassPrizeMul");
        };
        let base = (last_level as i32).wrapping_mul(4).wrapping_mul(self.ctx.prize_money_mul);
        let prize: u32;
        if self.bs.battle_type & u::BATTLE_TYPE_TAG != 0 || self.bs.battle_type == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER {
            prize = base.wrapping_mul(mul as i32) as u32;
        } else if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            prize = base.wrapping_mul(2).wrapping_mul(mul as i32) as u32;
        } else {
            prize = base.wrapping_mul(mul as i32) as u32;
        }
        prize
    }

    /// `BattleMessageParams_Make` (battle_script.c:11221).
    pub(crate) fn battle_message_params_make(&mut self, msg_params: &mut BattleMessageParams) {
        msg_params.id = self.battle_script_read();
        msg_params.tags = self.battle_script_read();

        let tag_count = match tag_kinds(msg_params.tags) {
            Some(kinds) => kinds.len(),
            None => 0, // GF_ASSERT("FALSE")
        };

        for i in 0..tag_count {
            msg_params.params[i] = self.battle_script_read();
        }
    }

    /// `BattleMessage_Make` (battle_script.c:11326). Parameters the tag does not use keep what
    /// `msg` had.
    pub(crate) fn battle_message_make(&mut self, msg_params: &mut BattleMessageParams, msg: &mut BattleMessage) {
        msg.id = msg_params.id as u16;
        msg.tags = msg_params.tags as u8;

        let Some(kinds) = tag_kinds(msg.tags as i32) else {
            return; // GF_ASSERT("FALSE")
        };
        for (i, kind) in kinds.iter().enumerate() {
            let p = msg_params.params[i];
            msg.params[i] = match kind {
                Tag::Battler => self.battle_script_battler(p),
                Tag::Name => self.battle_message_name_tag(p),
                Tag::Move => self.battle_message_move_tag(p),
                Tag::Stat => self.battle_message_stat_tag(p),
                Tag::Item => self.battle_message_item_tag(p),
                Tag::Num => self.battle_message_num_tag(p),
                Tag::TrName => self.battle_message_trainer_name_tag(p),
                Tag::TrClass => self.battle_message_trainer_class_tag(p),
                Tag::Ability => self.battle_message_ability_tag(p),
                Tag::Type => self.battle_message_type_tag(p),
                Tag::Poke => self.battle_message_poke_tag(p),
                Tag::Poffin => self.battle_message_poffin_tag(p),
                Tag::Status => self.battle_message_status_tag(p),
                Tag::Flavor => self.battle_message_flavor_tag(p),
                Tag::Raw => p,
            };
        }
    }

    /// `BattleMessage_NameTag` (battle_script.c:11679).
    pub(crate) fn battle_message_name_tag(&mut self, battler_in: i32) -> i32 {
        let battler = self.battle_script_battler(battler_in);
        let mut tag = battler;

        if battler_in == BTLSCR_SWITCHED_MON_AFTER {
            tag |= (self.ctx.switched_party_slot[battler as usize] as i32) << 8;
        } else {
            tag |= (self.ctx.selected_party_slot[battler as usize] as i32) << 8;
        }

        tag
    }

    /// `BattleMessage_MoveTag` (battle_script.c:11700).
    pub(crate) fn battle_message_move_tag(&mut self, battler_in: i32) -> i32 {
        match battler_in {
            BTLSCR_ATTACKER => self.ctx.move_cur as i32,
            BTLSCR_MSG_TEMP => self.ctx.msg_move_temp,
            _ => self.unsupported("BattleMessage_MoveTag returns an uninitialised value"),
        }
    }

    /// `BattleMessage_ItemTag` (battle_script.c:11726).
    pub(crate) fn battle_message_item_tag(&mut self, battler_in: i32) -> i32 {
        let item: i32;
        match battler_in {
            BTLSCR_ATTACKER => {
                let b = self.ctx.attacker;
                item = self.ctx.battle_mons[b as usize].held_item as i32;
                self.battle_ai_set_held_item(b as u8, item as u16);
            }
            BTLSCR_DEFENDER => {
                let b = self.ctx.defender;
                item = self.ctx.battle_mons[b as usize].held_item as i32;
                self.battle_ai_set_held_item(b as u8, item as u16);
            }
            BTLSCR_MSG_BATTLER_TEMP => {
                let b = self.ctx.msg_battler_temp;
                item = self.ctx.battle_mons[b as usize].held_item as i32;
                self.battle_ai_set_held_item(b as u8, item as u16);
            }
            BTLSCR_MSG_TEMP => item = self.ctx.msg_item_temp,
            _ => self.unsupported("BattleMessage_ItemTag returns an uninitialised value"),
        }
        item
    }

    /// `BattleMessage_NumTag` (battle_script.c:11763).
    pub(crate) fn battle_message_num_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_NumTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_TypeTag` (battle_script.c:11780).
    pub(crate) fn battle_message_type_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_TypeTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_AbilityTag` (battle_script.c:11798).
    pub(crate) fn battle_message_ability_tag(&mut self, battler_in: i32) -> i32 {
        let ability: i32;
        if battler_in == BTLSCR_MSG_TEMP {
            ability = self.ctx.msg_ability_temp;
        } else {
            let battler = self.battle_script_battler(battler_in);
            ability = self.ctx.battle_mons[battler as usize].ability as i32;
            self.battle_ai_set_ability(battler as u8, ability as u8);
        }
        ability
    }

    /// `BattleMessage_StatTag` (battle_script.c:11819).
    pub(crate) fn battle_message_stat_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_StatTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_StatusTag` (battle_script.c:11836).
    pub(crate) fn battle_message_status_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_StatusTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_PokeTag` (battle_script.c:11857).
    pub(crate) fn battle_message_poke_tag(&mut self, battler_in: i32) -> i32 {
        let battler = self.battle_script_battler(battler_in);
        let mut tag = battler;
        tag |= (self.ctx.selected_party_slot[battler as usize] as i32) << 8;
        tag
    }

    /// `BattleMessage_PoffinTag` (battle_script.c:11873).
    pub(crate) fn battle_message_poffin_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_PoffinTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_FlavorTag` (battle_script.c:11890).
    pub(crate) fn battle_message_flavor_tag(&mut self, battler_in: i32) -> i32 {
        if battler_in != BTLSCR_MSG_TEMP {
            self.unsupported("BattleMessage_FlavorTag returns an uninitialised value");
        }
        self.ctx.msg_temp
    }

    /// `BattleMessage_TrainerClassTag` (battle_script.c:11908).
    pub(crate) fn battle_message_trainer_class_tag(&mut self, battler_in: i32) -> i32 {
        self.battle_script_battler(battler_in)
    }

    /// `BattleMessage_TrainerNameTag` (battle_script.c:11921).
    pub(crate) fn battle_message_trainer_name_tag(&mut self, battler_in: i32) -> i32 {
        self.battle_script_battler(battler_in)
    }

    /// `BattleScript_LoadPartyLevelUpIcon` (battle_script.c:11952): display.
    pub(crate) fn battle_script_load_party_level_up_icon(&mut self, data: (), mon: &Pokemon) {
        // display
    }

    /// `BattleScript_FreePartyLevelUpIcon` (battle_script.c:12039): display.
    pub(crate) fn battle_script_free_party_level_up_icon(&mut self, data: ()) {
        // display
    }

    /// `BattleScript_UpdateFriendship` (battle_script.c:12068).
    pub(crate) fn battle_script_update_friendship(&mut self, fainting_battler: i32) {
        if self.battle_system_get_battler_side(fainting_battler) != 0 {
            return;
        }

        let mut battler: u8;
        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
            battler = self.battle_system_get_battler_of_type(BATTLER_TYPE_ENEMY_SIDE_SLOT_1) as u8;
            let battler2 = self.battle_system_get_battler_of_type(BATTLER_TYPE_ENEMY_SIDE_SLOT_2) as u8;
            if self.ctx.battle_mons[battler2 as usize].level > self.ctx.battle_mons[battler as usize].level {
                battler = battler2;
            }
        } else {
            battler = self.battle_system_get_battler_of_type(BATTLER_TYPE_SOLO_ENEMY) as u8;
        }

        let engine = self.engine;
        let map_id = self.battle_system_get_map_header() as u16;
        let slot = self.ctx.selected_party_slot[fainting_battler as usize] as i32;
        let level = self.ctx.battle_mons[battler as usize].level as i32;
        let fainting_level = self.ctx.battle_mons[fainting_battler as usize].level as i32;
        let mon = self.party_mon_mut(fainting_battler, slot);

        if level > fainting_level {
            if level - fainting_level >= 30 {
                pokemon_update_friendship(engine, mon, FRIENDSHIP_EVENT_BATTLE_FAINT_HIGH_LVL_DIFF as u8, map_id);
            } else {
                pokemon_update_friendship(engine, mon, FRIENDSHIP_EVENT_BATTLE_FAINT as u8, map_id);
            }
        } else {
            pokemon_update_friendship(engine, mon, FRIENDSHIP_EVENT_BATTLE_FAINT as u8, map_id);
        }
    }

    /// `BattleAI_SetAbility` (battle_script.c:12106).
    pub(crate) fn battle_ai_set_ability(&mut self, battler: u8, ability: u8) {
        self.ctx.ai_context.battler_abilities[battler as usize] = ability;
    }

    /// `BattleAI_SetHeldItem` (battle_script.c:12119).
    pub(crate) fn battle_ai_set_held_item(&mut self, battler: u8, item: u16) {
        self.ctx.ai_context.battler_held_items[battler as usize] = item;
    }

    /// `BattleSystem_UseBagItem` (battle_system.c:435). `move_slot` is 0 where the C passes NULL.
    pub(crate) fn battle_system_use_bag_item(&mut self, battler: i32, party_slot: i32, move_slot: i32, item: i32) -> bool {
        let engine = self.engine;
        let mut battler = battler;
        let mut move_slot = move_slot;
        let mut result = false;
        let mut param: i32;
        let selected_slot = self.battle_context_get(BATTLECTX_SELECTED_PARTY_SLOT, battler);

        let target_slot: i32;
        if self.battle_system_get_battle_type() == u::BATTLE_TYPE_TRAINER_DOUBLES
            || (self.battle_system_get_battle_type() & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_THEM == 0)
        {
            let partner = self.battle_system_get_partner(battler);
            target_slot = self.battle_context_get(BATTLECTX_SELECTED_PARTY_SLOT, partner);
            if target_slot == party_slot {
                battler = self.battle_system_get_partner(battler);
            }
        } else {
            target_slot = selected_slot;
        }

        let on_field = selected_slot == party_slot || target_slot == party_slot;
        let mon_get = |b: &Battle, p: i32| b.party_mon_get(battler, party_slot, p);
        let mut friendship = 0i32;

        // The status cures: (item param, status bits, also clear Nightmare).
        let cures = [
            (ITEM_PARAM_HEAL_SLEEP, MON_CONDITION_SLEEP, true),
            (ITEM_PARAM_HEAL_POISON, MON_CONDITION_ANY_POISON, false),
            (ITEM_PARAM_HEAL_BURN, MON_CONDITION_BURN, false),
            (ITEM_PARAM_HEAL_FREEZE, MON_CONDITION_FREEZE, false),
            (ITEM_PARAM_HEAL_PARALYSIS, MON_CONDITION_PARALYSIS, false),
        ];
        for (item_param, condition, nightmare) in cures {
            if self.item_load_param(item, item_param) != 0 {
                param = mon_get(self, MON_DATA_STATUS) as i32;
                if param & condition != 0 {
                    param &= !condition;
                    self.party_mon_set(battler, party_slot, MON_DATA_STATUS, param as u32);

                    if on_field {
                        param = self.battle_mon_get(battler, BATTLEMON_STATUS);
                        param &= !condition;
                        self.battle_mon_set(battler, BATTLEMON_STATUS, param);

                        if nightmare {
                            param = self.battle_mon_get(battler, BATTLEMON_VOLATILE_STATUS);
                            param &= !VOLATILE_CONDITION_NIGHTMARE;
                            self.battle_mon_set(battler, BATTLEMON_VOLATILE_STATUS, param);
                        }
                    }

                    result = true;
                }
            }
        }

        for (item_param, condition) in [(ITEM_PARAM_HEAL_CONFUSION, VOLATILE_CONDITION_CONFUSION), (ITEM_PARAM_HEAL_ATTRACT, VOLATILE_CONDITION_ATTRACT)] {
            if self.item_load_param(item, item_param) != 0 && on_field {
                param = self.battle_mon_get(battler, BATTLEMON_VOLATILE_STATUS);
                if param & condition != 0 {
                    param &= !condition;
                    self.battle_mon_set(battler, BATTLEMON_VOLATILE_STATUS, param);
                    result = true;
                }
            }
        }

        if self.item_load_param(item, ITEM_PARAM_GUARD_SPEC) != 0 {
            param = self.battle_context_get(BATTLECTX_SIDE_MIST_TURNS, battler);
            if param == 0 {
                param = self.battle_context_get(BATTLECTX_SIDE_CONDITIONS_MASK, battler);
                param |= SIDE_CONDITION_MIST;

                self.battle_context_set(BATTLECTX_SIDE_CONDITIONS_MASK, battler, param);
                self.battle_context_set(BATTLECTX_SIDE_MIST_TURNS, battler, 5);
                result = true;
            }
        }

        for (item_param, stage) in [
            (ITEM_PARAM_ATK_STAGES, BATTLEMON_ATTACK_STAGE),
            (ITEM_PARAM_DEF_STAGES, BATTLEMON_DEFENSE_STAGE),
            (ITEM_PARAM_SPATK_STAGES, BATTLEMON_SP_ATTACK_STAGE),
            (ITEM_PARAM_SPDEF_STAGES, BATTLEMON_SP_DEFENSE_STAGE),
            (ITEM_PARAM_SPEED_STAGES, BATTLEMON_SPEED_STAGE),
            (ITEM_PARAM_ACC_STAGES, BATTLEMON_ACCURACY_STAGE),
        ] {
            if self.item_load_param(item, item_param) != 0 && on_field && self.battle_mon_get(battler, stage) < MAX_STAT_STAGE {
                self.battler_add_val(battler, stage, 1);
                result = true;
            }
        }

        if self.item_load_param(item, ITEM_PARAM_CRIT_STAGES) != 0 && on_field {
            param = self.battle_mon_get(battler, BATTLEMON_VOLATILE_STATUS);

            if param & VOLATILE_CONDITION_FOCUS_ENERGY == 0 {
                param |= VOLATILE_CONDITION_FOCUS_ENERGY;
                self.battle_mon_set(battler, BATTLEMON_VOLATILE_STATUS, param);
                result = true;
            }
        }

        let pp_restore = self.item_load_param(item, ITEM_PARAM_PP_RESTORE) != 0;
        let pp_restore_all = self.item_load_param(item, ITEM_PARAM_PP_RESTORE_ALL) != 0;
        for all in [false, true] {
            if (!all && !pp_restore) || (all && !pp_restore_all) {
                continue;
            }
            param = self.item_load_param(item, ITEM_PARAM_PP_RESTORED);
            let slots = if all { 0..LEARNED_MOVES_MAX } else { move_slot..move_slot + 1 };
            for ms in slots {
                if all {
                    move_slot = ms;
                }
                if mon_get(self, MON_DATA_MOVE1_PP + ms) != mon_get(self, MON_DATA_MOVE1_MAX_PP + ms) {
                    pokemon_increase_value(engine, self.party_mon_mut(battler, party_slot), MON_DATA_MOVE1_PP + ms, param);

                    // Don't permit restoring PP on copied moves
                    if on_field
                        && self.battle_mon_get(battler, BATTLEMON_VOLATILE_STATUS) & VOLATILE_CONDITION_TRANSFORM == 0
                        && self.battle_mon_get(battler, BATTLEMON_MIMICKED_MOVE_SLOT) as u32 & flag_index(ms) == 0
                    {
                        self.battler_add_val(battler, BATTLEMON_CUR_PP_1 + ms, param);
                    }

                    result = true;
                }
            }
        }

        if self.item_load_param(item, ITEM_PARAM_HP_RESTORE) != 0 {
            param = 0;

            if self.item_load_param(item, ITEM_PARAM_REVIVE) != 0 {
                if mon_get(self, MON_DATA_HP) == 0 {
                    param = 1;
                }
            } else {
                param = mon_get(self, MON_DATA_HP) as i32;
            }

            if param != 0 && mon_get(self, MON_DATA_HP) != mon_get(self, MON_DATA_MAX_HP) {
                param = self.item_load_param(item, ITEM_PARAM_HP_RESTORED);

                match param {
                    0xFF => param = mon_get(self, MON_DATA_MAX_HP) as i32,
                    0xFE => {
                        param = mon_get(self, MON_DATA_MAX_HP) as i32 / 2;
                        if param == 0 {
                            param = 1;
                        }
                    }
                    0xFD => {
                        param = (mon_get(self, MON_DATA_MAX_HP) as i32).wrapping_mul(25) / 100;
                        if param == 0 {
                            param = 1;
                        }
                    }
                    _ => {}
                }

                pokemon_increase_value(engine, self.party_mon_mut(battler, party_slot), MON_DATA_HP, param);

                if self.item_load_param(item, ITEM_PARAM_REVIVE) == 0 {
                    if self.battle_system_get_battler_side(battler) != 0 {
                        self.battle_mon_set(battler, BATTLEMON_ITEM_HP_RECOVERY, param);
                    } else if on_field {
                        self.battler_add_val(battler, BATTLEMON_CUR_HP, param);
                    }
                }

                result = true;
            }
        }

        let fr = mon_get(self, MON_DATA_FRIENDSHIP) as i32;
        if self.item_load_param(item, ITEM_PARAM_GIVE_FRIENDSHIP_LOW) != 0 && fr < 100 && result {
            friendship = self.item_load_param(item, ITEM_PARAM_FRIENDSHIP_LOW);
        }

        let fr = mon_get(self, MON_DATA_FRIENDSHIP) as i32;
        if self.item_load_param(item, ITEM_PARAM_GIVE_FRIENDSHIP_MED) != 0 && fr >= 100 && fr < 200 && result {
            friendship = self.item_load_param(item, ITEM_PARAM_FRIENDSHIP_MED);
        }

        let fr = mon_get(self, MON_DATA_FRIENDSHIP) as i32;
        if self.item_load_param(item, ITEM_PARAM_GIVE_FRIENDSHIP_HIGH) != 0 && fr >= 200 && result {
            friendship = self.item_load_param(item, ITEM_PARAM_FRIENDSHIP_HIGH);
        }

        if friendship != 0 {
            if friendship > 0 {
                if mon_get(self, MON_DATA_POKEBALL) as i32 == ITEM_LUXURY_BALL {
                    friendship += 1;
                }

                if pokemon_egg_location(self.party_mon(battler, party_slot)) == self.battle_system_get_map_header() as u32 {
                    friendship += 1;
                }

                param = mon_get(self, MON_DATA_HELD_ITEM) as i32;
                // Platinum checks the item used, not the held one; HeartGold/SoulSilver
                // (BattleSystem_RecoverStatus) the held one.
                let checked = if engine.rom.game.hgss() { param } else { item };
                if self.item_load_param(checked, ITEM_PARAM_HOLD_EFFECT) == HOLD_EFFECT_FRIENDSHIP_UP {
                    friendship = friendship * 150 / 100;
                }
            }

            pokemon_increase_value(engine, self.party_mon_mut(battler, party_slot), MON_DATA_FRIENDSHIP, friendship);
            if on_field {
                self.battler_add_val(battler, BATTLEMON_FRIENDSHIP, friendship);
            }
        }

        // HeartGold/SoulSilver: ApplyItemEffectOnMonMood.
        if result && engine.rom.game.hgss() {
            let by = match item {
                ITEM_RARE_CANDY => 40,
                ITEM_ENERGYPOWDER | ITEM_HEAL_POWDER => -20,
                ITEM_ENERGY_ROOT => -30,
                ITEM_REVIVAL_HERB => -40,
                ITEM_HP_UP | ITEM_PROTEIN | ITEM_IRON | ITEM_CARBOS | ITEM_CALCIUM | ITEM_ZINC => 8,
                ITEM_GUARD_SPEC | ITEM_DIRE_HIT | ITEM_X_ATTACK | ITEM_X_DEFENSE | ITEM_X_SPEED | ITEM_X_ACCURACY | ITEM_X_SPECIAL | ITEM_X_SP_DEF => 10,
                _ => 0,
            };
            if by != 0 {
                let mon = self.party_mon_mut(battler, party_slot);
                let mood = mon.blocks[96 + 0x1F] as i8 as i32;
                mon.blocks[96 + 0x1F] = (mood + by).clamp(-127, 127) as i8 as u8;
            }
        }

        result
    }
}

/// The message parameters of a tag (`BattleMessageParams_Make`'s tag count is their number);
/// `None` for an unknown tag.
fn tag_kinds(tags: i32) -> Option<&'static [Tag]> {
    use Tag::*;
    Some(match tags {
        TAG_NONE => &[],
        TAG_NONE_SIDE_CONSCIOUS => &[Battler],
        TAG_NICKNAME => &[Name],
        TAG_MOVE => &[Move],
        TAG_STAT => &[Stat],
        TAG_ITEM => &[Item],
        TAG_NUMBER | TAG_NUMBERS => &[Num],
        TAG_TRNAME => &[TrName],
        TAG_NICKNAME_NICKNAME => &[Name, Name],
        TAG_NICKNAME_MOVE => &[Name, Move],
        TAG_NICKNAME_ABILITY => &[Name, Ability],
        TAG_NICKNAME_STAT => &[Name, Stat],
        TAG_NICKNAME_TYPE => &[Name, Type],
        TAG_NICKNAME_POKE => &[Name, Poke],
        TAG_NICKNAME_ITEM => &[Name, Item],
        TAG_NICKNAME_POFFIN => &[Name, Poffin],
        TAG_NICKNAME_NUM => &[Name, Num],
        TAG_NICKNAME_TRNAME => &[Name, TrName],
        TAG_NICKNAME_BOX => &[Name, Raw],
        TAG_MOVE_SIDE => &[Move, Battler],
        TAG_MOVE_NICKNAME => &[Move, Name],
        TAG_MOVE_MOVE => &[Move, Move],
        TAG_ABILITY_NICKNAME => &[Ability, Name],
        TAG_ITEM_MOVE => &[Item, Move],
        TAG_NUMBER_NUMBER => &[Num, Num],
        TAG_TRNAME_TRNAME => &[TrName, TrName],
        TAG_TRNAME_NICKNAME => &[TrName, Name],
        TAG_TRNAME_ITEM => &[TrName, Item],
        TAG_TRNAME_NUM => &[TrName, Num],
        TAG_TRCLASS_TRNAME => &[TrClass, TrName],
        TAG_NICKNAME_NICKNAME_MOVE => &[Name, Name, Move],
        TAG_NICKNAME_NICKNAME_ABILITY => &[Name, Name, Ability],
        TAG_NICKNAME_NICKNAME_ITEM => &[Name, Name, Item],
        TAG_NICKNAME_MOVE_MOVE => &[Name, Move, Move],
        TAG_NICKNAME_MOVE_NUMBER => &[Name, Move, Num],
        TAG_NICKNAME_ABILITY_NICKNAME => &[Name, Ability, Name],
        TAG_NICKNAME_ABILITY_MOVE => &[Name, Ability, Move],
        TAG_NICKNAME_ABILITY_ITEM => &[Name, Ability, Item],
        TAG_NICKNAME_ABILITY_STAT => &[Name, Ability, Stat],
        TAG_NICKNAME_ABILITY_TYPE => &[Name, Ability, Type],
        TAG_NICKNAME_ABILITY_STATUS => &[Name, Ability, Status],
        TAG_NICKNAME_ABILITY_NUMBER => &[Name, Ability, Num],
        TAG_NICKNAME_ITEM_NICKNAME => &[Name, Item, Name],
        TAG_NICKNAME_ITEM_MOVE => &[Name, Item, Move],
        TAG_NICKNAME_ITEM_STAT => &[Name, Item, Stat],
        TAG_NICKNAME_ITEM_STATUS => &[Name, Item, Status],
        TAG_NICKNAME_BOX_BOX => &[Name, Raw, Raw],
        TAG_ITEM_NICKNAME_FLAVOR => &[Item, Name, Flavor],
        TAG_TRNAME_NICKNAME_NICKNAME => &[TrName, Name, Name],
        TAG_TRCLASS_TRNAME_NICKNAME => &[TrClass, TrName, Name],
        TAG_TRCLASS_TRNAME_ITEM => &[TrClass, TrName, Item],
        TAG_NICKNAME_ABILITY_NICKNAME_MOVE => &[Name, Ability, Name, Move],
        TAG_NICKNAME_ABILITY_NICKNAME_ABILITY => &[Name, Ability, Name, Ability],
        TAG_NICKNAME_ABILITY_NICKNAME_STAT => &[Name, Ability, Name, Stat],
        TAG_NICKNAME_ITEM_NICKNAME_ITEM => &[Name, Item, Name, Item],
        TAG_TRNAME_NICKNAME_TRNAME_NICKNAME => &[TrName, Name, TrName, Name],
        TAG_TRCLASS_TRNAME_NICKNAME_NICKNAME => &[TrClass, TrName, Name, Name],
        TAG_TRCLASS_TRNAME_NICKNAME_TRNAME => &[TrClass, TrName, Name, TrName],
        TAG_TRCLASS_TRNAME_TRCLASS_TRNAME => &[TrClass, TrName, TrClass, TrName],
        TAG_TRCLASS_TRNAME_NICKNAME_TRCLASS_TRNAME_NICKNAME => &[TrClass, TrName, Name, TrClass, TrName, Name],
        _ => return None,
    })
}

/// `MoveTable_Get` (move_table.c): a field of a move table entry (the C leaves the result
/// uninitialised for an unknown parameter).
fn move_table_get(entry: &MoveTable, param: i32, b: &Battle) -> u32 {
    match param {
        MOVEATTRIBUTE_EFFECT => entry.effect as u32,
        MOVEATTRIBUTE_CLASS => entry.class as u32,
        MOVEATTRIBUTE_POWER => entry.power as u32,
        MOVEATTRIBUTE_TYPE => entry.type_ as u32,
        MOVEATTRIBUTE_ACCURACY => entry.accuracy as u32,
        MOVEATTRIBUTE_PP => entry.pp as u32,
        MOVEATTRIBUTE_EFFECT_CHANCE => entry.effect_chance as u32,
        MOVEATTRIBUTE_RANGE => entry.range as u32,
        MOVEATTRIBUTE_PRIORTY => entry.priority as i32 as u32,
        MOVEATTRIBUTE_FLAGS => entry.flags as u32,
        MOVEATTRIBUTE_CONTEST_EFFECT => entry.contest[0] as u32,
        MOVEATTRIBUTE_CONTEST_TYPE => entry.contest[1] as u32,
        _ => b.unsupported(format!("MoveTable_Get({param}) returns an uninitialised value")),
    }
}

// --- pokemon.c ------------------------------------------------------------------------------------

/// `MON_DATA_EGG_LOCATION` (`Pokemon_GetValue`): the Diamond/Pearl field, or the Platinum one when
/// the D/P field holds the fateful-encounter location.
pub(crate) fn pokemon_egg_location(mon: &Pokemon) -> u32 {
    let dp = u16::from_le_bytes([mon.blocks[96 + 0x16], mon.blocks[96 + 0x17]]) as u32;
    let pt = u16::from_le_bytes([mon.blocks[32 + 0x1C], mon.blocks[32 + 0x1D]]) as u32;
    if dp == FATEFUL_ENCOUNTER_LOCATION && pt != 0 { pt } else { dp }
}

/// `Pokemon_GetNatureStatValue` (pokemon.c), with `sNatureStatAffinities` (nature / 5 is the
/// raised stat, nature % 5 the lowered one, in the order Attack, Defense, Speed, Sp. Atk, Sp. Def).
fn pokemon_get_nature_stat_value(nature: u8, value: u16, stat_type: u8) -> u16 {
    if (stat_type as i32) < STAT_ATTACK || stat_type as i32 > STAT_SPECIAL_DEFENSE {
        return value;
    }
    let k = stat_type - 1;
    let (up, down) = (nature / 5, nature % 5);
    let affinity: i8 = if up == down {
        0
    } else if k == up {
        1
    } else if k == down {
        -1
    } else {
        0
    };
    // `u16 result = value * 110; result /= 100;`: the product is cut to 16 bits first.
    match affinity {
        1 => ((value as u32 * 110) as u16) / 100,
        -1 => ((value as u32 * 90) as u16) / 100,
        _ => value,
    }
}

/// `Pokemon_CalcStats` (pokemon.c).
pub(crate) fn pokemon_calc_stats(engine: &Engine, mon: &mut Pokemon) {
    let level = mon.get_value(engine, MON_DATA_LEVEL) as i32;
    let max_hp_old = mon.get_value(engine, MON_DATA_MAX_HP) as i32;
    let mut cur_hp = mon.get_value(engine, MON_DATA_HP) as i32;
    let iv = |m: &Pokemon, p: i32| m.get_value(engine, p) as i32;
    let (hp_iv, hp_ev) = (iv(mon, MON_DATA_HP_IV), iv(mon, MON_DATA_HP_EV));
    let (atk_iv, atk_ev) = (iv(mon, MON_DATA_ATK_IV), iv(mon, MON_DATA_ATK_EV));
    let (def_iv, def_ev) = (iv(mon, MON_DATA_DEF_IV), iv(mon, MON_DATA_DEF_EV));
    let (spe_iv, spe_ev) = (iv(mon, MON_DATA_SPEED_IV), iv(mon, MON_DATA_SPEED_EV));
    let (spa_iv, spa_ev) = (iv(mon, MON_DATA_SPATK_IV), iv(mon, MON_DATA_SPATK_EV));
    let (spd_iv, spd_ev) = (iv(mon, MON_DATA_SPDEF_IV), iv(mon, MON_DATA_SPDEF_EV));
    let form = mon.get_value(engine, MON_DATA_FORM) as i32;
    let species = mon.get_value(engine, MON_DATA_SPECIES) as i32;
    let base = |p: i32| engine.species_value(species, form, p);

    let new_max_hp = if species == SPECIES_SHEDINJA { 1 } else { (2 * base(SPECIES_DATA_BASE_HP) + hp_iv + hp_ev / 4) * level / 100 + level + 10 };
    mon.set_value(engine, MON_DATA_MAX_HP, new_max_hp as u32);

    let nature = mon.nature();
    let stat = |b: i32, iv: i32, ev: i32, which: i32| {
        let v = (2 * b + iv + ev / 4) * level / 100 + 5;
        pokemon_get_nature_stat_value(nature, v as u16, which as u8) as u32
    };
    let v = stat(base(SPECIES_DATA_BASE_ATK), atk_iv, atk_ev, STAT_ATTACK);
    mon.set_value(engine, MON_DATA_ATK, v);
    let v = stat(base(SPECIES_DATA_BASE_DEF), def_iv, def_ev, STAT_DEFENSE);
    mon.set_value(engine, MON_DATA_DEF, v);
    let v = stat(base(SPECIES_DATA_BASE_SPEED), spe_iv, spe_ev, STAT_SPEED);
    mon.set_value(engine, MON_DATA_SPEED, v);
    let v = stat(base(SPECIES_DATA_BASE_SP_ATK), spa_iv, spa_ev, STAT_SPECIAL_ATTACK);
    mon.set_value(engine, MON_DATA_SP_ATK, v);
    let v = stat(base(SPECIES_DATA_BASE_SP_DEF), spd_iv, spd_ev, STAT_SPECIAL_DEFENSE);
    mon.set_value(engine, MON_DATA_SP_DEF, v);

    if cur_hp != 0 || max_hp_old == 0 {
        if species == SPECIES_SHEDINJA {
            cur_hp = 1;
        } else if cur_hp == 0 {
            cur_hp = new_max_hp;
        } else {
            cur_hp += new_max_hp - max_hp_old;
        }
    }

    if cur_hp != 0 {
        mon.set_value(engine, MON_DATA_HP, cur_hp as u32);
    }
}

/// `Pokemon_ShouldLevelUp` (pokemon.c): one level up when the experience reaches the next level
/// (the experience is first capped at level 100's).
pub(crate) fn pokemon_should_level_up(engine: &Engine, mon: &mut Pokemon) -> bool {
    let species = mon.get_value(engine, MON_DATA_SPECIES) as u16;
    let next_level = (mon.get_value(engine, MON_DATA_LEVEL) as u8).wrapping_add(1);
    let mut exp = mon.get_value(engine, MON_DATA_EXPERIENCE);
    let exp_rate = engine.species_value(species as i32, 0, SPECIES_DATA_EXP_RATE);
    let mut max_exp = engine.exp_at(exp_rate, MAX_POKEMON_LEVEL);

    if exp > max_exp {
        exp = max_exp;
        mon.set_value(engine, MON_DATA_EXPERIENCE, exp);
    }

    if next_level as i32 > MAX_POKEMON_LEVEL {
        return false;
    }

    max_exp = engine.exp_at(exp_rate, next_level as i32);

    if exp >= max_exp {
        mon.set_value(engine, MON_DATA_LEVEL, next_level as u32);
        return true;
    }

    false
}

/// `sFriendshipChangeTable` (pokemon.c).
const S_FRIENDSHIP_CHANGE_TABLE: [[i8; 3]; 10] =
    [[5, 3, 2], [5, 3, 2], [1, 1, 0], [3, 2, 1], [1, 1, 0], [1, 1, 1], [-1, -1, -1], [-5, -5, -10], [-5, -5, -10], [3, 2, 1]];

/// `Pokemon_UpdateFriendship` (pokemon.c). The walking event's `LCRNG_Next` coin flip is not
/// ported (no battle uses it).
pub(crate) fn pokemon_update_friendship(engine: &Engine, mon: &mut Pokemon, friendship_event: u8, map_id: u16) {
    if friendship_event as i32 == FRIENDSHIP_EVENT_WALK_CYCLE {
        std::panic::panic_any(crate::battle::UnsupportedPanic("Pokemon_UpdateFriendship(FRIENDSHIP_EVENT_WALK_CYCLE)".into()));
    }

    let species_egg = mon.get_value(engine, MON_DATA_SPECIES_OR_EGG) as u16;

    if species_egg as i32 == SPECIES_NONE || species_egg as i32 == SPECIES_EGG {
        return;
    }

    let held_item = mon.get_value(engine, MON_DATA_HELD_ITEM) as u16;
    let item_hold_effect = engine.item_param(held_item as i32, ITEM_PARAM_HOLD_EFFECT) as u8;
    let mut friendship_tier = 0usize;
    let mut friendship = mon.get_value(engine, MON_DATA_FRIENDSHIP) as i16;

    if friendship as i32 >= LOW_FRIENDSHIP_LIMIT {
        friendship_tier += 1;
    }

    if friendship as i32 >= MED_FRIENDSHIP_LIMIT {
        friendship_tier += 1;
    }

    let mut change: i8 = S_FRIENDSHIP_CHANGE_TABLE[friendship_event as usize][friendship_tier];

    if change > 0 && mon.get_value(engine, MON_DATA_POKEBALL) as i32 == ITEM_LUXURY_BALL {
        change = change.wrapping_add(1);
    }

    if change > 0 && pokemon_egg_location(mon) == map_id as u32 {
        change = change.wrapping_add(1);
    }

    if change > 0 && item_hold_effect as i32 == HOLD_EFFECT_FRIENDSHIP_UP {
        change = (change as i32 * 150 / 100) as i8;
    }

    friendship = friendship.wrapping_add(change as i16);

    if friendship < 0 {
        friendship = 0;
    }

    if friendship as i32 > MAX_FRIENDSHIP_VALUE {
        friendship = MAX_FRIENDSHIP_VALUE as i16;
    }

    mon.set_value(engine, MON_DATA_FRIENDSHIP, friendship as u32);
}

/// `Pokemon_IncreaseValue` (pokemon.c) for HP, a move's PP and friendship.
pub(crate) fn pokemon_increase_value(engine: &Engine, mon: &mut Pokemon, param: i32, value: i32) {
    match param {
        MON_DATA_HP => {
            let hp = mon.get_value(engine, MON_DATA_HP) as i32;
            let max_hp = mon.get_value(engine, MON_DATA_MAX_HP) as i32;
            if hp + value > max_hp {
                mon.set_value(engine, MON_DATA_HP, max_hp as u32);
            } else {
                mon.set_value(engine, MON_DATA_HP, (hp + value) as u32);
            }
        }
        MON_DATA_FRIENDSHIP => {
            let mut new_value = mon.get_value(engine, MON_DATA_FRIENDSHIP) as i32;

            if new_value + value > MAX_FRIENDSHIP_VALUE {
                new_value = MAX_FRIENDSHIP_VALUE;
            }

            // As in the game: past the cap, 255 + value is stored (in a u8).
            if new_value + value < 0 {
                new_value = 0;
            } else {
                new_value += value;
            }

            mon.set_value(engine, MON_DATA_FRIENDSHIP, new_value as u32);
        }
        MON_DATA_MOVE1_PP..=MON_DATA_MOVE4_PP => {
            let k = param - MON_DATA_MOVE1_PP;
            let pp = mon.get_value(engine, param) as i32;
            let mv = mon.get_value(engine, MON_DATA_MOVE1 + k) as u16;
            let ups = mon.get_value(engine, MON_DATA_MOVE1_PP_UPS + k) as u8;
            let max_pp = engine.move_max_pp(mv, ups) as i32;
            if pp + value > max_pp {
                mon.set_value(engine, param, max_pp as u32);
            } else {
                mon.set_value(engine, param, (pp + value) as u32);
            }
        }
        _ => std::panic::panic_any(crate::battle::UnsupportedPanic(format!("Pokemon_IncreaseValue({param})"))),
    }
}

/// `BoxPokemon_SetMoveSlot` (pokemon.c).
pub(crate) fn pokemon_set_move_slot(engine: &Engine, mon: &mut Pokemon, move_id: u16, move_slot: u8) {
    mon.set_value(engine, MON_DATA_MOVE1 + move_slot as i32, move_id as u32);

    let pp_ups = mon.get_value(engine, MON_DATA_MOVE1_PP_UPS + move_slot as i32) as u8;
    let max_pp = engine.move_max_pp(move_id, pp_ups);

    mon.set_value(engine, MON_DATA_MOVE1_PP + move_slot as i32, max_pp as u32);
}

/// `BoxPokemon_AddMove` (pokemon.c).
pub(crate) fn pokemon_add_move(engine: &Engine, mon: &mut Pokemon, move_id: u16) -> u16 {
    let mut result = LEARNSET_ALL_SLOTS_FILLED;

    for i in 0..LEARNED_MOVES_MAX {
        let slot_move = mon.get_value(engine, MON_DATA_MOVE1 + i) as u16;
        if slot_move as i32 == MOVE_NONE {
            pokemon_set_move_slot(engine, mon, move_id, i as u8);
            result = move_id;
            break;
        } else if slot_move == move_id {
            result = LEARNSET_MOVE_ALREADY_KNOWN;
            break;
        }
    }

    result
}

/// `Pokemon_LevelUpMove` (pokemon.c).
pub(crate) fn pokemon_level_up_move(engine: &Engine, mon: &mut Pokemon, index: &mut i32, move_id: &mut u16) -> u16 {
    let mut result = MOVE_NONE as u16;
    let species = mon.get_value(engine, MON_DATA_SPECIES) as u16;
    let form = mon.get_value(engine, MON_DATA_FORM) as i32;
    let level = mon.get_value(engine, MON_DATA_LEVEL) as u8;

    let moves = engine.learnset(species as i32, form);
    let at = |i: i32| -> u16 { if i < 0 { LEARNSET_SENTINEL_ENTRY } else { moves.get(i as usize).copied().unwrap_or(LEARNSET_SENTINEL_ENTRY) } };

    if at(*index) == LEARNSET_SENTINEL_ENTRY {
        return MOVE_NONE as u16;
    }

    while (at(*index) as i32 & 0xFE00) != (level as i32) << 9 {
        *index += 1;
        if at(*index) == LEARNSET_SENTINEL_ENTRY {
            return MOVE_NONE as u16;
        }
    }

    if (at(*index) as i32 & 0xFE00) == (level as i32) << 9 {
        *move_id = at(*index) & 0x1FF;
        *index += 1;
        result = pokemon_add_move(engine, mon, *move_id);
    }

    result
}

/// `Pokemon_HasPokerus` (pokemon.c).
pub(crate) fn pokemon_has_pokerus(engine: &Engine, party: &Party, param1: u8) -> u8 {
    let mut party_slot = 0usize;
    let mut v1: u8 = 1;
    let mut param1 = param1;
    let mut result: u8 = 0;

    if param1 != 0 {
        loop {
            if param1 & 1 != 0 && party.mons[party_slot.min(5)].get_value(engine, MON_DATA_POKERUS) != 0 {
                result |= v1;
            }

            party_slot += 1;
            v1 = v1.wrapping_shl(1);
            param1 >>= 1;
            if param1 == 0 {
                break;
            }
        }
    } else if party.mons[party_slot].get_value(engine, MON_DATA_POKERUS) != 0 {
        result += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nature_stat_value() {
        // Lonely (1): +Attack -Defense.
        assert_eq!(pokemon_get_nature_stat_value(1, 100, STAT_ATTACK as u8), 110);
        assert_eq!(pokemon_get_nature_stat_value(1, 100, STAT_DEFENSE as u8), 90);
        assert_eq!(pokemon_get_nature_stat_value(1, 100, STAT_SPEED as u8), 100);
        // Hardy (0) is neutral.
        assert_eq!(pokemon_get_nature_stat_value(0, 100, STAT_ATTACK as u8), 100);
        // The 16-bit product: 600 * 110 = 66000 -> 464 -> 4.
        assert_eq!(pokemon_get_nature_stat_value(1, 600, STAT_ATTACK as u8), 4);
        assert_eq!(pokemon_get_nature_stat_value(1, 100, STAT_HP as u8), 100);
    }

    #[test]
    fn tag_counts() {
        assert_eq!(tag_kinds(TAG_NONE).unwrap().len(), 0);
        assert_eq!(tag_kinds(TAG_TRNAME).unwrap().len(), 1);
        assert_eq!(tag_kinds(TAG_TRCLASS_TRNAME).unwrap().len(), 2);
        assert_eq!(tag_kinds(TAG_TRCLASS_TRNAME_ITEM).unwrap().len(), 3);
        assert_eq!(tag_kinds(TAG_TRCLASS_TRNAME_TRCLASS_TRNAME).unwrap().len(), 4);
        assert_eq!(tag_kinds(TAG_TRCLASS_TRNAME_NICKNAME_TRCLASS_TRNAME_NICKNAME).unwrap().len(), 6);
        assert!(tag_kinds(61).is_none());
    }
}
