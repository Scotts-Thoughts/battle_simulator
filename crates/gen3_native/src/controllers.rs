//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `void HandleLinkBattleSetup(void)` (battle_controllers.c:29)
    #[allow(unused_variables)]
    pub fn handle_link_battle_setup(&mut self) {
        self.unsupported("HandleLinkBattleSetup is not ported")
    }

    /// `void SetUpBattleVarsAndBirchZigzagoon(void)` (battle_controllers.c:42)
    #[allow(unused_variables)]
    pub fn set_up_battle_vars_and_birch_zigzagoon(&mut self) {
        self.unsupported("SetUpBattleVarsAndBirchZigzagoon is not ported")
    }

    /// `void InitBattleControllers(void)` (battle_controllers.c:75)
    #[allow(unused_variables)]
    pub fn init_battle_controllers(&mut self) {
        self.unsupported("InitBattleControllers is not ported")
    }

    /// `static void InitSinglePlayerBtlControllers(void)` (battle_controllers.c:107)
    #[allow(unused_variables)]
    pub fn init_single_player_btl_controllers(&mut self) {
        self.unsupported("InitSinglePlayerBtlControllers is not ported")
    }

    /// `static void InitLinkBtlControllers(void)` (battle_controllers.c:385)
    #[allow(unused_variables)]
    pub fn init_link_btl_controllers(&mut self) {
        self.unsupported("InitLinkBtlControllers is not ported")
    }

    /// `static void SetBattlePartyIds(void)` (battle_controllers.c:580)
    #[allow(unused_variables)]
    pub fn set_battle_party_ids(&mut self) {
        self.unsupported("SetBattlePartyIds is not ported")
    }

    /// `static void PrepareBufferDataTransfer(u8 bufferId, u8 *data, u16 size)` (battle_controllers.c:650)
    #[allow(unused_variables)]
    pub fn prepare_buffer_data_transfer(&mut self, buffer_id: u8, data: u32 /* u8 *data (an address) */, size: u16) {
        self.unsupported("PrepareBufferDataTransfer is not ported")
    }

    /// `static void CreateTasksForSendRecvLinkBuffers(void)` (battle_controllers.c:674)
    #[allow(unused_variables)]
    pub fn create_tasks_for_send_recv_link_buffers(&mut self) {
        self.unsupported("CreateTasksForSendRecvLinkBuffers is not ported")
    }

    /// `void PrepareBufferDataTransferLink(u8 bufferId, u16 size, u8 *data)` (battle_controllers.c:705)
    #[allow(unused_variables)]
    pub fn prepare_buffer_data_transfer_link(&mut self, buffer_id: u8, size: u16, data: u32 /* u8 *data (an address) */) {
        self.unsupported("PrepareBufferDataTransferLink is not ported")
    }

    /// `static void Task_HandleSendLinkBuffersData(u8 taskId)` (battle_controllers.c:731)
    #[allow(unused_variables)]
    pub fn task_handle_send_link_buffers_data(&mut self, task_id: u8) {
        self.unsupported("Task_HandleSendLinkBuffersData is not ported")
    }

    /// `void TryReceiveLinkBattleData(void)` (battle_controllers.c:814)
    #[allow(unused_variables)]
    pub fn try_receive_link_battle_data(&mut self) {
        self.unsupported("TryReceiveLinkBattleData is not ported")
    }

    /// `static void Task_HandleCopyReceivedLinkBuffersData(u8 taskId)` (battle_controllers.c:852)
    #[allow(unused_variables)]
    pub fn task_handle_copy_received_link_buffers_data(&mut self, task_id: u8) {
        self.unsupported("Task_HandleCopyReceivedLinkBuffersData is not ported")
    }

    /// `void BtlController_EmitGetMonData(u8 bufferId, u8 requestId, u8 monToCheck)` (battle_controllers.c:899)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_get_mon_data(&mut self, buffer_id: u8, request_id: u8, mon_to_check: u8) {
        self.unsupported("BtlController_EmitGetMonData is not ported")
    }

    /// `static void UNUSED BtlController_EmitGetRawMonData(u8 bufferId, u8 monId, u8 bytes)` (battle_controllers.c:908)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_get_raw_mon_data(&mut self, buffer_id: u8, mon_id: u8, bytes: u8) {
        self.unsupported("BtlController_EmitGetRawMonData is not ported")
    }

    /// `void BtlController_EmitSetMonData(u8 bufferId, u8 requestId, u8 monToCheck, u8 bytes, void *data)` (battle_controllers.c:917)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_set_mon_data(&mut self, buffer_id: u8, request_id: u8, mon_to_check: u8, bytes: u8, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitSetMonData is not ported")
    }

    /// `static void UNUSED BtlController_EmitSetRawMonData(u8 bufferId, u8 monId, u8 bytes, void *data)` (battle_controllers.c:929)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_set_raw_mon_data(&mut self, buffer_id: u8, mon_id: u8, bytes: u8, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitSetRawMonData is not ported")
    }

    /// `void BtlController_EmitLoadMonSprite(u8 bufferId)` (battle_controllers.c:941)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_load_mon_sprite(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitLoadMonSprite is not ported")
    }

    /// `void BtlController_EmitSwitchInAnim(u8 bufferId, u8 partyId, bool8 dontClearSubstituteBit)` (battle_controllers.c:950)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_switch_in_anim(&mut self, buffer_id: u8, party_id: u8, dont_clear_substitute_bit: bool) {
        self.unsupported("BtlController_EmitSwitchInAnim is not ported")
    }

    /// `void BtlController_EmitReturnMonToBall(u8 bufferId, bool8 skipAnim)` (battle_controllers.c:959)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_return_mon_to_ball(&mut self, buffer_id: u8, skip_anim: bool) {
        self.unsupported("BtlController_EmitReturnMonToBall is not ported")
    }

    /// `void BtlController_EmitDrawTrainerPic(u8 bufferId)` (battle_controllers.c:966)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_draw_trainer_pic(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitDrawTrainerPic is not ported")
    }

    /// `void BtlController_EmitTrainerSlide(u8 bufferId)` (battle_controllers.c:975)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_trainer_slide(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitTrainerSlide is not ported")
    }

    /// `void BtlController_EmitTrainerSlideBack(u8 bufferId)` (battle_controllers.c:984)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_trainer_slide_back(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitTrainerSlideBack is not ported")
    }

    /// `void BtlController_EmitFaintAnimation(u8 bufferId)` (battle_controllers.c:993)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_faint_animation(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitFaintAnimation is not ported")
    }

    /// `static void UNUSED BtlController_EmitPaletteFade(u8 bufferId)` (battle_controllers.c:1002)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_palette_fade(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitPaletteFade is not ported")
    }

    /// `static void UNUSED BtlController_EmitSuccessBallThrowAnim(u8 bufferId)` (battle_controllers.c:1011)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_success_ball_throw_anim(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitSuccessBallThrowAnim is not ported")
    }

    /// `void BtlController_EmitBallThrowAnim(u8 bufferId, u8 caseId)` (battle_controllers.c:1020)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_ball_throw_anim(&mut self, buffer_id: u8, case_id: u8) {
        self.unsupported("BtlController_EmitBallThrowAnim is not ported")
    }

    /// `static void UNUSED BtlController_EmitPause(u8 bufferId, u8 toWait, void *data)` (battle_controllers.c:1027)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_pause(&mut self, buffer_id: u8, to_wait: u8, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitPause is not ported")
    }

    /// `void BtlController_EmitMoveAnimation(u8 bufferId, u16 move, u8 turnOfMove, u16 movePower, s32 dmg, u8 friendship, struct DisableStruct *disableStructPtr, u8 multihit)` (battle_controllers.c:1038)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_move_animation(&mut self, buffer_id: u8, move_: u16, turn_of_move: u8, move_power: u16, dmg: i32, friendship: u8, disable_struct_ptr: u32 /* struct DisableStruct *disableStructPtr (an address) */, multihit: u8) {
        self.unsupported("BtlController_EmitMoveAnimation is not ported")
    }

    /// `void BtlController_EmitPrintString(u8 bufferId, u16 stringID)` (battle_controllers.c:1068)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_print_string(&mut self, buffer_id: u8, string_id: u16) {
        self.unsupported("BtlController_EmitPrintString is not ported")
    }

    /// `void BtlController_EmitPrintSelectionString(u8 bufferId, u16 stringID)` (battle_controllers.c:1100)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_print_selection_string(&mut self, buffer_id: u8, string_id: u16) {
        self.unsupported("BtlController_EmitPrintSelectionString is not ported")
    }

    /// `void BtlController_EmitChooseAction(u8 bufferId, u8 action, u16 itemId)` (battle_controllers.c:1130)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_choose_action(&mut self, buffer_id: u8, action: u8, item_id: u16) {
        self.unsupported("BtlController_EmitChooseAction is not ported")
    }

    /// `void BtlController_EmitYesNoBox(u8 bufferId)` (battle_controllers.c:1141)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_yes_no_box(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitYesNoBox is not ported")
    }

    /// `void BtlController_EmitChooseMove(u8 bufferId, bool8 isDoubleBattle, bool8 NoPpNumber, struct ChooseMoveStruct *movePpData)` (battle_controllers.c:1150)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_choose_move(&mut self, buffer_id: u8, is_double_battle: bool, no_pp_number: bool, move_pp_data: u32 /* struct ChooseMoveStruct *movePpData (an address) */) {
        self.unsupported("BtlController_EmitChooseMove is not ported")
    }

    /// `void BtlController_EmitChooseItem(u8 bufferId, u8 *battlePartyOrder)` (battle_controllers.c:1163)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_choose_item(&mut self, buffer_id: u8, battle_party_order: u32 /* u8 *battlePartyOrder (an address) */) {
        self.unsupported("BtlController_EmitChooseItem is not ported")
    }

    /// `void BtlController_EmitChoosePokemon(u8 bufferId, u8 caseId, u8 slotId, u8 abilityId, u8 *data)` (battle_controllers.c:1173)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_choose_pokemon(&mut self, buffer_id: u8, case_id: u8, slot_id: u8, ability_id: u8, data: u32 /* u8 *data (an address) */) {
        self.unsupported("BtlController_EmitChoosePokemon is not ported")
    }

    /// `static void UNUSED BtlController_EmitCmd23(u8 bufferId)` (battle_controllers.c:1186)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_cmd23(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitCmd23 is not ported")
    }

    /// `void BtlController_EmitHealthBarUpdate(u8 bufferId, u16 hpValue)` (battle_controllers.c:1196)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_health_bar_update(&mut self, buffer_id: u8, hp_value: u16) {
        self.unsupported("BtlController_EmitHealthBarUpdate is not ported")
    }

    /// `void BtlController_EmitExpUpdate(u8 bufferId, u8 partyId, u16 expPoints)` (battle_controllers.c:1206)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_exp_update(&mut self, buffer_id: u8, party_id: u8, exp_points: u16) {
        self.unsupported("BtlController_EmitExpUpdate is not ported")
    }

    /// `void BtlController_EmitStatusIconUpdate(u8 bufferId, u32 status1, u32 status2)` (battle_controllers.c:1215)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_status_icon_update(&mut self, buffer_id: u8, status1: u32, status2: u32) {
        self.unsupported("BtlController_EmitStatusIconUpdate is not ported")
    }

    /// `void BtlController_EmitStatusAnimation(u8 bufferId, bool8 status2, u32 status)` (battle_controllers.c:1229)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_status_animation(&mut self, buffer_id: u8, status2: bool, status: u32) {
        self.unsupported("BtlController_EmitStatusAnimation is not ported")
    }

    /// `static void UNUSED BtlController_EmitStatusXor(u8 bufferId, u8 b)` (battle_controllers.c:1240)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_status_xor(&mut self, buffer_id: u8, b: u8) {
        self.unsupported("BtlController_EmitStatusXor is not ported")
    }

    /// `void BtlController_EmitDataTransfer(u8 bufferId, u16 size, void *data)` (battle_controllers.c:1247)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_data_transfer(&mut self, buffer_id: u8, size: u16, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitDataTransfer is not ported")
    }

    /// `static void UNUSED BtlController_EmitDMA3Transfer(u8 bufferId, void *dst, u16 size, void *data)` (battle_controllers.c:1260)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_dma3_transfer(&mut self, buffer_id: u8, dst: u32 /* void *dst (an address) */, size: u16, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitDMA3Transfer is not ported")
    }

    /// `static void UNUSED BtlController_EmitPlayBGM(u8 bufferId, u16 songId, void *data)` (battle_controllers.c:1276)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_play_bgm(&mut self, buffer_id: u8, song_id: u16, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitPlayBGM is not ported")
    }

    /// `static void UNUSED BtlController_EmitCmd32(u8 bufferId, u16 size, void *data)` (battle_controllers.c:1291)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_cmd32(&mut self, buffer_id: u8, size: u16, data: u32 /* void *data (an address) */) {
        self.unsupported("BtlController_EmitCmd32 is not ported")
    }

    /// `void BtlController_EmitTwoReturnValues(u8 bufferId, u8 ret8, u16 ret16)` (battle_controllers.c:1303)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_two_return_values(&mut self, buffer_id: u8, ret8: u8, ret16: u16) {
        self.unsupported("BtlController_EmitTwoReturnValues is not ported")
    }

    /// `void BtlController_EmitChosenMonReturnValue(u8 bufferId, u8 partyId, u8 *battlePartyOrder)` (battle_controllers.c:1312)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_chosen_mon_return_value(&mut self, buffer_id: u8, party_id: u8, battle_party_order: u32 /* u8 *battlePartyOrder (an address) */) {
        self.unsupported("BtlController_EmitChosenMonReturnValue is not ported")
    }

    /// `void BtlController_EmitOneReturnValue(u8 bufferId, u16 ret)` (battle_controllers.c:1323)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_one_return_value(&mut self, buffer_id: u8, ret: u16) {
        self.unsupported("BtlController_EmitOneReturnValue is not ported")
    }

    /// `void BtlController_EmitOneReturnValue_Duplicate(u8 bufferId, u16 ret)` (battle_controllers.c:1332)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_one_return_value_duplicate(&mut self, buffer_id: u8, ret: u16) {
        self.unsupported("BtlController_EmitOneReturnValue_Duplicate is not ported")
    }

    /// `static void UNUSED BtlController_EmitClearUnkVar(u8 bufferId)` (battle_controllers.c:1341)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_clear_unk_var(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitClearUnkVar is not ported")
    }

    /// `static void UNUSED BtlController_EmitSetUnkVar(u8 bufferId, u8 b)` (battle_controllers.c:1350)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_set_unk_var(&mut self, buffer_id: u8, b: u8) {
        self.unsupported("BtlController_EmitSetUnkVar is not ported")
    }

    /// `static void UNUSED BtlController_EmitClearUnkFlag(u8 bufferId)` (battle_controllers.c:1357)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_clear_unk_flag(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitClearUnkFlag is not ported")
    }

    /// `static void UNUSED BtlController_EmitToggleUnkFlag(u8 bufferId)` (battle_controllers.c:1366)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_toggle_unk_flag(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitToggleUnkFlag is not ported")
    }

    /// `void BtlController_EmitHitAnimation(u8 bufferId)` (battle_controllers.c:1375)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_hit_animation(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitHitAnimation is not ported")
    }

    /// `void BtlController_EmitCantSwitch(u8 bufferId)` (battle_controllers.c:1384)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_cant_switch(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitCantSwitch is not ported")
    }

    /// `void BtlController_EmitPlaySE(u8 bufferId, u16 songId)` (battle_controllers.c:1393)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_play_se(&mut self, buffer_id: u8, song_id: u16) {
        self.unsupported("BtlController_EmitPlaySE is not ported")
    }

    /// `void BtlController_EmitPlayFanfareOrBGM(u8 bufferId, u16 songId, bool8 playBGM)` (battle_controllers.c:1402)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_play_fanfare_or_bgm(&mut self, buffer_id: u8, song_id: u16, play_bgm: bool) {
        self.unsupported("BtlController_EmitPlayFanfareOrBGM is not ported")
    }

    /// `void BtlController_EmitFaintingCry(u8 bufferId)` (battle_controllers.c:1411)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_fainting_cry(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitFaintingCry is not ported")
    }

    /// `void BtlController_EmitIntroSlide(u8 bufferId, u8 terrainId)` (battle_controllers.c:1420)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_intro_slide(&mut self, buffer_id: u8, terrain_id: u8) {
        self.unsupported("BtlController_EmitIntroSlide is not ported")
    }

    /// `void BtlController_EmitIntroTrainerBallThrow(u8 bufferId)` (battle_controllers.c:1427)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_intro_trainer_ball_throw(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitIntroTrainerBallThrow is not ported")
    }

    /// `void BtlController_EmitDrawPartyStatusSummary(u8 bufferId, struct HpAndStatus* hpAndStatus, u8 flags)` (battle_controllers.c:1436)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_draw_party_status_summary(&mut self, buffer_id: u8, hp_and_status: u32 /* struct HpAndStatus* hpAndStatus (an address) */, flags: u8) {
        self.unsupported("BtlController_EmitDrawPartyStatusSummary is not ported")
    }

    /// `void BtlController_EmitHidePartyStatusSummary(u8 bufferId)` (battle_controllers.c:1449)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_hide_party_status_summary(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitHidePartyStatusSummary is not ported")
    }

    /// `void BtlController_EmitEndBounceEffect(u8 bufferId)` (battle_controllers.c:1458)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_end_bounce_effect(&mut self, buffer_id: u8) {
        self.unsupported("BtlController_EmitEndBounceEffect is not ported")
    }

    /// `void BtlController_EmitSpriteInvisibility(u8 bufferId, bool8 isInvisible)` (battle_controllers.c:1467)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_sprite_invisibility(&mut self, buffer_id: u8, is_invisible: bool) {
        self.unsupported("BtlController_EmitSpriteInvisibility is not ported")
    }

    /// `void BtlController_EmitBattleAnimation(u8 bufferId, u8 animationId, u16 argument)` (battle_controllers.c:1476)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_battle_animation(&mut self, buffer_id: u8, animation_id: u8, argument: u16) {
        self.unsupported("BtlController_EmitBattleAnimation is not ported")
    }

    /// `void BtlController_EmitLinkStandbyMsg(u8 bufferId, u8 mode, bool32 record)` (battle_controllers.c:1486)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_link_standby_msg(&mut self, buffer_id: u8, mode: u8, record: bool) {
        self.unsupported("BtlController_EmitLinkStandbyMsg is not ported")
    }

    /// `void BtlController_EmitResetActionMoveSelection(u8 bufferId, u8 caseId)` (battle_controllers.c:1500)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_reset_action_move_selection(&mut self, buffer_id: u8, case_id: u8) {
        self.unsupported("BtlController_EmitResetActionMoveSelection is not ported")
    }

    /// `void BtlController_EmitEndLinkBattle(u8 bufferId, u8 battleOutcome)` (battle_controllers.c:1507)
    #[allow(unused_variables)]
    pub fn btl_controller_emit_end_link_battle(&mut self, buffer_id: u8, battle_outcome: u8) {
        self.unsupported("BtlController_EmitEndLinkBattle is not ported")
    }

}
