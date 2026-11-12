//! FireRed's names for the `void f(void)` functions it reaches through pointers, where they differ
//! from Emerald's (or exist only in FireRed): (C name, object file of a static, the port). Kept by
//! the part that ports the functions.
//!
//! The controllers: FireRed's command tables (`sPlayerBufferCommands`, `sOpponentBufferCommands`)
//! name some handlers differently (`Cmd37`..`Cmd40`, `Cmd42`, `Cmd55`, `PlayFanfare`,
//! `UnknownYesNoBox`, `BallThrowAnim`) and some continuations (`CompleteOnBattlerSpritePosX_0`,
//! `CompleteOnBattlerSpriteCallbackDummy2`, `EndBounceEffect2`, `SetCB2ToReshowScreenAfterMenu`).

use crate::battle::Battle;

pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[
    // battle_controller_player.c
    ("CompleteOnBattlerSpritePosX_0", Some("battle_controller_player.o"), |b| b.complete_on_bank_sprite_pos_x_0()),
    ("EndBounceEffect2", Some("battle_controller_player.o"), |b| b.unused_end_bounce_effect()),
    ("CompleteOnBattlerSpriteCallbackDummy2", Some("battle_controller_player.o"), |b| b.player_complete_on_bank_sprite_callback_dummy2()),
    ("SetCB2ToReshowScreenAfterMenu", None, |b| b.cb2_set_up_reshow_battle_screen_after_menu()),
    ("SetCB2ToReshowScreenAfterMenu2", None, |b| b.cb2_set_up_reshow_battle_screen_after_menu2()),
    ("PlayerHandleUnknownYesNoBox", Some("battle_controller_player.o"), |b| b.player_handle_unknown_yes_no_box()),
    ("PlayerHandleCmd37", Some("battle_controller_player.o"), |b| b.player_handle_clear_unk_var()),
    ("PlayerHandleCmd38", Some("battle_controller_player.o"), |b| b.player_handle_set_unk_var()),
    ("PlayerHandleCmd39", Some("battle_controller_player.o"), |b| b.player_handle_clear_unk_flag()),
    ("PlayerHandleCmd40", Some("battle_controller_player.o"), |b| b.player_handle_toggle_unk_flag()),
    ("PlayerHandleCmd42", Some("battle_controller_player.o"), |b| b.player_handle_cant_switch()),
    ("PlayerHandlePlayFanfare", Some("battle_controller_player.o"), |b| b.player_handle_play_fanfare_or_bgm()),
    ("PlayerHandleCmd55", Some("battle_controller_player.o"), |b| b.player_handle_end_link_battle()),
    // battle_controller_opponent.c
    ("CompleteOnBattlerSpriteCallbackDummy2", Some("battle_controller_opponent.o"), |b| b.opponent_complete_on_bank_sprite_callback_dummy2()),
    ("OpponentHandleBallThrowAnim", Some("battle_controller_opponent.o"), |b| b.opponent_handle_ball_throw()),
    ("OpponentHandleUnknownYesNoBox", Some("battle_controller_opponent.o"), |b| b.opponent_handle_yes_no_box()),
    ("OpponentHandleCmd37", Some("battle_controller_opponent.o"), |b| b.opponent_handle_clear_unk_var()),
    ("OpponentHandleCmd38", Some("battle_controller_opponent.o"), |b| b.opponent_handle_set_unk_var()),
    ("OpponentHandleCmd39", Some("battle_controller_opponent.o"), |b| b.opponent_handle_clear_unk_flag()),
    ("OpponentHandleCmd40", Some("battle_controller_opponent.o"), |b| b.opponent_handle_toggle_unk_flag()),
    ("OpponentHandleCmd42", Some("battle_controller_opponent.o"), |b| b.opponent_handle_cant_switch()),
    ("OpponentHandlePlayFanfare", Some("battle_controller_opponent.o"), |b| b.opponent_handle_play_fanfare_or_bgm()),
    ("OpponentHandleCmd55", Some("battle_controller_opponent.o"), |b| b.opponent_handle_end_link_battle()),
];
