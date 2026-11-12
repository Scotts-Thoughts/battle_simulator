//! `battle_controllers.c`: the emitters (`BtlController_Emit*`), which build a command in
//! `sBattleBuffersTransferData` and copy it into `gBattleBufferA` / `gBattleBufferB` of
//! `gActiveBattler` (`PrepareBufferDataTransfer`). The setup functions (controller init, link
//! buffers) are not ported: the native battle starts after them. The emitters are the same in
//! FireRed but for the few noted.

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
    pub fn prepare_buffer_data_transfer(&mut self, buffer_id: u8, data: u32 /* u8 *data (an address) */, size: u16) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
            self.prepare_buffer_data_transfer_link(buffer_id, size, data);
        } else {
            let b = self.get(self.active_battler()) as usize;
            match buffer_id as u32 {
                BUFFER_A => {
                    for i in 0..size as u32 {
                        let v = self.r8(data + i);
                        self.set(self.battle_buffer_a(b, i as usize), v);
                    }
                }
                BUFFER_B => {
                    for i in 0..size as u32 {
                        let v = self.r8(data + i);
                        self.set(self.battle_buffer_b(b, i as usize), v);
                    }
                }
                _ => {}
            }
        }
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

    /// `sBattleBuffersTransferData` (a static of battle_controllers.c, 0x100 bytes).
    fn tbuf(&self) -> u32 {
        self.sym_addr_in("sBattleBuffersTransferData", "battle_controllers.o")
    }

    /// `sBattleBuffersTransferData[i] = v` (truncated to a byte, as the C assignment).
    fn tb(&mut self, i: u32, v: u32) {
        let a = self.tbuf() + i;
        self.w8(a, v as u8);
    }

    /// `sBattleBuffersTransferData[i]`.
    fn tb_get(&self, i: u32) -> u8 {
        self.r8(self.tbuf() + i)
    }

    /// `PrepareBufferDataTransfer(bufferId, sBattleBuffersTransferData, size)`.
    fn tb_send(&mut self, buffer_id: u8, size: u32) {
        let t = self.tbuf();
        self.prepare_buffer_data_transfer(buffer_id, t, size as u16)
    }

    /// The emitters whose four bytes are all the command id.
    fn emit_cmd4(&mut self, buffer_id: u8, cmd: u32) {
        self.tb(0, cmd);
        self.tb(1, cmd);
        self.tb(2, cmd);
        self.tb(3, cmd);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitGetMonData(u8 bufferId, u8 requestId, u8 monToCheck)` (battle_controllers.c:899)
    pub fn btl_controller_emit_get_mon_data(&mut self, buffer_id: u8, request_id: u8, mon_to_check: u8) {
        self.tb(0, CONTROLLER_GETMONDATA);
        self.tb(1, request_id as u32);
        self.tb(2, mon_to_check as u32);
        self.tb(3, 0);
        self.tb_send(buffer_id, 4);
    }

    /// `static void UNUSED BtlController_EmitGetRawMonData(u8 bufferId, u8 monId, u8 bytes)` (battle_controllers.c:908)
    pub fn btl_controller_emit_get_raw_mon_data(&mut self, buffer_id: u8, mon_id: u8, bytes: u8) {
        self.tb(0, CONTROLLER_GETRAWMONDATA);
        self.tb(1, mon_id as u32);
        self.tb(2, bytes as u32);
        self.tb(3, 0);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitSetMonData(u8 bufferId, u8 requestId, u8 monToCheck, u8 bytes, void *data)` (battle_controllers.c:917)
    pub fn btl_controller_emit_set_mon_data(&mut self, buffer_id: u8, request_id: u8, mon_to_check: u8, bytes: u8, data: u32 /* void *data (an address) */) {
        self.tb(0, CONTROLLER_SETMONDATA);
        self.tb(1, request_id as u32);
        self.tb(2, mon_to_check as u32);
        for i in 0..bytes as u32 {
            let v = self.r8(data + i);
            self.tb(3 + i, v as u32);
        }
        self.tb_send(buffer_id, 3 + bytes as u32);
    }

    /// `static void UNUSED BtlController_EmitSetRawMonData(u8 bufferId, u8 monId, u8 bytes, void *data)` (battle_controllers.c:929)
    pub fn btl_controller_emit_set_raw_mon_data(&mut self, buffer_id: u8, mon_id: u8, bytes: u8, data: u32 /* void *data (an address) */) {
        self.tb(0, CONTROLLER_SETRAWMONDATA);
        self.tb(1, mon_id as u32);
        self.tb(2, bytes as u32);
        for i in 0..bytes as u32 {
            let v = self.r8(data + i);
            self.tb(3 + i, v as u32);
        }
        self.tb_send(buffer_id, bytes as u32 + 3);
    }

    /// `void BtlController_EmitLoadMonSprite(u8 bufferId)` (battle_controllers.c:941)
    pub fn btl_controller_emit_load_mon_sprite(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_LOADMONSPRITE)
    }

    /// `void BtlController_EmitSwitchInAnim(u8 bufferId, u8 partyId, bool8 dontClearSubstituteBit)` (battle_controllers.c:950)
    pub fn btl_controller_emit_switch_in_anim(&mut self, buffer_id: u8, party_id: u8, dont_clear_substitute_bit: bool) {
        self.tb(0, CONTROLLER_SWITCHINANIM);
        self.tb(1, party_id as u32);
        self.tb(2, dont_clear_substitute_bit as u32);
        self.tb(3, 5);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitReturnMonToBall(u8 bufferId, bool8 skipAnim)` (battle_controllers.c:959)
    pub fn btl_controller_emit_return_mon_to_ball(&mut self, buffer_id: u8, skip_anim: bool) {
        self.tb(0, CONTROLLER_RETURNMONTOBALL);
        self.tb(1, skip_anim as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `void BtlController_EmitDrawTrainerPic(u8 bufferId)` (battle_controllers.c:966)
    pub fn btl_controller_emit_draw_trainer_pic(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_DRAWTRAINERPIC)
    }

    /// `void BtlController_EmitTrainerSlide(u8 bufferId)` (battle_controllers.c:975)
    pub fn btl_controller_emit_trainer_slide(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_TRAINERSLIDE)
    }

    /// `void BtlController_EmitTrainerSlideBack(u8 bufferId)` (battle_controllers.c:984)
    pub fn btl_controller_emit_trainer_slide_back(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_TRAINERSLIDEBACK)
    }

    /// `void BtlController_EmitFaintAnimation(u8 bufferId)` (battle_controllers.c:993)
    pub fn btl_controller_emit_faint_animation(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_FAINTANIMATION)
    }

    /// `static void UNUSED BtlController_EmitPaletteFade(u8 bufferId)` (battle_controllers.c:1002)
    pub fn btl_controller_emit_palette_fade(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_PALETTEFADE)
    }

    /// `static void UNUSED BtlController_EmitSuccessBallThrowAnim(u8 bufferId)` (battle_controllers.c:1011)
    pub fn btl_controller_emit_success_ball_throw_anim(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_SUCCESSBALLTHROWANIM)
    }

    /// `void BtlController_EmitBallThrowAnim(u8 bufferId, u8 caseId)` (battle_controllers.c:1020)
    pub fn btl_controller_emit_ball_throw_anim(&mut self, buffer_id: u8, case_id: u8) {
        self.tb(0, CONTROLLER_BALLTHROWANIM);
        self.tb(1, case_id as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `static void UNUSED BtlController_EmitPause(u8 bufferId, u8 toWait, void *data)` (battle_controllers.c:1027)
    pub fn btl_controller_emit_pause(&mut self, buffer_id: u8, to_wait: u8, data: u32 /* void *data (an address) */) {
        self.tb(0, CONTROLLER_PAUSE);
        self.tb(1, to_wait as u32);
        for i in 0..to_wait as u32 * 3 {
            let v = self.r8(data + i);
            self.tb(2 + i, v as u32);
        }
        self.tb_send(buffer_id, to_wait as u32 * 3 + 2);
    }

    /// `void BtlController_EmitMoveAnimation(u8 bufferId, u16 move, u8 turnOfMove, u16 movePower, s32 dmg, u8 friendship, struct DisableStruct *disableStructPtr, u8 multihit)` (battle_controllers.c:1038)
    ///
    /// FireRed's has no `multihit` parameter and writes `gMultiHitCounter` in its place.
    pub fn btl_controller_emit_move_animation(&mut self, buffer_id: u8, move_: u16, turn_of_move: u8, move_power: u16, dmg: i32, friendship: u8, disable_struct_ptr: u32 /* struct DisableStruct *disableStructPtr (an address) */, multihit: u8) {
        let move_ = move_ as u32;
        let move_power = move_power as u32;
        let dmg = dmg as u32;
        self.tb(0, CONTROLLER_MOVEANIMATION);
        self.tb(1, move_);
        self.tb(2, (move_ & 0xFF00) >> 8);
        self.tb(3, turn_of_move as u32);
        self.tb(4, move_power);
        self.tb(5, (move_power & 0xFF00) >> 8);
        self.tb(6, dmg);
        self.tb(7, (dmg & 0x0000FF00) >> 8);
        self.tb(8, (dmg & 0x00FF0000) >> 16);
        self.tb(9, (dmg & 0xFF000000) >> 24);
        self.tb(10, friendship as u32);
        if self.emerald() {
            self.tb(11, multihit as u32);
        } else {
            let m = self.get(self.multi_hit_counter());
            self.tb(11, m as u32);
        }
        // WEATHER_HAS_EFFECT2: !ABILITY_ON_FIELD2(ABILITY_CLOUD_NINE) && !ABILITY_ON_FIELD2(ABILITY_AIR_LOCK)
        let weather_has_effect2 = self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
            && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0;
        if weather_has_effect2 {
            let w = self.get(self.battle_weather()) as u32;
            self.tb(12, w);
            self.tb(13, (w & 0xFF00) >> 8);
        } else {
            self.tb(12, 0);
            self.tb(13, 0);
        }
        self.tb(14, 0);
        self.tb(15, 0);
        let n = DisableStruct::sizeof(self.l);
        let t = self.tbuf();
        self.memcpy(t + 16, disable_struct_ptr, n as usize);
        self.tb_send(buffer_id, 16 + n);
    }

    /// The `struct BattleMsgData` the two string emitters fill at `sBattleBuffersTransferData[4]`
    /// (the same layout in both games). `full`: PrintString (also hpScale, itemEffectBattler,
    /// moveType; PrintSelectionString leaves those bytes as the buffer held them).
    fn emit_string_info(&mut self, full: bool) {
        let s = self.tbuf() + 4;
        let current_move = self.get(self.current_move());
        self.w16(s, current_move);
        let v = self.get(self.chosen_move());
        self.w16(s + 2, v);
        let v = self.get(self.last_used_item());
        self.w16(s + 4, v);
        let v = self.get(self.last_used_ability());
        self.w8(s + 6, v);
        let v = self.get(self.battle_scripting().battler());
        self.w8(s + 7, v);
        let v = self.get(self.battle_struct().script_party_idx());
        self.w8(s + 8, v);
        if full {
            let v = self.get(self.battle_struct().hp_scale());
            self.w8(s + 9, v);
            let v = self.get(self.potential_item_effect_battler());
            self.w8(s + 10, v);
            let v = self.get(self.battle_moves(current_move as usize).type_());
            self.w8(s + 11, v);
        }
        for i in 0..MAX_BATTLERS_COUNT as usize {
            let v = self.get(self.battle_mons(i).ability());
            self.w8(s + 12 + i as u32, v);
        }
        for i in 0..TEXT_BUFF_ARRAY_COUNT as usize {
            let v = self.get(self.battle_text_buff1(i));
            self.w8(s + 16 + i as u32, v);
            let v = self.get(self.battle_text_buff2(i));
            self.w8(s + 16 + TEXT_BUFF_ARRAY_COUNT + i as u32, v);
            let v = self.get(self.battle_text_buff3(i));
            self.w8(s + 16 + 2 * TEXT_BUFF_ARRAY_COUNT + i as u32, v);
        }
    }

    /// `void BtlController_EmitPrintString(u8 bufferId, u16 stringID)` (battle_controllers.c:1068)
    pub fn btl_controller_emit_print_string(&mut self, buffer_id: u8, string_id: u16) {
        let string_id = string_id as u32;
        self.tb(0, CONTROLLER_PRINTSTRING);
        let o = self.get(self.battle_outcome());
        self.tb(1, o as u32);
        self.tb(2, string_id);
        self.tb(3, (string_id & 0xFF00) >> 8);
        self.emit_string_info(true);
        self.tb_send(buffer_id, BATTLE_MSG_DATA_SIZE + 4);
    }

    /// `void BtlController_EmitPrintSelectionString(u8 bufferId, u16 stringID)` (battle_controllers.c:1100)
    pub fn btl_controller_emit_print_selection_string(&mut self, buffer_id: u8, string_id: u16) {
        let string_id = string_id as u32;
        self.tb(0, CONTROLLER_PRINTSTRINGPLAYERONLY);
        self.tb(1, CONTROLLER_PRINTSTRINGPLAYERONLY);
        self.tb(2, string_id);
        self.tb(3, (string_id & 0xFF00) >> 8);
        self.emit_string_info(false);
        self.tb_send(buffer_id, BATTLE_MSG_DATA_SIZE + 4);
    }

    /// `void BtlController_EmitChooseAction(u8 bufferId, u8 action, u16 itemId)` (battle_controllers.c:1130)
    pub fn btl_controller_emit_choose_action(&mut self, buffer_id: u8, action: u8, item_id: u16) {
        let item_id = item_id as u32;
        self.tb(0, CONTROLLER_CHOOSEACTION);
        self.tb(1, action as u32);
        self.tb(2, item_id);
        self.tb(3, (item_id & 0xFF00) >> 8);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitYesNoBox(u8 bufferId)` (battle_controllers.c:1141)
    ///
    /// Emerald's (the Frontier's forfeit prompt); FireRed's `BtlController_EmitUnknownYesNoBox`
    /// has another shape and is unused.
    pub fn btl_controller_emit_yes_no_box(&mut self, buffer_id: u8) {
        if !self.emerald() {
            self.unsupported("BtlController_EmitUnknownYesNoBox (FireRed) is not ported");
        }
        self.emit_cmd4(buffer_id, emerald::CONTROLLER_YESNOBOX)
    }

    /// `void BtlController_EmitChooseMove(u8 bufferId, bool8 isDoubleBattle, bool8 NoPpNumber, struct ChooseMoveStruct *movePpData)` (battle_controllers.c:1150)
    pub fn btl_controller_emit_choose_move(&mut self, buffer_id: u8, is_double_battle: bool, no_pp_number: bool, move_pp_data: u32 /* struct ChooseMoveStruct *movePpData (an address) */) {
        self.tb(0, CONTROLLER_CHOOSEMOVE);
        self.tb(1, is_double_battle as u32);
        self.tb(2, no_pp_number as u32);
        self.tb(3, 0);
        let n = ChooseMoveStruct::sizeof(self.l);
        for i in 0..n {
            let v = self.r8(move_pp_data + i);
            self.tb(4 + i, v as u32);
        }
        self.tb_send(buffer_id, n + 4);
    }

    /// `void BtlController_EmitChooseItem(u8 bufferId, u8 *battlePartyOrder)` (battle_controllers.c:1163)
    pub fn btl_controller_emit_choose_item(&mut self, buffer_id: u8, battle_party_order: u32 /* u8 *battlePartyOrder (an address) */) {
        self.tb(0, CONTROLLER_OPENBAG);
        for i in 0..PARTY_SIZE / 2 {
            let v = self.r8(battle_party_order + i);
            self.tb(1 + i, v as u32);
        }
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitChoosePokemon(u8 bufferId, u8 caseId, u8 slotId, u8 abilityId, u8 *data)` (battle_controllers.c:1173)
    pub fn btl_controller_emit_choose_pokemon(&mut self, buffer_id: u8, case_id: u8, slot_id: u8, ability_id: u8, data: u32 /* u8 *data (an address) */) {
        self.tb(0, CONTROLLER_CHOOSEPOKEMON);
        self.tb(1, case_id as u32);
        self.tb(2, slot_id as u32);
        self.tb(3, ability_id as u32);
        for i in 0..3 {
            let v = self.r8(data + i);
            self.tb(4 + i, v as u32);
        }
        self.tb_send(buffer_id, 8); // Only 7 bytes were written.
    }

    /// `static void UNUSED BtlController_EmitCmd23(u8 bufferId)` (battle_controllers.c:1186)
    pub fn btl_controller_emit_cmd23(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_23)
    }

    /// `void BtlController_EmitHealthBarUpdate(u8 bufferId, u16 hpValue)` (battle_controllers.c:1196)
    pub fn btl_controller_emit_health_bar_update(&mut self, buffer_id: u8, hp_value: u16) {
        let v = hp_value as i16 as i32;
        self.tb(0, CONTROLLER_HEALTHBARUPDATE);
        self.tb(1, 0);
        self.tb(2, v as u32);
        self.tb(3, ((v & 0xFF00) >> 8) as u32);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitExpUpdate(u8 bufferId, u8 partyId, u16 expPoints)` (battle_controllers.c:1206)
    pub fn btl_controller_emit_exp_update(&mut self, buffer_id: u8, party_id: u8, exp_points: u16) {
        let v = exp_points as i16 as i32;
        self.tb(0, CONTROLLER_EXPUPDATE);
        self.tb(1, party_id as u32);
        self.tb(2, v as u32);
        self.tb(3, ((v & 0xFF00) >> 8) as u32);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitStatusIconUpdate(u8 bufferId, u32 status1, u32 status2)` (battle_controllers.c:1215)
    pub fn btl_controller_emit_status_icon_update(&mut self, buffer_id: u8, status1: u32, status2: u32) {
        self.tb(0, CONTROLLER_STATUSICONUPDATE);
        self.tb(1, status1);
        self.tb(2, (status1 & 0x0000FF00) >> 8);
        self.tb(3, (status1 & 0x00FF0000) >> 16);
        self.tb(4, (status1 & 0xFF000000) >> 24);
        self.tb(5, status2);
        self.tb(6, (status2 & 0x0000FF00) >> 8);
        self.tb(7, (status2 & 0x00FF0000) >> 16);
        self.tb(8, (status2 & 0xFF000000) >> 24);
        self.tb_send(buffer_id, 9);
    }

    /// `void BtlController_EmitStatusAnimation(u8 bufferId, bool8 status2, u32 status)` (battle_controllers.c:1229)
    pub fn btl_controller_emit_status_animation(&mut self, buffer_id: u8, status2: bool, status: u32) {
        self.tb(0, CONTROLLER_STATUSANIMATION);
        self.tb(1, status2 as u32);
        self.tb(2, status);
        self.tb(3, (status & 0x0000FF00) >> 8);
        self.tb(4, (status & 0x00FF0000) >> 16);
        self.tb(5, (status & 0xFF000000) >> 24);
        self.tb_send(buffer_id, 6);
    }

    /// `static void UNUSED BtlController_EmitStatusXor(u8 bufferId, u8 b)` (battle_controllers.c:1240)
    pub fn btl_controller_emit_status_xor(&mut self, buffer_id: u8, b: u8) {
        self.tb(0, CONTROLLER_STATUSXOR);
        self.tb(1, b as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `void BtlController_EmitDataTransfer(u8 bufferId, u16 size, void *data)` (battle_controllers.c:1247)
    pub fn btl_controller_emit_data_transfer(&mut self, buffer_id: u8, size: u16, data: u32 /* void *data (an address) */) {
        let size = size as u32;
        self.tb(0, CONTROLLER_DATATRANSFER);
        self.tb(1, CONTROLLER_DATATRANSFER);
        self.tb(2, size);
        self.tb(3, (size & 0xFF00) >> 8);
        for i in 0..size {
            let v = self.r8(data + i);
            self.tb(4 + i, v as u32);
        }
        self.tb_send(buffer_id, size + 4);
    }

    /// `static void UNUSED BtlController_EmitDMA3Transfer(u8 bufferId, void *dst, u16 size, void *data)` (battle_controllers.c:1260)
    pub fn btl_controller_emit_dma3_transfer(&mut self, buffer_id: u8, dst: u32 /* void *dst (an address) */, size: u16, data: u32 /* void *data (an address) */) {
        let size = size as u32;
        self.tb(0, CONTROLLER_DMA3TRANSFER);
        self.tb(1, dst);
        self.tb(2, (dst & 0x0000FF00) >> 8);
        self.tb(3, (dst & 0x00FF0000) >> 16);
        self.tb(4, (dst & 0xFF000000) >> 24);
        self.tb(5, size);
        self.tb(6, (size & 0xFF00) >> 8);
        for i in 0..size {
            let v = self.r8(data + i);
            self.tb(7 + i, v as u32);
        }
        self.tb_send(buffer_id, size + 7);
    }

    /// `static void UNUSED BtlController_EmitPlayBGM(u8 bufferId, u16 songId, void *data)` (battle_controllers.c:1276)
    pub fn btl_controller_emit_play_bgm(&mut self, buffer_id: u8, song_id: u16, data: u32 /* void *data (an address) */) {
        let song_id = song_id as u32;
        self.tb(0, CONTROLLER_PLAYBGM);
        self.tb(1, song_id);
        self.tb(2, (song_id & 0xFF00) >> 8);
        // Nonsense loop using songId as a size
        for i in 0..song_id {
            let v = self.r8(data + i);
            self.tb(3 + i, v as u32);
        }
        self.tb_send(buffer_id, song_id + 3);
    }

    /// `static void UNUSED BtlController_EmitCmd32(u8 bufferId, u16 size, void *data)` (battle_controllers.c:1291)
    pub fn btl_controller_emit_cmd32(&mut self, buffer_id: u8, size: u16, data: u32 /* void *data (an address) */) {
        let size = size as u32;
        self.tb(0, CONTROLLER_32);
        self.tb(1, size);
        self.tb(2, (size & 0xFF00) >> 8);
        for i in 0..size {
            let v = self.r8(data + i);
            self.tb(3 + i, v as u32);
        }
        self.tb_send(buffer_id, size + 3);
    }

    /// `void BtlController_EmitTwoReturnValues(u8 bufferId, u8 ret8, u16 ret16)` (battle_controllers.c:1303)
    pub fn btl_controller_emit_two_return_values(&mut self, buffer_id: u8, ret8: u8, ret16: u16) {
        let ret16 = ret16 as u32;
        self.tb(0, CONTROLLER_TWORETURNVALUES);
        self.tb(1, ret8 as u32);
        self.tb(2, ret16);
        self.tb(3, (ret16 & 0xFF00) >> 8);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitChosenMonReturnValue(u8 bufferId, u8 partyId, u8 *battlePartyOrder)` (battle_controllers.c:1312)
    ///
    /// With `battlePartyOrder` NULL (the opponent's CHOOSEPOKEMON answer, the player's dummy
    /// CHOSENMONRETURNVALUE) the loop reads addresses 0..2, the GBA BIOS, which returns open bus
    /// (on mGBA: the last opcode the BIOS fetched, which depends on the last interrupt). The
    /// native memory has no BIOS: those three bytes are written as 0. No battle logic reads
    /// `gBattleBufferB[battler][2..4]` after such an answer (`Cmd_switchhandleorder` and
    /// `Cmd_openpartyscreen` read byte 1 only); the checker must mask them.
    pub fn btl_controller_emit_chosen_mon_return_value(&mut self, buffer_id: u8, party_id: u8, battle_party_order: u32 /* u8 *battlePartyOrder (an address) */) {
        self.tb(0, CONTROLLER_CHOSENMONRETURNVALUE);
        self.tb(1, party_id as u32);
        for i in 0..PARTY_SIZE / 2 {
            let v = if battle_party_order == 0 { 0 } else { self.r8(battle_party_order + i) };
            self.tb(2 + i, v as u32);
        }
        self.tb_send(buffer_id, 5);
    }

    /// `void BtlController_EmitOneReturnValue(u8 bufferId, u16 ret)` (battle_controllers.c:1323)
    pub fn btl_controller_emit_one_return_value(&mut self, buffer_id: u8, ret: u16) {
        let ret = ret as u32;
        self.tb(0, CONTROLLER_ONERETURNVALUE);
        self.tb(1, ret);
        self.tb(2, (ret & 0xFF00) >> 8);
        self.tb(3, 0);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitOneReturnValue_Duplicate(u8 bufferId, u16 ret)` (battle_controllers.c:1332)
    pub fn btl_controller_emit_one_return_value_duplicate(&mut self, buffer_id: u8, ret: u16) {
        let ret = ret as u32;
        self.tb(0, CONTROLLER_ONERETURNVALUE_DUPLICATE);
        self.tb(1, ret);
        self.tb(2, (ret & 0xFF00) >> 8);
        self.tb(3, 0);
        self.tb_send(buffer_id, 4);
    }

    /// `static void UNUSED BtlController_EmitClearUnkVar(u8 bufferId)` (battle_controllers.c:1341)
    pub fn btl_controller_emit_clear_unk_var(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_CLEARUNKVAR)
    }

    /// `static void UNUSED BtlController_EmitSetUnkVar(u8 bufferId, u8 b)` (battle_controllers.c:1350)
    pub fn btl_controller_emit_set_unk_var(&mut self, buffer_id: u8, b: u8) {
        self.tb(0, CONTROLLER_SETUNKVAR);
        self.tb(1, b as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `static void UNUSED BtlController_EmitClearUnkFlag(u8 bufferId)` (battle_controllers.c:1357)
    pub fn btl_controller_emit_clear_unk_flag(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_CLEARUNKFLAG)
    }

    /// `static void UNUSED BtlController_EmitToggleUnkFlag(u8 bufferId)` (battle_controllers.c:1366)
    pub fn btl_controller_emit_toggle_unk_flag(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_TOGGLEUNKFLAG)
    }

    /// `void BtlController_EmitHitAnimation(u8 bufferId)` (battle_controllers.c:1375)
    pub fn btl_controller_emit_hit_animation(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_HITANIMATION)
    }

    /// `void BtlController_EmitCantSwitch(u8 bufferId)` (battle_controllers.c:1384)
    pub fn btl_controller_emit_cant_switch(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_CANTSWITCH)
    }

    /// `void BtlController_EmitPlaySE(u8 bufferId, u16 songId)` (battle_controllers.c:1393)
    pub fn btl_controller_emit_play_se(&mut self, buffer_id: u8, song_id: u16) {
        let song_id = song_id as u32;
        self.tb(0, CONTROLLER_PLAYSE);
        self.tb(1, song_id);
        self.tb(2, (song_id & 0xFF00) >> 8);
        self.tb(3, 0);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitPlayFanfareOrBGM(u8 bufferId, u16 songId, bool8 playBGM)` (battle_controllers.c:1402)
    ///
    /// FireRed's `BtlController_EmitPlayFanfare(bufferId, songId)` writes 0 for `playBGM`.
    pub fn btl_controller_emit_play_fanfare_or_bgm(&mut self, buffer_id: u8, song_id: u16, play_bgm: bool) {
        let song_id = song_id as u32;
        // CONTROLLER_PLAYFANFAREORBGM (Emerald) and CONTROLLER_PLAYFANFARE (FireRed) are both 44.
        self.tb(0, emerald::CONTROLLER_PLAYFANFAREORBGM);
        self.tb(1, song_id);
        self.tb(2, (song_id & 0xFF00) >> 8);
        let third = if self.emerald() { play_bgm as u32 } else { 0 };
        self.tb(3, third);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitFaintingCry(u8 bufferId)` (battle_controllers.c:1411)
    pub fn btl_controller_emit_fainting_cry(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_FAINTINGCRY)
    }

    /// `void BtlController_EmitIntroSlide(u8 bufferId, u8 terrainId)` (battle_controllers.c:1420)
    pub fn btl_controller_emit_intro_slide(&mut self, buffer_id: u8, terrain_id: u8) {
        self.tb(0, CONTROLLER_INTROSLIDE);
        self.tb(1, terrain_id as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `void BtlController_EmitIntroTrainerBallThrow(u8 bufferId)` (battle_controllers.c:1427)
    pub fn btl_controller_emit_intro_trainer_ball_throw(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_INTROTRAINERBALLTHROW)
    }

    /// `void BtlController_EmitDrawPartyStatusSummary(u8 bufferId, struct HpAndStatus* hpAndStatus, u8 flags)` (battle_controllers.c:1436)
    pub fn btl_controller_emit_draw_party_status_summary(&mut self, buffer_id: u8, hp_and_status: u32 /* struct HpAndStatus* hpAndStatus (an address) */, flags: u8) {
        let flags = flags as u32;
        self.tb(0, CONTROLLER_DRAWPARTYSTATUSSUMMARY);
        self.tb(1, flags & !PARTY_SUMM_SKIP_DRAW_DELAY); // If true, skip player side
        self.tb(2, (flags & PARTY_SUMM_SKIP_DRAW_DELAY) >> 7); // If true, skip delay after drawing. True during intro
        self.tb(3, CONTROLLER_DRAWPARTYSTATUSSUMMARY);
        for i in 0..HP_AND_STATUS_SIZE * PARTY_SIZE {
            let v = self.r8(hp_and_status + i);
            self.tb(4 + i, v as u32);
        }
        self.tb_send(buffer_id, HP_AND_STATUS_SIZE * PARTY_SIZE + 4);
    }

    /// `void BtlController_EmitHidePartyStatusSummary(u8 bufferId)` (battle_controllers.c:1449)
    pub fn btl_controller_emit_hide_party_status_summary(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_HIDEPARTYSTATUSSUMMARY)
    }

    /// `void BtlController_EmitEndBounceEffect(u8 bufferId)` (battle_controllers.c:1458)
    pub fn btl_controller_emit_end_bounce_effect(&mut self, buffer_id: u8) {
        self.emit_cmd4(buffer_id, CONTROLLER_ENDBOUNCE)
    }

    /// `void BtlController_EmitSpriteInvisibility(u8 bufferId, bool8 isInvisible)` (battle_controllers.c:1467)
    pub fn btl_controller_emit_sprite_invisibility(&mut self, buffer_id: u8, is_invisible: bool) {
        self.tb(0, CONTROLLER_SPRITEINVISIBILITY);
        self.tb(1, is_invisible as u32);
        self.tb(2, CONTROLLER_SPRITEINVISIBILITY);
        self.tb(3, CONTROLLER_SPRITEINVISIBILITY);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitBattleAnimation(u8 bufferId, u8 animationId, u16 argument)` (battle_controllers.c:1476)
    pub fn btl_controller_emit_battle_animation(&mut self, buffer_id: u8, animation_id: u8, argument: u16) {
        let argument = argument as u32;
        self.tb(0, CONTROLLER_BATTLEANIMATION);
        self.tb(1, animation_id as u32);
        self.tb(2, argument);
        self.tb(3, (argument & 0xFF00) >> 8);
        self.tb_send(buffer_id, 4);
    }

    /// `void BtlController_EmitLinkStandbyMsg(u8 bufferId, u8 mode, bool32 record)` (battle_controllers.c:1486)
    ///
    /// FireRed's has no `record` and sends two bytes.
    pub fn btl_controller_emit_link_standby_msg(&mut self, buffer_id: u8, mode: u8, record: bool) {
        let record_ = record;
        self.tb(0, CONTROLLER_LINKSTANDBYMSG);
        self.tb(1, mode as u32);
        if !self.emerald() {
            return self.tb_send(buffer_id, 2);
        }
        if record_ {
            let t = self.tbuf();
            let n = self.recorded_battle_buffer_new_battler_data(t + 4);
            self.tb(2, n as u32);
            self.tb(3, n as u32);
        } else {
            self.tb(2, 0);
            self.tb(3, 0);
        }
        let n = self.tb_get(2) as u32;
        self.tb_send(buffer_id, n + 4);
    }

    /// `void BtlController_EmitResetActionMoveSelection(u8 bufferId, u8 caseId)` (battle_controllers.c:1500)
    pub fn btl_controller_emit_reset_action_move_selection(&mut self, buffer_id: u8, case_id: u8) {
        self.tb(0, CONTROLLER_RESETACTIONMOVESELECTION);
        self.tb(1, case_id as u32);
        self.tb_send(buffer_id, 2);
    }

    /// `void BtlController_EmitEndLinkBattle(u8 bufferId, u8 battleOutcome)` (battle_controllers.c:1507)
    ///
    /// Only link battles send it (Emerald's also reads the save block's frontier record flag and
    /// the recorded battle): not ported. FireRed's (battle_controllers.c:1210) is the two bytes
    /// [CONTROLLER_ENDLINKBATTLE, battleOutcome].
    pub fn btl_controller_emit_end_link_battle(&mut self, buffer_id: u8, battle_outcome: u8) {
        if self.firered() {
            self.tb(0, CONTROLLER_ENDLINKBATTLE);
            self.tb(1, battle_outcome as u32);
            return self.tb_send(buffer_id, 2);
        }
        let _ = (buffer_id, battle_outcome);
        self.unsupported("BtlController_EmitEndLinkBattle (link battles) is not ported")
    }
}

/// `TEXT_BUFF_ARRAY_COUNT`: max(16, MOVE_NAME_LENGTH + 2, POKEMON_NAME_LENGTH + 1) = 16.
const TEXT_BUFF_ARRAY_COUNT: u32 = 16;
/// `sizeof(struct BattleMsgData)` (both games): 3 u16, 6 u8, 4 abilities, 3 text buffers.
const BATTLE_MSG_DATA_SIZE: u32 = 16 + 3 * TEXT_BUFF_ARRAY_COUNT;
/// `sizeof(struct HpAndStatus)` (`u16 hp; u32 status;`).
const HP_AND_STATUS_SIZE: u32 = 8;
