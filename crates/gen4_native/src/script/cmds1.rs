//! Port of `src/battle/battle_script.c` (Platinum), lines 1-4050. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `BtlCmd_PlayEncounterAnimation` (battle_script.c:370).
    pub(crate) fn btl_cmd_play_encounter_animation(&mut self) -> bool {
        todo!("BtlCmd_PlayEncounterAnimation")
    }

    /// `BtlCmd_SetPokemonEncounter` (battle_script.c:390).
    pub(crate) fn btl_cmd_set_pokemon_encounter(&mut self) -> bool {
        todo!("BtlCmd_SetPokemonEncounter")
    }

    /// `BtlCmd_PokemonSlideIn` (battle_script.c:437).
    pub(crate) fn btl_cmd_pokemon_slide_in(&mut self) -> bool {
        todo!("BtlCmd_PokemonSlideIn")
    }

    /// `BtlCmd_PokemonSendOut` (battle_script.c:543).
    pub(crate) fn btl_cmd_pokemon_send_out(&mut self) -> bool {
        todo!("BtlCmd_PokemonSendOut")
    }

    /// `BtlCmd_RecallPokemon` (battle_script.c:647).
    pub(crate) fn btl_cmd_recall_pokemon(&mut self) -> bool {
        todo!("BtlCmd_RecallPokemon")
    }

    /// `BtlCmd_DeletePokemon` (battle_script.c:702).
    pub(crate) fn btl_cmd_delete_pokemon(&mut self) -> bool {
        todo!("BtlCmd_DeletePokemon")
    }

    /// `BtlCmd_SetTrainerEncounter` (battle_script.c:724).
    pub(crate) fn btl_cmd_set_trainer_encounter(&mut self) -> bool {
        todo!("BtlCmd_SetTrainerEncounter")
    }

    /// `BtlCmd_ThrowPokeball` (battle_script.c:806).
    pub(crate) fn btl_cmd_throw_pokeball(&mut self) -> bool {
        todo!("BtlCmd_ThrowPokeball")
    }

    /// `BtlCmd_TrainerSlideOut` (battle_script.c:877).
    pub(crate) fn btl_cmd_trainer_slide_out(&mut self) -> bool {
        todo!("BtlCmd_TrainerSlideOut")
    }

    /// `BtlCmd_TrainerSlideIn` (battle_script.c:994).
    pub(crate) fn btl_cmd_trainer_slide_in(&mut self) -> bool {
        todo!("BtlCmd_TrainerSlideIn")
    }

    /// `BtlCmd_BackgroundSlideIn` (battle_script.c:1096).
    pub(crate) fn btl_cmd_background_slide_in(&mut self) -> bool {
        todo!("BtlCmd_BackgroundSlideIn")
    }

    /// `BtlCmd_HealthBoxSlideIn` (battle_script.c:1120).
    pub(crate) fn btl_cmd_health_box_slide_in(&mut self) -> bool {
        todo!("BtlCmd_HealthBoxSlideIn")
    }

    /// `BtlCmd_HealthBoxSlideInDelay` (battle_script.c:1177).
    pub(crate) fn btl_cmd_health_box_slide_in_delay(&mut self) -> bool {
        todo!("BtlCmd_HealthBoxSlideInDelay")
    }

    /// `BtlCmd_HealthBoxSlideOut` (battle_script.c:1236).
    pub(crate) fn btl_cmd_health_box_slide_out(&mut self) -> bool {
        todo!("BtlCmd_HealthBoxSlideOut")
    }

    /// `BtlCmd_Wait` (battle_script.c:1298).
    pub(crate) fn btl_cmd_wait(&mut self) -> bool {
        todo!("BtlCmd_Wait")
    }

    /// `BattleScript_CalcMoveDamage` (battle_script.c:1323).
    pub(crate) fn battle_script_calc_move_damage(&mut self) {
        todo!("BattleScript_CalcMoveDamage")
    }

    /// `BtlCmd_CalcDamage` (battle_script.c:1380).
    pub(crate) fn btl_cmd_calc_damage(&mut self) -> bool {
        todo!("BtlCmd_CalcDamage")
    }

    /// `BtlCmd_CalcMaxDamage` (battle_script.c:1402).
    pub(crate) fn btl_cmd_calc_max_damage(&mut self) -> bool {
        todo!("BtlCmd_CalcMaxDamage")
    }

    /// `BtlCmd_PrintAttackMessage` (battle_script.c:1423).
    pub(crate) fn btl_cmd_print_attack_message(&mut self) -> bool {
        todo!("BtlCmd_PrintAttackMessage")
    }

    /// `BtlCmd_PrintMessage` (battle_script.c:1449).
    pub(crate) fn btl_cmd_print_message(&mut self) -> bool {
        todo!("BtlCmd_PrintMessage")
    }

    /// `BtlCmd_PrintGlobalMessage` (battle_script.c:1480).
    pub(crate) fn btl_cmd_print_global_message(&mut self) -> bool {
        todo!("BtlCmd_PrintGlobalMessage")
    }

    /// `BtlCmd_PrintBufferedMessage` (battle_script.c:1505).
    pub(crate) fn btl_cmd_print_buffered_message(&mut self) -> bool {
        todo!("BtlCmd_PrintBufferedMessage")
    }

    /// `BtlCmd_BufferMessage` (battle_script.c:1529).
    pub(crate) fn btl_cmd_buffer_message(&mut self) -> bool {
        todo!("BtlCmd_BufferMessage")
    }

    /// `BtlCmd_BufferLocalMessage` (battle_script.c:1553).
    pub(crate) fn btl_cmd_buffer_local_message(&mut self) -> bool {
        todo!("BtlCmd_BufferLocalMessage")
    }

    /// `BtlCmd_PlayMoveAnimation` (battle_script.c:1583).
    pub(crate) fn btl_cmd_play_move_animation(&mut self) -> bool {
        todo!("BtlCmd_PlayMoveAnimation")
    }

    /// `BtlCmd_PlayMoveAnimationOnMons` (battle_script.c:1623).
    pub(crate) fn btl_cmd_play_move_animation_on_mons(&mut self) -> bool {
        todo!("BtlCmd_PlayMoveAnimationOnMons")
    }

    /// `BtlCmd_FlickerMon` (battle_script.c:1660).
    pub(crate) fn btl_cmd_flicker_mon(&mut self) -> bool {
        todo!("BtlCmd_FlickerMon")
    }

    /// `BtlCmd_UpdateHealthBarValue` (battle_script.c:1694).
    pub(crate) fn btl_cmd_update_health_bar_value(&mut self) -> bool {
        todo!("BtlCmd_UpdateHealthBarValue")
    }

    /// `BtlCmd_UpdateHealthBar` (battle_script.c:1735).
    pub(crate) fn btl_cmd_update_health_bar(&mut self) -> bool {
        todo!("BtlCmd_UpdateHealthBar")
    }

    /// `BtlCmd_TryFaintMon` (battle_script.c:1763).
    pub(crate) fn btl_cmd_try_faint_mon(&mut self) -> bool {
        todo!("BtlCmd_TryFaintMon")
    }

    /// `BtlCmd_PlayFaintAnimation` (battle_script.c:1794).
    pub(crate) fn btl_cmd_play_faint_animation(&mut self) -> bool {
        todo!("BtlCmd_PlayFaintAnimation")
    }

    /// `BtlCmd_WaitButtonABTime` (battle_script.c:1823).
    pub(crate) fn btl_cmd_wait_button_ab_time(&mut self) -> bool {
        todo!("BtlCmd_WaitButtonABTime")
    }

    /// `BtlCmd_PlaySound` (battle_script.c:1867).
    pub(crate) fn btl_cmd_play_sound(&mut self) -> bool {
        todo!("BtlCmd_PlaySound")
    }

    /// `BtlCmd_CompareVarToValue` (battle_script.c:1891).
    pub(crate) fn btl_cmd_compare_var_to_value(&mut self) -> bool {
        todo!("BtlCmd_CompareVarToValue")
    }

    /// `BtlCmd_CompareMonDataToValue` (battle_script.c:1970).
    pub(crate) fn btl_cmd_compare_mon_data_to_value(&mut self) -> bool {
        todo!("BtlCmd_CompareMonDataToValue")
    }

    /// `BtlCmd_FadeOutBattle` (battle_script.c:2045).
    pub(crate) fn btl_cmd_fade_out_battle(&mut self) -> bool {
        todo!("BtlCmd_FadeOutBattle")
    }

    /// `BtlCmd_GoToSubscript` (battle_script.c:2063).
    pub(crate) fn btl_cmd_go_to_subscript(&mut self) -> bool {
        todo!("BtlCmd_GoToSubscript")
    }

    /// `BtlCmd_GoToEffectScript` (battle_script.c:2080).
    pub(crate) fn btl_cmd_go_to_effect_script(&mut self) -> bool {
        todo!("BtlCmd_GoToEffectScript")
    }

    /// `BtlCmd_GoToMoveScript` (battle_script.c:2111).
    pub(crate) fn btl_cmd_go_to_move_script(&mut self) -> bool {
        todo!("BtlCmd_GoToMoveScript")
    }

    /// `BtlCmd_CalcCrit` (battle_script.c:2150).
    pub(crate) fn btl_cmd_calc_crit(&mut self) -> bool {
        todo!("BtlCmd_CalcCrit")
    }

    /// `BtlCmd_CalcExpGain` (battle_script.c:2187).
    pub(crate) fn btl_cmd_calc_exp_gain(&mut self) -> bool {
        todo!("BtlCmd_CalcExpGain")
    }

    /// `BtlCmd_StartGetExpTask` (battle_script.c:2315).
    pub(crate) fn btl_cmd_start_get_exp_task(&mut self) -> bool {
        todo!("BtlCmd_StartGetExpTask")
    }

    /// `BtlCmd_WaitGetExpTask` (battle_script.c:2340).
    pub(crate) fn btl_cmd_wait_get_exp_task(&mut self) -> bool {
        todo!("BtlCmd_WaitGetExpTask")
    }

    /// `BtlCmd_Dummy2A` (battle_script.c:2360).
    pub(crate) fn btl_cmd_dummy2_a(&mut self) -> bool {
        todo!("BtlCmd_Dummy2A")
    }

    /// `BtlCmd_ShowParty` (battle_script.c:2378).
    pub(crate) fn btl_cmd_show_party(&mut self) -> bool {
        todo!("BtlCmd_ShowParty")
    }

    /// `BtlCmd_WaitMonSelection` (battle_script.c:2429).
    pub(crate) fn btl_cmd_wait_mon_selection(&mut self) -> bool {
        todo!("BtlCmd_WaitMonSelection")
    }

    /// `BtlCmd_SwitchAndUpdateMon` (battle_script.c:2488).
    pub(crate) fn btl_cmd_switch_and_update_mon(&mut self) -> bool {
        todo!("BtlCmd_SwitchAndUpdateMon")
    }

    /// `BtlCmd_GoToIfAnySwitches` (battle_script.c:2537).
    pub(crate) fn btl_cmd_go_to_if_any_switches(&mut self) -> bool {
        todo!("BtlCmd_GoToIfAnySwitches")
    }

    /// `BtlCmd_StartCatchMonTask` (battle_script.c:2570).
    pub(crate) fn btl_cmd_start_catch_mon_task(&mut self) -> bool {
        todo!("BtlCmd_StartCatchMonTask")
    }

    /// `BtlCmd_WaitCatchMonTask` (battle_script.c:2597).
    pub(crate) fn btl_cmd_wait_catch_mon_task(&mut self) -> bool {
        todo!("BtlCmd_WaitCatchMonTask")
    }

    /// `BtlCmd_SetMultiHit` (battle_script.c:2634).
    pub(crate) fn btl_cmd_set_multi_hit(&mut self) -> bool {
        todo!("BtlCmd_SetMultiHit")
    }

    /// `BtlCmd_UpdateVar` (battle_script.c:2675).
    pub(crate) fn btl_cmd_update_var(&mut self) -> bool {
        todo!("BtlCmd_UpdateVar")
    }

    /// `AbilityBlocksSpecificStatReduction` (battle_script.c:2755).
    pub(crate) fn ability_blocks_specific_stat_reduction(&mut self, stat_offset: i32, ability: i32, stat: i32) -> bool {
        todo!("AbilityBlocksSpecificStatReduction")
    }

    /// `SetupNicknameStatMsg` (battle_script.c:2761).
    pub(crate) fn setup_nickname_stat_msg(&mut self, msg_id: i32, stat_offset: i32) {
        todo!("SetupNicknameStatMsg")
    }

    /// `SetupNicknameAbilityStatMsg` (battle_script.c:2769).
    pub(crate) fn setup_nickname_ability_stat_msg(&mut self, msg_id: i32, stat_offset: i32) {
        todo!("SetupNicknameAbilityStatMsg")
    }

    /// `SetupNicknameAbilityNicknameAbilityMsg` (battle_script.c:2778).
    pub(crate) fn setup_nickname_ability_nickname_ability_msg(&mut self, msg_id: i32) {
        todo!("SetupNicknameAbilityNicknameAbilityMsg")
    }

    /// `BtlCmd_ChangeStatStage` (battle_script.c:2804).
    pub(crate) fn btl_cmd_change_stat_stage(&mut self) -> bool {
        todo!("BtlCmd_ChangeStatStage")
    }

    /// `BtlCmd_UpdateMonData` (battle_script.c:2994).
    pub(crate) fn btl_cmd_update_mon_data(&mut self) -> bool {
        todo!("BtlCmd_UpdateMonData")
    }

    /// `BtlCmd_ClearVolatileStatus` (battle_script.c:3094).
    pub(crate) fn btl_cmd_clear_volatile_status(&mut self) -> bool {
        todo!("BtlCmd_ClearVolatileStatus")
    }

    /// `BtlCmd_ToggleVanish` (battle_script.c:3116).
    pub(crate) fn btl_cmd_toggle_vanish(&mut self) -> bool {
        todo!("BtlCmd_ToggleVanish")
    }

    /// `BtlCmd_CheckAbility` (battle_script.c:3145).
    pub(crate) fn btl_cmd_check_ability(&mut self) -> bool {
        todo!("BtlCmd_CheckAbility")
    }

    /// `BtlCmd_Random` (battle_script.c:3200).
    pub(crate) fn btl_cmd_random(&mut self) -> bool {
        todo!("BtlCmd_Random")
    }

    /// `BtlCmd_UpdateVarFromVar` (battle_script.c:3225).
    pub(crate) fn btl_cmd_update_var_from_var(&mut self) -> bool {
        todo!("BtlCmd_UpdateVarFromVar")
    }

    /// `BtlCmd_UpdateMonDataFromVar` (battle_script.c:3321).
    pub(crate) fn btl_cmd_update_mon_data_from_var(&mut self) -> bool {
        todo!("BtlCmd_UpdateMonDataFromVar")
    }

    /// `BtlCmd_GoTo` (battle_script.c:3423).
    pub(crate) fn btl_cmd_go_to(&mut self) -> bool {
        todo!("BtlCmd_GoTo")
    }

    /// `BtlCmd_Call` (battle_script.c:3444).
    pub(crate) fn btl_cmd_call(&mut self) -> bool {
        todo!("BtlCmd_Call")
    }

    /// `BtlCmd_CallFromVar` (battle_script.c:3465).
    pub(crate) fn btl_cmd_call_from_var(&mut self) -> bool {
        todo!("BtlCmd_CallFromVar")
    }

    /// `BtlCmd_SetMirrorMove` (battle_script.c:3483).
    pub(crate) fn btl_cmd_set_mirror_move(&mut self) -> bool {
        todo!("BtlCmd_SetMirrorMove")
    }

    /// `BtlCmd_ResetAllStatChanges` (battle_script.c:3534).
    pub(crate) fn btl_cmd_reset_all_stat_changes(&mut self) -> bool {
        todo!("BtlCmd_ResetAllStatChanges")
    }

    /// `BtlCmd_LockMoveChoice` (battle_script.c:3563).
    pub(crate) fn btl_cmd_lock_move_choice(&mut self) -> bool {
        todo!("BtlCmd_LockMoveChoice")
    }

    /// `BtlCmd_UnlockMoveChoice` (battle_script.c:3587).
    pub(crate) fn btl_cmd_unlock_move_choice(&mut self) -> bool {
        todo!("BtlCmd_UnlockMoveChoice")
    }

    /// `BtlCmd_SetHealthBoxStatusIcon` (battle_script.c:3609).
    pub(crate) fn btl_cmd_set_health_box_status_icon(&mut self) -> bool {
        todo!("BtlCmd_SetHealthBoxStatusIcon")
    }

    /// `BtlCmd_PrintTrainerMessage` (battle_script.c:3632).
    pub(crate) fn btl_cmd_print_trainer_message(&mut self) -> bool {
        todo!("BtlCmd_PrintTrainerMessage")
    }

    /// `BattleScript_CalcPrizeMoney` (battle_script.c:3646).
    pub(crate) fn battle_script_calc_prize_money(&mut self, battler: i32) -> u32 {
        todo!("BattleScript_CalcPrizeMoney")
    }

    /// `BtlCmd_PayPrizeMoney` (battle_script.c:3705).
    pub(crate) fn btl_cmd_pay_prize_money(&mut self) -> bool {
        todo!("BtlCmd_PayPrizeMoney")
    }

    /// `BtlCmd_PlayBattleAnimation` (battle_script.c:3748).
    pub(crate) fn btl_cmd_play_battle_animation(&mut self) -> bool {
        todo!("BtlCmd_PlayBattleAnimation")
    }

    /// `BtlCmd_PlayBattleAnimationOnMons` (battle_script.c:3783).
    pub(crate) fn btl_cmd_play_battle_animation_on_mons(&mut self) -> bool {
        todo!("BtlCmd_PlayBattleAnimationOnMons")
    }

    /// `BtlCmd_PlayBattleAnimationFromVar` (battle_script.c:3818).
    pub(crate) fn btl_cmd_play_battle_animation_from_var(&mut self) -> bool {
        todo!("BtlCmd_PlayBattleAnimationFromVar")
    }

    /// `BtlCmd_PrintRecallMessage` (battle_script.c:3849).
    pub(crate) fn btl_cmd_print_recall_message(&mut self) -> bool {
        todo!("BtlCmd_PrintRecallMessage")
    }

    /// `BtlCmd_PrintSendOutMessage` (battle_script.c:3870).
    pub(crate) fn btl_cmd_print_send_out_message(&mut self) -> bool {
        todo!("BtlCmd_PrintSendOutMessage")
    }

    /// `BtlCmd_PrintEncounterMessage` (battle_script.c:3892).
    pub(crate) fn btl_cmd_print_encounter_message(&mut self) -> bool {
        todo!("BtlCmd_PrintEncounterMessage")
    }

    /// `BtlCmd_PrintFirstSendOutMessage` (battle_script.c:3913).
    pub(crate) fn btl_cmd_print_first_send_out_message(&mut self) -> bool {
        todo!("BtlCmd_PrintFirstSendOutMessage")
    }

    /// `BtlCmd_PrintBufferedTrainerMessage` (battle_script.c:3934).
    pub(crate) fn btl_cmd_print_buffered_trainer_message(&mut self) -> bool {
        todo!("BtlCmd_PrintBufferedTrainerMessage")
    }

    /// `BtlCmd_TryConversion` (battle_script.c:3955).
    pub(crate) fn btl_cmd_try_conversion(&mut self) -> bool {
        todo!("BtlCmd_TryConversion")
    }

    /// `BtlCmd_CompareVarToVar` (battle_script.c:4036).
    pub(crate) fn btl_cmd_compare_var_to_var(&mut self) -> bool {
        todo!("BtlCmd_CompareVarToVar")
    }

}
