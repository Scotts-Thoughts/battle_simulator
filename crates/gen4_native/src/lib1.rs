//! Port of `src/battle/battle_lib.c` (Platinum), lines 1-4100. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `BattleSystem_InitBattleMon` (battle_lib.c:70).
    pub fn battle_system_init_battle_mon(&mut self, battler: i32, party_slot: i32) {
        todo!("BattleSystem_InitBattleMon")
    }

    /// `BattleSystem_ReloadPokemon` (battle_lib.c:169).
    pub fn battle_system_reload_pokemon(&mut self, battler: i32, party_slot: i32) {
        todo!("BattleSystem_ReloadPokemon")
    }

    /// `BattleMon_Get` (battle_lib.c:301).
    /// Native signature: no destination buffer (the nickname and OT name are read from the fields).
    pub fn battle_mon_get(&self, battler: i32, param_id: i32) -> i32 {
        todo!("BattleMon_Get")
    }

    /// `BattleMon_Set` (battle_lib.c:587).
    /// Native signature: the value itself instead of a pointer to it.
    pub fn battle_mon_set(&mut self, battler: i32, param_id: i32, value: i32) {
        todo!("BattleMon_Set")
    }

    /// `Battler_AddVal` (battle_lib.c:940).
    pub fn battler_add_val(&mut self, battler: i32, param_id: i32, val: i32) {
        todo!("Battler_AddVal")
    }

    /// `BattleMon_AddVal` (battle_lib.c:945).
    /// Native signature: no `self` (it touches only the mon).
    pub fn battle_mon_add_val(mon: &mut BattleMon, param_id: i32, val: i32) {
        todo!("BattleMon_AddVal")
    }

    /// `CompareSpeed_ApplySimple` (battle_lib.c:1171).
    pub(crate) fn compare_speed_apply_simple(&mut self, battler: i32, stage: i32) -> i32 {
        todo!("CompareSpeed_ApplySimple")
    }

    /// `BattleSystem_CompareBattlerSpeed` (battle_lib.c:1188).
    pub fn battle_system_compare_battler_speed(&mut self, battler1: i32, battler2: i32, ignore_quick_claw: bool) -> u8 {
        todo!("BattleSystem_CompareBattlerSpeed")
    }

    /// `BattleSystem_ClearSideExpGain` (battle_lib.c:1456).
    pub fn battle_system_clear_side_exp_gain(&mut self, battler: i32) {
        todo!("BattleSystem_ClearSideExpGain")
    }

    /// `BattleSystem_FlagBattlerExpGain` (battle_lib.c:1461).
    pub fn battle_system_flag_battler_exp_gain(&mut self, battler: i32) {
        todo!("BattleSystem_FlagBattlerExpGain")
    }

    /// `BattleSystem_TriggerPrimaryEffect` (battle_lib.c:1481).
    pub fn battle_system_trigger_primary_effect(&mut self, effect: &mut i32) -> bool {
        todo!("BattleSystem_TriggerPrimaryEffect")
    }

    /// `SetupSideEffect` (battle_lib.c:1513).
    pub(crate) fn setup_side_effect(&mut self, effect: &mut i32, source: i32) {
        todo!("SetupSideEffect")
    }

    /// `BattleSystem_TriggerSecondaryEffect` (battle_lib.c:1519).
    pub fn battle_system_trigger_secondary_effect(&mut self, effect: &mut i32) -> bool {
        todo!("BattleSystem_TriggerSecondaryEffect")
    }

    /// `BattleSystem_Defender` (battle_lib.c:1600).
    pub fn battle_system_defender(&mut self, attacker: i32, move_: u16, randomize: bool, in_range: i32) -> i32 {
        todo!("BattleSystem_Defender")
    }

    /// `BattleSystem_CheckRedirectionAbilities` (battle_lib.c:1732).
    pub fn battle_system_check_redirection_abilities(&mut self, attacker: i32, move_: u16) {
        todo!("BattleSystem_CheckRedirectionAbilities")
    }

    /// `BattleSystem_TriggerRedirectionAbilities` (battle_lib.c:1792).
    pub fn battle_system_trigger_redirection_abilities(&mut self) -> bool {
        todo!("BattleSystem_TriggerRedirectionAbilities")
    }

    /// `BattleMon_CopyToParty` (battle_lib.c:1819).
    pub fn battle_mon_copy_to_party(&mut self, battler: i32) {
        todo!("BattleMon_CopyToParty")
    }

    /// `Battler_LockMoveChoice` (battle_lib.c:1828).
    pub fn battler_lock_move_choice(&mut self, battler: i32) {
        todo!("Battler_LockMoveChoice")
    }

    /// `Battler_UnlockMoveChoice` (battle_lib.c:1834).
    pub fn battler_unlock_move_choice(&mut self, battler: i32) {
        todo!("Battler_UnlockMoveChoice")
    }

    /// `Battler_StatusCondition` (battle_lib.c:1843).
    pub fn battler_status_condition(&mut self, battler: i32) -> i32 {
        todo!("Battler_StatusCondition")
    }

    /// `BattleSystem_CheckTrainerMessage` (battle_lib.c:1873).
    pub fn battle_system_check_trainer_message(&mut self) -> bool {
        todo!("BattleSystem_CheckTrainerMessage")
    }

    /// `BattleContext_Init` (battle_lib.c:1974).
    pub fn battle_context_init(&mut self) {
        todo!("BattleContext_Init")
    }

    /// `BattleContext_InitCounters` (battle_lib.c:2019).
    pub fn battle_context_init_counters(&mut self) {
        todo!("BattleContext_InitCounters")
    }

    /// `BattleSystem_UpdateAfterSwitch` (battle_lib.c:2040).
    pub fn battle_system_update_after_switch(&mut self, battler: i32) {
        todo!("BattleSystem_UpdateAfterSwitch")
    }

    /// `BattleSystem_CleanupFaintedMon` (battle_lib.c:2156).
    pub fn battle_system_cleanup_fainted_mon(&mut self, battler: i32) {
        todo!("BattleSystem_CleanupFaintedMon")
    }

    /// `BattleSystem_SetupNextTurn` (battle_lib.c:2228).
    pub fn battle_system_setup_next_turn(&mut self) {
        todo!("BattleSystem_SetupNextTurn")
    }

    /// `BattleSystem_CheckInvalidMoves` (battle_lib.c:2255).
    pub fn battle_system_check_invalid_moves(&mut self, battler: i32, invalid_moves: i32, op_mask: i32) -> i32 {
        todo!("BattleSystem_CheckInvalidMoves")
    }

    /// `BattleSystem_CanUseMove` (battle_lib.c:2321).
    pub fn battle_system_can_use_move(&mut self, battler: i32, move_slot: i32, msg_out: &mut BattleMessage) -> bool {
        todo!("BattleSystem_CanUseMove")
    }

    /// `Battler_SlotForMove` (battle_lib.c:2376).
    /// Native signature: no `self`.
    pub fn battler_slot_for_move(mon: &BattleMon, move_: u16) -> i32 {
        todo!("Battler_SlotForMove")
    }

    /// `BasicTypeMulApplies` (battle_lib.c:2529).
    pub(crate) fn basic_type_mul_applies(&mut self, attacker: i32, defender: i32, chart_entry: i32) -> bool {
        todo!("BasicTypeMulApplies")
    }

    /// `BattleSystem_ApplyTypeChart` (battle_lib.c:2560).
    pub fn battle_system_apply_type_chart(&mut self, move_: i32, in_type: i32, attacker: i32, defender: i32, damage: i32, move_status_mask: &mut u32) -> i32 {
        todo!("BattleSystem_ApplyTypeChart")
    }

    /// `BattleSystem_CalcEffectiveness` (battle_lib.c:2681).
    pub fn battle_system_calc_effectiveness(&mut self, move_: i32, in_type: i32, attacker_ability: i32, defender_ability: i32, defender_item_effect: i32, defender_type1: i32, defender_type2: i32, move_status_mask: &mut u32) {
        todo!("BattleSystem_CalcEffectiveness")
    }

    /// `NoImmunityOverrides` (battle_lib.c:2756).
    pub(crate) fn no_immunity_overrides(&mut self, item_effect: i32, chart_entry: i32) -> bool {
        todo!("NoImmunityOverrides")
    }

    /// `UpateMoveStatusForTypeMul` (battle_lib.c:2781).
    pub(crate) fn upate_move_status_for_type_mul(&mut self, mul: i32, move_status_mask: &mut u32) {
        todo!("UpateMoveStatusForTypeMul")
    }

    /// `BattleContext_MoveFailed` (battle_lib.c:2808).
    pub fn battle_context_move_failed(&mut self, battler: i32) -> bool {
        todo!("BattleContext_MoveFailed")
    }

    /// `BattleSystem_CountAliveBattlers` (battle_lib.c:2825).
    pub fn battle_system_count_alive_battlers(&mut self, same_side: bool, defender: i32) -> u8 {
        todo!("BattleSystem_CountAliveBattlers")
    }

    /// `BattleSystem_NicknameTag` (battle_lib.c:2853).
    pub fn battle_system_nickname_tag(&mut self, battler: i32) -> i32 {
        todo!("BattleSystem_NicknameTag")
    }

    /// `Battler_SelectedMove` (battle_lib.c:2858).
    pub fn battler_selected_move(&mut self, battler: i32) -> u16 {
        todo!("Battler_SelectedMove")
    }

    /// `BattleSystem_CountAbility` (battle_lib.c:2870).
    pub fn battle_system_count_ability(&mut self, mode: i32, battler: i32, ability: i32) -> i32 {
        todo!("BattleSystem_CountAbility")
    }

    /// `Move_IsMultiTurn` (battle_lib.c:2975).
    pub fn move_is_multi_turn(&mut self, move_: i32) -> bool {
        todo!("Move_IsMultiTurn")
    }

    /// `BattleSystem_TypeMatchup` (battle_lib.c:2994).
    pub fn battle_system_type_matchup(&mut self, idx: i32, move_type: &mut u8, vs_type: &mut u8, multi: &mut u8) -> bool {
        todo!("BattleSystem_TypeMatchup")
    }

    /// `BattleSystem_TypeMatchupMultiplier` (battle_lib.c:3009).
    pub fn battle_system_type_matchup_multiplier(&mut self, attacking_type: u8, defending_type1: u8, defending_type2: u8) -> i32 {
        todo!("BattleSystem_TypeMatchupMultiplier")
    }

    /// `Move_IsInvoker` (battle_lib.c:3032).
    pub fn move_is_invoker(&mut self, move_: u16) -> bool {
        todo!("Move_IsInvoker")
    }

    /// `Move_IsGhostCurse` (battle_lib.c:3048).
    pub fn move_is_ghost_curse(&mut self, move_: u16, battler: i32) -> bool {
        todo!("Move_IsGhostCurse")
    }

    /// `BattleSystem_CanStealItem` (battle_lib.c:3053).
    pub fn battle_system_can_steal_item(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_CanStealItem")
    }

    /// `BattleSystem_NotHoldingMail` (battle_lib.c:3067).
    pub fn battle_system_not_holding_mail(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_NotHoldingMail")
    }

    /// `BattleSystem_CanWhirlwind` (battle_lib.c:3072).
    pub fn battle_system_can_whirlwind(&mut self) -> bool {
        todo!("BattleSystem_CanWhirlwind")
    }

    /// `Battler_Ability` (battle_lib.c:3088).
    pub fn battler_ability(&mut self, battler: i32) -> u8 {
        todo!("Battler_Ability")
    }

    /// `Battler_IgnorableAbility` (battle_lib.c:3108).
    pub fn battler_ignorable_ability(&mut self, attacker: i32, defender: i32, ability: i32) -> bool {
        todo!("Battler_IgnorableAbility")
    }

    /// `BattleSystem_AnyReplacementMons` (battle_lib.c:3125).
    pub fn battle_system_any_replacement_mons(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_AnyReplacementMons")
    }

    /// `Battler_IsTrappedMsg` (battle_lib.c:3183).
    pub fn battler_is_trapped_msg(&mut self, battler: i32, msg_out: &mut BattleMessage) -> bool {
        todo!("Battler_IsTrappedMsg")
    }

    /// `Battler_CanEscape` (battle_lib.c:3269).
    pub fn battler_can_escape(&mut self, battler: i32) -> bool {
        todo!("Battler_CanEscape")
    }

    /// `Battler_CheckTruant` (battle_lib.c:3304).
    pub fn battler_check_truant(&mut self, battler: i32) -> bool {
        todo!("Battler_CheckTruant")
    }

    /// `Move_Imprisoned` (battle_lib.c:3316).
    pub fn move_imprisoned(&mut self, battler: i32, move_: i32) -> bool {
        todo!("Move_Imprisoned")
    }

    /// `BattleSystem_AnyBattlersWithMoveEffect` (battle_lib.c:3342).
    pub fn battle_system_any_battlers_with_move_effect(&mut self, effect_mask: i32) -> bool {
        todo!("BattleSystem_AnyBattlersWithMoveEffect")
    }

    /// `BattleSystem_SetupLoop` (battle_lib.c:3357).
    pub fn battle_system_setup_loop(&mut self) {
        todo!("BattleSystem_SetupLoop")
    }

    /// `BattleSystem_SortMonSpeedOrder` (battle_lib.c:3364).
    pub fn battle_system_sort_mon_speed_order(&mut self) {
        todo!("BattleSystem_SortMonSpeedOrder")
    }

    /// `Move_FailsInHighGravity` (battle_lib.c:3394).
    pub fn move_fails_in_high_gravity(&mut self, battler: i32, move_: i32) -> bool {
        todo!("Move_FailsInHighGravity")
    }

    /// `Move_HealBlocked` (battle_lib.c:3427).
    pub fn move_heal_blocked(&mut self, battler: i32, move_: i32) -> bool {
        todo!("Move_HealBlocked")
    }

    /// `BattleSystem_UpdateLastResort` (battle_lib.c:3443).
    pub fn battle_system_update_last_resort(&mut self) {
        todo!("BattleSystem_UpdateLastResort")
    }

    /// `Battler_CountMoves` (battle_lib.c:3461).
    pub fn battler_count_moves(&mut self, battler: i32) -> i32 {
        todo!("Battler_CountMoves")
    }

    /// `BattleSystem_TriggerImmunityAbility` (battle_lib.c:3488).
    pub fn battle_system_trigger_immunity_ability(&mut self, attacker: i32, defender: i32) -> i32 {
        todo!("BattleSystem_TriggerImmunityAbility")
    }

    /// `BattleSystem_TriggerTurnEndAbility` (battle_lib.c:3549).
    pub fn battle_system_trigger_turn_end_ability(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_TriggerTurnEndAbility")
    }

    /// `BattleSystem_Divide` (battle_lib.c:3599).
    pub fn battle_system_divide(&mut self, dividend: i32, divisor: i32) -> i32 {
        todo!("BattleSystem_Divide")
    }

    /// `BattleSystem_TriggerEffectOnSwitch` (battle_lib.c:3649).
    pub fn battle_system_trigger_effect_on_switch(&mut self) -> i32 {
        todo!("BattleSystem_TriggerEffectOnSwitch")
    }

}
