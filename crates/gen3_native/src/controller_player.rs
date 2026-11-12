//! `battle_controller_player.c`: the player's controller. Each command handler runs to its
//! completion at once (see `ctrl.rs`): the player's choices come from the strategy
//! (`Battle::choose_move`), the bag and the party menu hand the battle over, and the display
//! continuations (sprite and text waits, the tasks) are folded into the handler that starts them.
//! The functions that only run as such continuations (`CompleteOn*`, `Intro_*`, `SwitchIn_*`,
//! the exp tasks) are not called by the native controllers and stay unsupported.
//!
//! The stp build's `Stp_UpdateCallback1()` calls (tracking for external tools, in the link and
//! battle-end callbacks) are left out.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `void BattleControllerDummy(void)` (battle_controller_player.c:189)
    pub fn battle_controller_dummy(&mut self) {
    }

    /// `void SetControllerToPlayer(void)` (battle_controller_player.c:193)
    pub fn set_controller_to_player(&mut self) {
        let ab = self.ab();
        let f = self.sym_addr_in("PlayerBufferRunCommand", "battle_controller_player.o");
        self.set(self.battler_controller_funcs(ab), f);
        self.set(self.doing_battle_anim(), 0);
        // FireRed has no gPlayerDpadHoldFrames.
        if !self.firered() {
            self.set(self.player_dpad_hold_frames(), 0);
        }
    }

    /// `static void PlayerBufferExecCompleted(void)` (battle_controller_player.c:200)
    pub fn player_buffer_exec_completed(&mut self) {
        let ab = self.ab();
        let f = self.sym_addr_in("PlayerBufferRunCommand", "battle_controller_player.o");
        self.set(self.battler_controller_funcs(ab), f);
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
            self.unsupported("PlayerBufferExecCompleted in a link battle");
        } else {
            let bit = self.bit_table(ab as u32);
            self.update(self.battle_controller_exec_flags(), |f| f & !bit);
        }
    }

    /// `static void PlayerBufferRunCommand(void)` (battle_controller_player.c:216)
    pub fn player_buffer_run_command(&mut self) {
        let ab = self.ab();
        if self.get(self.battle_controller_exec_flags()) & self.bit_table(ab as u32) != 0 {
            let cmd = self.buf_a(0) as u32;
            if cmd < CONTROLLER_CMDS_COUNT {
                match cmd {
                    CONTROLLER_GETMONDATA => self.player_handle_get_mon_data(),
                    CONTROLLER_GETRAWMONDATA => self.player_handle_get_raw_mon_data(),
                    CONTROLLER_SETMONDATA => self.player_handle_set_mon_data(),
                    CONTROLLER_SETRAWMONDATA => self.player_handle_set_raw_mon_data(),
                    CONTROLLER_LOADMONSPRITE => self.player_handle_load_mon_sprite(),
                    CONTROLLER_SWITCHINANIM => self.player_handle_switch_in_anim(),
                    CONTROLLER_RETURNMONTOBALL => self.player_handle_return_mon_to_ball(),
                    CONTROLLER_DRAWTRAINERPIC => self.player_handle_draw_trainer_pic(),
                    CONTROLLER_TRAINERSLIDE => self.player_handle_trainer_slide(),
                    CONTROLLER_TRAINERSLIDEBACK => self.player_handle_trainer_slide_back(),
                    CONTROLLER_FAINTANIMATION => self.player_handle_faint_animation(),
                    CONTROLLER_PALETTEFADE => self.player_handle_palette_fade(),
                    CONTROLLER_SUCCESSBALLTHROWANIM => self.player_handle_success_ball_throw_anim(),
                    CONTROLLER_BALLTHROWANIM => self.player_handle_ball_throw_anim(),
                    CONTROLLER_PAUSE => self.player_handle_pause(),
                    CONTROLLER_MOVEANIMATION => self.player_handle_move_animation(),
                    CONTROLLER_PRINTSTRING => self.player_handle_print_string(),
                    CONTROLLER_PRINTSTRINGPLAYERONLY => self.player_handle_print_selection_string(),
                    CONTROLLER_CHOOSEACTION => self.player_handle_choose_action(),
                    // CONTROLLER_YESNOBOX (Emerald) / CONTROLLER_UNKNOWNYESNOBOX (FireRed)
                    emerald::CONTROLLER_YESNOBOX if self.firered() => self.player_handle_unknown_yes_no_box(),
                    emerald::CONTROLLER_YESNOBOX => self.player_handle_yes_no_box(),
                    CONTROLLER_CHOOSEMOVE => self.player_handle_choose_move(),
                    CONTROLLER_OPENBAG => self.player_handle_choose_item(),
                    CONTROLLER_CHOOSEPOKEMON => self.player_handle_choose_pokemon(),
                    CONTROLLER_23 => self.player_handle_cmd23(),
                    CONTROLLER_HEALTHBARUPDATE => self.player_handle_health_bar_update(),
                    CONTROLLER_EXPUPDATE => self.player_handle_exp_update(),
                    CONTROLLER_STATUSICONUPDATE => self.player_handle_status_icon_update(),
                    CONTROLLER_STATUSANIMATION => self.player_handle_status_animation(),
                    CONTROLLER_STATUSXOR => self.player_handle_status_xor(),
                    CONTROLLER_DATATRANSFER => self.player_handle_data_transfer(),
                    CONTROLLER_DMA3TRANSFER => self.player_handle_dma3_transfer(),
                    CONTROLLER_PLAYBGM => self.player_handle_play_bgm(),
                    CONTROLLER_32 => self.player_handle_cmd32(),
                    CONTROLLER_TWORETURNVALUES => self.player_handle_two_return_values(),
                    CONTROLLER_CHOSENMONRETURNVALUE => self.player_handle_chosen_mon_return_value(),
                    CONTROLLER_ONERETURNVALUE => self.player_handle_one_return_value(),
                    CONTROLLER_ONERETURNVALUE_DUPLICATE => self.player_handle_one_return_value_duplicate(),
                    CONTROLLER_CLEARUNKVAR => self.player_handle_clear_unk_var(),
                    CONTROLLER_SETUNKVAR => self.player_handle_set_unk_var(),
                    CONTROLLER_CLEARUNKFLAG => self.player_handle_clear_unk_flag(),
                    CONTROLLER_TOGGLEUNKFLAG => self.player_handle_toggle_unk_flag(),
                    CONTROLLER_HITANIMATION => self.player_handle_hit_animation(),
                    CONTROLLER_CANTSWITCH => self.player_handle_cant_switch(),
                    CONTROLLER_PLAYSE => self.player_handle_play_se(),
                    // CONTROLLER_PLAYFANFAREORBGM (Emerald) / CONTROLLER_PLAYFANFARE (FireRed: the
                    // fanfare only, also sound)
                    emerald::CONTROLLER_PLAYFANFAREORBGM => self.player_handle_play_fanfare_or_bgm(),
                    CONTROLLER_FAINTINGCRY => self.player_handle_fainting_cry(),
                    CONTROLLER_INTROSLIDE => self.player_handle_intro_slide(),
                    CONTROLLER_INTROTRAINERBALLTHROW => self.player_handle_intro_trainer_ball_throw(),
                    CONTROLLER_DRAWPARTYSTATUSSUMMARY => self.player_handle_draw_party_status_summary(),
                    CONTROLLER_HIDEPARTYSTATUSSUMMARY => self.player_handle_hide_party_status_summary(),
                    CONTROLLER_ENDBOUNCE => self.player_handle_end_bounce_effect(),
                    CONTROLLER_SPRITEINVISIBILITY => self.player_handle_sprite_invisibility(),
                    CONTROLLER_BATTLEANIMATION => self.player_handle_battle_animation(),
                    CONTROLLER_LINKSTANDBYMSG => self.player_handle_link_standby_msg(),
                    CONTROLLER_RESETACTIONMOVESELECTION => self.player_handle_reset_action_move_selection(),
                    // FireRed's PlayerHandleCmd55 (link battles): not ported either.
                    CONTROLLER_ENDLINKBATTLE => self.player_handle_end_link_battle(),
                    _ => self.player_cmd_end(), // CONTROLLER_TERMINATOR_NOP
                }
            } else {
                self.player_buffer_exec_completed();
            }
        }
    }

    /// `static void CompleteOnBankSpritePosX_0(void)` (battle_controller_player.c:227)
    #[allow(unused_variables)]
    pub fn complete_on_bank_sprite_pos_x_0(&mut self) {
        self.unsupported("CompleteOnBankSpritePosX_0 is not ported")
    }

    /// `static void HandleInputChooseAction(void)` (battle_controller_player.c:233)
    pub fn handle_input_choose_action(&mut self) {
        // Native: the frame on which the player, the cursor moved to FIGHT, presses A (the
        // strategy's choice is taken in PlayerHandleChooseAction).
        let ab = self.ab();
        let _item_id = self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8;
        // display: DoBounceEffect
        // No D-pad held on the frame A is pressed (Emerald's counter; FireRed has none).
        if !self.firered() {
            self.set(self.player_dpad_hold_frames(), 0);
        }
        // The D-pad moves the cursor to FIGHT (top left) first (display: the cursor's tiles).
        self.set(self.action_selection_cursor(ab), 0);
        // display: PlaySE(SE_SELECT)
        match self.get(self.action_selection_cursor(ab)) {
            0 => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_USE_MOVE as u8, 0),
            1 => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_USE_ITEM as u8, 0),
            2 => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0),
            3 => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_RUN as u8, 0),
            _ => {}
        }
        self.player_buffer_exec_completed();
    }

    /// `static void UNUSED UnusedEndBounceEffect(void)` (battle_controller_player.c:332)
    #[allow(unused_variables)]
    pub fn unused_end_bounce_effect(&mut self) {
        self.unsupported("UnusedEndBounceEffect is not ported")
    }

    /// `static void HandleInputChooseTarget(void)` (battle_controller_player.c:339)
    #[allow(unused_variables)]
    pub fn handle_input_choose_target(&mut self) {
        self.unsupported("HandleInputChooseTarget is not ported")
    }

    /// `static void HandleInputChooseMove(void)` (battle_controller_player.c:471)
    pub fn handle_input_choose_move(&mut self) {
        // Native: the frame on which the player presses A on the move at gMoveSelectionCursor
        // (set from the strategy's choice in PlayerHandleChooseMove).
        let ab = self.ab();
        let mut can_select_target = false;
        let move_info = ChooseMoveStruct::at(self.battle_buffer_a(ab, 4).addr, self.l);
        // FireRed: PreviewDeterminativeMoveTargets (display: a palette fade in double battles).
        // No D-pad held on the frame A is pressed (Emerald's counter; FireRed has none).
        if !self.firered() {
            self.set(self.player_dpad_hold_frames(), 0);
        }
        // JOY_NEW(A_BUTTON):
        let move_target: u8;
        // display: PlaySE(SE_SELECT)
        let cursor = self.get(self.move_selection_cursor(ab)) as usize;
        let mv = self.get(move_info.moves(cursor));
        if mv as u32 == MOVE_CURSE {
            if self.get(move_info.mon_type1()) as u32 != TYPE_GHOST && self.get(move_info.mon_type2()) as u32 != TYPE_GHOST {
                move_target = MOVE_TARGET_USER as u8;
            } else {
                move_target = MOVE_TARGET_SELECTED as u8;
            }
        } else {
            move_target = self.get(self.battle_moves(mv as usize).target());
        }
        let mt = move_target as u32;
        if mt & MOVE_TARGET_USER != 0 {
            self.set(self.multi_use_player_cursor(), ab as u8);
        } else {
            // GetBattlerAtPosition(BATTLE_OPPOSITE(GET_BATTLER_SIDE(gActiveBattler)))
            let side = self.get_battler_position(ab as u8) as u32 & BIT_SIDE;
            let b = self.get_battler_at_position((side ^ BIT_SIDE) as u8);
            self.set(self.multi_use_player_cursor(), b);
        }
        if self.buf_a(1) == 0 {
            // not a double battle
            if mt & MOVE_TARGET_USER_OR_SELECTED != 0 && self.buf_a(2) == 0 {
                can_select_target = true;
            }
        } else {
            // double battle
            if mt & (MOVE_TARGET_RANDOM | MOVE_TARGET_BOTH | MOVE_TARGET_DEPENDS | MOVE_TARGET_FOES_AND_ALLY | MOVE_TARGET_OPPONENTS_FIELD | MOVE_TARGET_USER) == 0 {
                can_select_target = true; // either selected or user
            }
            if self.get(move_info.current_pp(cursor)) == 0 {
                can_select_target = false;
            } else if mt & (MOVE_TARGET_USER | MOVE_TARGET_USER_OR_SELECTED) == 0 && self.count_alive_mons_in_battle(BATTLE_ALIVE_EXCEPT_ACTIVE as u8) <= 1 {
                let t = self.get_default_move_target(ab as u8);
                self.set(self.multi_use_player_cursor(), t);
                can_select_target = false;
            }
        }
        // FireRed: ResetPaletteFadeControl, BeginNormalPaletteFade (display).
        if !can_select_target {
            let c = self.get(self.move_selection_cursor(ab)) as u16;
            let m = self.get(self.multi_use_player_cursor()) as u16;
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, c | (m << 8));
            self.player_buffer_exec_completed();
        } else {
            // gBattlerControllerFuncs = HandleInputChooseTarget: the player picks a target.
            self.unsupported("the player's target choice (HandleInputChooseTarget)");
        }
    }

    /// `static u32 UNUSED HandleMoveInputUnused(void)` (battle_controller_player.c:617)
    #[allow(unused_variables)]
    pub fn handle_move_input_unused(&mut self) -> u32 {
        self.unsupported("HandleMoveInputUnused is not ported")
    }

    /// `static void HandleMoveSwitching(void)` (battle_controller_player.c:667)
    #[allow(unused_variables)]
    pub fn handle_move_switching(&mut self) {
        self.unsupported("HandleMoveSwitching is not ported")
    }

    /// `static void SetLinkBattleEndCallbacks(void)` (battle_controller_player.c:851)
    #[allow(unused_variables)]
    pub fn set_link_battle_end_callbacks(&mut self) {
        self.unsupported("SetLinkBattleEndCallbacks is not ported")
    }

    /// `void SetBattleEndCallbacks(void)` (battle_controller_player.c:884)
    #[allow(unused_variables)]
    pub fn set_battle_end_callbacks(&mut self) {
        self.unsupported("SetBattleEndCallbacks is not ported")
    }

    /// `static void CompleteOnBattlerSpriteCallbackDummy(void)` (battle_controller_player.c:911)
    #[allow(unused_variables)]
    pub fn player_complete_on_battler_sprite_callback_dummy(&mut self) {
        self.unsupported("CompleteOnBattlerSpriteCallbackDummy is not ported")
    }

    /// `static void CompleteOnBankSpriteCallbackDummy2(void)` (battle_controller_player.c:917)
    #[allow(unused_variables)]
    pub fn player_complete_on_bank_sprite_callback_dummy2(&mut self) {
        self.unsupported("CompleteOnBankSpriteCallbackDummy2 is not ported")
    }

    /// `static void FreeTrainerSpriteAfterSlide(void)` (battle_controller_player.c:923)
    #[allow(unused_variables)]
    pub fn player_free_trainer_sprite_after_slide(&mut self) {
        self.unsupported("FreeTrainerSpriteAfterSlide is not ported")
    }

    /// `static void Intro_DelayAndEnd(void)` (battle_controller_player.c:934)
    #[allow(unused_variables)]
    pub fn player_intro_delay_and_end(&mut self) {
        self.unsupported("Intro_DelayAndEnd is not ported")
    }

    /// `static void Intro_WaitForShinyAnimAndHealthbox(void)` (battle_controller_player.c:943)
    #[allow(unused_variables)]
    pub fn player_intro_wait_for_shiny_anim_and_healthbox(&mut self) {
        self.unsupported("Intro_WaitForShinyAnimAndHealthbox is not ported")
    }

    /// `static void Intro_TryShinyAnimShowHealthbox(void)` (battle_controller_player.c:982)
    #[allow(unused_variables)]
    pub fn player_intro_try_shiny_anim_show_healthbox(&mut self) {
        self.unsupported("Intro_TryShinyAnimShowHealthbox is not ported")
    }

    /// `static void SwitchIn_CleanShinyAnimShowSubstitute(void)` (battle_controller_player.c:1068)
    #[allow(unused_variables)]
    pub fn switch_in_clean_shiny_anim_show_substitute(&mut self) {
        self.unsupported("SwitchIn_CleanShinyAnimShowSubstitute is not ported")
    }

    /// `static void SwitchIn_HandleSoundAndEnd(void)` (battle_controller_player.c:1090)
    #[allow(unused_variables)]
    pub fn player_switch_in_handle_sound_and_end(&mut self) {
        self.unsupported("SwitchIn_HandleSoundAndEnd is not ported")
    }

    /// `static void SwitchIn_TryShinyAnimShowHealthbox(void)` (battle_controller_player.c:1101)
    #[allow(unused_variables)]
    pub fn switch_in_try_shiny_anim_show_healthbox(&mut self) {
        self.unsupported("SwitchIn_TryShinyAnimShowHealthbox is not ported")
    }

    /// `void Task_PlayerController_RestoreBgmAfterCry(u8 taskId)` (battle_controller_player.c:1120)
    #[allow(unused_variables)]
    pub fn task_player_controller_restore_bgm_after_cry(&mut self, task_id: u8) {
        self.unsupported("Task_PlayerController_RestoreBgmAfterCry is not ported")
    }

    /// `static void CompleteOnHealthbarDone(void)` (battle_controller_player.c:1129)
    #[allow(unused_variables)]
    pub fn player_complete_on_healthbar_done(&mut self) {
        self.unsupported("CompleteOnHealthbarDone is not ported")
    }

    /// `static void CompleteOnInactiveTextPrinter(void)` (battle_controller_player.c:1146)
    #[allow(unused_variables)]
    pub fn player_complete_on_inactive_text_printer(&mut self) {
        self.unsupported("CompleteOnInactiveTextPrinter is not ported")
    }

    /// `static void Task_GiveExpToMon(u8 taskId)` (battle_controller_player.c:1157)
    #[allow(unused_variables)]
    pub fn task_give_exp_to_mon(&mut self, task_id: u8) {
        self.unsupported("Task_GiveExpToMon is not ported")
    }

    /// `static void Task_PrepareToGiveExpWithExpBar(u8 taskId)` (battle_controller_player.c:1203)
    #[allow(unused_variables)]
    pub fn task_prepare_to_give_exp_with_exp_bar(&mut self, task_id: u8) {
        self.unsupported("Task_PrepareToGiveExpWithExpBar is not ported")
    }

    /// `static void Task_GiveExpWithExpBar(u8 taskId)` (battle_controller_player.c:1222)
    #[allow(unused_variables)]
    pub fn task_give_exp_with_exp_bar(&mut self, task_id: u8) {
        self.unsupported("Task_GiveExpWithExpBar is not ported")
    }

    /// `static void Task_LaunchLvlUpAnim(u8 taskId)` (battle_controller_player.c:1274)
    #[allow(unused_variables)]
    pub fn task_launch_lvl_up_anim(&mut self, task_id: u8) {
        self.unsupported("Task_LaunchLvlUpAnim is not ported")
    }

    /// `static void Task_UpdateLvlInHealthbox(u8 taskId)` (battle_controller_player.c:1286)
    #[allow(unused_variables)]
    pub fn task_update_lvl_in_healthbox(&mut self, task_id: u8) {
        self.unsupported("Task_UpdateLvlInHealthbox is not ported")
    }

    /// `static void DestroyExpTaskAndCompleteOnInactiveTextPrinter(u8 taskId)` (battle_controller_player.c:1305)
    #[allow(unused_variables)]
    pub fn destroy_exp_task_and_complete_on_inactive_text_printer(&mut self, task_id: u8) {
        self.unsupported("DestroyExpTaskAndCompleteOnInactiveTextPrinter is not ported")
    }

    /// `static void FreeMonSpriteAfterFaintAnim(void)` (battle_controller_player.c:1317)
    #[allow(unused_variables)]
    pub fn free_mon_sprite_after_faint_anim(&mut self) {
        self.unsupported("FreeMonSpriteAfterFaintAnim is not ported")
    }

    /// `static void FreeMonSpriteAfterSwitchOutAnim(void)` (battle_controller_player.c:1331)
    #[allow(unused_variables)]
    pub fn player_free_mon_sprite_after_switch_out_anim(&mut self) {
        self.unsupported("FreeMonSpriteAfterSwitchOutAnim is not ported")
    }

    /// `static void CompleteOnInactiveTextPrinter2(void)` (battle_controller_player.c:1342)
    #[allow(unused_variables)]
    pub fn complete_on_inactive_text_printer2(&mut self) {
        self.unsupported("CompleteOnInactiveTextPrinter2 is not ported")
    }

    /// `static void OpenPartyMenuToChooseMon(void)` (battle_controller_player.c:1348)
    #[allow(unused_variables)]
    pub fn open_party_menu_to_choose_mon(&mut self) {
        self.unsupported("OpenPartyMenuToChooseMon is not ported")
    }

    /// `static void WaitForMonSelection(void)` (battle_controller_player.c:1362)
    #[allow(unused_variables)]
    pub fn wait_for_mon_selection(&mut self) {
        self.unsupported("WaitForMonSelection is not ported")
    }

    /// `static void OpenBagAndChooseItem(void)` (battle_controller_player.c:1378)
    #[allow(unused_variables)]
    pub fn open_bag_and_choose_item(&mut self) {
        self.unsupported("OpenBagAndChooseItem is not ported")
    }

    /// `static void CompleteWhenChoseItem(void)` (battle_controller_player.c:1389)
    #[allow(unused_variables)]
    pub fn complete_when_chose_item(&mut self) {
        self.unsupported("CompleteWhenChoseItem is not ported")
    }

    /// `static void CompleteOnSpecialAnimDone(void)` (battle_controller_player.c:1398)
    #[allow(unused_variables)]
    pub fn complete_on_special_anim_done(&mut self) {
        self.unsupported("CompleteOnSpecialAnimDone is not ported")
    }

    /// `static void DoHitAnimBlinkSpriteEffect(void)` (battle_controller_player.c:1404)
    #[allow(unused_variables)]
    pub fn player_do_hit_anim_blink_sprite_effect(&mut self) {
        self.unsupported("DoHitAnimBlinkSpriteEffect is not ported")
    }

    /// `static void PlayerHandleYesNoInput(void)` (battle_controller_player.c:1423)
    #[allow(unused_variables)]
    pub fn player_handle_yes_no_input(&mut self) {
        self.unsupported("PlayerHandleYesNoInput is not ported")
    }

    /// `static void MoveSelectionDisplayMoveNames(void)` (battle_controller_player.c:1459)
    pub fn move_selection_display_move_names(&mut self) {
        let ab = self.ab();
        let move_info = ChooseMoveStruct::at(self.battle_buffer_a(ab, 4).addr, self.l);
        self.set(self.number_of_moves_to_choose(), 0);
        for i in 0..MAX_MON_MOVES as usize {
            // display: MoveSelectionDestroyCursorAt, the move's name in gDisplayedStringBattle and its window
            if self.get(move_info.moves(i)) as u32 != MOVE_NONE {
                self.update(self.number_of_moves_to_choose(), |n| n.wrapping_add(1));
            }
        }
    }

    /// `static void MoveSelectionDisplayPpString(void)` (battle_controller_player.c:1476)
    pub fn move_selection_display_pp_string(&mut self) {
        // display
    }

    /// `static void MoveSelectionDisplayPpNumber(void)` (battle_controller_player.c:1482)
    pub fn move_selection_display_pp_number(&mut self) {
        // display (the PP text in gDisplayedStringBattle)
    }

    /// `static void MoveSelectionDisplayMoveType(void)` (battle_controller_player.c:1499)
    pub fn move_selection_display_move_type(&mut self) {
        // display (the type text in gDisplayedStringBattle)
    }

    /// `static void MoveSelectionCreateCursorAt(u8 cursorPosition, u8 baseTileNum)` (battle_controller_player.c:1513)
    pub fn move_selection_create_cursor_at(&mut self, cursor_position: u8, base_tile_num: u8) {
        let _ = (cursor_position, base_tile_num); // display
    }

    /// `static void MoveSelectionDestroyCursorAt(u8 cursorPosition)` (battle_controller_player.c:1523)
    pub fn move_selection_destroy_cursor_at(&mut self, cursor_position: u8) {
        let _ = cursor_position; // display
    }

    /// `void ActionSelectionCreateCursorAt(u8 cursorPosition, u8 baseTileNum)` (battle_controller_player.c:1533)
    pub fn action_selection_create_cursor_at(&mut self, cursor_position: u8, base_tile_num: u8) {
        let _ = (cursor_position, base_tile_num); // display
    }

    /// `void ActionSelectionDestroyCursorAt(u8 cursorPosition)` (battle_controller_player.c:1543)
    pub fn action_selection_destroy_cursor_at(&mut self, cursor_position: u8) {
        let _ = cursor_position; // display
    }

    /// `void CB2_SetUpReshowBattleScreenAfterMenu(void)` (battle_controller_player.c:1553)
    #[allow(unused_variables)]
    pub fn cb2_set_up_reshow_battle_screen_after_menu(&mut self) {
        self.unsupported("CB2_SetUpReshowBattleScreenAfterMenu is not ported")
    }

    /// `void CB2_SetUpReshowBattleScreenAfterMenu2(void)` (battle_controller_player.c:1558)
    #[allow(unused_variables)]
    pub fn cb2_set_up_reshow_battle_screen_after_menu2(&mut self) {
        self.unsupported("CB2_SetUpReshowBattleScreenAfterMenu2 is not ported")
    }

    /// `static void CompleteOnFinishedStatusAnimation(void)` (battle_controller_player.c:1563)
    #[allow(unused_variables)]
    pub fn player_complete_on_finished_status_animation(&mut self) {
        self.unsupported("CompleteOnFinishedStatusAnimation is not ported")
    }

    /// `static void CompleteOnFinishedBattleAnimation(void)` (battle_controller_player.c:1569)
    #[allow(unused_variables)]
    pub fn player_complete_on_finished_battle_animation(&mut self) {
        self.unsupported("CompleteOnFinishedBattleAnimation is not ported")
    }

    /// `static void PrintLinkStandbyMsg(void)` (battle_controller_player.c:1575)
    #[allow(unused_variables)]
    pub fn print_link_standby_msg(&mut self) {
        self.unsupported("PrintLinkStandbyMsg is not ported")
    }

    /// `static void PlayerHandleGetMonData(void)` (battle_controller_player.c:1585)
    pub fn player_handle_get_mon_data(&mut self) {
        self.ctrl_handle_get_mon_data(crate::ctrl::Party::Player);
        self.player_buffer_exec_completed();
    }

    /// `static u32 CopyPlayerMonData(u8 monId, u8 *dst)` (battle_controller_player.c:1610)
    pub fn copy_player_mon_data(&mut self, mon_id: u8, dst: u32 /* u8 *dst (an address) */) -> u32 {
        self.ctrl_copy_mon_data(crate::ctrl::Party::Player, mon_id, dst)
    }

    /// `void PlayerHandleGetRawMonData(void)` (battle_controller_player.c:1916)
    pub fn player_handle_get_raw_mon_data(&mut self) {
        self.ctrl_handle_get_raw_mon_data(crate::ctrl::Party::Player);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleSetMonData(void)` (battle_controller_player.c:1930)
    pub fn player_handle_set_mon_data(&mut self) {
        self.ctrl_handle_set_mon_data(crate::ctrl::Party::Player);
        self.player_buffer_exec_completed();
    }

    /// `static void SetPlayerMonData(u8 monId)` (battle_controller_player.c:1952)
    pub fn set_player_mon_data(&mut self, mon_id: u8) {
        self.ctrl_set_mon_data(crate::ctrl::Party::Player, mon_id);
        // HandleLowHpMusicChange: sound (and gBattleSpritesDataPtr's low-HP flag)
    }

    /// `static void PlayerHandleSetRawMonData(void)` (battle_controller_player.c:2170)
    pub fn player_handle_set_raw_mon_data(&mut self) {
        self.ctrl_handle_set_raw_mon_data(crate::ctrl::Party::Player);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleLoadMonSprite(void)` (battle_controller_player.c:2181)
    pub fn player_handle_load_mon_sprite(&mut self) {
        // display: the mon's sprite; gBattlerControllerFuncs = CompleteOnBankSpritePosX_0, which
        // completes once the sprite is in place.
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleSwitchInAnim(void)` (battle_controller_player.c:2188)
    pub fn player_handle_switch_in_anim(&mut self) {
        let ab = self.ab();
        let dont_clear = self.buf_a(2) != 0;
        self.clear_temporary_species_sprite_data(ab as u8, dont_clear);
        let idx = self.buf_a(1) as u16;
        self.set(self.battler_party_indexes(ab), idx);
        // display: BattleLoadPlayerMonSpriteGfx
        self.set(self.action_selection_cursor(ab), 0);
        self.set(self.move_selection_cursor(ab), 0);
        self.player_start_send_out_anim(ab as u8, dont_clear);
        // gBattlerControllerFuncs = SwitchIn_TryShinyAnimShowHealthbox, then
        // SwitchIn_CleanShinyAnimShowSubstitute and SwitchIn_HandleSoundAndEnd: display (the
        // ball and shiny animations, the health box, the substitute's sprite, the music), then
        // PlayerBufferExecCompleted.
        self.player_buffer_exec_completed();
    }

    /// `static void StartSendOutAnim(u8 battlerId, bool8 dontClearSubstituteBit)` (battle_controller_player.c:2199)
    pub fn player_start_send_out_anim(&mut self, battler_id: u8, dont_clear_substitute_bit: bool) {
        self.clear_temporary_species_sprite_data(battler_id, dont_clear_substitute_bit);
        let idx = self.get(self.battle_buffer_a(battler_id as usize, 1)) as u16;
        self.set(self.battler_party_indexes(battler_id as usize), idx);
        let mon = self.party_mon(crate::ctrl::Party::Player, idx as u32);
        let _species = self.get_mon_data(mon, MON_DATA_SPECIES);
        // display: gBattleControllerData[battlerId] = CreateInvisibleSpriteWithCallback(...) (a
        // sprite id), the mon's sprite and the ball's send-out animation.
    }

    /// `static void PlayerHandleReturnMonToBall(void)` (battle_controller_player.c:2230)
    pub fn player_handle_return_mon_to_ball(&mut self) {
        // display: the switch-out animation (or the sprite removed at once)
        self.player_buffer_exec_completed();
    }

    /// `static void DoSwitchOutAnimation(void)` (battle_controller_player.c:2247)
    #[allow(unused_variables)]
    pub fn player_do_switch_out_animation(&mut self) {
        self.unsupported("DoSwitchOutAnimation is not ported")
    }

    /// `static void PlayerHandleDrawTrainerPic(void)` (battle_controller_player.c:2273)
    pub fn player_handle_draw_trainer_pic(&mut self) {
        // display (the link branch reads gLinkPlayers: link battles do not reach here)
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleTrainerSlide(void)` (battle_controller_player.c:2356)
    pub fn player_handle_trainer_slide(&mut self) {
        // display
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleTrainerSlideBack(void)` (battle_controller_player.c:2396)
    pub fn player_handle_trainer_slide_back(&mut self) {
        // display
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleFaintAnimation(void)` (battle_controller_player.c:2411)
    pub fn player_handle_faint_animation(&mut self) {
        // display: the substitute's sprite, HandleLowHpMusicChange (sound), the faint slide;
        // FreeMonSpriteAfterFaintAnim completes.
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandlePaletteFade(void)` (battle_controller_player.c:2437)
    pub fn player_handle_palette_fade(&mut self) {
        // display: BeginNormalPaletteFade
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleSuccessBallThrowAnim(void)` (battle_controller_player.c:2443)
    pub fn player_handle_success_ball_throw_anim(&mut self) {
        self.unsupported("PlayerHandleSuccessBallThrowAnim (catching)")
    }

    /// `static void PlayerHandleBallThrowAnim(void)` (battle_controller_player.c:2451)
    pub fn player_handle_ball_throw_anim(&mut self) {
        self.unsupported("PlayerHandleBallThrowAnim (a ball throw)")
    }

    /// `static void PlayerHandlePause(void)` (battle_controller_player.c:2461)
    pub fn player_handle_pause(&mut self) {
        let mut timer = self.buf_a(1);
        while timer != 0 {
            timer -= 1;
        }
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleMoveAnimation(void)` (battle_controller_player.c:2471)
    pub fn player_handle_move_animation(&mut self) {
        // IsBattleSEPlaying: a display wait.
        let ab = self.ab();
        let move_ = self.buf_a(1) as u16 | (self.buf_a(2) as u16) << 8;
        // display: gAnimMoveTurn, gAnimMovePower, gAnimMoveDmg, gAnimFriendship, gWeatherMoveAnim,
        // gAnimDisableStructPtr (the animation's inputs)
        let weather_move_anim = self.buf_a(12) as u16 | (self.buf_a(13) as u16) << 8;
        let anim_disable_struct_ptr = self.battle_buffer_a(ab, 16).addr;
        self.ctrl_move_animation_personality();
        // IsMoveWithoutAnimation always returns FALSE:
        // animationState = 0; gBattlerControllerFuncs = PlayerDoMoveAnimation (display: the
        // move's animation), which completes.
        // Emerald's Battle TV (FireRed has none).
        if !self.firered() {
            self.battle_tv_set_data_based_on_move(move_, weather_move_anim, anim_disable_struct_ptr);
        }
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerDoMoveAnimation(void)` (battle_controller_player.c:2497)
    #[allow(unused_variables)]
    pub fn player_do_move_animation(&mut self) {
        self.unsupported("PlayerDoMoveAnimation is not ported")
    }

    /// `static void PlayerHandlePrintString(void)` (battle_controller_player.c:2546)
    pub fn player_handle_print_string(&mut self) {
        let ab = self.ab();
        // display: gBattle_BG0_X = 0; gBattle_BG0_Y = 0;
        let string_id = self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8;
        self.buffer_string_battle(string_id);
        // display: BattlePutTextOnWindow (FireRed: BattleStringShouldBeColored picks the window
        // flag); gBattlerControllerFuncs = CompleteOnInactiveTextPrinter2, which completes once
        // the text is printed.
        // Emerald's Battle TV and Battle Arena (FireRed calls neither).
        if !self.firered() {
            self.battle_tv_set_data_based_on_string(string_id);
            self.battle_arena_deduct_skill_points(ab as u8, string_id);
        }
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandlePrintSelectionString(void)` (battle_controller_player.c:2560)
    pub fn player_handle_print_selection_string(&mut self) {
        let ab = self.ab();
        if self.get_battler_side(ab as u8) as u32 == B_SIDE_PLAYER {
            self.player_handle_print_string();
        } else {
            self.player_buffer_exec_completed();
        }
    }

    /// `static void HandleChooseActionAfterDma3(void)` (battle_controller_player.c:2568)
    #[allow(unused_variables)]
    pub fn handle_choose_action_after_dma3(&mut self) {
        self.unsupported("HandleChooseActionAfterDma3 is not ported")
    }

    /// `static void PlayerHandleChooseAction(void)` (battle_controller_player.c:2578)
    pub fn player_handle_choose_action(&mut self) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            self.unsupported("the player's action in a double battle");
        }
        let ab = self.ab();
        // gBattlerControllerFuncs = HandleChooseActionAfterDma3, then HandleInputChooseAction
        // (where the battle waits for the player).
        let f = self.sym_addr_in("HandleInputChooseAction", "battle_controller_player.o");
        self.set(self.battler_controller_funcs(ab), f);
        // Emerald's Battle TV (FireRed instead clears the message window: display).
        if !self.firered() {
            self.battle_tv_clear_explosion_faint_cause();
        }
        // display: the action menu, its cursor, "What will X do?" (gDisplayedStringBattle)
        match self.choose_move() {
            Some(c) => self.player_choice = Some(c),
            None => {
                self.request_stop();
                return;
            }
        }
        self.handle_input_choose_action();
    }

    /// `static void PlayerHandleYesNoBox(void)` (battle_controller_player.c:2594)
    pub fn player_handle_yes_no_box(&mut self) {
        let ab = self.ab();
        if self.get_battler_side(ab as u8) as u32 == B_SIDE_PLAYER {
            self.unsupported("PlayerHandleYesNoBox (the Frontier's forfeit prompt)");
        } else {
            self.player_buffer_exec_completed();
        }
    }

    /// `static void PlayerHandleUnknownYesNoBox(void)` (FireRed's battle_controller_player.c:2526):
    /// an empty body, which never completes the command (FireRed never sends it).
    pub fn player_handle_unknown_yes_no_box(&mut self) {
    }

    /// `static void HandleChooseMoveAfterDma3(void)` (battle_controller_player.c:2610)
    #[allow(unused_variables)]
    pub fn handle_choose_move_after_dma3(&mut self) {
        self.unsupported("HandleChooseMoveAfterDma3 is not ported")
    }

    /// `static void PlayerChooseMoveInBattlePalace(void)` (battle_controller_player.c:2622)
    #[allow(unused_variables)]
    pub fn player_choose_move_in_battle_palace(&mut self) {
        self.unsupported("PlayerChooseMoveInBattlePalace is not ported")
    }

    /// `static void PlayerHandleChooseMove(void)` (battle_controller_player.c:2632)
    pub fn player_handle_choose_move(&mut self) {
        let ab = self.ab();
        // Emerald's Battle Palace (FireRed has no such branch: its bit 17 is WILD_SCRIPTED).
        if !self.firered() && self.get(self.battle_type_flags()) & emerald::BATTLE_TYPE_PALACE != 0 {
            self.unsupported("the Battle Palace's move choice");
        }
        self.init_move_selections_vars_and_strings();
        // gBattlerControllerFuncs = HandleChooseMoveAfterDma3, then HandleInputChooseMove.
        let Some(choice) = self.player_choice.take() else {
            self.unsupported("the game asks for the player's move again this turn")
        };
        let slot = choice.slot;
        let move_info = ChooseMoveStruct::at(self.battle_buffer_a(ab, 4).addr, self.l);
        if slot as u32 >= MAX_MON_MOVES || slot >= self.get(self.number_of_moves_to_choose()) || self.get(move_info.moves(slot as usize)) as u32 == MOVE_NONE {
            self.unsupported(format!("the strategy chose move slot {slot}, which the move menu cannot reach"));
        }
        // The D-pad moves the cursor to the slot (display: cursor, PP and type texts).
        self.set(self.move_selection_cursor(ab), slot);
        self.handle_input_choose_move();
    }

    /// `void InitMoveSelectionsVarsAndStrings(void)` (battle_controller_player.c:2646)
    pub fn init_move_selections_vars_and_strings(&mut self) {
        self.move_selection_display_move_names();
        self.set(self.multi_use_player_cursor(), 0xFF);
        let ab = self.ab();
        let c = self.get(self.move_selection_cursor(ab));
        self.move_selection_create_cursor_at(c, 0);
        self.move_selection_display_pp_string();
        self.move_selection_display_pp_number();
        self.move_selection_display_move_type();
    }

    /// `static void PlayerHandleChooseItem(void)` (battle_controller_player.c:2656)
    pub fn player_handle_choose_item(&mut self) {
        self.unsupported("the player's bag (PlayerHandleChooseItem)")
    }

    /// `static void PlayerHandleChoosePokemon(void)` (battle_controller_player.c:2668)
    pub fn player_handle_choose_pokemon(&mut self) {
        self.unsupported("the player's party menu (PlayerHandleChoosePokemon)")
    }

    /// `static void PlayerHandleCmd23(void)` (battle_controller_player.c:2693)
    pub fn player_handle_cmd23(&mut self) {
        // display: BattleStopLowHpSound, BeginNormalPaletteFade
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleHealthBarUpdate(void)` (battle_controller_player.c:2700)
    pub fn player_handle_health_bar_update(&mut self) {
        // display: LoadBattleBarGfx(0)
        let hp_val = (self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8) as i16;
        // gPlayerPartyLostHP used by Battle Dome, but never read (Emerald only)
        if !self.firered() && hp_val > 0 {
            let lost = self.var::<u32>("gPlayerPartyLostHP");
            self.update(lost, |v| v.wrapping_add(hp_val as i32 as u32));
        }
        // display: SetBattleBarStruct, UpdateHpTextInHealthbox (GetMonData only reads);
        // gBattlerControllerFuncs = CompleteOnHealthbarDone, which completes once the bar has
        // moved (and calls HandleLowHpMusicChange: sound).
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleExpUpdate(void)` (battle_controller_player.c:2729)
    pub fn player_handle_exp_update(&mut self) {
        let ab = self.ab();
        let mon_id = self.buf_a(1);
        let mon = self.party_mon(crate::ctrl::Party::Player, mon_id as u32);
        if self.get_mon_data(mon, MON_DATA_LEVEL) >= MAX_LEVEL {
            self.player_buffer_exec_completed();
        } else {
            // display: LoadBattleBarGfx(1)
            self.get_mon_data(mon, MON_DATA_SPECIES); // Unused return value.
            let exp_points_to_give = (self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8) as i16;
            // taskId = CreateTask(Task_GiveExpToMon, 10) with tExpTask_monId = monId,
            // tExpTask_gainedExp = expPointsToGive, tExpTask_battler = gActiveBattler;
            // gBattlerControllerFuncs = BattleControllerDummy.
            self.player_give_exp(mon_id, exp_points_to_give, ab as u8);
        }
    }

    /// `static void PlayerHandleStatusIconUpdate(void)` (battle_controller_player.c:2758)
    pub fn player_handle_status_icon_update(&mut self) {
        // IsBattleSEPlaying: a display wait; display: UpdateHealthboxAttribute, statusAnimActive;
        // CompleteOnFinishedStatusAnimation completes.
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleStatusAnimation(void)` (battle_controller_player.c:2771)
    pub fn player_handle_status_animation(&mut self) {
        // display: InitAndLaunchChosenStatusAnimation; CompleteOnFinishedStatusAnimation completes.
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleStatusXor(void)` (battle_controller_player.c:2781)
    pub fn player_handle_status_xor(&mut self) {
        let ab = self.ab();
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let mon = self.party_mon(crate::ctrl::Party::Player, idx);
        let val = (self.get_mon_data(mon, MON_DATA_STATUS) ^ self.buf_a(1) as u32) as u8;
        // SetMonData(MON_DATA_STATUS) reads a u32 at &val: the three bytes after the u8 local are
        // the stack's (0 here). The command is never sent (its emitter is unused).
        let p = self.tmp_u8(val);
        self.set_mon_data(mon, MON_DATA_STATUS as i32, p);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleDataTransfer(void)` (battle_controller_player.c:2789)
    pub fn player_handle_data_transfer(&mut self) {
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleDMA3Transfer(void)` (battle_controller_player.c:2794)
    pub fn player_handle_dma3_transfer(&mut self) {
        let ab = self.ab();
        let dst_arg = self.buf_a(1) as u32 | (self.buf_a(2) as u32) << 8 | (self.buf_a(3) as u32) << 16 | (self.buf_a(4) as u32) << 24;
        let size_arg = self.buf_a(5) as u16 | (self.buf_a(6) as u16) << 8;
        let mut src = self.battle_buffer_a(ab, 7).addr;
        let mut dst = dst_arg;
        let mut size = size_arg as u32;
        loop {
            if size <= 0x1000 {
                // DmaCopy16(3, src, dst, size): size / 2 halfwords
                self.memcpy(dst, src, (size / 2 * 2) as usize);
                break;
            }
            self.memcpy(dst, src, 0x1000);
            src += 0x1000;
            dst += 0x1000;
            size -= 0x1000;
        }
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandlePlayBGM(void)` (battle_controller_player.c:2821)
    pub fn player_handle_play_bgm(&mut self) {
        // sound: PlayBGM
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleCmd32(void)` (battle_controller_player.c:2827)
    pub fn player_handle_cmd32(&mut self) {
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleTwoReturnValues(void)` (battle_controller_player.c:2832)
    pub fn player_handle_two_return_values(&mut self) {
        self.btl_controller_emit_two_return_values(BUFFER_B as u8, 0, 0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleChosenMonReturnValue(void)` (battle_controller_player.c:2838)
    pub fn player_handle_chosen_mon_return_value(&mut self) {
        self.btl_controller_emit_chosen_mon_return_value(BUFFER_B as u8, 0, 0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleOneReturnValue(void)` (battle_controller_player.c:2844)
    pub fn player_handle_one_return_value(&mut self) {
        self.btl_controller_emit_one_return_value(BUFFER_B as u8, 0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleOneReturnValue_Duplicate(void)` (battle_controller_player.c:2850)
    pub fn player_handle_one_return_value_duplicate(&mut self) {
        self.btl_controller_emit_one_return_value_duplicate(BUFFER_B as u8, 0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleClearUnkVar(void)` (battle_controller_player.c:2856)
    pub fn player_handle_clear_unk_var(&mut self) {
        self.set_unused_controller_unk(0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleSetUnkVar(void)` (battle_controller_player.c:2862)
    pub fn player_handle_set_unk_var(&mut self) {
        let v = self.buf_a(1);
        self.set_unused_controller_unk(v);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleClearUnkFlag(void)` (battle_controller_player.c:2868)
    pub fn player_handle_clear_unk_flag(&mut self) {
        self.set_unused_controller_flag(0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleToggleUnkFlag(void)` (battle_controller_player.c:2874)
    pub fn player_handle_toggle_unk_flag(&mut self) {
        let f = self.unused_controller_flag();
        self.set_unused_controller_flag(f ^ 1);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleHitAnimation(void)` (battle_controller_player.c:2880)
    pub fn player_handle_hit_animation(&mut self) {
        // An invisible sprite (gSprites: display state) completes at once; a visible one sets
        // gDoingBattleAnim = TRUE, blinks, and DoHitAnimBlinkSpriteEffect sets it back to FALSE
        // and completes. Only a ball throw leaves it TRUE otherwise, and its command clears it
        // before completing, so either way it is FALSE here.
        self.set(self.doing_battle_anim(), 0);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleCantSwitch(void)` (battle_controller_player.c:2895)
    pub fn player_handle_cant_switch(&mut self) {
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandlePlaySE(void)` (battle_controller_player.c:2900)
    pub fn player_handle_play_se(&mut self) {
        // sound: PlaySE12WithPanning
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandlePlayFanfareOrBGM(void)` (battle_controller_player.c:2913)
    pub fn player_handle_play_fanfare_or_bgm(&mut self) {
        // sound: BattleStopLowHpSound and PlayBGM, or PlayFanfare
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleFaintingCry(void)` (battle_controller_player.c:2928)
    pub fn player_handle_fainting_cry(&mut self) {
        let ab = self.ab();
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let mon = self.party_mon(crate::ctrl::Party::Player, idx);
        let _species = self.get_mon_data(mon, MON_DATA_SPECIES);
        // sound: PlayCry_ByMode
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleIntroSlide(void)` (battle_controller_player.c:2936)
    pub fn player_handle_intro_slide(&mut self) {
        // display: HandleIntroSlide
        self.update(self.intro_slide_flags(), |f| f | 1);
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleIntroTrainerBallThrow(void)` (battle_controller_player.c:2949)
    pub fn player_handle_intro_trainer_ball_throw(&mut self) {
        // display: the trainer's sprite slides out, gBattleSpritesDataPtr's introAnimActive; a task
        // (Task_StartSendOutAnim) sends the mons out 31 frames later:
        let saved_active_battler = self.get(self.active_battler());
        let ab = saved_active_battler; // gActiveBattler = gTasks[taskId].tBattlerId
        if !self.is_double_battle() || self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI != 0 {
            let idx = self.get(self.battler_party_indexes(ab as usize)) as u8;
            self.set(self.battle_buffer_a(ab as usize, 1), idx);
            self.player_start_send_out_anim(ab, false);
        } else {
            let idx = self.get(self.battler_party_indexes(ab as usize)) as u8;
            self.set(self.battle_buffer_a(ab as usize, 1), idx);
            self.player_start_send_out_anim(ab, false);
            let partner = ab ^ BIT_FLANK as u8;
            self.set(self.active_battler(), partner);
            let idx = self.get(self.battler_party_indexes(partner as usize)) as u8;
            self.set(self.battle_buffer_a(partner as usize, 1), idx);
            // display: BattleLoadPlayerMonSpriteGfx
            self.player_start_send_out_anim(partner, false);
            self.set(self.active_battler(), ab);
        }
        // gBattlerControllerFuncs[gActiveBattler] = Intro_TryShinyAnimShowHealthbox, then
        // Intro_WaitForShinyAnimAndHealthbox and Intro_DelayAndEnd: display, then completion.
        self.set(self.active_battler(), saved_active_battler);
        self.player_buffer_exec_completed();
    }

    /// `void SpriteCB_FreePlayerSpriteLoadMonSprite(struct Sprite *sprite)` (battle_controller_player.c:2979)
    #[allow(unused_variables)]
    pub fn sprite_cb_free_player_sprite_load_mon_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_FreePlayerSpriteLoadMonSprite is not ported")
    }

    /// `static void Task_StartSendOutAnim(u8 taskId)` (battle_controller_player.c:2996)
    #[allow(unused_variables)]
    pub fn player_task_start_send_out_anim(&mut self, task_id: u8) {
        self.unsupported("Task_StartSendOutAnim is not ported")
    }

    /// `static void PlayerHandleDrawPartyStatusSummary(void)` (battle_controller_player.c:3031)
    pub fn player_handle_draw_party_status_summary(&mut self) {
        // display: the party balls (gBattlerStatusSummaryTaskId is a task id)
        self.player_buffer_exec_completed();
    }

    /// `static void EndDrawPartyStatusSummary(void)` (battle_controller_player.c:3051)
    #[allow(unused_variables)]
    pub fn player_end_draw_party_status_summary(&mut self) {
        self.unsupported("EndDrawPartyStatusSummary is not ported")
    }

    /// `static void PlayerHandleHidePartyStatusSummary(void)` (battle_controller_player.c:3060)
    pub fn player_handle_hide_party_status_summary(&mut self) {
        // display
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleEndBounceEffect(void)` (battle_controller_player.c:3067)
    pub fn player_handle_end_bounce_effect(&mut self) {
        // display
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleSpriteInvisibility(void)` (battle_controller_player.c:3074)
    pub fn player_handle_sprite_invisibility(&mut self) {
        // display: gSprites' and gBattleSpritesDataPtr's invisibility
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleBattleAnimation(void)` (battle_controller_player.c:3084)
    pub fn player_handle_battle_animation(&mut self) {
        // IsBattleSEPlaying: a display wait.
        let ab = self.ab() as u8;
        let animation_id = self.buf_a(1);
        let argument = self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8;
        // Emerald's Battle TV (FireRed has none).
        let tv = !self.firered();
        if self.try_handle_launch_battle_table_animation(ab, ab, ab, animation_id, argument) {
            self.player_buffer_exec_completed();
            if tv {
                self.battle_tv_set_data_based_on_animation(animation_id);
            }
        } else {
            // gBattlerControllerFuncs = CompleteOnFinishedBattleAnimation: completes when the
            // animation ends.
            if tv {
                self.battle_tv_set_data_based_on_animation(animation_id);
            }
            self.player_buffer_exec_completed();
        }
    }

    /// `static void PlayerHandleLinkStandbyMsg(void)` (battle_controller_player.c:3100)
    pub fn player_handle_link_standby_msg(&mut self) {
        let ab = self.ab();
        // Emerald's recorded battles (FireRed has none).
        if !self.firered() {
            let src = self.battle_buffer_a(ab, 2).addr;
            self.recorded_battle_record_all_battler_data(src);
        }
        // display: PrintLinkStandbyMsg (link battles), EndBounceEffect
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleResetActionMoveSelection(void)` (battle_controller_player.c:3119)
    pub fn player_handle_reset_action_move_selection(&mut self) {
        let ab = self.ab();
        match self.buf_a(1) as u32 {
            RESET_ACTION_MOVE_SELECTION => {
                self.set(self.action_selection_cursor(ab), 0);
                self.set(self.move_selection_cursor(ab), 0);
            }
            RESET_ACTION_SELECTION => self.set(self.action_selection_cursor(ab), 0),
            RESET_MOVE_SELECTION => self.set(self.move_selection_cursor(ab), 0),
            _ => {}
        }
        self.player_buffer_exec_completed();
    }

    /// `static void PlayerHandleEndLinkBattle(void)` (battle_controller_player.c:3137)
    pub fn player_handle_end_link_battle(&mut self) {
        self.unsupported("PlayerHandleEndLinkBattle (link battles)")
    }

    /// `static void PlayerCmdEnd(void)` (battle_controller_player.c:3148)
    pub fn player_cmd_end(&mut self) {
    }

}

impl<'e> Battle<'e> {
    /// The exp task chain `PlayerHandleExpUpdate` starts, run to its end: `Task_GiveExpToMon`
    /// (battle_controller_player.c:1157), or, for the mon on the field in a single battle,
    /// `Task_PrepareToGiveExpWithExpBar` and `Task_GiveExpWithExpBar` once the bar has filled
    /// (1203, 1222); on a level-up `Task_LaunchLvlUpAnim` and `Task_UpdateLvlInHealthbox`
    /// (display), then `DestroyExpTaskAndCompleteOnInactiveTextPrinter` (1305); in every case
    /// `CompleteOnInactiveTextPrinter` completes the command. `gTasks` is not modelled.
    fn player_give_exp(&mut self, mon_id: u8, gained_exp: i16, battler_id: u8) {
        let mut gained_exp = gained_exp;
        let mon_id32 = mon_id as u32; // u32 monId = (u8)(gTasks[taskId].tExpTask_monId)
        let mon = self.party_mon(crate::ctrl::Party::Player, mon_id32);
        if self.is_double_battle() == true || mon_id32 != self.get(self.battler_party_indexes(battler_id as usize)) as u32 {
            // Task_GiveExpToMon: give exp without moving the expbar.
            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let level = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
            let mut curr_exp: u32 = self.get_mon_data(mon, MON_DATA_EXP);
            let growth = self.get(self.species_info(species as usize).growth_rate()) as usize;
            let next_lvl_exp: u32 = self.get(self.experience_tables(growth, level as usize + 1));
            if curr_exp.wrapping_add(gained_exp as i32 as u32) >= next_lvl_exp {
                let p = self.tmp_u32(next_lvl_exp);
                self.set_mon_data(mon, MON_DATA_EXP as i32, p);
                self.calculate_mon_stats(mon);
                gained_exp = (gained_exp as i32 as u32).wrapping_sub(next_lvl_exp.wrapping_sub(curr_exp)) as u16 as i16;
                let saved_active_battler = self.get(self.active_battler());
                self.set(self.active_battler(), battler_id);
                self.btl_controller_emit_two_return_values(BUFFER_B as u8, RET_VALUE_LEVELED_UP as u8, gained_exp as u16);
                self.set(self.active_battler(), saved_active_battler);
                // In a double battle with the mon on the field: Task_LaunchLvlUpAnim and
                // Task_UpdateLvlInHealthbox first (display). Then:
                self.player_destroy_exp_task_and_complete(mon_id, battler_id);
            } else {
                curr_exp = curr_exp.wrapping_add(gained_exp as i32 as u32);
                let p = self.tmp_u32(curr_exp);
                self.set_mon_data(mon, MON_DATA_EXP as i32, p);
                // gBattlerControllerFuncs[battlerId] = CompleteOnInactiveTextPrinter; DestroyTask
                self.player_complete_battler(battler_id);
            }
        } else {
            // Task_PrepareToGiveExpWithExpBar: reads the level, species and exp for the bar
            // (display: SetBattleBarStruct, PlaySE). Task_GiveExpWithExpBar, once the bar is full:
            let level = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
            let mut curr_exp: i32 = self.get_mon_data(mon, MON_DATA_EXP) as i32;
            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let growth = self.get(self.species_info(species as usize).growth_rate()) as usize;
            let exp_on_next_lvl: i32 = self.get(self.experience_tables(growth, level as usize + 1)) as i32;
            if curr_exp.wrapping_add(gained_exp as i32) >= exp_on_next_lvl {
                let p = self.tmp_u32(exp_on_next_lvl as u32);
                self.set_mon_data(mon, MON_DATA_EXP as i32, p);
                self.calculate_mon_stats(mon);
                gained_exp = (gained_exp as i32).wrapping_sub(exp_on_next_lvl.wrapping_sub(curr_exp)) as i16;
                let saved_active_battler = self.get(self.active_battler());
                self.set(self.active_battler(), battler_id);
                self.btl_controller_emit_two_return_values(BUFFER_B as u8, RET_VALUE_LEVELED_UP as u8, gained_exp as u16);
                self.set(self.active_battler(), saved_active_battler);
                // Task_LaunchLvlUpAnim, Task_UpdateLvlInHealthbox: display. Then:
                self.player_destroy_exp_task_and_complete(mon_id, battler_id);
            } else {
                curr_exp = curr_exp.wrapping_add(gained_exp as i32);
                let p = self.tmp_u32(curr_exp as u32);
                self.set_mon_data(mon, MON_DATA_EXP as i32, p);
                // gBattlerControllerFuncs[battlerId] = CompleteOnInactiveTextPrinter; DestroyTask
                self.player_complete_battler(battler_id);
            }
        }
    }

    /// `DestroyExpTaskAndCompleteOnInactiveTextPrinter` (battle_controller_player.c:1305).
    /// FireRed's does not read the level; when the battler's sprite is visible it runs
    /// `Task_CreateLevelUpVerticalStripes` first (display: the BG offsets are restored).
    fn player_destroy_exp_task_and_complete(&mut self, mon_id: u8, battler_id: u8) {
        if !self.firered() {
            let mon = self.party_mon(crate::ctrl::Party::Player, mon_id as u32);
            self.get_mon_data(mon, MON_DATA_LEVEL); // Unused return value.
        }
        self.player_complete_battler(battler_id);
    }

    /// `gBattlerControllerFuncs[battlerId] = CompleteOnInactiveTextPrinter`: once the text is
    /// printed, `PlayerBufferExecCompleted` runs as battler `battlerId`'s controller.
    fn player_complete_battler(&mut self, battler_id: u8) {
        let saved = self.get(self.active_battler());
        self.set(self.active_battler(), battler_id);
        self.player_buffer_exec_completed();
        self.set(self.active_battler(), saved);
    }
}
