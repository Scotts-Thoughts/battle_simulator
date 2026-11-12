//! Port of `src/battle/battle_script.c` (Platinum), lines 8101-12123. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

/// `BattleMessageParams` (message building; fill in as the port needs it).
#[derive(Clone, Debug, Default)]
pub struct BattleMessageParams {
    pub id: i32,
    pub tags: i32,
    pub params: [i32; 6],
}

impl<'e> Battle<'e> {
    /// `BtlCmd_TryPluck` (battle_script.c:8116).
    pub(crate) fn btl_cmd_try_pluck(&mut self) -> bool {
        todo!("BtlCmd_TryPluck")
    }

    /// `BtlCmd_TryFling` (battle_script.c:8144).
    pub(crate) fn btl_cmd_try_fling(&mut self) -> bool {
        todo!("BtlCmd_TryFling")
    }

    /// `BtlCmd_YesNoMenu` (battle_script.c:8166).
    pub(crate) fn btl_cmd_yes_no_menu(&mut self) -> bool {
        todo!("BtlCmd_YesNoMenu")
    }

    /// `BtlCmd_WaitYesNoResult` (battle_script.c:8192).
    pub(crate) fn btl_cmd_wait_yes_no_result(&mut self) -> bool {
        todo!("BtlCmd_WaitYesNoResult")
    }

    /// `BtlCmd_ChoosePokemonMenu` (battle_script.c:8221).
    pub(crate) fn btl_cmd_choose_pokemon_menu(&mut self) -> bool {
        todo!("BtlCmd_ChoosePokemonMenu")
    }

    /// `BtlCmd_WaitPokemonMenuResult` (battle_script.c:8249).
    pub(crate) fn btl_cmd_wait_pokemon_menu_result(&mut self) -> bool {
        todo!("BtlCmd_WaitPokemonMenuResult")
    }

    /// `BtlCmd_SetLinkBattleResult` (battle_script.c:8276).
    pub(crate) fn btl_cmd_set_link_battle_result(&mut self) -> bool {
        todo!("BtlCmd_SetLinkBattleResult")
    }

    /// `BtlCmd_CheckStealthRock` (battle_script.c:8302).
    pub(crate) fn btl_cmd_check_stealth_rock(&mut self) -> bool {
        todo!("BtlCmd_CheckStealthRock")
    }

    /// `BtlCmd_CheckEffectActivation` (battle_script.c:8363).
    pub(crate) fn btl_cmd_check_effect_activation(&mut self) -> bool {
        todo!("BtlCmd_CheckEffectActivation")
    }

    /// `BtlCmd_CheckChatterActivation` (battle_script.c:8397).
    pub(crate) fn btl_cmd_check_chatter_activation(&mut self) -> bool {
        todo!("BtlCmd_CheckChatterActivation")
    }

    /// `BtlCmd_GetCurrentMoveData` (battle_script.c:8451).
    pub(crate) fn btl_cmd_get_current_move_data(&mut self) -> bool {
        todo!("BtlCmd_GetCurrentMoveData")
    }

    /// `BtlCmd_SetMosaic` (battle_script.c:8473).
    pub(crate) fn btl_cmd_set_mosaic(&mut self) -> bool {
        todo!("BtlCmd_SetMosaic")
    }

    /// `BtlCmd_ChangeForm` (battle_script.c:8496).
    pub(crate) fn btl_cmd_change_form(&mut self) -> bool {
        todo!("BtlCmd_ChangeForm")
    }

    /// `BtlCmd_SetBattleBackground` (battle_script.c:8514).
    pub(crate) fn btl_cmd_set_battle_background(&mut self) -> bool {
        todo!("BtlCmd_SetBattleBackground")
    }

    /// `BtlCmd_UseBagItem` (battle_script.c:8533).
    pub(crate) fn btl_cmd_use_bag_item(&mut self) -> bool {
        todo!("BtlCmd_UseBagItem")
    }

    /// `BtlCmd_TryEscape` (battle_script.c:8555).
    pub(crate) fn btl_cmd_try_escape(&mut self) -> bool {
        todo!("BtlCmd_TryEscape")
    }

    /// `BtlCmd_ShowBattleStartPartyGauge` (battle_script.c:8580).
    pub(crate) fn btl_cmd_show_battle_start_party_gauge(&mut self) -> bool {
        todo!("BtlCmd_ShowBattleStartPartyGauge")
    }

    /// `BtlCmd_HideBattleStartPartyGauge` (battle_script.c:8601).
    pub(crate) fn btl_cmd_hide_battle_start_party_gauge(&mut self) -> bool {
        todo!("BtlCmd_HideBattleStartPartyGauge")
    }

    /// `BtlCmd_ShowPartyGauge` (battle_script.c:8622).
    pub(crate) fn btl_cmd_show_party_gauge(&mut self) -> bool {
        todo!("BtlCmd_ShowPartyGauge")
    }

    /// `BtlCmd_HidePartyGauge` (battle_script.c:8643).
    pub(crate) fn btl_cmd_hide_party_gauge(&mut self) -> bool {
        todo!("BtlCmd_HidePartyGauge")
    }

    /// `BtlCmd_LoadPartyGaugeGraphics` (battle_script.c:8661).
    pub(crate) fn btl_cmd_load_party_gauge_graphics(&mut self) -> bool {
        todo!("BtlCmd_LoadPartyGaugeGraphics")
    }

    /// `BtlCmd_FreePartyGaugeGraphics` (battle_script.c:8676).
    pub(crate) fn btl_cmd_free_party_gauge_graphics(&mut self) -> bool {
        todo!("BtlCmd_FreePartyGaugeGraphics")
    }

    /// `BtlCmd_IncrementGameRecord` (battle_script.c:8684).
    pub(crate) fn btl_cmd_increment_game_record(&mut self) -> bool {
        todo!("BtlCmd_IncrementGameRecord")
    }

    /// `BtlCmd_RestoreSprite` (battle_script.c:8708).
    pub(crate) fn btl_cmd_restore_sprite(&mut self) -> bool {
        todo!("BtlCmd_RestoreSprite")
    }

    /// `BtlCmd_TriggerAbilityOnHit` (battle_script.c:8733).
    pub(crate) fn btl_cmd_trigger_ability_on_hit(&mut self) -> bool {
        todo!("BtlCmd_TriggerAbilityOnHit")
    }

    /// `BtlCmd_SpriteToOAM` (battle_script.c:8755).
    pub(crate) fn btl_cmd_sprite_to_oam(&mut self) -> bool {
        todo!("BtlCmd_SpriteToOAM")
    }

    /// `BtlCmd_OAMToSprite` (battle_script.c:8800).
    pub(crate) fn btl_cmd_oam_to_sprite(&mut self) -> bool {
        todo!("BtlCmd_OAMToSprite")
    }

    /// `BtlCmd_CheckBlackOut` (battle_script.c:8846).
    pub(crate) fn btl_cmd_check_black_out(&mut self) -> bool {
        todo!("BtlCmd_CheckBlackOut")
    }

    /// `BtlCmd_BoostRandomStatBy2` (battle_script.c:8932).
    pub(crate) fn btl_cmd_boost_random_stat_by2(&mut self) -> bool {
        todo!("BtlCmd_BoostRandomStatBy2")
    }

    /// `BtlCmd_RemoveItem` (battle_script.c:8972).
    pub(crate) fn btl_cmd_remove_item(&mut self) -> bool {
        todo!("BtlCmd_RemoveItem")
    }

    /// `BtlCmd_TryRecycle` (battle_script.c:9000).
    pub(crate) fn btl_cmd_try_recycle(&mut self) -> bool {
        todo!("BtlCmd_TryRecycle")
    }

    /// `BtlCmd_TriggerHeldItemOnHit` (battle_script.c:9025).
    pub(crate) fn btl_cmd_trigger_held_item_on_hit(&mut self) -> bool {
        todo!("BtlCmd_TriggerHeldItemOnHit")
    }

    /// `BtlCmd_PrintBattleResultMessage` (battle_script.c:9044).
    pub(crate) fn btl_cmd_print_battle_result_message(&mut self) -> bool {
        todo!("BtlCmd_PrintBattleResultMessage")
    }

    /// `BtlCmd_PrintEscapeMessage` (battle_script.c:9059).
    pub(crate) fn btl_cmd_print_escape_message(&mut self) -> bool {
        todo!("BtlCmd_PrintEscapeMessage")
    }

    /// `BtlCmd_PrintForfeitMessage` (battle_script.c:9074).
    pub(crate) fn btl_cmd_print_forfeit_message(&mut self) -> bool {
        todo!("BtlCmd_PrintForfeitMessage")
    }

    /// `BtlCmd_CheckHoldOnWith1HP` (battle_script.c:9098).
    pub(crate) fn btl_cmd_check_hold_on_with1_hp(&mut self) -> bool {
        todo!("BtlCmd_CheckHoldOnWith1HP")
    }

    /// `BtlCmd_TryRestoreStatusOnSwitch` (battle_script.c:9139).
    pub(crate) fn btl_cmd_try_restore_status_on_switch(&mut self) -> bool {
        todo!("BtlCmd_TryRestoreStatusOnSwitch")
    }

    /// `BtlCmd_CheckSubstitute` (battle_script.c:9173).
    pub(crate) fn btl_cmd_check_substitute(&mut self) -> bool {
        todo!("BtlCmd_CheckSubstitute")
    }

    /// `BtlCmd_CheckIgnoreWeather` (battle_script.c:9195).
    pub(crate) fn btl_cmd_check_ignore_weather(&mut self) -> bool {
        todo!("BtlCmd_CheckIgnoreWeather")
    }

    /// `BtlCmd_SetRandomTarget` (battle_script.c:9218).
    pub(crate) fn btl_cmd_set_random_target(&mut self) -> bool {
        todo!("BtlCmd_SetRandomTarget")
    }

    /// `BtlCmd_TriggerHeldItemOnPivotMove` (battle_script.c:9239).
    pub(crate) fn btl_cmd_trigger_held_item_on_pivot_move(&mut self) -> bool {
        todo!("BtlCmd_TriggerHeldItemOnPivotMove")
    }

    /// `BtlCmd_RefreshSprite` (battle_script.c:9262).
    pub(crate) fn btl_cmd_refresh_sprite(&mut self) -> bool {
        todo!("BtlCmd_RefreshSprite")
    }

    /// `BtlCmd_PlayMoveHitSound` (battle_script.c:9283).
    pub(crate) fn btl_cmd_play_move_hit_sound(&mut self) -> bool {
        todo!("BtlCmd_PlayMoveHitSound")
    }

    /// `BtlCmd_PlayBGM` (battle_script.c:9305).
    pub(crate) fn btl_cmd_play_bgm(&mut self) -> bool {
        todo!("BtlCmd_PlayBGM")
    }

    /// `BtlCmd_CheckSafariGameDone` (battle_script.c:9327).
    pub(crate) fn btl_cmd_check_safari_game_done(&mut self) -> bool {
        todo!("BtlCmd_CheckSafariGameDone")
    }

    /// `BtlCmd_WaitTime` (battle_script.c:9353).
    pub(crate) fn btl_cmd_wait_time(&mut self) -> bool {
        todo!("BtlCmd_WaitTime")
    }

    /// `BtlCmd_CheckCurMoveIsType` (battle_script.c:9388).
    pub(crate) fn btl_cmd_check_cur_move_is_type(&mut self) -> bool {
        todo!("BtlCmd_CheckCurMoveIsType")
    }

    /// `BtlCmd_LoadArchivedMonData` (battle_script.c:9414).
    pub(crate) fn btl_cmd_load_archived_mon_data(&mut self) -> bool {
        todo!("BtlCmd_LoadArchivedMonData")
    }

    /// `BtlCmd_RefreshMonData` (battle_script.c:9438).
    pub(crate) fn btl_cmd_refresh_mon_data(&mut self) -> bool {
        todo!("BtlCmd_RefreshMonData")
    }

    /// `BtlCmd_End` (battle_script.c:9459).
    pub(crate) fn btl_cmd_end(&mut self) -> bool {
        todo!("BtlCmd_End")
    }

    // BattleScript_Read, _Iter, _Jump, _Call and _VarAddress are in script/mod.rs.

    /// `BattleScript_GetExpTask` (battle_script.c:9685).  // CHECK the signature
    // void BattleScript_GetExpTask(SysTask *task, void *inData) is a task: port it as synchronous code where it is started.
    /// `BattleScript_CalcEffortValues` (battle_script.c:10214).  // CHECK the signature
    pub(crate) fn battle_script_calc_effort_values(&mut self, party: usize, slot: i32, species: i32, form: i32) {
        todo!("BattleScript_CalcEffortValues")
    }

    /// `BattleScript_CatchMonTask` (battle_script.c:10354).  // CHECK the signature
    // void BattleScript_CatchMonTask(SysTask *task, void *inData) is a task: port it as synchronous code where it is started.
    /// `BattleScript_CalcCatchShakes` (battle_script.c:10904).
    pub(crate) fn battle_script_calc_catch_shakes(&mut self) -> i32 {
        todo!("BattleScript_CalcCatchShakes")
    }

    /// `BattleScript_Battler` (battle_script.c:11030).
    pub(crate) fn battle_script_battler(&mut self, battler_in: i32) -> i32 {
        todo!("BattleScript_Battler")
    }

    /// `BattleMessageParams_Make` (battle_script.c:11221).  // CHECK the signature
    pub(crate) fn battle_message_params_make(&mut self, msg_params: &mut BattleMessageParams) {
        todo!("BattleMessageParams_Make")
    }

    /// `BattleMessage_Make` (battle_script.c:11326).  // CHECK the signature
    pub(crate) fn battle_message_make(&mut self, msg_params: &mut BattleMessageParams, msg: &mut BattleMessage) {
        todo!("BattleMessage_Make")
    }

    /// `BattleMessage_NameTag` (battle_script.c:11679).
    pub(crate) fn battle_message_name_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_NameTag")
    }

    /// `BattleMessage_MoveTag` (battle_script.c:11700).
    pub(crate) fn battle_message_move_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_MoveTag")
    }

    /// `BattleMessage_ItemTag` (battle_script.c:11726).
    pub(crate) fn battle_message_item_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_ItemTag")
    }

    /// `BattleMessage_NumTag` (battle_script.c:11763).
    pub(crate) fn battle_message_num_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_NumTag")
    }

    /// `BattleMessage_TypeTag` (battle_script.c:11780).
    pub(crate) fn battle_message_type_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_TypeTag")
    }

    /// `BattleMessage_AbilityTag` (battle_script.c:11798).
    pub(crate) fn battle_message_ability_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_AbilityTag")
    }

    /// `BattleMessage_StatTag` (battle_script.c:11819).
    pub(crate) fn battle_message_stat_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_StatTag")
    }

    /// `BattleMessage_StatusTag` (battle_script.c:11836).
    pub(crate) fn battle_message_status_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_StatusTag")
    }

    /// `BattleMessage_PokeTag` (battle_script.c:11857).
    pub(crate) fn battle_message_poke_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_PokeTag")
    }

    /// `BattleMessage_PoffinTag` (battle_script.c:11873).
    pub(crate) fn battle_message_poffin_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_PoffinTag")
    }

    /// `BattleMessage_FlavorTag` (battle_script.c:11890).
    pub(crate) fn battle_message_flavor_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_FlavorTag")
    }

    /// `BattleMessage_TrainerClassTag` (battle_script.c:11908).
    pub(crate) fn battle_message_trainer_class_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_TrainerClassTag")
    }

    /// `BattleMessage_TrainerNameTag` (battle_script.c:11921).
    pub(crate) fn battle_message_trainer_name_tag(&mut self, battler_in: i32) -> i32 {
        todo!("BattleMessage_TrainerNameTag")
    }

    /// `BattleScript_LoadPartyLevelUpIcon` (battle_script.c:11952).  // CHECK the signature
    pub(crate) fn battle_script_load_party_level_up_icon(&mut self, data: (), mon: &Pokemon) {
        todo!("BattleScript_LoadPartyLevelUpIcon")
    }

    /// `BattleScript_FreePartyLevelUpIcon` (battle_script.c:12039).  // CHECK the signature
    pub(crate) fn battle_script_free_party_level_up_icon(&mut self, data: ()) {
        todo!("BattleScript_FreePartyLevelUpIcon")
    }

    /// `BattleScript_UpdateFriendship` (battle_script.c:12068).
    pub(crate) fn battle_script_update_friendship(&mut self, fainting_battler: i32) {
        todo!("BattleScript_UpdateFriendship")
    }

    /// `BattleAI_SetAbility` (battle_script.c:12106).
    pub(crate) fn battle_ai_set_ability(&mut self, battler: u8, ability: u8) {
        todo!("BattleAI_SetAbility")
    }

    /// `BattleAI_SetHeldItem` (battle_script.c:12119).
    pub(crate) fn battle_ai_set_held_item(&mut self, battler: u8, item: u16) {
        todo!("BattleAI_SetHeldItem")
    }

}
