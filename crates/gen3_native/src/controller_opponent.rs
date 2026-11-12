//! `battle_controller_opponent.c`: the opponent's controller. Each command handler runs to its
//! completion at once (see `ctrl.rs`): the AI chooses (`AI_TrySwitchOrUseItem`,
//! `BattleAI_ChooseMoveOrAction`, `GetMostSuitableMonToSwitchInto`), and the display
//! continuations (sprite and text waits) are folded into the handler that starts them. The
//! functions that only run as such continuations (`CompleteOn*`, `Intro_*`, `SwitchIn_*`...) are
//! not called by the native controllers and stay unsupported.
//!
//! The stp build's `Stp_UpdateCallback1()` call (tracking for external tools, in
//! `OpponentHandleEndLinkBattle`) is left out.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `static void OpponentDummy(void)` (battle_controller_opponent.c:171)
    pub fn opponent_dummy(&mut self) {
    }

    /// `void SetControllerToOpponent(void)` (battle_controller_opponent.c:175)
    pub fn set_controller_to_opponent(&mut self) {
        let ab = self.ab();
        let f = self.sym_addr_in("OpponentBufferRunCommand", "battle_controller_opponent.o");
        self.set(self.battler_controller_funcs(ab), f);
    }

    /// `static void OpponentBufferRunCommand(void)` (battle_controller_opponent.c:180)
    pub fn opponent_buffer_run_command(&mut self) {
        let ab = self.ab();
        if self.get(self.battle_controller_exec_flags()) & self.bit_table(ab as u32) != 0 {
            let cmd = self.buf_a(0) as u32;
            if cmd < CONTROLLER_CMDS_COUNT {
                match cmd {
                    CONTROLLER_GETMONDATA => self.opponent_handle_get_mon_data(),
                    CONTROLLER_GETRAWMONDATA => self.opponent_handle_get_raw_mon_data(),
                    CONTROLLER_SETMONDATA => self.opponent_handle_set_mon_data(),
                    CONTROLLER_SETRAWMONDATA => self.opponent_handle_set_raw_mon_data(),
                    CONTROLLER_LOADMONSPRITE => self.opponent_handle_load_mon_sprite(),
                    CONTROLLER_SWITCHINANIM => self.opponent_handle_switch_in_anim(),
                    CONTROLLER_RETURNMONTOBALL => self.opponent_handle_return_mon_to_ball(),
                    CONTROLLER_DRAWTRAINERPIC => self.opponent_handle_draw_trainer_pic(),
                    CONTROLLER_TRAINERSLIDE => self.opponent_handle_trainer_slide(),
                    CONTROLLER_TRAINERSLIDEBACK => self.opponent_handle_trainer_slide_back(),
                    CONTROLLER_FAINTANIMATION => self.opponent_handle_faint_animation(),
                    CONTROLLER_PALETTEFADE => self.opponent_handle_palette_fade(),
                    CONTROLLER_SUCCESSBALLTHROWANIM => self.opponent_handle_success_ball_throw_anim(),
                    CONTROLLER_BALLTHROWANIM => self.opponent_handle_ball_throw(),
                    CONTROLLER_PAUSE => self.opponent_handle_pause(),
                    CONTROLLER_MOVEANIMATION => self.opponent_handle_move_animation(),
                    CONTROLLER_PRINTSTRING => self.opponent_handle_print_string(),
                    CONTROLLER_PRINTSTRINGPLAYERONLY => self.opponent_handle_print_selection_string(),
                    CONTROLLER_CHOOSEACTION => self.opponent_handle_choose_action(),
                    // CONTROLLER_YESNOBOX (Emerald) / CONTROLLER_UNKNOWNYESNOBOX (FireRed's
                    // OpponentHandleUnknownYesNoBox: the same completion)
                    emerald::CONTROLLER_YESNOBOX => self.opponent_handle_yes_no_box(),
                    CONTROLLER_CHOOSEMOVE => self.opponent_handle_choose_move(),
                    CONTROLLER_OPENBAG => self.opponent_handle_choose_item(),
                    CONTROLLER_CHOOSEPOKEMON => self.opponent_handle_choose_pokemon(),
                    CONTROLLER_23 => self.opponent_handle_cmd23(),
                    CONTROLLER_HEALTHBARUPDATE => self.opponent_handle_health_bar_update(),
                    CONTROLLER_EXPUPDATE => self.opponent_handle_exp_update(),
                    CONTROLLER_STATUSICONUPDATE => self.opponent_handle_status_icon_update(),
                    CONTROLLER_STATUSANIMATION => self.opponent_handle_status_animation(),
                    CONTROLLER_STATUSXOR => self.opponent_handle_status_xor(),
                    CONTROLLER_DATATRANSFER => self.opponent_handle_data_transfer(),
                    CONTROLLER_DMA3TRANSFER => self.opponent_handle_dma3_transfer(),
                    CONTROLLER_PLAYBGM => self.opponent_handle_play_bgm(),
                    CONTROLLER_32 => self.opponent_handle_cmd32(),
                    CONTROLLER_TWORETURNVALUES => self.opponent_handle_two_return_values(),
                    CONTROLLER_CHOSENMONRETURNVALUE => self.opponent_handle_chosen_mon_return_value(),
                    CONTROLLER_ONERETURNVALUE => self.opponent_handle_one_return_value(),
                    CONTROLLER_ONERETURNVALUE_DUPLICATE => self.opponent_handle_one_return_value_duplicate(),
                    CONTROLLER_CLEARUNKVAR => self.opponent_handle_clear_unk_var(),
                    CONTROLLER_SETUNKVAR => self.opponent_handle_set_unk_var(),
                    CONTROLLER_CLEARUNKFLAG => self.opponent_handle_clear_unk_flag(),
                    CONTROLLER_TOGGLEUNKFLAG => self.opponent_handle_toggle_unk_flag(),
                    CONTROLLER_HITANIMATION => self.opponent_handle_hit_animation(),
                    CONTROLLER_CANTSWITCH => self.opponent_handle_cant_switch(),
                    CONTROLLER_PLAYSE => self.opponent_handle_play_se(),
                    // CONTROLLER_PLAYFANFAREORBGM / CONTROLLER_PLAYFANFARE (FireRed): sound
                    emerald::CONTROLLER_PLAYFANFAREORBGM => self.opponent_handle_play_fanfare_or_bgm(),
                    CONTROLLER_FAINTINGCRY => self.opponent_handle_fainting_cry(),
                    CONTROLLER_INTROSLIDE => self.opponent_handle_intro_slide(),
                    CONTROLLER_INTROTRAINERBALLTHROW => self.opponent_handle_intro_trainer_ball_throw(),
                    CONTROLLER_DRAWPARTYSTATUSSUMMARY => self.opponent_handle_draw_party_status_summary(),
                    CONTROLLER_HIDEPARTYSTATUSSUMMARY => self.opponent_handle_hide_party_status_summary(),
                    CONTROLLER_ENDBOUNCE => self.opponent_handle_end_bounce_effect(),
                    CONTROLLER_SPRITEINVISIBILITY => self.opponent_handle_sprite_invisibility(),
                    CONTROLLER_BATTLEANIMATION => self.opponent_handle_battle_animation(),
                    CONTROLLER_LINKSTANDBYMSG => self.opponent_handle_link_standby_msg(),
                    CONTROLLER_RESETACTIONMOVESELECTION => self.opponent_handle_reset_action_move_selection(),
                    // FireRed's OpponentHandleCmd55: the same
                    CONTROLLER_ENDLINKBATTLE => self.opponent_handle_end_link_battle(),
                    _ => self.opponent_cmd_end(), // CONTROLLER_TERMINATOR_NOP
                }
            } else {
                self.opponent_buffer_exec_completed();
            }
        }
    }

    /// `static void CompleteOnBattlerSpriteCallbackDummy(void)` (battle_controller_opponent.c:191)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_battler_sprite_callback_dummy(&mut self) {
        self.unsupported("CompleteOnBattlerSpriteCallbackDummy is not ported")
    }

    /// `static void CompleteOnBankSpriteCallbackDummy2(void)` (battle_controller_opponent.c:197)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_bank_sprite_callback_dummy2(&mut self) {
        self.unsupported("CompleteOnBankSpriteCallbackDummy2 is not ported")
    }

    /// `static void FreeTrainerSpriteAfterSlide(void)` (battle_controller_opponent.c:203)
    #[allow(unused_variables)]
    pub fn opponent_free_trainer_sprite_after_slide(&mut self) {
        self.unsupported("FreeTrainerSpriteAfterSlide is not ported")
    }

    /// `static void Intro_DelayAndEnd(void)` (battle_controller_opponent.c:214)
    #[allow(unused_variables)]
    pub fn opponent_intro_delay_and_end(&mut self) {
        self.unsupported("Intro_DelayAndEnd is not ported")
    }

    /// `static void Intro_WaitForShinyAnimAndHealthbox(void)` (battle_controller_opponent.c:223)
    #[allow(unused_variables)]
    pub fn opponent_intro_wait_for_shiny_anim_and_healthbox(&mut self) {
        self.unsupported("Intro_WaitForShinyAnimAndHealthbox is not ported")
    }

    /// `static void Intro_TryShinyAnimShowHealthbox(void)` (battle_controller_opponent.c:286)
    #[allow(unused_variables)]
    pub fn opponent_intro_try_shiny_anim_show_healthbox(&mut self) {
        self.unsupported("Intro_TryShinyAnimShowHealthbox is not ported")
    }

    /// `static void TryShinyAnimAfterMonAnim(void)` (battle_controller_opponent.c:377)
    #[allow(unused_variables)]
    pub fn try_shiny_anim_after_mon_anim(&mut self) {
        self.unsupported("TryShinyAnimAfterMonAnim is not ported")
    }

    /// `static void CompleteOnHealthbarDone(void)` (battle_controller_opponent.c:395)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_healthbar_done(&mut self) {
        self.unsupported("CompleteOnHealthbarDone is not ported")
    }

    /// `static void HideHealthboxAfterMonFaint(void)` (battle_controller_opponent.c:405)
    #[allow(unused_variables)]
    pub fn hide_healthbox_after_mon_faint(&mut self) {
        self.unsupported("HideHealthboxAfterMonFaint is not ported")
    }

    /// `static void FreeMonSpriteAfterSwitchOutAnim(void)` (battle_controller_opponent.c:414)
    #[allow(unused_variables)]
    pub fn opponent_free_mon_sprite_after_switch_out_anim(&mut self) {
        self.unsupported("FreeMonSpriteAfterSwitchOutAnim is not ported")
    }

    /// `static void CompleteOnInactiveTextPrinter(void)` (battle_controller_opponent.c:426)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_inactive_text_printer(&mut self) {
        self.unsupported("CompleteOnInactiveTextPrinter is not ported")
    }

    /// `static void DoHitAnimBlinkSpriteEffect(void)` (battle_controller_opponent.c:432)
    #[allow(unused_variables)]
    pub fn opponent_do_hit_anim_blink_sprite_effect(&mut self) {
        self.unsupported("DoHitAnimBlinkSpriteEffect is not ported")
    }

    /// `static void SwitchIn_ShowSubstitute(void)` (battle_controller_opponent.c:451)
    #[allow(unused_variables)]
    pub fn switch_in_show_substitute(&mut self) {
        self.unsupported("SwitchIn_ShowSubstitute is not ported")
    }

    /// `static void SwitchIn_HandleSoundAndEnd(void)` (battle_controller_opponent.c:461)
    #[allow(unused_variables)]
    pub fn opponent_switch_in_handle_sound_and_end(&mut self) {
        self.unsupported("SwitchIn_HandleSoundAndEnd is not ported")
    }

    /// `static void SwitchIn_ShowHealthbox(void)` (battle_controller_opponent.c:474)
    #[allow(unused_variables)]
    pub fn switch_in_show_healthbox(&mut self) {
        self.unsupported("SwitchIn_ShowHealthbox is not ported")
    }

    /// `static void SwitchIn_TryShinyAnim(void)` (battle_controller_opponent.c:492)
    #[allow(unused_variables)]
    pub fn switch_in_try_shiny_anim(&mut self) {
        self.unsupported("SwitchIn_TryShinyAnim is not ported")
    }

    /// `static void CompleteOnFinishedStatusAnimation(void)` (battle_controller_opponent.c:507)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_finished_status_animation(&mut self) {
        self.unsupported("CompleteOnFinishedStatusAnimation is not ported")
    }

    /// `static void CompleteOnFinishedBattleAnimation(void)` (battle_controller_opponent.c:513)
    #[allow(unused_variables)]
    pub fn opponent_complete_on_finished_battle_animation(&mut self) {
        self.unsupported("CompleteOnFinishedBattleAnimation is not ported")
    }

    /// `static void OpponentBufferExecCompleted(void)` (battle_controller_opponent.c:519)
    pub fn opponent_buffer_exec_completed(&mut self) {
        let ab = self.ab();
        let f = self.sym_addr_in("OpponentBufferRunCommand", "battle_controller_opponent.o");
        self.set(self.battler_controller_funcs(ab), f);
        // FireRed's has no link branch (battle_controller_opponent.c:423).
        if !self.firered() && self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
            self.unsupported("OpponentBufferExecCompleted in a link battle");
        } else {
            let bit = self.bit_table(ab as u32);
            self.update(self.battle_controller_exec_flags(), |f| f & !bit);
        }
    }

    /// `static void OpponentHandleGetMonData(void)` (battle_controller_opponent.c:535)
    pub fn opponent_handle_get_mon_data(&mut self) {
        self.ctrl_handle_get_mon_data(crate::ctrl::Party::Enemy);
        self.opponent_buffer_exec_completed();
    }

    /// `static u32 GetOpponentMonData(u8 monId, u8 *dst)` (battle_controller_opponent.c:560)
    pub fn get_opponent_mon_data(&mut self, mon_id: u8, dst: u32 /* u8 *dst (an address) */) -> u32 {
        self.ctrl_copy_mon_data(crate::ctrl::Party::Enemy, mon_id, dst)
    }

    /// `static void OpponentHandleGetRawMonData(void)` (battle_controller_opponent.c:866)
    pub fn opponent_handle_get_raw_mon_data(&mut self) {
        self.ctrl_handle_get_raw_mon_data(crate::ctrl::Party::Enemy);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleSetMonData(void)` (battle_controller_opponent.c:880)
    pub fn opponent_handle_set_mon_data(&mut self) {
        self.ctrl_handle_set_mon_data(crate::ctrl::Party::Enemy);
        self.opponent_buffer_exec_completed();
    }

    /// `static void SetOpponentMonData(u8 monId)` (battle_controller_opponent.c:902)
    pub fn set_opponent_mon_data(&mut self, mon_id: u8) {
        self.ctrl_set_mon_data(crate::ctrl::Party::Enemy, mon_id);
    }

    /// `static void OpponentHandleSetRawMonData(void)` (battle_controller_opponent.c:1118)
    pub fn opponent_handle_set_raw_mon_data(&mut self) {
        self.ctrl_handle_set_raw_mon_data(crate::ctrl::Party::Enemy);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleLoadMonSprite(void)` (battle_controller_opponent.c:1129)
    pub fn opponent_handle_load_mon_sprite(&mut self) {
        let ab = self.ab();
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let mon = self.party_mon(crate::ctrl::Party::Enemy, idx);
        let _species = self.get_mon_data(mon, MON_DATA_SPECIES);
        // display: the mon's sprite (gBattlerSpriteIds), its shadow; TryShinyAnimAfterMonAnim
        // completes once the sprite is in place.
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleSwitchInAnim(void)` (battle_controller_opponent.c:1152)
    pub fn opponent_handle_switch_in_anim(&mut self) {
        let ab = self.ab();
        self.set(self.battle_struct().mon_to_switch_into_id(ab), PARTY_SIZE as u8);
        let idx = self.buf_a(1) as u16;
        self.set(self.battler_party_indexes(ab), idx);
        let dont_clear = self.buf_a(2) != 0;
        self.opponent_start_send_out_anim(ab as u8, dont_clear);
        // gBattlerControllerFuncs = SwitchIn_TryShinyAnim, then SwitchIn_ShowHealthbox,
        // SwitchIn_ShowSubstitute and SwitchIn_HandleSoundAndEnd: display, then completion.
        self.opponent_buffer_exec_completed();
    }

    /// `static void StartSendOutAnim(u8 battlerId, bool8 dontClearSubstituteBit)` (battle_controller_opponent.c:1160)
    pub fn opponent_start_send_out_anim(&mut self, battler_id: u8, dont_clear_substitute_bit: bool) {
        self.clear_temporary_species_sprite_data(battler_id, dont_clear_substitute_bit);
        let idx = self.get(self.battle_buffer_a(battler_id as usize, 1)) as u16;
        self.set(self.battler_party_indexes(battler_id as usize), idx);
        let mon = self.party_mon(crate::ctrl::Party::Enemy, idx as u32);
        let _species = self.get_mon_data(mon, MON_DATA_SPECIES);
        // display: gBattleControllerData[battlerId] = CreateInvisibleSpriteWithCallback(...) (a
        // sprite id), the mon's sprite and the ball's send-out animation.
    }

    /// `static void OpponentHandleReturnMonToBall(void)` (battle_controller_opponent.c:1192)
    pub fn opponent_handle_return_mon_to_ball(&mut self) {
        // display: the switch-out animation (or the sprite removed at once)
        self.opponent_buffer_exec_completed();
    }

    /// `static void DoSwitchOutAnimation(void)` (battle_controller_opponent.c:1209)
    #[allow(unused_variables)]
    pub fn opponent_do_switch_out_animation(&mut self) {
        self.unsupported("DoSwitchOutAnimation is not ported")
    }

    /// `static void OpponentHandleDrawTrainerPic(void)` (battle_controller_opponent.c:1232)
    pub fn opponent_handle_draw_trainer_pic(&mut self) {
        // display (the trainer's sprite)
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleTrainerSlide(void)` (battle_controller_opponent.c:1317)
    pub fn opponent_handle_trainer_slide(&mut self) {
        // display
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleTrainerSlideBack(void)` (battle_controller_opponent.c:1389)
    pub fn opponent_handle_trainer_slide_back(&mut self) {
        // display
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleFaintAnimation(void)` (battle_controller_opponent.c:1400)
    pub fn opponent_handle_faint_animation(&mut self) {
        // display: the substitute's sprite, the faint animation and sound; HideHealthboxAfterMonFaint
        // completes.
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePaletteFade(void)` (battle_controller_opponent.c:1420)
    pub fn opponent_handle_palette_fade(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleSuccessBallThrowAnim(void)` (battle_controller_opponent.c:1425)
    pub fn opponent_handle_success_ball_throw_anim(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleBallThrow(void)` (battle_controller_opponent.c:1430)
    pub fn opponent_handle_ball_throw(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePause(void)` (battle_controller_opponent.c:1435)
    pub fn opponent_handle_pause(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleMoveAnimation(void)` (battle_controller_opponent.c:1440)
    pub fn opponent_handle_move_animation(&mut self) {
        // IsBattleSEPlaying: a display wait.
        let _move = self.buf_a(1) as u16 | (self.buf_a(2) as u16) << 8;
        // display: gAnimMoveTurn, gAnimMovePower, gAnimMoveDmg, gAnimFriendship, gWeatherMoveAnim,
        // gAnimDisableStructPtr (the animation's inputs)
        self.ctrl_move_animation_personality();
        // IsMoveWithoutAnimation always returns FALSE: animationState = 0;
        // gBattlerControllerFuncs = OpponentDoMoveAnimation (display: the move's animation),
        // which completes.
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentDoMoveAnimation(void)` (battle_controller_opponent.c:1465)
    #[allow(unused_variables)]
    pub fn opponent_do_move_animation(&mut self) {
        self.unsupported("OpponentDoMoveAnimation is not ported")
    }

    /// `static void OpponentHandlePrintString(void)` (battle_controller_opponent.c:1514)
    pub fn opponent_handle_print_string(&mut self) {
        let ab = self.ab();
        // display: gBattle_BG0_X = 0; gBattle_BG0_Y = 0;
        let string_id = self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8;
        self.buffer_string_battle(string_id);
        // display: BattlePutTextOnWindow; gBattlerControllerFuncs = CompleteOnInactiveTextPrinter,
        // which completes once the text is printed.
        if self.firered() {
            // FireRed's first (rival) battle: Oak's comments (PrintOakText_HowDisappointing,
            // PrintOakText_OakNoRunningFromATrainer) step gBattleStruct->simulatedInputState.
            // Those battles' controllers are not ported (ctrl.rs hands them over).
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_FIRST_BATTLE != 0
                && (string_id as u32 == firered::STRINGID_TRAINER1WINTEXT || string_id as u32 == STRINGID_DONTLEAVEBIRCH)
            {
                self.unsupported("Oak's text in FireRed's first battle (the Oak and Old Man controller)");
            }
        } else {
            self.battle_arena_deduct_skill_points(ab as u8, string_id);
        }
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePrintSelectionString(void)` (battle_controller_opponent.c:1527)
    pub fn opponent_handle_print_selection_string(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleChooseAction(void)` (battle_controller_opponent.c:1532)
    pub fn opponent_handle_choose_action(&mut self) {
        self.ai_try_switch_or_use_item();
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleYesNoBox(void)` (battle_controller_opponent.c:1538)
    pub fn opponent_handle_yes_no_box(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleChooseMove(void)` (battle_controller_opponent.c:1543)
    pub fn opponent_handle_choose_move(&mut self) {
        let ab = self.ab();
        let flags = self.get(self.battle_type_flags());
        // Emerald's Battle Palace (FireRed has no such branch: its bit 17 is WILD_SCRIPTED).
        if !self.firered() && flags & emerald::BATTLE_TYPE_PALACE != 0 {
            let r = self.choose_move_and_target_in_battle_palace();
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, r);
            self.opponent_buffer_exec_completed();
        } else {
            let mut chosen_move_id: u8;
            // struct ChooseMoveStruct *moveInfo = &gBattleBufferA[gActiveBattler][4]
            let move_info = ChooseMoveStruct::at(self.battle_buffer_a(ab, 4).addr, self.l);
            if flags & (BATTLE_TYPE_TRAINER | BATTLE_TYPE_FIRST_BATTLE | BATTLE_TYPE_SAFARI | BATTLE_TYPE_ROAMER) != 0 {
                // FireRed's BattleAI_SetupAIData() takes no argument (its port ignores the mask).
                self.battle_ai_setup_ai_data(emerald::ALL_MOVES_MASK as u8);
                chosen_move_id = self.battle_ai_choose_move_or_action();
                match chosen_move_id as u32 {
                    AI_CHOICE_WATCH => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SAFARI_WATCH_CAREFULLY as u8, 0),
                    AI_CHOICE_FLEE => self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_RUN as u8, 0),
                    // Emerald only (FireRed's BattleAI_ChooseMoveOrAction returns 0..5).
                    6 if !self.firered() => {
                        let t = self.get(self.battler_target()) as u16;
                        self.btl_controller_emit_two_return_values(BUFFER_B as u8, 15, t);
                    }
                    _ => {
                        // moveInfo->moves[chosenMoveId] (read where the index points)
                        let mv = self.r16(move_info.moves(0).addr + 2 * chosen_move_id as u32);
                        let target = self.get(self.battle_moves(mv as usize).target()) as u32;
                        if target & (MOVE_TARGET_USER_OR_SELECTED | MOVE_TARGET_USER) != 0 {
                            self.set(self.battler_target(), ab as u8);
                        }
                        if target & MOVE_TARGET_BOTH != 0 {
                            let b = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
                            self.set(self.battler_target(), b);
                            let bt = self.get(self.battler_target()) as u32;
                            if self.get(self.absent_battler_flags()) as u32 & self.bit_table(bt) != 0 {
                                let b = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
                                self.set(self.battler_target(), b);
                            }
                        }
                        let t = self.get(self.battler_target()) as u16;
                        self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, (chosen_move_id as u16) | (t << 8));
                    }
                }
                self.opponent_buffer_exec_completed();
            } else {
                let mut move_: u16;
                loop {
                    chosen_move_id = (self.random("OpponentHandleChooseMove") % MAX_MON_MOVES as u16) as u8;
                    move_ = self.get(move_info.moves(chosen_move_id as usize));
                    if move_ as u32 != MOVE_NONE {
                        break;
                    }
                }
                let target = self.get(self.battle_moves(move_ as usize).target()) as u32;
                if target & (MOVE_TARGET_USER_OR_SELECTED | MOVE_TARGET_USER) != 0 {
                    self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, (chosen_move_id as u16) | ((ab as u16) << 8));
                } else if flags & BATTLE_TYPE_DOUBLE != 0 {
                    let pos = (self.random("OpponentHandleChooseMove") & 2) as u8;
                    let b = self.get_battler_at_position(pos) as u16;
                    self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, (chosen_move_id as u16) | (b << 8));
                } else {
                    let b = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8) as u16;
                    self.btl_controller_emit_two_return_values(BUFFER_B as u8, 10, (chosen_move_id as u16) | (b << 8));
                }
                self.opponent_buffer_exec_completed();
            }
        }
    }

    /// `static void OpponentHandleChooseItem(void)` (battle_controller_opponent.c:1607)
    pub fn opponent_handle_choose_item(&mut self) {
        let ab = self.ab();
        let item = self.get(self.battle_struct().chosen_item((ab / 2) * 2)) as u16;
        self.btl_controller_emit_one_return_value(BUFFER_B as u8, item);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleChoosePokemon(void)` (battle_controller_opponent.c:1613)
    ///
    /// FireRed's `AI_monToSwitchIntoId` has one entry per flank, indexed by
    /// `GetBattlerPosition(gActiveBattler) >> 1`, and its fallback search is always 0..6.
    pub fn opponent_handle_choose_pokemon(&mut self) {
        let ab = self.ab();
        let mut chosen_mon_id: i32;
        // The AI_monToSwitchIntoId slot: by battler (Emerald), by flank (FireRed).
        let ai_slot = if self.firered() { (self.get_battler_position(ab as u8) >> 1) as usize } else { ab };
        if self.get(self.battle_struct().ai_mon_to_switch_into_id(ai_slot)) as u32 == PARTY_SIZE {
            chosen_mon_id = self.get_most_suitable_mon_to_switch_into() as i32;
            if chosen_mon_id == PARTY_SIZE as i32 {
                let battler1: i32;
                let battler2: i32;
                let first_id: i32;
                let last_id: i32;
                let flags = self.get(self.battle_type_flags());
                if flags & BATTLE_TYPE_DOUBLE == 0 {
                    battler1 = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8) as i32;
                    battler2 = battler1;
                } else {
                    battler1 = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8) as i32;
                    battler2 = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8) as i32;
                }
                if !self.firered() && flags & (emerald::BATTLE_TYPE_TWO_OPPONENTS | emerald::BATTLE_TYPE_TOWER_LINK_MULTI) != 0 {
                    if ab == 1 {
                        first_id = 0;
                        last_id = PARTY_SIZE as i32 / 2;
                    } else {
                        first_id = PARTY_SIZE as i32 / 2;
                        last_id = PARTY_SIZE as i32;
                    }
                } else {
                    first_id = 0;
                    last_id = PARTY_SIZE as i32;
                }
                chosen_mon_id = first_id;
                while chosen_mon_id < last_id {
                    let mon = self.party_mon(crate::ctrl::Party::Enemy, chosen_mon_id as u32);
                    if self.get_mon_data(mon, MON_DATA_HP) != 0
                        && chosen_mon_id != self.get(self.battler_party_indexes(battler1 as usize)) as i32
                        && chosen_mon_id != self.get(self.battler_party_indexes(battler2 as usize)) as i32
                    {
                        break;
                    }
                    chosen_mon_id += 1;
                }
            }
        } else {
            chosen_mon_id = self.get(self.battle_struct().ai_mon_to_switch_into_id(ai_slot)) as i32;
            self.set(self.battle_struct().ai_mon_to_switch_into_id(ai_slot), PARTY_SIZE as u8);
        }
        self.set(self.battle_struct().mon_to_switch_into_id(ab), chosen_mon_id as u8);
        self.btl_controller_emit_chosen_mon_return_value(BUFFER_B as u8, chosen_mon_id as u8, 0);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleCmd23(void)` (battle_controller_opponent.c:1670)
    pub fn opponent_handle_cmd23(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleHealthBarUpdate(void)` (battle_controller_opponent.c:1675)
    pub fn opponent_handle_health_bar_update(&mut self) {
        // display: LoadBattleBarGfx, SetBattleBarStruct (GetMonData only reads);
        // gBattlerControllerFuncs = CompleteOnHealthbarDone, which completes once the bar has moved.
        // FireRed's CompleteOnHealthbarDone, in the first battle, runs Oak's text
        // (PrintOakText_InflictingDamageIsKey) the first time: not ported (ctrl.rs hands those
        // battles over).
        if self.firered()
            && self.get(self.battle_type_flags()) & BATTLE_TYPE_FIRST_BATTLE != 0
            && self.get(self.battle_struct().simulated_input_state(2)) & 1 == 0
        {
            self.unsupported("Oak's text in FireRed's first battle (the Oak and Old Man controller)");
        }
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleExpUpdate(void)` (battle_controller_opponent.c:1699)
    pub fn opponent_handle_exp_update(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleStatusIconUpdate(void)` (battle_controller_opponent.c:1704)
    pub fn opponent_handle_status_icon_update(&mut self) {
        // IsBattleSEPlaying: a display wait; display: UpdateHealthboxAttribute, statusAnimActive;
        // CompleteOnFinishedStatusAnimation completes.
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleStatusAnimation(void)` (battle_controller_opponent.c:1717)
    pub fn opponent_handle_status_animation(&mut self) {
        // display: InitAndLaunchChosenStatusAnimation; CompleteOnFinishedStatusAnimation completes.
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleStatusXor(void)` (battle_controller_opponent.c:1727)
    pub fn opponent_handle_status_xor(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleDataTransfer(void)` (battle_controller_opponent.c:1732)
    pub fn opponent_handle_data_transfer(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleDMA3Transfer(void)` (battle_controller_opponent.c:1737)
    pub fn opponent_handle_dma3_transfer(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePlayBGM(void)` (battle_controller_opponent.c:1742)
    pub fn opponent_handle_play_bgm(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleCmd32(void)` (battle_controller_opponent.c:1747)
    pub fn opponent_handle_cmd32(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleTwoReturnValues(void)` (battle_controller_opponent.c:1752)
    pub fn opponent_handle_two_return_values(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleChosenMonReturnValue(void)` (battle_controller_opponent.c:1757)
    pub fn opponent_handle_chosen_mon_return_value(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleOneReturnValue(void)` (battle_controller_opponent.c:1762)
    pub fn opponent_handle_one_return_value(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleOneReturnValue_Duplicate(void)` (battle_controller_opponent.c:1767)
    pub fn opponent_handle_one_return_value_duplicate(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleClearUnkVar(void)` (battle_controller_opponent.c:1772)
    pub fn opponent_handle_clear_unk_var(&mut self) {
        self.set_unused_controller_unk(0);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleSetUnkVar(void)` (battle_controller_opponent.c:1778)
    pub fn opponent_handle_set_unk_var(&mut self) {
        let v = self.buf_a(1);
        self.set_unused_controller_unk(v);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleClearUnkFlag(void)` (battle_controller_opponent.c:1784)
    pub fn opponent_handle_clear_unk_flag(&mut self) {
        self.set_unused_controller_flag(0);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleToggleUnkFlag(void)` (battle_controller_opponent.c:1790)
    pub fn opponent_handle_toggle_unk_flag(&mut self) {
        let f = self.unused_controller_flag();
        self.set_unused_controller_flag(f ^ 1);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleHitAnimation(void)` (battle_controller_opponent.c:1796)
    pub fn opponent_handle_hit_animation(&mut self) {
        // An invisible sprite (gSprites: display state) completes at once; a visible one sets
        // gDoingBattleAnim = TRUE, blinks, and DoHitAnimBlinkSpriteEffect sets it back to FALSE
        // and completes. Only a ball throw leaves it TRUE otherwise, and its command clears it
        // before completing, so either way it is FALSE here.
        self.set(self.doing_battle_anim(), 0);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleCantSwitch(void)` (battle_controller_opponent.c:1811)
    pub fn opponent_handle_cant_switch(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePlaySE(void)` (battle_controller_opponent.c:1816)
    pub fn opponent_handle_play_se(&mut self) {
        // sound: PlaySE12WithPanning
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandlePlayFanfareOrBGM(void)` (battle_controller_opponent.c:1829)
    pub fn opponent_handle_play_fanfare_or_bgm(&mut self) {
        // sound: BattleStopLowHpSound and PlayBGM, or PlayFanfare
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleFaintingCry(void)` (battle_controller_opponent.c:1844)
    pub fn opponent_handle_fainting_cry(&mut self) {
        let ab = self.ab();
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let mon = self.party_mon(crate::ctrl::Party::Enemy, idx);
        let _species = self.get_mon_data(mon, MON_DATA_SPECIES);
        // sound: PlayCry_ByMode
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleIntroSlide(void)` (battle_controller_opponent.c:1852)
    pub fn opponent_handle_intro_slide(&mut self) {
        // display: HandleIntroSlide
        self.update(self.intro_slide_flags(), |f| f | 1);
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleIntroTrainerBallThrow(void)` (battle_controller_opponent.c:1859)
    pub fn opponent_handle_intro_trainer_ball_throw(&mut self) {
        // display: the trainer's sprite slides out, gBattleSpritesDataPtr's introAnimActive; a task
        // (Task_StartSendOutAnim) sends the mons out:
        let saved_active_bank = self.get(self.active_battler());
        let ab = saved_active_bank; // gActiveBattler = gTasks[taskId].data[0]
        let flags = self.get(self.battle_type_flags());
        if !self.is_double_battle() || flags & BATTLE_TYPE_MULTI != 0 {
            let idx = self.get(self.battler_party_indexes(ab as usize)) as u8;
            self.set(self.battle_buffer_a(ab as usize, 1), idx);
            self.opponent_start_send_out_anim(ab, false);
        } else if !self.firered() && flags & emerald::BATTLE_TYPE_TWO_OPPONENTS != 0 {
            // Emerald only (FireRed's Task_StartSendOutAnim has no such branch; its bit 15 is GHOST)
            let idx = self.get(self.battler_party_indexes(ab as usize)) as u8;
            self.set(self.battle_buffer_a(ab as usize, 1), idx);
            self.opponent_start_send_out_anim(ab, false);
        } else {
            let idx = self.get(self.battler_party_indexes(ab as usize)) as u8;
            self.set(self.battle_buffer_a(ab as usize, 1), idx);
            self.opponent_start_send_out_anim(ab, false);
            let partner = ab ^ BIT_FLANK as u8;
            self.set(self.active_battler(), partner);
            let idx = self.get(self.battler_party_indexes(partner as usize)) as u8;
            self.set(self.battle_buffer_a(partner as usize, 1), idx);
            self.opponent_start_send_out_anim(partner, false);
            self.set(self.active_battler(), ab);
        }
        // gBattlerControllerFuncs[gActiveBattler] = Intro_TryShinyAnimShowHealthbox, then
        // Intro_WaitForShinyAnimAndHealthbox and Intro_DelayAndEnd: display, then completion.
        self.set(self.active_battler(), saved_active_bank);
        self.opponent_buffer_exec_completed();
    }

    /// `static void SpriteCB_FreeOpponentSprite(struct Sprite *sprite)` (battle_controller_opponent.c:1882)
    #[allow(unused_variables)]
    pub fn sprite_cb_free_opponent_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_FreeOpponentSprite is not ported")
    }

    /// `static void Task_StartSendOutAnim(u8 taskId)` (battle_controller_opponent.c:1889)
    #[allow(unused_variables)]
    pub fn opponent_task_start_send_out_anim(&mut self, task_id: u8) {
        self.unsupported("Task_StartSendOutAnim is not ported")
    }

    /// `static void OpponentHandleDrawPartyStatusSummary(void)` (battle_controller_opponent.c:1918)
    pub fn opponent_handle_draw_party_status_summary(&mut self) {
        // display: the party balls (gBattlerStatusSummaryTaskId is a task id)
        self.opponent_buffer_exec_completed();
    }

    /// `static void EndDrawPartyStatusSummary(void)` (battle_controller_opponent.c:1951)
    #[allow(unused_variables)]
    pub fn opponent_end_draw_party_status_summary(&mut self) {
        self.unsupported("EndDrawPartyStatusSummary is not ported")
    }

    /// `static void OpponentHandleHidePartyStatusSummary(void)` (battle_controller_opponent.c:1960)
    pub fn opponent_handle_hide_party_status_summary(&mut self) {
        // display
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleEndBounceEffect(void)` (battle_controller_opponent.c:1967)
    pub fn opponent_handle_end_bounce_effect(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleSpriteInvisibility(void)` (battle_controller_opponent.c:1972)
    pub fn opponent_handle_sprite_invisibility(&mut self) {
        // display: gSprites' and gBattleSpritesDataPtr's invisibility
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleBattleAnimation(void)` (battle_controller_opponent.c:1982)
    pub fn opponent_handle_battle_animation(&mut self) {
        // IsBattleSEPlaying: a display wait.
        let ab = self.ab() as u8;
        let animation_id = self.buf_a(1);
        let argument = self.buf_a(2) as u16 | (self.buf_a(3) as u16) << 8;
        if self.try_handle_launch_battle_table_animation(ab, ab, ab, animation_id, argument) {
            self.opponent_buffer_exec_completed();
        } else {
            // gBattlerControllerFuncs = CompleteOnFinishedBattleAnimation: completes when the
            // animation ends.
            self.opponent_buffer_exec_completed();
        }
    }

    /// `static void OpponentHandleLinkStandbyMsg(void)` (battle_controller_opponent.c:1996)
    pub fn opponent_handle_link_standby_msg(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleResetActionMoveSelection(void)` (battle_controller_opponent.c:2001)
    pub fn opponent_handle_reset_action_move_selection(&mut self) {
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentHandleEndLinkBattle(void)` (battle_controller_opponent.c:2006)
    pub fn opponent_handle_end_link_battle(&mut self) {
        let flags = self.get(self.battle_type_flags());
        if flags & BATTLE_TYPE_LINK != 0 && flags & BATTLE_TYPE_IS_MASTER == 0 {
            self.unsupported("OpponentHandleEndLinkBattle in a link battle");
        }
        self.opponent_buffer_exec_completed();
    }

    /// `static void OpponentCmdEnd(void)` (battle_controller_opponent.c:2018)
    pub fn opponent_cmd_end(&mut self) {
    }

}
