//! Port of `src/battle/battle_controller_player.c` (Platinum), lines 1-4863. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `BattleControllerPlayer_CheckMoveHit` (battle_controller_player.c:217).
    pub fn battle_controller_player_check_move_hit(&mut self, attacker: i32, defender: i32, move_: i32) {
        todo!("BattleControllerPlayer_CheckMoveHit")
    }

    /// `BattleControllerPlayer_InitBattleMons` (battle_controller_player.c:223).
    pub(crate) fn battle_controller_player_init_battle_mons(&mut self) {
        todo!("BattleControllerPlayer_InitBattleMons")
    }

    /// `BattleControllerPlayer_StartEncounter` (battle_controller_player.c:234).
    pub(crate) fn battle_controller_player_start_encounter(&mut self) {
        todo!("BattleControllerPlayer_StartEncounter")
    }

    /// `BattleControllerPlayer_TrainerMessage` (battle_controller_player.c:241).
    pub(crate) fn battle_controller_player_trainer_message(&mut self) {
        todo!("BattleControllerPlayer_TrainerMessage")
    }

    /// `BattleControllerPlayer_ShowBattleMon` (battle_controller_player.c:254).
    pub(crate) fn battle_controller_player_show_battle_mon(&mut self) {
        todo!("BattleControllerPlayer_ShowBattleMon")
    }

    /// `BattleControllerPlayer_InitCommandSelection` (battle_controller_player.c:269).
    pub(crate) fn battle_controller_player_init_command_selection(&mut self) {
        todo!("BattleControllerPlayer_InitCommandSelection")
    }

    /// `SingleControllerForSide` (battle_controller_player.c:307).
    pub(crate) fn single_controller_for_side(&mut self, battler: i32, side: i32) -> bool {
        todo!("SingleControllerForSide")
    }

    /// `BattleControllerPlayer_CommandSelectionInput` (battle_controller_player.c:312).
    pub(crate) fn battle_controller_player_command_selection_input(&mut self) {
        todo!("BattleControllerPlayer_CommandSelectionInput")
    }

    /// `BattleControllerPlayer_CalcTurnOrder` (battle_controller_player.c:707).
    pub(crate) fn battle_controller_player_calc_turn_order(&mut self) {
        todo!("BattleControllerPlayer_CalcTurnOrder")
    }

    /// `BattleControllerPlayer_CheckPreMoveActions` (battle_controller_player.c:803).
    pub(crate) fn battle_controller_player_check_pre_move_actions(&mut self) {
        todo!("BattleControllerPlayer_CheckPreMoveActions")
    }

    /// `BattleControllerPlayer_BranchActions` (battle_controller_player.c:873).
    pub(crate) fn battle_controller_player_branch_actions(&mut self) {
        todo!("BattleControllerPlayer_BranchActions")
    }

    /// `PrepareSubroutineSequence` (battle_controller_player.c:917).
    pub(crate) fn prepare_subroutine_sequence(&mut self, script: i32) {
        todo!("PrepareSubroutineSequence")
    }

    /// `StepFieldConditionCheck` (battle_controller_player.c:924).
    pub(crate) fn step_field_condition_check(&mut self, state: i32) {
        todo!("StepFieldConditionCheck")
    }

    /// `BattleControllerPlayer_CheckFieldConditions` (battle_controller_player.c:932).
    pub(crate) fn battle_controller_player_check_field_conditions(&mut self) {
        todo!("BattleControllerPlayer_CheckFieldConditions")
    }

    /// `BattleControllerPlayer_CheckMonConditions` (battle_controller_player.c:1289).
    pub(crate) fn battle_controller_player_check_mon_conditions(&mut self) {
        todo!("BattleControllerPlayer_CheckMonConditions")
    }

    /// `BattleControllerPlayer_CheckSideConditions` (battle_controller_player.c:1746).
    pub(crate) fn battle_controller_player_check_side_conditions(&mut self) {
        todo!("BattleControllerPlayer_CheckSideConditions")
    }

    /// `BattleControllerPlayer_TurnEnd` (battle_controller_player.c:1844).
    pub(crate) fn battle_controller_player_turn_end(&mut self) {
        todo!("BattleControllerPlayer_TurnEnd")
    }

    /// `BattleControllerPlayer_FightCommand` (battle_controller_player.c:1861).
    pub(crate) fn battle_controller_player_fight_command(&mut self) {
        todo!("BattleControllerPlayer_FightCommand")
    }

    /// `BattleControllerPlayer_ItemCommand` (battle_controller_player.c:1905).
    pub(crate) fn battle_controller_player_item_command(&mut self) {
        todo!("BattleControllerPlayer_ItemCommand")
    }

    /// `BattleControllerPlayer_SwitchCommand` (battle_controller_player.c:1977).
    pub(crate) fn battle_controller_player_switch_command(&mut self) {
        todo!("BattleControllerPlayer_SwitchCommand")
    }

    /// `BattleControllerPlayer_FleeCommand` (battle_controller_player.c:1989).
    pub(crate) fn battle_controller_player_flee_command(&mut self) {
        todo!("BattleControllerPlayer_FleeCommand")
    }

    /// `BattleControllerPlayer_SafariBallCommand` (battle_controller_player.c:2021).
    pub(crate) fn battle_controller_player_safari_ball_command(&mut self) {
        todo!("BattleControllerPlayer_SafariBallCommand")
    }

    /// `BattleControllerPlayer_SafariBaitCommand` (battle_controller_player.c:2036).
    pub(crate) fn battle_controller_player_safari_bait_command(&mut self) {
        todo!("BattleControllerPlayer_SafariBaitCommand")
    }

    /// `BattleControllerPlayer_SafariRockCommand` (battle_controller_player.c:2057).
    pub(crate) fn battle_controller_player_safari_rock_command(&mut self) {
        todo!("BattleControllerPlayer_SafariRockCommand")
    }

    /// `BattleControllerPlayer_SafariFleeCommand` (battle_controller_player.c:2080).
    pub(crate) fn battle_controller_player_safari_flee_command(&mut self) {
        todo!("BattleControllerPlayer_SafariFleeCommand")
    }

    /// `BattleControllerPlayer_CheckObedience` (battle_controller_player.c:2109).
    pub(crate) fn battle_controller_player_check_obedience(&mut self, next_seq: &mut i32) -> i32 {
        todo!("BattleControllerPlayer_CheckObedience")
    }

    /// `BattleControllerPlayer_DecrementPP` (battle_controller_player.c:2235).
    pub(crate) fn battle_controller_player_decrement_pp(&mut self) -> bool {
        todo!("BattleControllerPlayer_DecrementPP")
    }

    /// `BattleControllerPlayer_HasNoTarget` (battle_controller_player.c:2306).
    pub(crate) fn battle_controller_player_has_no_target(&mut self) -> bool {
        todo!("BattleControllerPlayer_HasNoTarget")
    }

    /// `BattleControllerPlayer_CheckTypeChart` (battle_controller_player.c:2350).
    pub(crate) fn battle_controller_player_check_type_chart(&mut self) -> i32 {
        todo!("BattleControllerPlayer_CheckTypeChart")
    }

    /// `BattleControllerPlayer_CheckStatusDisruption` (battle_controller_player.c:2417).
    pub(crate) fn battle_controller_player_check_status_disruption(&mut self) -> bool {
        todo!("BattleControllerPlayer_CheckStatusDisruption")
    }

    /// `BattleControllerPlayer_TriggerImmunityAbilities` (battle_controller_player.c:2782).
    pub(crate) fn battle_controller_player_trigger_immunity_abilities(&mut self) -> bool {
        todo!("BattleControllerPlayer_TriggerImmunityAbilities")
    }

    /// `BattleControllerPlayer_LoadQuickClawCheck` (battle_controller_player.c:2823).
    pub(crate) fn battle_controller_player_load_quick_claw_check(&mut self) -> bool {
        todo!("BattleControllerPlayer_LoadQuickClawCheck")
    }

    /// `CalcMoveType` (battle_controller_player.c:2835).
    /// (Renamed: battle_lib.c has a static function of the same name.)
    pub(crate) fn controller_calc_move_type(&mut self, attacker: i32, move_: i32) -> i32 {
        todo!("CalcMoveType")
    }

    /// `BattleControllerPlayer_CheckMoveHitAccuracy` (battle_controller_player.c:2865).
    pub(crate) fn battle_controller_player_check_move_hit_accuracy(&mut self, attacker: i32, defender: i32, move_: i32) -> i32 {
        todo!("BattleControllerPlayer_CheckMoveHitAccuracy")
    }

    /// `BattleControllerPlayer_CheckMoveHitOverrides` (battle_controller_player.c:3001).
    pub(crate) fn battle_controller_player_check_move_hit_overrides(&mut self, attacker: i32, defender: i32, move_: i32) -> i32 {
        todo!("BattleControllerPlayer_CheckMoveHitOverrides")
    }

    /// `BattleControllerPlayer_MoveStolen` (battle_controller_player.c:3059).
    pub(crate) fn battle_controller_player_move_stolen(&mut self) -> bool {
        todo!("BattleControllerPlayer_MoveStolen")
    }

    /// `BattleControllerPlayer_ExecScript` (battle_controller_player.c:3115).
    pub(crate) fn battle_controller_player_exec_script(&mut self) {
        todo!("BattleControllerPlayer_ExecScript")
    }

    /// `BattleControllerPlayer_BeforeMove` (battle_controller_player.c:3137).
    pub(crate) fn battle_controller_player_before_move(&mut self) {
        todo!("BattleControllerPlayer_BeforeMove")
    }

    /// `BattleControllerPlayer_TryMove` (battle_controller_player.c:3237).
    pub(crate) fn battle_controller_player_try_move(&mut self) {
        todo!("BattleControllerPlayer_TryMove")
    }

    /// `BattleControllerPlayer_PrimaryEffect` (battle_controller_player.c:3298).
    pub(crate) fn battle_controller_player_primary_effect(&mut self) {
        todo!("BattleControllerPlayer_PrimaryEffect")
    }

    /// `BattleControllerPlayer_CheckMoveFailure` (battle_controller_player.c:3312).
    pub(crate) fn battle_controller_player_check_move_failure(&mut self) {
        todo!("BattleControllerPlayer_CheckMoveFailure")
    }

    /// `BattleControllerPlayer_UseMove` (battle_controller_player.c:3334).
    pub(crate) fn battle_controller_player_use_move(&mut self) {
        todo!("BattleControllerPlayer_UseMove")
    }

    /// `BattleControllerPlayer_UpdateHP` (battle_controller_player.c:3341).
    pub(crate) fn battle_controller_player_update_hp(&mut self) {
        todo!("BattleControllerPlayer_UpdateHP")
    }

    /// `BattleControllerPlayer_AfterMoveMessage` (battle_controller_player.c:3467).
    pub(crate) fn battle_controller_player_after_move_message(&mut self) {
        todo!("BattleControllerPlayer_AfterMoveMessage")
    }

    /// `BattleControllerPlayer_LeftoverState29` (battle_controller_player.c:3607).
    pub(crate) fn battle_controller_player_leftover_state29(&mut self) {
        todo!("BattleControllerPlayer_LeftoverState29")
    }

    /// `CalcCurrentMoveType` (battle_controller_player.c:3612).
    pub(crate) fn calc_current_move_type(&mut self) -> i32 {
        todo!("CalcCurrentMoveType")
    }

    /// `BattleControllerPlayer_AfterMoveEffects` (battle_controller_player.c:3638).
    pub(crate) fn battle_controller_player_after_move_effects(&mut self) {
        todo!("BattleControllerPlayer_AfterMoveEffects")
    }

    /// `BattleControllerPlayer_LeftoverState32` (battle_controller_player.c:3772).
    pub(crate) fn battle_controller_player_leftover_state32(&mut self) {
        todo!("BattleControllerPlayer_LeftoverState32")
    }

    /// `BattleControllerPlayer_LoopMultiHit` (battle_controller_player.c:3777).
    pub(crate) fn battle_controller_player_loop_multi_hit(&mut self) {
        todo!("BattleControllerPlayer_LoopMultiHit")
    }

    /// `BattleControllerPlayer_LoopWhileFainted` (battle_controller_player.c:3820).
    pub(crate) fn battle_controller_player_loop_while_fainted(&mut self) {
        todo!("BattleControllerPlayer_LoopWhileFainted")
    }

    /// `BattleControllerPlayer_LoopSpreadMoves` (battle_controller_player.c:3829).
    pub(crate) fn battle_controller_player_loop_spread_moves(&mut self) {
        todo!("BattleControllerPlayer_LoopSpreadMoves")
    }

    /// `BattleControllerPlayer_FaintAfterSelfdestruct` (battle_controller_player.c:3889).
    pub(crate) fn battle_controller_player_faint_after_selfdestruct(&mut self) {
        todo!("BattleControllerPlayer_FaintAfterSelfdestruct")
    }

    /// `BattleControllerPlayer_TriggerAfterHitEffects` (battle_controller_player.c:3903).
    pub(crate) fn battle_controller_player_trigger_after_hit_effects(&mut self) {
        todo!("BattleControllerPlayer_TriggerAfterHitEffects")
    }

    /// `BattleControllerPlayer_LeftoverState37` (battle_controller_player.c:3912).
    pub(crate) fn battle_controller_player_leftover_state37(&mut self) {
        todo!("BattleControllerPlayer_LeftoverState37")
    }

    /// `BattleControllerPlayer_UpdateMoveBuffers` (battle_controller_player.c:3917).
    pub(crate) fn battle_controller_player_update_move_buffers(&mut self) {
        todo!("BattleControllerPlayer_UpdateMoveBuffers")
    }

    /// `BattleControllerPlayer_MoveEnd` (battle_controller_player.c:3962).
    pub(crate) fn battle_controller_player_move_end(&mut self) {
        todo!("BattleControllerPlayer_MoveEnd")
    }

    /// `BattleControllerPlayer_CheckAnyFainted` (battle_controller_player.c:4002).
    pub(crate) fn battle_controller_player_check_any_fainted(&mut self) {
        todo!("BattleControllerPlayer_CheckAnyFainted")
    }

    /// `BattleControllerPlayer_HandleResult` (battle_controller_player.c:4011).
    pub(crate) fn battle_controller_player_handle_result(&mut self) {
        todo!("BattleControllerPlayer_HandleResult")
    }

    /// `BattleControllerPlayer_ScreenWipe` (battle_controller_player.c:4034).
    pub(crate) fn battle_controller_player_screen_wipe(&mut self) {
        todo!("BattleControllerPlayer_ScreenWipe")
    }

    /// `BattleControllerPlayer_EndFight` (battle_controller_player.c:4041).
    pub(crate) fn battle_controller_player_end_fight(&mut self) {
        todo!("BattleControllerPlayer_EndFight")
    }

    /// `BattleControllerPlayer_EndWait` (battle_controller_player.c:4058).
    pub(crate) fn battle_controller_player_end_wait(&mut self) {
        todo!("BattleControllerPlayer_EndWait")
    }

    /// `BattleControllerPlayer_ReplaceFainted` (battle_controller_player.c:4070).
    pub(crate) fn battle_controller_player_replace_fainted(&mut self) -> bool {
        todo!("BattleControllerPlayer_ReplaceFainted")
    }

    /// `BattleControllerPlayer_CheckBattleOver` (battle_controller_player.c:4181).
    pub(crate) fn battle_controller_player_check_battle_over(&mut self) -> bool {
        todo!("BattleControllerPlayer_CheckBattleOver")
    }

    /// `BattleControllerPlayer_MustSelectTarget` (battle_controller_player.c:4342).
    pub(crate) fn battle_controller_player_must_select_target(&mut self, battler: u8, battle_type: u32, range: &mut i32, move_slot: i32, target: &mut u32) -> bool {
        todo!("BattleControllerPlayer_MustSelectTarget")
    }

    /// `BattleControllerPlayer_ClearFlags` (battle_controller_player.c:4379).
    pub(crate) fn battle_controller_player_clear_flags(&mut self) {
        todo!("BattleControllerPlayer_ClearFlags")
    }

    /// `BattleControllerPlayer_AnyFainted` (battle_controller_player.c:4409).
    pub(crate) fn battle_controller_player_any_fainted(&mut self, next_cmd: i32, next_cmd_no_fainted: i32, only_faint: bool) -> bool {
        todo!("BattleControllerPlayer_AnyFainted")
    }

    /// `BattleControllerPlayer_AnyExpPayout` (battle_controller_player.c:4449).
    pub(crate) fn battle_controller_player_any_exp_payout(&mut self, next_cmd: i32, next_cmd_no_exp: i32) -> bool {
        todo!("BattleControllerPlayer_AnyExpPayout")
    }

    /// `BattleControllerPlayer_UpdateFlagsWhenHit` (battle_controller_player.c:4477).
    pub(crate) fn battle_controller_player_update_flags_when_hit(&mut self) {
        todo!("BattleControllerPlayer_UpdateFlagsWhenHit")
    }

    /// `BattleControllerPlayer_CriticalMessage` (battle_controller_player.c:4547).
    pub(crate) fn battle_controller_player_critical_message(&mut self) -> bool {
        todo!("BattleControllerPlayer_CriticalMessage")
    }

    /// `BattleControllerPlayer_FollowupMessage` (battle_controller_player.c:4567).
    pub(crate) fn battle_controller_player_followup_message(&mut self) -> bool {
        todo!("BattleControllerPlayer_FollowupMessage")
    }

    /// `BattleControllerPlayer_RageBuilding` (battle_controller_player.c:4598).
    pub(crate) fn battle_controller_player_rage_building(&mut self) -> bool {
        todo!("BattleControllerPlayer_RageBuilding")
    }

    /// `BattleControllerPlayer_CheckExtraFlinch` (battle_controller_player.c:4630).
    pub(crate) fn battle_controller_player_check_extra_flinch(&mut self) -> bool {
        todo!("BattleControllerPlayer_CheckExtraFlinch")
    }

    /// `BattleControllerPlayer_ToggleSemiInvulnMons` (battle_controller_player.c:4664).
    pub(crate) fn battle_controller_player_toggle_semi_invuln_mons(&mut self) -> bool {
        todo!("BattleControllerPlayer_ToggleSemiInvulnMons")
    }

    /// `BattleControllerPlayer_TriggerAfterMoveHitEffects` (battle_controller_player.c:4715).
    pub(crate) fn battle_controller_player_trigger_after_move_hit_effects(&mut self) -> bool {
        todo!("BattleControllerPlayer_TriggerAfterMoveHitEffects")
    }

    /// `BattleControllerPlayer_InitAI` (battle_controller_player.c:4796).
    pub(crate) fn battle_controller_player_init_ai(&mut self) {
        todo!("BattleControllerPlayer_InitAI")
    }

    /// `BattleSystem_RecordCommand` (battle_controller_player.c:4819).
    pub(crate) fn battle_system_record_command(&mut self) {
        todo!("BattleSystem_RecordCommand")
    }

}
