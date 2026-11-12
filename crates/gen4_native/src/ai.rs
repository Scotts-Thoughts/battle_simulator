//! Port of `src/battle/trainer_ai/trainer_ai.c` (Platinum), lines 1-4200. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `TrainerAI_Init` (trainer_ai.c:211).
    pub fn trainer_ai_init(&mut self, battler: u8, init_score: u8) {
        todo!("TrainerAI_Init")
    }

    /// `TrainerAI_Main` (trainer_ai.c:258).
    pub fn trainer_ai_main(&mut self, battler: u8) -> u8 {
        todo!("TrainerAI_Main")
    }

    /// `TrainerAI_MainSingles` (trainer_ai.c:286).
    pub(crate) fn trainer_ai_main_singles(&mut self) -> u8 {
        todo!("TrainerAI_MainSingles")
    }

    /// `TrainerAI_MainDoubles` (trainer_ai.c:352).
    pub(crate) fn trainer_ai_main_doubles(&mut self) -> u8 {
        todo!("TrainerAI_MainDoubles")
    }

    /// `TrainerAI_EvalMoves` (trainer_ai.c:483).
    pub(crate) fn trainer_ai_eval_moves(&mut self) {
        todo!("TrainerAI_EvalMoves")
    }

    /// `AICmd_IfRandomLessThan` (trainer_ai.c:528).
    pub(crate) fn ai_cmd_if_random_less_than(&mut self) {
        todo!("AICmd_IfRandomLessThan")
    }

    /// `AICmd_IfRandomGreaterThan` (trainer_ai.c:540).
    pub(crate) fn ai_cmd_if_random_greater_than(&mut self) {
        todo!("AICmd_IfRandomGreaterThan")
    }

    /// `AICmd_IfRandomEqualTo` (trainer_ai.c:552).
    pub(crate) fn ai_cmd_if_random_equal_to(&mut self) {
        todo!("AICmd_IfRandomEqualTo")
    }

    /// `AICmd_IfRandomNotEqualTo` (trainer_ai.c:564).
    pub(crate) fn ai_cmd_if_random_not_equal_to(&mut self) {
        todo!("AICmd_IfRandomNotEqualTo")
    }

    /// `AICmd_AddToMoveScore` (trainer_ai.c:576).
    pub(crate) fn ai_cmd_add_to_move_score(&mut self) {
        todo!("AICmd_AddToMoveScore")
    }

    /// `AICmd_IfHPPercentLessThan` (trainer_ai.c:588).
    pub(crate) fn ai_cmd_if_hp_percent_less_than(&mut self) {
        todo!("AICmd_IfHPPercentLessThan")
    }

    /// `AICmd_IfHPPercentGreaterThan` (trainer_ai.c:603).
    pub(crate) fn ai_cmd_if_hp_percent_greater_than(&mut self) {
        todo!("AICmd_IfHPPercentGreaterThan")
    }

    /// `AICmd_IfHPPercentEqualTo` (trainer_ai.c:618).
    pub(crate) fn ai_cmd_if_hp_percent_equal_to(&mut self) {
        todo!("AICmd_IfHPPercentEqualTo")
    }

    /// `AICmd_IfHPPercentNotEqualTo` (trainer_ai.c:633).
    pub(crate) fn ai_cmd_if_hp_percent_not_equal_to(&mut self) {
        todo!("AICmd_IfHPPercentNotEqualTo")
    }

    /// `AICmd_IfStatus` (trainer_ai.c:648).
    pub(crate) fn ai_cmd_if_status(&mut self) {
        todo!("AICmd_IfStatus")
    }

    /// `AICmd_IfNotStatus` (trainer_ai.c:662).
    pub(crate) fn ai_cmd_if_not_status(&mut self) {
        todo!("AICmd_IfNotStatus")
    }

    /// `AICmd_IfVolatileStatus` (trainer_ai.c:676).
    pub(crate) fn ai_cmd_if_volatile_status(&mut self) {
        todo!("AICmd_IfVolatileStatus")
    }

    /// `AICmd_IfNotVolatileStatus` (trainer_ai.c:690).
    pub(crate) fn ai_cmd_if_not_volatile_status(&mut self) {
        todo!("AICmd_IfNotVolatileStatus")
    }

    /// `AICmd_IfMoveEffect` (trainer_ai.c:704).
    pub(crate) fn ai_cmd_if_move_effect(&mut self) {
        todo!("AICmd_IfMoveEffect")
    }

    /// `AICmd_IfNotMoveEffect` (trainer_ai.c:718).
    pub(crate) fn ai_cmd_if_not_move_effect(&mut self) {
        todo!("AICmd_IfNotMoveEffect")
    }

    /// `AICmd_IfSideCondition` (trainer_ai.c:732).
    pub(crate) fn ai_cmd_if_side_condition(&mut self) {
        todo!("AICmd_IfSideCondition")
    }

    /// `AICmd_IfNotSideCondition` (trainer_ai.c:747).
    pub(crate) fn ai_cmd_if_not_side_condition(&mut self) {
        todo!("AICmd_IfNotSideCondition")
    }

    /// `AICmd_IfLoadedLessThan` (trainer_ai.c:762).
    pub(crate) fn ai_cmd_if_loaded_less_than(&mut self) {
        todo!("AICmd_IfLoadedLessThan")
    }

    /// `AICmd_IfLoadedGreaterThan` (trainer_ai.c:774).
    pub(crate) fn ai_cmd_if_loaded_greater_than(&mut self) {
        todo!("AICmd_IfLoadedGreaterThan")
    }

    /// `AICmd_IfLoadedEqualTo` (trainer_ai.c:786).
    pub(crate) fn ai_cmd_if_loaded_equal_to(&mut self) {
        todo!("AICmd_IfLoadedEqualTo")
    }

    /// `AICmd_IfLoadedNotEqualTo` (trainer_ai.c:798).
    pub(crate) fn ai_cmd_if_loaded_not_equal_to(&mut self) {
        todo!("AICmd_IfLoadedNotEqualTo")
    }

    /// `AICmd_IfLoadedMask` (trainer_ai.c:810).
    pub(crate) fn ai_cmd_if_loaded_mask(&mut self) {
        todo!("AICmd_IfLoadedMask")
    }

    /// `AICmd_IfLoadedNotMask` (trainer_ai.c:822).
    pub(crate) fn ai_cmd_if_loaded_not_mask(&mut self) {
        todo!("AICmd_IfLoadedNotMask")
    }

    /// `AICmd_IfMoveEqualTo` (trainer_ai.c:834).
    pub(crate) fn ai_cmd_if_move_equal_to(&mut self) {
        todo!("AICmd_IfMoveEqualTo")
    }

    /// `AICmd_IfMoveNotEqualTo` (trainer_ai.c:846).
    pub(crate) fn ai_cmd_if_move_not_equal_to(&mut self) {
        todo!("AICmd_IfMoveNotEqualTo")
    }

    /// `AICmd_IfLoadedInTable` (trainer_ai.c:858).
    pub(crate) fn ai_cmd_if_loaded_in_table(&mut self) {
        todo!("AICmd_IfLoadedInTable")
    }

    /// `AICmd_IfLoadedNotInTable` (trainer_ai.c:876).
    pub(crate) fn ai_cmd_if_loaded_not_in_table(&mut self) {
        todo!("AICmd_IfLoadedNotInTable")
    }

    /// `AICmd_IfAttackerHasDamagingMoves` (trainer_ai.c:895).
    pub(crate) fn ai_cmd_if_attacker_has_damaging_moves(&mut self) {
        todo!("AICmd_IfAttackerHasDamagingMoves")
    }

    /// `AICmd_IfAttackerHasNoDamagingMoves` (trainer_ai.c:913).
    pub(crate) fn ai_cmd_if_attacker_has_no_damaging_moves(&mut self) {
        todo!("AICmd_IfAttackerHasNoDamagingMoves")
    }

    /// `AICmd_LoadTurnCount` (trainer_ai.c:931).
    pub(crate) fn ai_cmd_load_turn_count(&mut self) {
        todo!("AICmd_LoadTurnCount")
    }

    /// `AICmd_LoadTypeFrom` (trainer_ai.c:937).
    pub(crate) fn ai_cmd_load_type_from(&mut self) {
        todo!("AICmd_LoadTypeFrom")
    }

    /// `AICmd_FlagBattlerIsType` (trainer_ai.c:991).
    pub(crate) fn ai_cmd_flag_battler_is_type(&mut self) {
        todo!("AICmd_FlagBattlerIsType")
    }

    /// `AICmd_LoadMovePower` (trainer_ai.c:1006).
    pub(crate) fn ai_cmd_load_move_power(&mut self) {
        todo!("AICmd_LoadMovePower")
    }

    /// `AICmd_FlagMoveDamageScore` (trainer_ai.c:1012).
    pub(crate) fn ai_cmd_flag_move_damage_score(&mut self) {
        todo!("AICmd_FlagMoveDamageScore")
    }

    /// `AICmd_LoadBattlerPreviousMove` (trainer_ai.c:1068).
    pub(crate) fn ai_cmd_load_battler_previous_move(&mut self) {
        todo!("AICmd_LoadBattlerPreviousMove")
    }

    /// `AICmd_IfTempEqualTo` (trainer_ai.c:1078).
    pub(crate) fn ai_cmd_if_temp_equal_to(&mut self) {
        todo!("AICmd_IfTempEqualTo")
    }

    /// `AICmd_IfTempNotEqualTo` (trainer_ai.c:1090).
    pub(crate) fn ai_cmd_if_temp_not_equal_to(&mut self) {
        todo!("AICmd_IfTempNotEqualTo")
    }

    /// `AICmd_IfSpeedCompareEqualTo` (trainer_ai.c:1102).
    pub(crate) fn ai_cmd_if_speed_compare_equal_to(&mut self) {
        todo!("AICmd_IfSpeedCompareEqualTo")
    }

    /// `AICmd_IfSpeedCompareNotEqualTo` (trainer_ai.c:1114).
    pub(crate) fn ai_cmd_if_speed_compare_not_equal_to(&mut self) {
        todo!("AICmd_IfSpeedCompareNotEqualTo")
    }

    /// `AICmd_CountAlivePartyBattlers` (trainer_ai.c:1126).
    pub(crate) fn ai_cmd_count_alive_party_battlers(&mut self) {
        todo!("AICmd_CountAlivePartyBattlers")
    }

    /// `AICmd_LoadCurrentMove` (trainer_ai.c:1158).
    pub(crate) fn ai_cmd_load_current_move(&mut self) {
        todo!("AICmd_LoadCurrentMove")
    }

    /// `AICmd_LoadCurrentMoveEffect` (trainer_ai.c:1164).
    pub(crate) fn ai_cmd_load_current_move_effect(&mut self) {
        todo!("AICmd_LoadCurrentMoveEffect")
    }

    /// `AICmd_LoadBattlerAbility` (trainer_ai.c:1170).
    pub(crate) fn ai_cmd_load_battler_ability(&mut self) {
        todo!("AICmd_LoadBattlerAbility")
    }

    /// `AICmd_CheckBattlerAbility` (trainer_ai.c:1212).
    pub(crate) fn ai_cmd_check_battler_ability(&mut self) {
        todo!("AICmd_CheckBattlerAbility")
    }

    /// `AICmd_CalcMaxEffectiveness` (trainer_ai.c:1268).
    pub(crate) fn ai_cmd_calc_max_effectiveness(&mut self) {
        todo!("AICmd_CalcMaxEffectiveness")
    }

    /// `AICmd_IfMoveEffectivenessEquals` (trainer_ai.c:1311).
    pub(crate) fn ai_cmd_if_move_effectiveness_equals(&mut self) {
        todo!("AICmd_IfMoveEffectivenessEquals")
    }

    /// `AICmd_IfPartyMemberStatus` (trainer_ai.c:1348).
    pub(crate) fn ai_cmd_if_party_member_status(&mut self) {
        todo!("AICmd_IfPartyMemberStatus")
    }

    /// `AICmd_IfPartyMemberNotStatus` (trainer_ai.c:1381).
    pub(crate) fn ai_cmd_if_party_member_not_status(&mut self) {
        todo!("AICmd_IfPartyMemberNotStatus")
    }

    /// `AICmd_LoadCurrentWeather` (trainer_ai.c:1414).
    pub(crate) fn ai_cmd_load_current_weather(&mut self) {
        todo!("AICmd_LoadCurrentWeather")
    }

    /// `AICmd_IfCurrentMoveEffectEqualTo` (trainer_ai.c:1441).
    pub(crate) fn ai_cmd_if_current_move_effect_equal_to(&mut self) {
        todo!("AICmd_IfCurrentMoveEffectEqualTo")
    }

    /// `AICmd_IfCurrentMoveEffectNotEqualTo` (trainer_ai.c:1453).
    pub(crate) fn ai_cmd_if_current_move_effect_not_equal_to(&mut self) {
        todo!("AICmd_IfCurrentMoveEffectNotEqualTo")
    }

    /// `AICmd_IfStatStageLessThan` (trainer_ai.c:1465).
    pub(crate) fn ai_cmd_if_stat_stage_less_than(&mut self) {
        todo!("AICmd_IfStatStageLessThan")
    }

    /// `AICmd_IfStatStageGreaterThan` (trainer_ai.c:1480).
    pub(crate) fn ai_cmd_if_stat_stage_greater_than(&mut self) {
        todo!("AICmd_IfStatStageGreaterThan")
    }

    /// `AICmd_IfStatStageEqualTo` (trainer_ai.c:1495).
    pub(crate) fn ai_cmd_if_stat_stage_equal_to(&mut self) {
        todo!("AICmd_IfStatStageEqualTo")
    }

    /// `AICmd_IfStatStageNotEqualTo` (trainer_ai.c:1510).
    pub(crate) fn ai_cmd_if_stat_stage_not_equal_to(&mut self) {
        todo!("AICmd_IfStatStageNotEqualTo")
    }

    /// `AICmd_IfCurrentMoveKills` (trainer_ai.c:1525).
    pub(crate) fn ai_cmd_if_current_move_kills(&mut self) {
        todo!("AICmd_IfCurrentMoveKills")
    }

    /// `AICmd_IfCurrentMoveDoesNotKill` (trainer_ai.c:1576).
    pub(crate) fn ai_cmd_if_current_move_does_not_kill(&mut self) {
        todo!("AICmd_IfCurrentMoveDoesNotKill")
    }

    /// `AICmd_IfMoveKnown` (trainer_ai.c:1627).
    pub(crate) fn ai_cmd_if_move_known(&mut self) {
        todo!("AICmd_IfMoveKnown")
    }

    /// `AICmd_IfMoveNotKnown` (trainer_ai.c:1683).
    pub(crate) fn ai_cmd_if_move_not_known(&mut self) {
        todo!("AICmd_IfMoveNotKnown")
    }

    /// `AICmd_IfMoveEffectKnown` (trainer_ai.c:1739).
    pub(crate) fn ai_cmd_if_move_effect_known(&mut self) {
        todo!("AICmd_IfMoveEffectKnown")
    }

    /// `AICmd_IfMoveEffectNotKnown` (trainer_ai.c:1781).
    pub(crate) fn ai_cmd_if_move_effect_not_known(&mut self) {
        todo!("AICmd_IfMoveEffectNotKnown")
    }

    /// `AICmd_IfBattlerUnderEffect` (trainer_ai.c:1823).
    pub(crate) fn ai_cmd_if_battler_under_effect(&mut self) {
        todo!("AICmd_IfBattlerUnderEffect")
    }

    /// `AICmd_IfCurrentMoveMatchesEffect` (trainer_ai.c:1850).
    pub(crate) fn ai_cmd_if_current_move_matches_effect(&mut self) {
        todo!("AICmd_IfCurrentMoveMatchesEffect")
    }

    /// `AICmd_Escape` (trainer_ai.c:1875).
    pub(crate) fn ai_cmd_escape(&mut self) {
        todo!("AICmd_Escape")
    }

    /// `AICmd_Dummy3E` (trainer_ai.c:1881).
    pub(crate) fn ai_cmd_dummy3_e(&mut self) {
        todo!("AICmd_Dummy3E")
    }

    /// `AICmd_Dummy3F` (trainer_ai.c:1886).
    pub(crate) fn ai_cmd_dummy3_f(&mut self) {
        todo!("AICmd_Dummy3F")
    }

    /// `AICmd_LoadHeldItem` (trainer_ai.c:1891).
    pub(crate) fn ai_cmd_load_held_item(&mut self) {
        todo!("AICmd_LoadHeldItem")
    }

    /// `AICmd_LoadHeldItemEffect` (trainer_ai.c:1901).
    pub(crate) fn ai_cmd_load_held_item_effect(&mut self) {
        todo!("AICmd_LoadHeldItemEffect")
    }

    /// `AICmd_IfHeldItemEqualTo` (trainer_ai.c:1915).
    pub(crate) fn ai_cmd_if_held_item_equal_to(&mut self) {
        todo!("AICmd_IfHeldItemEqualTo")
    }

    /// `AICmd_IfFieldConditionsMask` (trainer_ai.c:1936).
    pub(crate) fn ai_cmd_if_field_conditions_mask(&mut self) {
        todo!("AICmd_IfFieldConditionsMask")
    }

    /// `AICmd_LoadSpikesLayers` (trainer_ai.c:1948).
    pub(crate) fn ai_cmd_load_spikes_layers(&mut self) {
        todo!("AICmd_LoadSpikesLayers")
    }

    /// `AICmd_IfAnyPartyMemberIsWounded` (trainer_ai.c:1968).
    pub(crate) fn ai_cmd_if_any_party_member_is_wounded(&mut self) {
        todo!("AICmd_IfAnyPartyMemberIsWounded")
    }

    /// `AICmd_IfAnyPartyMemberUsedPP` (trainer_ai.c:1987).
    pub(crate) fn ai_cmd_if_any_party_member_used_pp(&mut self) {
        todo!("AICmd_IfAnyPartyMemberUsedPP")
    }

    /// `AICmd_LoadFlingPower` (trainer_ai.c:2014).
    pub(crate) fn ai_cmd_load_fling_power(&mut self) {
        todo!("AICmd_LoadFlingPower")
    }

    /// `AICmd_LoadCurrentMovePP` (trainer_ai.c:2024).
    pub(crate) fn ai_cmd_load_current_move_pp(&mut self) {
        todo!("AICmd_LoadCurrentMovePP")
    }

    /// `AICmd_IfCanUseLastResort` (trainer_ai.c:2030).
    pub(crate) fn ai_cmd_if_can_use_last_resort(&mut self) {
        todo!("AICmd_IfCanUseLastResort")
    }

    /// `AICmd_LoadCurrentMoveClass` (trainer_ai.c:2044).
    pub(crate) fn ai_cmd_load_current_move_class(&mut self) {
        todo!("AICmd_LoadCurrentMoveClass")
    }

    /// `AICmd_LoadDefenderLastUsedMoveClass` (trainer_ai.c:2050).
    pub(crate) fn ai_cmd_load_defender_last_used_move_class(&mut self) {
        todo!("AICmd_LoadDefenderLastUsedMoveClass")
    }

    /// `AICmd_LoadBattlerSpeedRank` (trainer_ai.c:2056).
    pub(crate) fn ai_cmd_load_battler_speed_rank(&mut self) {
        todo!("AICmd_LoadBattlerSpeedRank")
    }

    /// `AICmd_LoadBattlerTurnCount` (trainer_ai.c:2096).
    pub(crate) fn ai_cmd_load_battler_turn_count(&mut self) {
        todo!("AICmd_LoadBattlerTurnCount")
    }

    /// `AICmd_IfPartyMemberDealsMoreDamage` (trainer_ai.c:2106).
    pub(crate) fn ai_cmd_if_party_member_deals_more_damage(&mut self) {
        todo!("AICmd_IfPartyMemberDealsMoreDamage")
    }

    /// `AICmd_IfHasSuperEffectiveMove` (trainer_ai.c:2176).
    pub(crate) fn ai_cmd_if_has_super_effective_move(&mut self) {
        todo!("AICmd_IfHasSuperEffectiveMove")
    }

    /// `AICmd_IfBattlerDealsMoreDamage` (trainer_ai.c:2187).
    pub(crate) fn ai_cmd_if_battler_deals_more_damage(&mut self) {
        todo!("AICmd_IfBattlerDealsMoreDamage")
    }

    /// `AICmd_SumPositiveStatStages` (trainer_ai.c:2243).
    pub(crate) fn ai_cmd_sum_positive_stat_stages(&mut self) {
        todo!("AICmd_SumPositiveStatStages")
    }

    /// `AICmd_DiffStatStages` (trainer_ai.c:2259).
    pub(crate) fn ai_cmd_diff_stat_stages(&mut self) {
        todo!("AICmd_DiffStatStages")
    }

    /// `AICmd_IfBattlerHasHigherStat` (trainer_ai.c:2270).
    pub(crate) fn ai_cmd_if_battler_has_higher_stat(&mut self) {
        todo!("AICmd_IfBattlerHasHigherStat")
    }

    /// `AICmd_IfBattlerHasLowerStat` (trainer_ai.c:2287).
    pub(crate) fn ai_cmd_if_battler_has_lower_stat(&mut self) {
        todo!("AICmd_IfBattlerHasLowerStat")
    }

    /// `AICmd_IfBattlerHasEqualStat` (trainer_ai.c:2304).
    pub(crate) fn ai_cmd_if_battler_has_equal_stat(&mut self) {
        todo!("AICmd_IfBattlerHasEqualStat")
    }

    /// `TrainerAI_GetStats` (trainer_ai.c:2330).
    pub(crate) fn trainer_ai_get_stats(&mut self, battler: i32, buf1: &mut i32, buf2: &mut i32, stat: i32) {
        todo!("TrainerAI_GetStats")
    }

    /// `AICmd_CheckIfHighestDamageWithPartner` (trainer_ai.c:2369).
    pub(crate) fn ai_cmd_check_if_highest_damage_with_partner(&mut self) {
        todo!("AICmd_CheckIfHighestDamageWithPartner")
    }

    /// `AICmd_IfBattlerFainted` (trainer_ai.c:2438).
    pub(crate) fn ai_cmd_if_battler_fainted(&mut self) {
        todo!("AICmd_IfBattlerFainted")
    }

    /// `AICmd_IfBattlerNotFainted` (trainer_ai.c:2454).
    pub(crate) fn ai_cmd_if_battler_not_fainted(&mut self) {
        todo!("AICmd_IfBattlerNotFainted")
    }

    /// `AICmd_LoadGender` (trainer_ai.c:2470).
    pub(crate) fn ai_cmd_load_gender(&mut self) {
        todo!("AICmd_LoadGender")
    }

    /// `AICmd_LoadIsFirstTurnInBattle` (trainer_ai.c:2480).
    pub(crate) fn ai_cmd_load_is_first_turn_in_battle(&mut self) {
        todo!("AICmd_LoadIsFirstTurnInBattle")
    }

    /// `AICmd_LoadStockpileCount` (trainer_ai.c:2494).
    pub(crate) fn ai_cmd_load_stockpile_count(&mut self) {
        todo!("AICmd_LoadStockpileCount")
    }

    /// `AICmd_LoadBattleType` (trainer_ai.c:2504).
    pub(crate) fn ai_cmd_load_battle_type(&mut self) {
        todo!("AICmd_LoadBattleType")
    }

    /// `AICmd_LoadRecycleItem` (trainer_ai.c:2510).
    pub(crate) fn ai_cmd_load_recycle_item(&mut self) {
        todo!("AICmd_LoadRecycleItem")
    }

    /// `AICmd_LoadTypeOfLoadedMove` (trainer_ai.c:2520).
    pub(crate) fn ai_cmd_load_type_of_loaded_move(&mut self) {
        todo!("AICmd_LoadTypeOfLoadedMove")
    }

    /// `AICmd_LoadPowerOfLoadedMove` (trainer_ai.c:2526).
    pub(crate) fn ai_cmd_load_power_of_loaded_move(&mut self) {
        todo!("AICmd_LoadPowerOfLoadedMove")
    }

    /// `AICmd_LoadEffectOfLoadedMove` (trainer_ai.c:2532).
    pub(crate) fn ai_cmd_load_effect_of_loaded_move(&mut self) {
        todo!("AICmd_LoadEffectOfLoadedMove")
    }

    /// `AICmd_LoadProtectChain` (trainer_ai.c:2538).
    pub(crate) fn ai_cmd_load_protect_chain(&mut self) {
        todo!("AICmd_LoadProtectChain")
    }

    /// `AICmd_PushAndGoTo` (trainer_ai.c:2554).
    pub(crate) fn ai_cmd_push_and_go_to(&mut self) {
        todo!("AICmd_PushAndGoTo")
    }

    /// `AICmd_GoTo` (trainer_ai.c:2561).
    pub(crate) fn ai_cmd_go_to(&mut self) {
        todo!("AICmd_GoTo")
    }

    /// `AICmd_PopOrEnd` (trainer_ai.c:2568).
    pub(crate) fn ai_cmd_pop_or_end(&mut self) {
        todo!("AICmd_PopOrEnd")
    }

    /// `AICmd_IfLevel` (trainer_ai.c:2579).
    pub(crate) fn ai_cmd_if_level(&mut self) {
        todo!("AICmd_IfLevel")
    }

    /// `AICmd_IfTargetIsTaunted` (trainer_ai.c:2610).
    pub(crate) fn ai_cmd_if_target_is_taunted(&mut self) {
        todo!("AICmd_IfTargetIsTaunted")
    }

    /// `AICmd_IfTargetIsNotTaunted` (trainer_ai.c:2620).
    pub(crate) fn ai_cmd_if_target_is_not_taunted(&mut self) {
        todo!("AICmd_IfTargetIsNotTaunted")
    }

    /// `AICmd_IfTargetIsPartner` (trainer_ai.c:2630).
    pub(crate) fn ai_cmd_if_target_is_partner(&mut self) {
        todo!("AICmd_IfTargetIsPartner")
    }

    /// `AICmd_IfActivatedFlashFire` (trainer_ai.c:2641).
    pub(crate) fn ai_cmd_if_activated_flash_fire(&mut self) {
        todo!("AICmd_IfActivatedFlashFire")
    }

    /// `AICmd_LoadAbility` (trainer_ai.c:2654).
    pub(crate) fn ai_cmd_load_ability(&mut self) {
        todo!("AICmd_LoadAbility")
    }

    /// `AIScript_PushCursor` (trainer_ai.c:2671).
    pub(crate) fn ai_script_push_cursor(&mut self, offset: i32) {
        todo!("AIScript_PushCursor")
    }

    /// `AIScript_PopCursor` (trainer_ai.c:2687).
    pub(crate) fn ai_script_pop_cursor(&mut self) -> bool {
        todo!("AIScript_PopCursor")
    }

    /// `TrainerAI_RecordLastMove` (trainer_ai.c:2705).
    pub(crate) fn trainer_ai_record_last_move(&mut self) {
        todo!("TrainerAI_RecordLastMove")
    }

    /// `AIScript_Read` (trainer_ai.c:2726).
    pub(crate) fn ai_script_read(&mut self) -> i32 {
        todo!("AIScript_Read")
    }

    /// `AIScript_ReadOffset` (trainer_ai.c:2741).
    pub(crate) fn ai_script_read_offset(&mut self, ofs: i32) -> i32 {
        todo!("AIScript_ReadOffset")
    }

    /// `AIScript_Iter` (trainer_ai.c:2752).
    pub(crate) fn ai_script_iter(&mut self, i: i32) {
        todo!("AIScript_Iter")
    }

    /// `AIScript_Battler` (trainer_ai.c:2765).
    pub(crate) fn ai_script_battler(&mut self, in_battler: u8) -> u8 {
        todo!("AIScript_Battler")
    }

    /// `TrainerAI_CalcAllDamage` (trainer_ai.c:2799).
    pub(crate) fn trainer_ai_calc_all_damage(&mut self, attacker: i32, moves: &mut u16, damage_vals: &mut i32, held_item: u16, ivs: &mut u8, ability: i32, embargo_turns: i32, vary_damage: bool) -> i32 {
        todo!("TrainerAI_CalcAllDamage")
    }

    /// `TrainerAI_CalcDamage` (trainer_ai.c:2868).
    pub(crate) fn trainer_ai_calc_damage(&mut self, move_: u16, held_item: u16, ivs: &mut u8, attacker: i32, ability: i32, embargo_turns: i32, variance: u8) -> i32 {
        todo!("TrainerAI_CalcDamage")
    }

    /// `TrainerAI_MoveType` (trainer_ai.c:3127).
    pub(crate) fn trainer_ai_move_type(&mut self, battler: i32, move_: i32) -> i32 {
        todo!("TrainerAI_MoveType")
    }

    /// `AI_PerishSongKO` (trainer_ai.c:3263).
    pub(crate) fn ai_perish_song_ko(&mut self, battler: i32) -> bool {
        todo!("AI_PerishSongKO")
    }

    /// `AI_CannotDamageWonderGuard` (trainer_ai.c:3286).
    pub(crate) fn ai_cannot_damage_wonder_guard(&mut self, battler: i32) -> bool {
        todo!("AI_CannotDamageWonderGuard")
    }

    /// `AI_OnlyIneffectiveMoves` (trainer_ai.c:3361).
    pub(crate) fn ai_only_ineffective_moves(&mut self, battler: i32) -> bool {
        todo!("AI_OnlyIneffectiveMoves")
    }

    /// `AI_HasSuperEffectiveMove` (trainer_ai.c:3560).
    pub(crate) fn ai_has_super_effective_move(&mut self, battler: i32, flag: bool) -> bool {
        todo!("AI_HasSuperEffectiveMove")
    }

    /// `AI_HasAbsorbAbilityInParty` (trainer_ai.c:3640).
    pub(crate) fn ai_has_absorb_ability_in_party(&mut self, battler: i32) -> bool {
        todo!("AI_HasAbsorbAbilityInParty")
    }

    /// `AI_HasPartyMemberWithSuperEffectiveMove` (trainer_ai.c:3727).
    pub(crate) fn ai_has_party_member_with_super_effective_move(&mut self, battler: i32, check_effectiveness: u32, rand: u8) -> bool {
        todo!("AI_HasPartyMemberWithSuperEffectiveMove")
    }

    /// `AI_IsAsleepWithNaturalCure` (trainer_ai.c:3817).
    pub(crate) fn ai_is_asleep_with_natural_cure(&mut self, battler: i32) -> bool {
        todo!("AI_IsAsleepWithNaturalCure")
    }

    /// `AI_IsHeavilyStatBoosted` (trainer_ai.c:3872).
    pub(crate) fn ai_is_heavily_stat_boosted(&mut self, battler: i32) -> bool {
        todo!("AI_IsHeavilyStatBoosted")
    }

    /// `TrainerAI_ShouldSwitch` (trainer_ai.c:3894).
    pub(crate) fn trainer_ai_should_switch(&mut self, battler: i32) -> bool {
        todo!("TrainerAI_ShouldSwitch")
    }

    /// `TrainerAI_PickCommand` (trainer_ai.c:3989).
    pub fn trainer_ai_pick_command(&mut self, battler: i32) -> i32 {
        todo!("TrainerAI_PickCommand")
    }

    /// `TrainerAI_ShouldUseItem` (trainer_ai.c:4056).
    pub(crate) fn trainer_ai_should_use_item(&mut self, battler: i32) -> bool {
        todo!("TrainerAI_ShouldUseItem")
    }

}
