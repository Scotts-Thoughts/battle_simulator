//! Port of `src/battle/battle_lib.c` (Platinum), lines 4101-8205. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `BattleSystem_RandomOpponent` (battle_lib.c:4177).
    pub fn battle_system_random_opponent(&mut self, attacker: i32) -> i32 {
        todo!("BattleSystem_RandomOpponent")
    }

    /// `BattleSystem_TriggerAbilityOnHit` (battle_lib.c:4200).
    pub fn battle_system_trigger_ability_on_hit(&mut self, subscript: &mut i32) -> bool {
        todo!("BattleSystem_TriggerAbilityOnHit")
    }

    /// `BattleSystem_RecoverStatusByAbility` (battle_lib.c:4378).
    pub fn battle_system_recover_status_by_ability(&mut self, battler: i32, skip_load: i32) -> bool {
        todo!("BattleSystem_RecoverStatusByAbility")
    }

    /// `Ability_ForbidsStatus` (battle_lib.c:4454).
    pub fn ability_forbids_status(&mut self, ability: i32, status: i32) -> bool {
        todo!("Ability_ForbidsStatus")
    }

    /// `BattleSystem_SynchronizeStatus` (battle_lib.c:4494).
    pub fn battle_system_synchronize_status(&mut self, controller_command: i32) -> bool {
        todo!("BattleSystem_SynchronizeStatus")
    }

    /// `BattleSystem_TriggerHeldItem` (battle_lib.c:4576).
    pub fn battle_system_trigger_held_item(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_TriggerHeldItem")
    }

    /// `BattleSystem_TriggerLeftovers` (battle_lib.c:4922).
    pub fn battle_system_trigger_leftovers(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_TriggerLeftovers")
    }

    /// `BattleSystem_TriggerHeldItemOnStatus` (battle_lib.c:4967).
    pub fn battle_system_trigger_held_item_on_status(&mut self, battler: i32, subscript: &mut i32) -> bool {
        todo!("BattleSystem_TriggerHeldItemOnStatus")
    }

    /// `BattleSystem_TriggerDetrimentalHeldItem` (battle_lib.c:5307).
    pub fn battle_system_trigger_detrimental_held_item(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_TriggerDetrimentalHeldItem")
    }

    /// `Battler_HeldItem` (battle_lib.c:5352).
    pub fn battler_held_item(&mut self, battler: i32) -> u16 {
        todo!("Battler_HeldItem")
    }

    /// `Battler_MovedThisTurn` (battle_lib.c:5365).
    pub fn battler_moved_this_turn(&mut self, battler: i32) -> bool {
        todo!("Battler_MovedThisTurn")
    }

    /// `BattleSystem_TriggerHeldItemOnHit` (battle_lib.c:5370).
    pub fn battle_system_trigger_held_item_on_hit(&mut self, subscript: &mut i32) -> bool {
        todo!("BattleSystem_TriggerHeldItemOnHit")
    }

    /// `Battler_HeldItemEffect` (battle_lib.c:5438).
    pub fn battler_held_item_effect(&mut self, battler: i32) -> i32 {
        todo!("Battler_HeldItemEffect")
    }

    /// `Battler_HeldItemPower` (battle_lib.c:5444).
    pub fn battler_held_item_power(&mut self, battler: i32, opcode: i32) -> i32 {
        todo!("Battler_HeldItemPower")
    }

    /// `Battler_NaturalGiftPower` (battle_lib.c:5465).
    pub fn battler_natural_gift_power(&mut self, battler: i32) -> i32 {
        todo!("Battler_NaturalGiftPower")
    }

    /// `Battler_NaturalGiftType` (battle_lib.c:5471).
    pub fn battler_natural_gift_type(&mut self, battler: i32) -> i32 {
        todo!("Battler_NaturalGiftType")
    }

    /// `Battler_ItemPluckEffect` (battle_lib.c:5477).
    pub fn battler_item_pluck_effect(&mut self, battler: i32) -> i32 {
        todo!("Battler_ItemPluckEffect")
    }

    /// `Battler_ItemFlingEffect` (battle_lib.c:5482).
    pub fn battler_item_fling_effect(&mut self, battler: i32) -> i32 {
        todo!("Battler_ItemFlingEffect")
    }

    /// `Battler_ItemFlingPower` (battle_lib.c:5491).
    pub fn battler_item_fling_power(&mut self, battler: i32) -> i32 {
        todo!("Battler_ItemFlingPower")
    }

    /// `BattlerIsGrounded` (battle_lib.c:5500).
    pub(crate) fn battler_is_grounded(&mut self, battler: i32) -> bool {
        todo!("BattlerIsGrounded")
    }

    /// `CountAbilityTheirSide` (battle_lib.c:5509).
    pub(crate) fn count_ability_their_side(&mut self, battler: i32, ability: i32) -> i32 {
        todo!("CountAbilityTheirSide")
    }

    /// `Battler_IsTrapped` (battle_lib.c:5514).
    pub fn battler_is_trapped(&mut self, battler: i32) -> bool {
        todo!("Battler_IsTrapped")
    }

    /// `BattleSystem_PluckBerry` (battle_lib.c:5539).
    pub fn battle_system_pluck_berry(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_PluckBerry")
    }

    /// `BattleSystem_FlingItem` (battle_lib.c:5854).
    pub fn battle_system_fling_item(&mut self, battler: i32) -> bool {
        todo!("BattleSystem_FlingItem")
    }

    /// `BattleSystem_UpdateMetronomeCount` (battle_lib.c:6160).
    pub fn battle_system_update_metronome_count(&mut self) {
        todo!("BattleSystem_UpdateMetronomeCount")
    }

    /// `BattleSystem_VerifyMetronomeCount` (battle_lib.c:6181).
    pub fn battle_system_verify_metronome_count(&mut self) {
        todo!("BattleSystem_VerifyMetronomeCount")
    }

    /// `Battler_CryModulation` (battle_lib.c:6199).
    pub fn battler_cry_modulation(&mut self, battler: i32, battler_type: i32, encounter: bool) -> i32 {
        todo!("Battler_CryModulation")
    }

    /// `Battler_CanPickCommand` (battle_lib.c:6224).
    pub fn battler_can_pick_command(&mut self, battler: i32) -> bool {
        todo!("Battler_CanPickCommand")
    }

    /// `BattleSystem_SetPokemonCatchData` (battle_lib.c:6238).
    pub fn battle_system_set_pokemon_catch_data(&mut self, mon: &mut Pokemon) {
        todo!("BattleSystem_SetPokemonCatchData")
    }

    /// `Battler_SubstituteWasHit` (battle_lib.c:6259).
    pub fn battler_substitute_was_hit(&mut self, battler: i32) -> bool {
        todo!("Battler_SubstituteWasHit")
    }

    /// `BattleSystem_TrainerIsOT` (battle_lib.c:6270).
    pub fn battle_system_trainer_is_ot(&mut self) -> bool {
        todo!("BattleSystem_TrainerIsOT")
    }

    /// `BattleSystem_PokemonIsOT` (battle_lib.c:6286).
    pub fn battle_system_pokemon_is_ot(&self, mon: &Pokemon) -> bool {
        todo!("BattleSystem_PokemonIsOT")
    }

    /// `BattleSystem_TriggerFormChange` (battle_lib.c:6305).
    pub fn battle_system_trigger_form_change(&mut self, subscript: &mut i32) -> bool {
        todo!("BattleSystem_TriggerFormChange")
    }

    /// `BattleSystem_InitPartyOrder` (battle_lib.c:6465).
    pub fn battle_system_init_party_order(&mut self) {
        todo!("BattleSystem_InitPartyOrder")
    }

    /// `BattleSystem_SwitchSlots` (battle_lib.c:6476).
    pub fn battle_system_switch_slots(&mut self, battler: i32, party_slot: i32) {
        todo!("BattleSystem_SwitchSlots")
    }

    /// `BattleSystem_CalcMoveDamage` (battle_lib.c:6601).
    pub fn battle_system_calc_move_damage(&mut self, move_: i32, side_conditions: u32, field_conditions: u32, in_power: u16, in_type: u8, attacker: u8, defender: u8, critical_mul: u8) -> i32 {
        todo!("BattleSystem_CalcMoveDamage")
    }

    /// `BattleSystem_CalcDamageVariance` (battle_lib.c:7081).
    pub fn battle_system_calc_damage_variance(&mut self, damage: i32) -> i32 {
        todo!("BattleSystem_CalcDamageVariance")
    }

    /// `BattleSystem_CalcCriticalMulti` (battle_lib.c:7105).
    pub fn battle_system_calc_critical_multi(&mut self, attacker: i32, defender: i32, critical_stage: i32, side_conditions: u32) -> i32 {
        todo!("BattleSystem_CalcCriticalMulti")
    }

    /// `Move_CanBeMimicked` (battle_lib.c:7182).
    pub fn move_can_be_mimicked(&mut self, move_: u16) -> bool {
        todo!("Move_CanBeMimicked")
    }

    /// `Move_CanBeMetronomed` (battle_lib.c:7194).
    pub fn move_can_be_metronomed(&mut self, battler: i32, move_: u16) -> bool {
        todo!("Move_CanBeMetronomed")
    }

    /// `Move_CanBeEncored` (battle_lib.c:7221).
    pub fn move_can_be_encored(&mut self, move_: u16) -> bool {
        todo!("Move_CanBeEncored")
    }

    /// `Move_MeFirstCanCopy` (battle_lib.c:7242).
    pub fn move_me_first_can_copy(&mut self, move_: u16) -> bool {
        todo!("Move_MeFirstCanCopy")
    }

    /// `BattleSystem_GetItemData` (battle_lib.c:7254).
    pub fn battle_system_get_item_data(&mut self, item: u16, param_id: i32) -> i32 {
        todo!("BattleSystem_GetItemData")
    }

    /// `BattleSystem_SideToBattler` (battle_lib.c:7262).
    pub fn battle_system_side_to_battler(&mut self, side: i32) -> i32 {
        todo!("BattleSystem_SideToBattler")
    }

    /// `BattleSystem_SortMonActionOrder` (battle_lib.c:7276).
    pub fn battle_system_sort_mon_action_order(&mut self) {
        todo!("BattleSystem_SortMonActionOrder")
    }

    /// `BattleSystem_ShouldShowStatusEffect` (battle_lib.c:7317).
    pub fn battle_system_should_show_status_effect(&mut self, battler: i32, status: i32) -> bool {
        todo!("BattleSystem_ShouldShowStatusEffect")
    }

    /// `BattleSystem_TriggerHeldItemOnPivotMove` (battle_lib.c:7336).
    pub fn battle_system_trigger_held_item_on_pivot_move(&mut self, subscript: &mut i32) -> bool {
        todo!("BattleSystem_TriggerHeldItemOnPivotMove")
    }

    /// `BattleSystem_DecPPForPressure` (battle_lib.c:7390).
    pub fn battle_system_dec_pp_for_pressure(&mut self, attacker: i32, defender: i32) {
        todo!("BattleSystem_DecPPForPressure")
    }

    /// `BattleSystem_IsRecordingStopped` (battle_lib.c:7399).
    pub fn battle_system_is_recording_stopped(&mut self) -> bool {
        todo!("BattleSystem_IsRecordingStopped")
    }

    /// `BattleContext_Get` (battle_lib.c:7409).
    pub fn battle_context_get(&mut self, param_id: i32, battler: i32) -> i32 {
        todo!("BattleContext_Get")
    }

    /// `BattleContext_Set` (battle_lib.c:7465).
    pub fn battle_context_set(&mut self, param_id: i32, battler: i32, val: i32) {
        todo!("BattleContext_Set")
    }

    /// `MapSideEffectToSubscript` (battle_lib.c:7511).
    pub(crate) fn map_side_effect_to_subscript(&mut self, type_: i32, effect: u32) -> i32 {
        todo!("MapSideEffectToSubscript")
    }

    /// `ApplyTypeMultiplier` (battle_lib.c:7542).
    pub(crate) fn apply_type_multiplier(&mut self, attacker: i32, mul: i32, damage: i32, update: bool, move_status: &mut u32) -> i32 {
        todo!("ApplyTypeMultiplier")
    }

    /// `MoveIsOnDamagingTurn` (battle_lib.c:7588).
    pub(crate) fn move_is_on_damaging_turn(&mut self, move_: i32) -> bool {
        todo!("MoveIsOnDamagingTurn")
    }

    /// `Battler_MonType` (battle_lib.c:7618).
    pub(crate) fn battler_mon_type(&mut self, battler: i32, param_id: i32) -> u8 {
        todo!("Battler_MonType")
    }

    /// `BattleAI_ClearKnownMoves` (battle_lib.c:7711).
    pub(crate) fn battle_ai_clear_known_moves(&mut self, battler: u8) {
        todo!("BattleAI_ClearKnownMoves")
    }

    /// `BattleAI_ClearKnownAbility` (battle_lib.c:7724).
    pub(crate) fn battle_ai_clear_known_ability(&mut self, battler: u8) {
        todo!("BattleAI_ClearKnownAbility")
    }

    /// `BattleAI_ClearKnownItem` (battle_lib.c:7735).
    pub(crate) fn battle_ai_clear_known_item(&mut self, battler: u8) {
        todo!("BattleAI_ClearKnownItem")
    }

    /// `ChooseTraceTarget` (battle_lib.c:7750).
    pub(crate) fn choose_trace_target(&mut self, defender1: i32, defender2: i32) -> i32 {
        todo!("ChooseTraceTarget")
    }

    /// `MoveCannotTriggerAnticipation` (battle_lib.c:7792).
    pub(crate) fn move_cannot_trigger_anticipation(&mut self, move_: i32) -> bool {
        todo!("MoveCannotTriggerAnticipation")
    }

    /// `CalcMoveType` (battle_lib.c:7815).
    pub(crate) fn calc_move_type(&mut self, item: i32, move_: i32) -> i32 {
        todo!("CalcMoveType")
    }

    /// `BattleAI_PostKOSwitchIn` (battle_lib.c:7923).
    pub fn battle_ai_post_ko_switch_in(&mut self, battler: i32) -> i32 {
        todo!("BattleAI_PostKOSwitchIn")
    }

    /// `BattleAI_SwitchedSlot` (battle_lib.c:8091).
    pub fn battle_ai_switched_slot(&mut self, battler: i32) -> i32 {
        todo!("BattleAI_SwitchedSlot")
    }

    /// `Move_CalcVariableType` (battle_lib.c:8097).
    pub fn move_calc_variable_type(&mut self, mon: &Pokemon, move_: i32) -> i32 {
        todo!("Move_CalcVariableType")
    }

}
