//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `void BattleAI_HandleItemUseBeforeAISetup(u8 defaultScoreMoves)` (battle_ai_script_commands.c:283)
    #[allow(unused_variables)]
    pub fn battle_ai_handle_item_use_before_ai_setup(&mut self, default_score_moves: u8) {
        self.unsupported("BattleAI_HandleItemUseBeforeAISetup is not ported")
    }

    /// `void BattleAI_SetupAIData(u8 defaultScoreMoves)` (battle_ai_script_commands.c:312)
    #[allow(unused_variables)]
    pub fn battle_ai_setup_ai_data(&mut self, default_score_moves: u8) {
        self.unsupported("BattleAI_SetupAIData is not ported")
    }

    /// `u8 BattleAI_ChooseMoveOrAction(void)` (battle_ai_script_commands.c:382)
    #[allow(unused_variables)]
    pub fn battle_ai_choose_move_or_action(&mut self) -> u8 {
        self.unsupported("BattleAI_ChooseMoveOrAction is not ported")
    }

    /// `static u8 ChooseMoveOrAction_Singles(void)` (battle_ai_script_commands.c:396)
    #[allow(unused_variables)]
    pub fn choose_move_or_action_singles(&mut self) -> u8 {
        self.unsupported("ChooseMoveOrAction_Singles is not ported")
    }

    /// `static u8 ChooseMoveOrAction_Doubles(void)` (battle_ai_script_commands.c:448)
    #[allow(unused_variables)]
    pub fn choose_move_or_action_doubles(&mut self) -> u8 {
        self.unsupported("ChooseMoveOrAction_Doubles is not ported")
    }

    /// `static void BattleAI_DoAIProcessing(void)` (battle_ai_script_commands.c:572)
    #[allow(unused_variables)]
    pub fn battle_ai_do_ai_processing(&mut self) {
        self.unsupported("BattleAI_DoAIProcessing is not ported")
    }

    /// `static void RecordLastUsedMoveByTarget(void)` (battle_ai_script_commands.c:618)
    #[allow(unused_variables)]
    pub fn record_last_used_move_by_target(&mut self) {
        self.unsupported("RecordLastUsedMoveByTarget is not ported")
    }

    /// `void ClearBattlerMoveHistory(u8 battlerId)` (battle_ai_script_commands.c:635)
    #[allow(unused_variables)]
    pub fn clear_battler_move_history(&mut self, battler_id: u8) {
        self.unsupported("ClearBattlerMoveHistory is not ported")
    }

    /// `void RecordAbilityBattle(u8 battlerId, u8 abilityId)` (battle_ai_script_commands.c:643)
    #[allow(unused_variables)]
    pub fn record_ability_battle(&mut self, battler_id: u8, ability_id: u8) {
        self.unsupported("RecordAbilityBattle is not ported")
    }

    /// `void ClearBattlerAbilityHistory(u8 battlerId)` (battle_ai_script_commands.c:648)
    #[allow(unused_variables)]
    pub fn clear_battler_ability_history(&mut self, battler_id: u8) {
        self.unsupported("ClearBattlerAbilityHistory is not ported")
    }

    /// `void RecordItemEffectBattle(u8 battlerId, u8 itemEffect)` (battle_ai_script_commands.c:653)
    #[allow(unused_variables)]
    pub fn record_item_effect_battle(&mut self, battler_id: u8, item_effect: u8) {
        self.unsupported("RecordItemEffectBattle is not ported")
    }

    /// `void ClearBattlerItemEffectHistory(u8 battlerId)` (battle_ai_script_commands.c:658)
    #[allow(unused_variables)]
    pub fn clear_battler_item_effect_history(&mut self, battler_id: u8) {
        self.unsupported("ClearBattlerItemEffectHistory is not ported")
    }

    /// `static void Cmd_if_random_less_than(void)` (battle_ai_script_commands.c:663)
    #[allow(unused_variables)]
    pub fn cmd_if_random_less_than(&mut self) {
        self.unsupported("Cmd_if_random_less_than is not ported")
    }

    /// `static void Cmd_if_random_greater_than(void)` (battle_ai_script_commands.c:673)
    #[allow(unused_variables)]
    pub fn cmd_if_random_greater_than(&mut self) {
        self.unsupported("Cmd_if_random_greater_than is not ported")
    }

    /// `static void Cmd_if_random_equal(void)` (battle_ai_script_commands.c:683)
    #[allow(unused_variables)]
    pub fn cmd_if_random_equal(&mut self) {
        self.unsupported("Cmd_if_random_equal is not ported")
    }

    /// `static void Cmd_if_random_not_equal(void)` (battle_ai_script_commands.c:693)
    #[allow(unused_variables)]
    pub fn cmd_if_random_not_equal(&mut self) {
        self.unsupported("Cmd_if_random_not_equal is not ported")
    }

    /// `static void Cmd_score(void)` (battle_ai_script_commands.c:703)
    #[allow(unused_variables)]
    pub fn cmd_score(&mut self) {
        self.unsupported("Cmd_score is not ported")
    }

    /// `static void Cmd_if_hp_less_than(void)` (battle_ai_script_commands.c:713)
    #[allow(unused_variables)]
    pub fn cmd_if_hp_less_than(&mut self) {
        self.unsupported("Cmd_if_hp_less_than is not ported")
    }

    /// `static void Cmd_if_hp_more_than(void)` (battle_ai_script_commands.c:728)
    #[allow(unused_variables)]
    pub fn cmd_if_hp_more_than(&mut self) {
        self.unsupported("Cmd_if_hp_more_than is not ported")
    }

    /// `static void Cmd_if_hp_equal(void)` (battle_ai_script_commands.c:743)
    #[allow(unused_variables)]
    pub fn cmd_if_hp_equal(&mut self) {
        self.unsupported("Cmd_if_hp_equal is not ported")
    }

    /// `static void Cmd_if_hp_not_equal(void)` (battle_ai_script_commands.c:758)
    #[allow(unused_variables)]
    pub fn cmd_if_hp_not_equal(&mut self) {
        self.unsupported("Cmd_if_hp_not_equal is not ported")
    }

    /// `static void Cmd_if_status(void)` (battle_ai_script_commands.c:773)
    #[allow(unused_variables)]
    pub fn cmd_if_status(&mut self) {
        self.unsupported("Cmd_if_status is not ported")
    }

    /// `static void Cmd_if_not_status(void)` (battle_ai_script_commands.c:791)
    #[allow(unused_variables)]
    pub fn cmd_if_not_status(&mut self) {
        self.unsupported("Cmd_if_not_status is not ported")
    }

    /// `static void Cmd_if_status2(void)` (battle_ai_script_commands.c:809)
    #[allow(unused_variables)]
    pub fn cmd_if_status2(&mut self) {
        self.unsupported("Cmd_if_status2 is not ported")
    }

    /// `static void Cmd_if_not_status2(void)` (battle_ai_script_commands.c:827)
    #[allow(unused_variables)]
    pub fn cmd_if_not_status2(&mut self) {
        self.unsupported("Cmd_if_not_status2 is not ported")
    }

    /// `static void Cmd_if_status3(void)` (battle_ai_script_commands.c:845)
    #[allow(unused_variables)]
    pub fn cmd_if_status3(&mut self) {
        self.unsupported("Cmd_if_status3 is not ported")
    }

    /// `static void Cmd_if_not_status3(void)` (battle_ai_script_commands.c:863)
    #[allow(unused_variables)]
    pub fn cmd_if_not_status3(&mut self) {
        self.unsupported("Cmd_if_not_status3 is not ported")
    }

    /// `static void Cmd_if_side_affecting(void)` (battle_ai_script_commands.c:881)
    #[allow(unused_variables)]
    pub fn cmd_if_side_affecting(&mut self) {
        self.unsupported("Cmd_if_side_affecting is not ported")
    }

    /// `static void Cmd_if_not_side_affecting(void)` (battle_ai_script_commands.c:900)
    #[allow(unused_variables)]
    pub fn cmd_if_not_side_affecting(&mut self) {
        self.unsupported("Cmd_if_not_side_affecting is not ported")
    }

    /// `static void Cmd_if_less_than(void)` (battle_ai_script_commands.c:919)
    #[allow(unused_variables)]
    pub fn cmd_if_less_than(&mut self) {
        self.unsupported("Cmd_if_less_than is not ported")
    }

    /// `static void Cmd_if_more_than(void)` (battle_ai_script_commands.c:927)
    #[allow(unused_variables)]
    pub fn cmd_if_more_than(&mut self) {
        self.unsupported("Cmd_if_more_than is not ported")
    }

    /// `static void Cmd_if_equal(void)` (battle_ai_script_commands.c:935)
    #[allow(unused_variables)]
    pub fn cmd_if_equal(&mut self) {
        self.unsupported("Cmd_if_equal is not ported")
    }

    /// `static void Cmd_if_not_equal(void)` (battle_ai_script_commands.c:943)
    #[allow(unused_variables)]
    pub fn cmd_if_not_equal(&mut self) {
        self.unsupported("Cmd_if_not_equal is not ported")
    }

    /// `static void Cmd_if_less_than_ptr(void)` (battle_ai_script_commands.c:951)
    #[allow(unused_variables)]
    pub fn cmd_if_less_than_ptr(&mut self) {
        self.unsupported("Cmd_if_less_than_ptr is not ported")
    }

    /// `static void Cmd_if_more_than_ptr(void)` (battle_ai_script_commands.c:961)
    #[allow(unused_variables)]
    pub fn cmd_if_more_than_ptr(&mut self) {
        self.unsupported("Cmd_if_more_than_ptr is not ported")
    }

    /// `static void Cmd_if_equal_ptr(void)` (battle_ai_script_commands.c:971)
    #[allow(unused_variables)]
    pub fn cmd_if_equal_ptr(&mut self) {
        self.unsupported("Cmd_if_equal_ptr is not ported")
    }

    /// `static void Cmd_if_not_equal_ptr(void)` (battle_ai_script_commands.c:981)
    #[allow(unused_variables)]
    pub fn cmd_if_not_equal_ptr(&mut self) {
        self.unsupported("Cmd_if_not_equal_ptr is not ported")
    }

    /// `static void Cmd_if_move(void)` (battle_ai_script_commands.c:991)
    #[allow(unused_variables)]
    pub fn cmd_if_move(&mut self) {
        self.unsupported("Cmd_if_move is not ported")
    }

    /// `static void Cmd_if_not_move(void)` (battle_ai_script_commands.c:1001)
    #[allow(unused_variables)]
    pub fn cmd_if_not_move(&mut self) {
        self.unsupported("Cmd_if_not_move is not ported")
    }

    /// `static void Cmd_if_in_bytes(void)` (battle_ai_script_commands.c:1011)
    #[allow(unused_variables)]
    pub fn cmd_if_in_bytes(&mut self) {
        self.unsupported("Cmd_if_in_bytes is not ported")
    }

    /// `static void Cmd_if_not_in_bytes(void)` (battle_ai_script_commands.c:1027)
    #[allow(unused_variables)]
    pub fn cmd_if_not_in_bytes(&mut self) {
        self.unsupported("Cmd_if_not_in_bytes is not ported")
    }

    /// `static void Cmd_if_in_hwords(void)` (battle_ai_script_commands.c:1043)
    #[allow(unused_variables)]
    pub fn cmd_if_in_hwords(&mut self) {
        self.unsupported("Cmd_if_in_hwords is not ported")
    }

    /// `static void Cmd_if_not_in_hwords(void)` (battle_ai_script_commands.c:1059)
    #[allow(unused_variables)]
    pub fn cmd_if_not_in_hwords(&mut self) {
        self.unsupported("Cmd_if_not_in_hwords is not ported")
    }

    /// `static void Cmd_if_user_has_attacking_move(void)` (battle_ai_script_commands.c:1075)
    #[allow(unused_variables)]
    pub fn cmd_if_user_has_attacking_move(&mut self) {
        self.unsupported("Cmd_if_user_has_attacking_move is not ported")
    }

    /// `static void Cmd_if_user_has_no_attacking_moves(void)` (battle_ai_script_commands.c:1092)
    #[allow(unused_variables)]
    pub fn cmd_if_user_has_no_attacking_moves(&mut self) {
        self.unsupported("Cmd_if_user_has_no_attacking_moves is not ported")
    }

    /// `static void Cmd_get_turn_count(void)` (battle_ai_script_commands.c:1109)
    #[allow(unused_variables)]
    pub fn cmd_get_turn_count(&mut self) {
        self.unsupported("Cmd_get_turn_count is not ported")
    }

    /// `static void Cmd_get_type(void)` (battle_ai_script_commands.c:1115)
    #[allow(unused_variables)]
    pub fn cmd_get_type(&mut self) {
        self.unsupported("Cmd_get_type is not ported")
    }

    /// `static u8 BattleAI_GetWantedBattler(u8 wantedBattler)` (battle_ai_script_commands.c:1140)
    #[allow(unused_variables)]
    pub fn battle_ai_get_wanted_battler(&mut self, wanted_battler: u8) -> u8 {
        self.unsupported("BattleAI_GetWantedBattler is not ported")
    }

    /// `static void Cmd_is_of_type(void)` (battle_ai_script_commands.c:1156)
    #[allow(unused_variables)]
    pub fn cmd_is_of_type(&mut self) {
        self.unsupported("Cmd_is_of_type is not ported")
    }

    /// `static void Cmd_get_considered_move_power(void)` (battle_ai_script_commands.c:1168)
    #[allow(unused_variables)]
    pub fn cmd_get_considered_move_power(&mut self) {
        self.unsupported("Cmd_get_considered_move_power is not ported")
    }

    /// `static void Cmd_get_how_powerful_move_is(void)` (battle_ai_script_commands.c:1174)
    #[allow(unused_variables)]
    pub fn cmd_get_how_powerful_move_is(&mut self) {
        self.unsupported("Cmd_get_how_powerful_move_is is not ported")
    }

    /// `static void Cmd_get_last_used_battler_move(void)` (battle_ai_script_commands.c:1242)
    #[allow(unused_variables)]
    pub fn cmd_get_last_used_battler_move(&mut self) {
        self.unsupported("Cmd_get_last_used_battler_move is not ported")
    }

    /// `static void Cmd_if_user_goes(void)` (battle_ai_script_commands.c:1268)
    #[allow(unused_variables)]
    pub fn cmd_if_user_goes(&mut self) {
        self.unsupported("Cmd_if_user_goes is not ported")
    }

    /// `static void Cmd_if_user_doesnt_go(void)` (battle_ai_script_commands.c:1276)
    #[allow(unused_variables)]
    pub fn cmd_if_user_doesnt_go(&mut self) {
        self.unsupported("Cmd_if_user_doesnt_go is not ported")
    }

    /// `static void Cmd_nop_2A(void)` (battle_ai_script_commands.c:1284)
    #[allow(unused_variables)]
    pub fn cmd_nop_2_a(&mut self) {
        self.unsupported("Cmd_nop_2A is not ported")
    }

    /// `static void Cmd_nop_2B(void)` (battle_ai_script_commands.c:1288)
    #[allow(unused_variables)]
    pub fn cmd_nop_2_b(&mut self) {
        self.unsupported("Cmd_nop_2B is not ported")
    }

    /// `static void Cmd_count_usable_party_mons(void)` (battle_ai_script_commands.c:1292)
    #[allow(unused_variables)]
    pub fn cmd_count_usable_party_mons(&mut self) {
        self.unsupported("Cmd_count_usable_party_mons is not ported")
    }

    /// `static void Cmd_get_considered_move(void)` (battle_ai_script_commands.c:1338)
    #[allow(unused_variables)]
    pub fn cmd_get_considered_move(&mut self) {
        self.unsupported("Cmd_get_considered_move is not ported")
    }

    /// `static void Cmd_get_considered_move_effect(void)` (battle_ai_script_commands.c:1344)
    #[allow(unused_variables)]
    pub fn cmd_get_considered_move_effect(&mut self) {
        self.unsupported("Cmd_get_considered_move_effect is not ported")
    }

    /// `static void Cmd_get_ability(void)` (battle_ai_script_commands.c:1350)
    #[allow(unused_variables)]
    pub fn cmd_get_ability(&mut self) {
        self.unsupported("Cmd_get_ability is not ported")
    }

    /// `static void Cmd_check_ability(void)` (battle_ai_script_commands.c:1407)
    #[allow(unused_variables)]
    pub fn cmd_check_ability(&mut self) {
        self.unsupported("Cmd_check_ability is not ported")
    }

    /// `static void Cmd_get_highest_type_effectiveness(void)` (battle_ai_script_commands.c:1467)
    #[allow(unused_variables)]
    pub fn cmd_get_highest_type_effectiveness(&mut self) {
        self.unsupported("Cmd_get_highest_type_effectiveness is not ported")
    }

    /// `static void Cmd_if_type_effectiveness(void)` (battle_ai_script_commands.c:1509)
    #[allow(unused_variables)]
    pub fn cmd_if_type_effectiveness(&mut self) {
        self.unsupported("Cmd_if_type_effectiveness is not ported")
    }

    /// `static void Cmd_nop_32(void)` (battle_ai_script_commands.c:1545)
    #[allow(unused_variables)]
    pub fn cmd_nop_32(&mut self) {
        self.unsupported("Cmd_nop_32 is not ported")
    }

    /// `static void Cmd_nop_33(void)` (battle_ai_script_commands.c:1549)
    #[allow(unused_variables)]
    pub fn cmd_nop_33(&mut self) {
        self.unsupported("Cmd_nop_33 is not ported")
    }

    /// `static void Cmd_if_status_in_party(void)` (battle_ai_script_commands.c:1553)
    #[allow(unused_variables)]
    pub fn cmd_if_status_in_party(&mut self) {
        self.unsupported("Cmd_if_status_in_party is not ported")
    }

    /// `static void Cmd_if_status_not_in_party(void)` (battle_ai_script_commands.c:1590)
    #[allow(unused_variables)]
    pub fn cmd_if_status_not_in_party(&mut self) {
        self.unsupported("Cmd_if_status_not_in_party is not ported")
    }

    /// `static void Cmd_get_weather(void)` (battle_ai_script_commands.c:1629)
    #[allow(unused_variables)]
    pub fn cmd_get_weather(&mut self) {
        self.unsupported("Cmd_get_weather is not ported")
    }

    /// `static void Cmd_if_effect(void)` (battle_ai_script_commands.c:1643)
    #[allow(unused_variables)]
    pub fn cmd_if_effect(&mut self) {
        self.unsupported("Cmd_if_effect is not ported")
    }

    /// `static void Cmd_if_not_effect(void)` (battle_ai_script_commands.c:1651)
    #[allow(unused_variables)]
    pub fn cmd_if_not_effect(&mut self) {
        self.unsupported("Cmd_if_not_effect is not ported")
    }

    /// `static void Cmd_if_stat_level_less_than(void)` (battle_ai_script_commands.c:1659)
    #[allow(unused_variables)]
    pub fn cmd_if_stat_level_less_than(&mut self) {
        self.unsupported("Cmd_if_stat_level_less_than is not ported")
    }

    /// `static void Cmd_if_stat_level_more_than(void)` (battle_ai_script_commands.c:1674)
    #[allow(unused_variables)]
    pub fn cmd_if_stat_level_more_than(&mut self) {
        self.unsupported("Cmd_if_stat_level_more_than is not ported")
    }

    /// `static void Cmd_if_stat_level_equal(void)` (battle_ai_script_commands.c:1689)
    #[allow(unused_variables)]
    pub fn cmd_if_stat_level_equal(&mut self) {
        self.unsupported("Cmd_if_stat_level_equal is not ported")
    }

    /// `static void Cmd_if_stat_level_not_equal(void)` (battle_ai_script_commands.c:1704)
    #[allow(unused_variables)]
    pub fn cmd_if_stat_level_not_equal(&mut self) {
        self.unsupported("Cmd_if_stat_level_not_equal is not ported")
    }

    /// `static void Cmd_if_can_faint(void)` (battle_ai_script_commands.c:1719)
    #[allow(unused_variables)]
    pub fn cmd_if_can_faint(&mut self) {
        self.unsupported("Cmd_if_can_faint is not ported")
    }

    /// `static void Cmd_if_cant_faint(void)` (battle_ai_script_commands.c:1748)
    #[allow(unused_variables)]
    pub fn cmd_if_cant_faint(&mut self) {
        self.unsupported("Cmd_if_cant_faint is not ported")
    }

    /// `static void Cmd_if_has_move(void)` (battle_ai_script_commands.c:1779)
    #[allow(unused_variables)]
    pub fn cmd_if_has_move(&mut self) {
        self.unsupported("Cmd_if_has_move is not ported")
    }

    /// `static void Cmd_if_doesnt_have_move(void)` (battle_ai_script_commands.c:1831)
    #[allow(unused_variables)]
    pub fn cmd_if_doesnt_have_move(&mut self) {
        self.unsupported("Cmd_if_doesnt_have_move is not ported")
    }

    /// `static void Cmd_if_has_move_with_effect(void)` (battle_ai_script_commands.c:1865)
    #[allow(unused_variables)]
    pub fn cmd_if_has_move_with_effect(&mut self) {
        self.unsupported("Cmd_if_has_move_with_effect is not ported")
    }

    /// `static void Cmd_if_doesnt_have_move_with_effect(void)` (battle_ai_script_commands.c:1904)
    #[allow(unused_variables)]
    pub fn cmd_if_doesnt_have_move_with_effect(&mut self) {
        self.unsupported("Cmd_if_doesnt_have_move_with_effect is not ported")
    }

    /// `static void Cmd_if_any_move_disabled_or_encored(void)` (battle_ai_script_commands.c:1937)
    #[allow(unused_variables)]
    pub fn cmd_if_any_move_disabled_or_encored(&mut self) {
        self.unsupported("Cmd_if_any_move_disabled_or_encored is not ported")
    }

    /// `static void Cmd_if_curr_move_disabled_or_encored(void)` (battle_ai_script_commands.c:1966)
    #[allow(unused_variables)]
    pub fn cmd_if_curr_move_disabled_or_encored(&mut self) {
        self.unsupported("Cmd_if_curr_move_disabled_or_encored is not ported")
    }

    /// `static void Cmd_flee(void)` (battle_ai_script_commands.c:1988)
    #[allow(unused_variables)]
    pub fn cmd_flee(&mut self) {
        self.unsupported("Cmd_flee is not ported")
    }

    /// `static void Cmd_if_random_safari_flee(void)` (battle_ai_script_commands.c:1993)
    #[allow(unused_variables)]
    pub fn cmd_if_random_safari_flee(&mut self) {
        self.unsupported("Cmd_if_random_safari_flee is not ported")
    }

    /// `static void Cmd_watch(void)` (battle_ai_script_commands.c:2003)
    #[allow(unused_variables)]
    pub fn cmd_watch(&mut self) {
        self.unsupported("Cmd_watch is not ported")
    }

    /// `static void Cmd_get_hold_effect(void)` (battle_ai_script_commands.c:2008)
    #[allow(unused_variables)]
    pub fn cmd_get_hold_effect(&mut self) {
        self.unsupported("Cmd_get_hold_effect is not ported")
    }

    /// `static void Cmd_if_holds_item(void)` (battle_ai_script_commands.c:2025)
    #[allow(unused_variables)]
    pub fn cmd_if_holds_item(&mut self) {
        self.unsupported("Cmd_if_holds_item is not ported")
    }

    /// `static void Cmd_get_gender(void)` (battle_ai_script_commands.c:2052)
    #[allow(unused_variables)]
    pub fn cmd_get_gender(&mut self) {
        self.unsupported("Cmd_get_gender is not ported")
    }

    /// `static void Cmd_is_first_turn_for(void)` (battle_ai_script_commands.c:2066)
    #[allow(unused_variables)]
    pub fn cmd_is_first_turn_for(&mut self) {
        self.unsupported("Cmd_is_first_turn_for is not ported")
    }

    /// `static void Cmd_get_stockpile_count(void)` (battle_ai_script_commands.c:2080)
    #[allow(unused_variables)]
    pub fn cmd_get_stockpile_count(&mut self) {
        self.unsupported("Cmd_get_stockpile_count is not ported")
    }

    /// `static void Cmd_is_double_battle(void)` (battle_ai_script_commands.c:2094)
    #[allow(unused_variables)]
    pub fn cmd_is_double_battle(&mut self) {
        self.unsupported("Cmd_is_double_battle is not ported")
    }

    /// `static void Cmd_get_used_held_item(void)` (battle_ai_script_commands.c:2101)
    #[allow(unused_variables)]
    pub fn cmd_get_used_held_item(&mut self) {
        self.unsupported("Cmd_get_used_held_item is not ported")
    }

    /// `static void Cmd_get_move_type_from_result(void)` (battle_ai_script_commands.c:2115)
    #[allow(unused_variables)]
    pub fn cmd_get_move_type_from_result(&mut self) {
        self.unsupported("Cmd_get_move_type_from_result is not ported")
    }

    /// `static void Cmd_get_move_power_from_result(void)` (battle_ai_script_commands.c:2122)
    #[allow(unused_variables)]
    pub fn cmd_get_move_power_from_result(&mut self) {
        self.unsupported("Cmd_get_move_power_from_result is not ported")
    }

    /// `static void Cmd_get_move_effect_from_result(void)` (battle_ai_script_commands.c:2129)
    #[allow(unused_variables)]
    pub fn cmd_get_move_effect_from_result(&mut self) {
        self.unsupported("Cmd_get_move_effect_from_result is not ported")
    }

    /// `static void Cmd_get_protect_count(void)` (battle_ai_script_commands.c:2136)
    #[allow(unused_variables)]
    pub fn cmd_get_protect_count(&mut self) {
        self.unsupported("Cmd_get_protect_count is not ported")
    }

    /// `static void Cmd_nop_52(void)` (battle_ai_script_commands.c:2150)
    #[allow(unused_variables)]
    pub fn cmd_nop_52(&mut self) {
        self.unsupported("Cmd_nop_52 is not ported")
    }

    /// `static void Cmd_nop_53(void)` (battle_ai_script_commands.c:2154)
    #[allow(unused_variables)]
    pub fn cmd_nop_53(&mut self) {
        self.unsupported("Cmd_nop_53 is not ported")
    }

    /// `static void Cmd_nop_54(void)` (battle_ai_script_commands.c:2158)
    #[allow(unused_variables)]
    pub fn cmd_nop_54(&mut self) {
        self.unsupported("Cmd_nop_54 is not ported")
    }

    /// `static void Cmd_nop_55(void)` (battle_ai_script_commands.c:2162)
    #[allow(unused_variables)]
    pub fn cmd_nop_55(&mut self) {
        self.unsupported("Cmd_nop_55 is not ported")
    }

    /// `static void Cmd_nop_56(void)` (battle_ai_script_commands.c:2166)
    #[allow(unused_variables)]
    pub fn cmd_nop_56(&mut self) {
        self.unsupported("Cmd_nop_56 is not ported")
    }

    /// `static void Cmd_nop_57(void)` (battle_ai_script_commands.c:2170)
    #[allow(unused_variables)]
    pub fn cmd_nop_57(&mut self) {
        self.unsupported("Cmd_nop_57 is not ported")
    }

    /// `static void Cmd_call(void)` (battle_ai_script_commands.c:2174)
    #[allow(unused_variables)]
    pub fn ai_cmd_call(&mut self) {
        self.unsupported("Cmd_call is not ported")
    }

    /// `static void Cmd_goto(void)` (battle_ai_script_commands.c:2180)
    #[allow(unused_variables)]
    pub fn ai_cmd_goto(&mut self) {
        self.unsupported("Cmd_goto is not ported")
    }

    /// `static void Cmd_end(void)` (battle_ai_script_commands.c:2185)
    #[allow(unused_variables)]
    pub fn ai_cmd_end(&mut self) {
        self.unsupported("Cmd_end is not ported")
    }

    /// `static void Cmd_if_level_cond(void)` (battle_ai_script_commands.c:2191)
    #[allow(unused_variables)]
    pub fn cmd_if_level_cond(&mut self) {
        self.unsupported("Cmd_if_level_cond is not ported")
    }

    /// `static void Cmd_if_target_taunted(void)` (battle_ai_script_commands.c:2216)
    #[allow(unused_variables)]
    pub fn cmd_if_target_taunted(&mut self) {
        self.unsupported("Cmd_if_target_taunted is not ported")
    }

    /// `static void Cmd_if_target_not_taunted(void)` (battle_ai_script_commands.c:2224)
    #[allow(unused_variables)]
    pub fn cmd_if_target_not_taunted(&mut self) {
        self.unsupported("Cmd_if_target_not_taunted is not ported")
    }

    /// `static void Cmd_if_target_is_ally(void)` (battle_ai_script_commands.c:2232)
    #[allow(unused_variables)]
    pub fn cmd_if_target_is_ally(&mut self) {
        self.unsupported("Cmd_if_target_is_ally is not ported")
    }

    /// `static void Cmd_if_flash_fired(void)` (battle_ai_script_commands.c:2240)
    #[allow(unused_variables)]
    pub fn cmd_if_flash_fired(&mut self) {
        self.unsupported("Cmd_if_flash_fired is not ported")
    }

    /// `static void AIStackPushVar(const u8 *var)` (battle_ai_script_commands.c:2250)
    #[allow(unused_variables)]
    pub fn ai_stack_push_var(&mut self, var: u32 /* u8 *var (an address) */) {
        self.unsupported("AIStackPushVar is not ported")
    }

    /// `static void UNUSED AIStackPushVar_cursor(void)` (battle_ai_script_commands.c:2255)
    #[allow(unused_variables)]
    pub fn ai_stack_push_var_cursor(&mut self) {
        self.unsupported("AIStackPushVar_cursor is not ported")
    }

    /// `static bool8 AIStackPop(void)` (battle_ai_script_commands.c:2260)
    #[allow(unused_variables)]
    pub fn ai_stack_pop(&mut self) -> bool {
        self.unsupported("AIStackPop is not ported")
    }

}
