//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `void HandleAction_UseMove(void)` (battle_util.c:78)
    #[allow(unused_variables)]
    pub fn handle_action_use_move(&mut self) {
        self.unsupported("HandleAction_UseMove is not ported")
    }

    /// `void HandleAction_Switch(void)` (battle_util.c:294)
    #[allow(unused_variables)]
    pub fn handle_action_switch(&mut self) {
        self.unsupported("HandleAction_Switch is not ported")
    }

    /// `void HandleAction_UseItem(void)` (battle_util.c:312)
    #[allow(unused_variables)]
    pub fn handle_action_use_item(&mut self) {
        self.unsupported("HandleAction_UseItem is not ported")
    }

    /// `bool8 TryRunFromBattle(u8 battler)` (battle_util.c:407)
    #[allow(unused_variables)]
    pub fn try_run_from_battle(&mut self, battler: u8) -> bool {
        self.unsupported("TryRunFromBattle is not ported")
    }

    /// `void HandleAction_Run(void)` (battle_util.c:487)
    #[allow(unused_variables)]
    pub fn handle_action_run(&mut self) {
        self.unsupported("HandleAction_Run is not ported")
    }

    /// `void HandleAction_WatchesCarefully(void)` (battle_util.c:541)
    #[allow(unused_variables)]
    pub fn handle_action_watches_carefully(&mut self) {
        self.unsupported("HandleAction_WatchesCarefully is not ported")
    }

    /// `void HandleAction_SafariZoneBallThrow(void)` (battle_util.c:550)
    #[allow(unused_variables)]
    pub fn handle_action_safari_zone_ball_throw(&mut self) {
        self.unsupported("HandleAction_SafariZoneBallThrow is not ported")
    }

    /// `void HandleAction_ThrowPokeblock(void)` (battle_util.c:561)
    #[allow(unused_variables)]
    pub fn handle_action_throw_pokeblock(&mut self) {
        self.unsupported("HandleAction_ThrowPokeblock is not ported")
    }

    /// `void HandleAction_GoNear(void)` (battle_util.c:590)
    #[allow(unused_variables)]
    pub fn handle_action_go_near(&mut self) {
        self.unsupported("HandleAction_GoNear is not ported")
    }

    /// `void HandleAction_SafariZoneRun(void)` (battle_util.c:617)
    #[allow(unused_variables)]
    pub fn handle_action_safari_zone_run(&mut self) {
        self.unsupported("HandleAction_SafariZoneRun is not ported")
    }

    /// `void HandleAction_WallyBallThrow(void)` (battle_util.c:625)
    #[allow(unused_variables)]
    pub fn handle_action_wally_ball_throw(&mut self) {
        self.unsupported("HandleAction_WallyBallThrow is not ported")
    }

    /// `void HandleAction_TryFinish(void)` (battle_util.c:638)
    #[allow(unused_variables)]
    pub fn handle_action_try_finish(&mut self) {
        self.unsupported("HandleAction_TryFinish is not ported")
    }

    /// `void HandleAction_NothingIsFainted(void)` (battle_util.c:647)
    #[allow(unused_variables)]
    pub fn handle_action_nothing_is_fainted(&mut self) {
        self.unsupported("HandleAction_NothingIsFainted is not ported")
    }

    /// `void HandleAction_ActionFinished(void)` (battle_util.c:658)
    #[allow(unused_variables)]
    pub fn handle_action_action_finished(&mut self) {
        self.unsupported("HandleAction_ActionFinished is not ported")
    }

    /// `u8 GetBattlerForBattleScript(u8 caseId)` (battle_util.c:694)
    #[allow(unused_variables)]
    pub fn get_battler_for_battle_script(&mut self, case_id: u8) -> u8 {
        self.unsupported("GetBattlerForBattleScript is not ported")
    }

    /// `void PressurePPLose(u8 target, u8 attacker, u16 move)` (battle_util.c:740)
    #[allow(unused_variables)]
    pub fn pressure_pp_lose(&mut self, target: u8, attacker: u8, move_: u16) {
        self.unsupported("PressurePPLose is not ported")
    }

    /// `void PressurePPLoseOnUsingImprison(u8 attacker)` (battle_util.c:767)
    #[allow(unused_variables)]
    pub fn pressure_pp_lose_on_using_imprison(&mut self, attacker: u8) {
        self.unsupported("PressurePPLoseOnUsingImprison is not ported")
    }

    /// `void PressurePPLoseOnUsingPerishSong(u8 attacker)` (battle_util.c:799)
    #[allow(unused_variables)]
    pub fn pressure_pp_lose_on_using_perish_song(&mut self, attacker: u8) {
        self.unsupported("PressurePPLoseOnUsingPerishSong is not ported")
    }

    /// `static void UNUSED MarkAllBattlersForControllerExec(void)` (battle_util.c:830)
    #[allow(unused_variables)]
    pub fn mark_all_battlers_for_controller_exec(&mut self) {
        self.unsupported("MarkAllBattlersForControllerExec is not ported")
    }

    /// `void MarkBattlerForControllerExec(u8 battlerId)` (battle_util.c:846)
    #[allow(unused_variables)]
    pub fn mark_battler_for_controller_exec(&mut self, battler_id: u8) {
        self.unsupported("MarkBattlerForControllerExec is not ported")
    }

    /// `void MarkBattlerReceivedLinkData(u8 battlerId)` (battle_util.c:854)
    #[allow(unused_variables)]
    pub fn mark_battler_received_link_data(&mut self, battler_id: u8) {
        self.unsupported("MarkBattlerReceivedLinkData is not ported")
    }

    /// `void CancelMultiTurnMoves(u8 battler)` (battle_util.c:864)
    #[allow(unused_variables)]
    pub fn cancel_multi_turn_moves(&mut self, battler: u8) {
        self.unsupported("CancelMultiTurnMoves is not ported")
    }

    /// `bool8 WasUnableToUseMove(u8 battler)` (battle_util.c:877)
    #[allow(unused_variables)]
    pub fn was_unable_to_use_move(&mut self, battler: u8) -> bool {
        self.unsupported("WasUnableToUseMove is not ported")
    }

    /// `void PrepareStringBattle(u16 stringId, u8 battler)` (battle_util.c:893)
    #[allow(unused_variables)]
    pub fn prepare_string_battle(&mut self, string_id: u16, battler: u8) {
        self.unsupported("PrepareStringBattle is not ported")
    }

    /// `void ResetSentPokesToOpponentValue(void)` (battle_util.c:900)
    #[allow(unused_variables)]
    pub fn reset_sent_pokes_to_opponent_value(&mut self) {
        self.unsupported("ResetSentPokesToOpponentValue is not ported")
    }

    /// `void OpponentSwitchInResetSentPokesToOpponentValue(u8 battler)` (battle_util.c:915)
    #[allow(unused_variables)]
    pub fn opponent_switch_in_reset_sent_pokes_to_opponent_value(&mut self, battler: u8) {
        self.unsupported("OpponentSwitchInResetSentPokesToOpponentValue is not ported")
    }

    /// `void UpdateSentPokesToOpponentValue(u8 battler)` (battle_util.c:934)
    #[allow(unused_variables)]
    pub fn update_sent_pokes_to_opponent_value(&mut self, battler: u8) {
        self.unsupported("UpdateSentPokesToOpponentValue is not ported")
    }

    /// `void BattleScriptPush(const u8 *bsPtr)` (battle_util.c:948)
    #[allow(unused_variables)]
    pub fn battle_script_push(&mut self, bs_ptr: u32 /* u8 *bsPtr (an address) */) {
        self.unsupported("BattleScriptPush is not ported")
    }

    /// `void BattleScriptPushCursor(void)` (battle_util.c:953)
    #[allow(unused_variables)]
    pub fn battle_script_push_cursor(&mut self) {
        self.unsupported("BattleScriptPushCursor is not ported")
    }

    /// `void BattleScriptPop(void)` (battle_util.c:958)
    #[allow(unused_variables)]
    pub fn battle_script_pop(&mut self) {
        self.unsupported("BattleScriptPop is not ported")
    }

    /// `u8 TrySetCantSelectMoveBattleScript(void)` (battle_util.c:963)
    #[allow(unused_variables)]
    pub fn try_set_cant_select_move_battle_script(&mut self) -> u8 {
        self.unsupported("TrySetCantSelectMoveBattleScript is not ported")
    }

    /// `u8 CheckMoveLimitations(u8 battlerId, u8 unusableMoves, u8 check)` (battle_util.c:1069)
    #[allow(unused_variables)]
    pub fn check_move_limitations(&mut self, battler_id: u8, unusable_moves: u8, check: u8) -> u8 {
        self.unsupported("CheckMoveLimitations is not ported")
    }

    /// `bool8 AreAllMovesUnusable(void)` (battle_util.c:1112)
    #[allow(unused_variables)]
    pub fn are_all_moves_unusable(&mut self) -> bool {
        self.unsupported("AreAllMovesUnusable is not ported")
    }

    /// `u8 GetImprisonedMovesCount(u8 battlerId, u16 move)` (battle_util.c:1129)
    #[allow(unused_variables)]
    pub fn get_imprisoned_moves_count(&mut self, battler_id: u8, move_: u16) -> u8 {
        self.unsupported("GetImprisonedMovesCount is not ported")
    }

    /// `u8 DoFieldEndTurnEffects(void)` (battle_util.c:1168)
    #[allow(unused_variables)]
    pub fn do_field_end_turn_effects(&mut self) -> u8 {
        self.unsupported("DoFieldEndTurnEffects is not ported")
    }

    /// `u8 DoBattlerEndTurnEffects(void)` (battle_util.c:1447)
    #[allow(unused_variables)]
    pub fn do_battler_end_turn_effects(&mut self) -> u8 {
        self.unsupported("DoBattlerEndTurnEffects is not ported")
    }

    /// `bool8 HandleWishPerishSongOnTurnEnd(void)` (battle_util.c:1768)
    #[allow(unused_variables)]
    pub fn handle_wish_perish_song_on_turn_end(&mut self) -> bool {
        self.unsupported("HandleWishPerishSongOnTurnEnd is not ported")
    }

    /// `bool8 HandleFaintedMonActions(void)` (battle_util.c:1877)
    #[allow(unused_variables)]
    pub fn handle_fainted_mon_actions(&mut self) -> bool {
        self.unsupported("HandleFaintedMonActions is not ported")
    }

    /// `void TryClearRageStatuses(void)` (battle_util.c:1956)
    #[allow(unused_variables)]
    pub fn try_clear_rage_statuses(&mut self) {
        self.unsupported("TryClearRageStatuses is not ported")
    }

    /// `u8 AtkCanceller_UnableToUseMove(void)` (battle_util.c:1985)
    #[allow(unused_variables)]
    pub fn atk_canceller_unable_to_use_move(&mut self) -> u8 {
        self.unsupported("AtkCanceller_UnableToUseMove is not ported")
    }

    /// `bool8 HasNoMonsToSwitch(u8 battler, u8 partyIdBattlerOn1, u8 partyIdBattlerOn2)` (battle_util.c:2262)
    #[allow(unused_variables)]
    pub fn has_no_mons_to_switch(&mut self, battler: u8, party_id_battler_on1: u8, party_id_battler_on2: u8) -> bool {
        self.unsupported("HasNoMonsToSwitch is not ported")
    }

    /// `u8 CastformDataTypeChange(u8 battler)` (battle_util.c:2379)
    #[allow(unused_variables)]
    pub fn castform_data_type_change(&mut self, battler: u8) -> u8 {
        self.unsupported("CastformDataTypeChange is not ported")
    }

    /// `u8 AbilityBattleEffects(u8 caseID, u8 battler, u8 ability, u8 special, u16 moveArg)` (battle_util.c:2414)
    #[allow(unused_variables)]
    pub fn ability_battle_effects(&mut self, case_id: u8, battler: u8, ability: u8, special: u8, move_arg: u16) -> u8 {
        self.unsupported("AbilityBattleEffects is not ported")
    }

    /// `void BattleScriptExecute(const u8 *BS_ptr)` (battle_util.c:3246)
    #[allow(unused_variables)]
    pub fn battle_script_execute(&mut self, bs_ptr: u32 /* u8 *BS_ptr (an address) */) {
        self.unsupported("BattleScriptExecute is not ported")
    }

    /// `void BattleScriptPushCursorAndCallback(const u8 *BS_ptr)` (battle_util.c:3254)
    #[allow(unused_variables)]
    pub fn battle_script_push_cursor_and_callback(&mut self, bs_ptr: u32 /* u8 *BS_ptr (an address) */) {
        self.unsupported("BattleScriptPushCursorAndCallback is not ported")
    }

    /// `u8 ItemBattleEffects(u8 caseID, u8 battlerId, bool8 moveTurn)` (battle_util.c:3302)
    #[allow(unused_variables)]
    pub fn item_battle_effects(&mut self, case_id: u8, battler_id: u8, move_turn: bool) -> u8 {
        self.unsupported("ItemBattleEffects is not ported")
    }

    /// `void ClearFuryCutterDestinyBondGrudge(u8 battlerId)` (battle_util.c:3860)
    #[allow(unused_variables)]
    pub fn clear_fury_cutter_destiny_bond_grudge(&mut self, battler_id: u8) {
        self.unsupported("ClearFuryCutterDestinyBondGrudge is not ported")
    }

    /// `u8 GetMoveTarget(u16 move, u8 setTarget)` (battle_util.c:3873)
    #[allow(unused_variables)]
    pub fn get_move_target(&mut self, move_: u16, set_target: u8) -> u8 {
        self.unsupported("GetMoveTarget is not ported")
    }

    /// `static bool32 IsBattlerModernFatefulEncounter(u8 battlerId)` (battle_util.c:3952)
    #[allow(unused_variables)]
    pub fn is_battler_modern_fateful_encounter(&mut self, battler_id: u8) -> bool {
        self.unsupported("IsBattlerModernFatefulEncounter is not ported")
    }

    /// `u8 IsMonDisobedient(void)` (battle_util.c:3962)
    #[allow(unused_variables)]
    pub fn is_mon_disobedient(&mut self) -> u8 {
        self.unsupported("IsMonDisobedient is not ported")
    }

}
