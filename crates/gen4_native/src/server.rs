//! Port of `src/battle/battle_controller_player.c` (Platinum), lines 1-4863. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, non_upper_case_globals, dead_code, clippy::all)]

use crate::prelude::*;

// enum BattleControllerState
const STATE_PROCESSING: i32 = 0;
const STATE_BREAK_OUT: i32 = 1;
const STATE_DONE: i32 = 2;

// enum CommandSelectionState
const COMMAND_SELECTION_INIT: i32 = 0;
const COMMAND_SELECTION_SELECT: i32 = 1;
const COMMAND_SELECTION_SELECT2: i32 = 2;
const COMMAND_SELECTION_MOVE_SELECT_INIT: i32 = 3;
const COMMAND_SELECTION_MOVE_SELECT: i32 = 4;
const COMMAND_SELECTION_TARGET_SELECT_INIT: i32 = 5;
const COMMAND_SELECTION_TARGET_SELECT: i32 = 6;
const COMMAND_SELECTION_ITEM_SELECT_INIT: i32 = 7;
const COMMAND_SELECTION_ITEM_SELECT: i32 = 8;
const COMMAND_SELECTION_PARTY_SELECT_INIT: i32 = 9;
const COMMAND_SELECTION_PARTY_SELECT: i32 = 10;
const COMMAND_SELECTION_RUN_SELECT_INIT: i32 = 11;
const COMMAND_SELECTION_RUN_SELECT: i32 = 12;
const COMMAND_SELECTION_WAIT: i32 = 13;
const COMMAND_SELECTION_END: i32 = 14;
const COMMAND_SELECTION_ALERT_MESSAGE_WAIT: i32 = 15;
const COMMAND_SELECTION_STRUGGLE_MESSAGE: i32 = 16;
const COMMAND_SELECTION_CLEAR_TOUCH_SCREEN: i32 = 17;

// enum PreMoveActionState
const PRE_MOVE_ACTION_STATE_TIGHTEN_FOCUS: i32 = 0;
const PRE_MOVE_ACTION_STATE_CHECK_RAGE_FLAG: i32 = 1;
const PRE_MOVE_ACTION_STATE_SPEED_RNG: i32 = 2;
const PRE_MOVE_ACTION_END: i32 = 3;

// enum FieldCondCheckState
const FIELD_COND_CHECK_START: i32 = 0;
const FIELD_COND_CHECK_STATE_REFLECT: i32 = 0;
const FIELD_COND_CHECK_STATE_LIGHT_SCREEN: i32 = 1;
const FIELD_COND_CHECK_STATE_MIST: i32 = 2;
const FIELD_COND_CHECK_STATE_SAFEGUARD: i32 = 3;
const FIELD_COND_CHECK_STATE_TAILWIND: i32 = 4;
const FIELD_COND_CHECK_STATE_LUCKY_CHANT: i32 = 5;
const FIELD_COND_CHECK_STATE_WISH: i32 = 6;
const FIELD_COND_CHECK_STATE_RAINING: i32 = 7;
const FIELD_COND_CHECK_STATE_SANDSTORM: i32 = 8;
const FIELD_COND_CHECK_STATE_SUNNY: i32 = 9;
const FIELD_COND_CHECK_STATE_HAILING: i32 = 10;
const FIELD_COND_CHECK_STATE_DEEP_FOG: i32 = 11;
const FIELD_COND_CHECK_STATE_GRAVITY: i32 = 12;
const FIELD_COND_CHECK_END: i32 = 13;

// enum MonCondCheckState
const MON_COND_CHECK_START: i32 = 0;
const MON_COND_CHECK_STATE_INGRAIN: i32 = 0;
const MON_COND_CHECK_STATE_AQUA_RING: i32 = 1;
const MON_COND_CHECK_STATE_ABILITY: i32 = 2;
const MON_COND_CHECK_STATE_USE_ITEM: i32 = 3;
const MON_COND_CHECK_STATE_LEFTOVERS: i32 = 4;
const MON_COND_CHECK_STATE_LEECH_SEED: i32 = 5;
const MON_COND_CHECK_STATE_POISON: i32 = 6;
const MON_COND_CHECK_STATE_TOXIC: i32 = 7;
const MON_COND_CHECK_STATE_BURN: i32 = 8;
const MON_COND_CHECK_STATE_NIGHTMARE: i32 = 9;
const MON_COND_CHECK_STATE_CURSE: i32 = 10;
const MON_COND_CHECK_STATE_BIND: i32 = 11;
const MON_COND_CHECK_STATE_BAD_DREAMS: i32 = 12;
const MON_COND_CHECK_STATE_UPROAR: i32 = 13;
const MON_COND_CHECK_STATE_THRASH: i32 = 14;
const MON_COND_CHECK_STATE_DISABLE: i32 = 15;
const MON_COND_CHECK_STATE_ENCORE: i32 = 16;
const MON_COND_CHECK_STATE_LOCK_ON: i32 = 17;
const MON_COND_CHECK_STATE_CHARGE: i32 = 18;
const MON_COND_CHECK_STATE_TAUNT: i32 = 19;
const MON_COND_CHECK_STATE_MAGNET_RISE: i32 = 20;
const MON_COND_CHECK_STATE_HEAL_BLOCK: i32 = 21;
const MON_COND_CHECK_STATE_EMBARGO: i32 = 22;
const MON_COND_CHECK_STATE_YAWN: i32 = 23;
const MON_COND_CHECK_STATE_ITEM_CONDITION: i32 = 24;
const MON_COND_CHECK_STATE_ITEM_DETRIMENTAL_EFFECT: i32 = 25;
const MON_COND_CHECK_END: i32 = 26;

// enum SideCondCheckState
const SIDE_COND_CHECK_START: i32 = 0;
const SIDE_COND_CHECK_STATE_FUTURE_SIGHT: i32 = 0;
const SIDE_COND_CHECK_STATE_PERISH_SONG: i32 = 1;
const SIDE_COND_CHECK_STATE_TRICK_ROOM: i32 = 2;

// enum ObedienceCheckResult
const OBEY_CHECK_SUCCESS: i32 = 0;
const OBEY_CHECK_DO_NOTHING: i32 = 1;
const OBEY_CHECK_DIFFERENT_MOVE: i32 = 2;
const OBEY_CHECK_HIT_SELF: i32 = 3;

// enum CheckStatusState
const CHECK_STATUS_START: i32 = 0;
const CHECK_STATUS_STATE_SLEEP: i32 = 1;
const CHECK_STATUS_STATE_FREEZE: i32 = 2;
const CHECK_STATUS_STATE_TRUANT: i32 = 3;
const CHECK_STATUS_STATE_RECHARGING: i32 = 4;
const CHECK_STATUS_STATE_FLINCH: i32 = 5;
const CHECK_STATUS_STATE_DISABLE: i32 = 6;
const CHECK_STATUS_STATE_TAUNT: i32 = 7;
const CHECK_STATUS_STATE_IMPRISON: i32 = 8;
const CHECK_STATUS_STATE_GRAVITY: i32 = 9;
const CHECK_STATUS_STATE_HEAL_BLOCK: i32 = 10;
const CHECK_STATUS_STATE_CONFUSION: i32 = 11;
const CHECK_STATUS_STATE_PARALYSIS: i32 = 12;
const CHECK_STATUS_STATE_ATTRACT: i32 = 13;
const CHECK_STATUS_STATE_BIDE: i32 = 14;
const CHECK_STATUS_STATE_SELF_THAW: i32 = 15;
const CHECK_STATUS_END: i32 = 16;

// enum CheckStatusAction
const CHECK_STATUS_LOOP_BACK: i32 = 0;
const CHECK_STATUS_DISRUPT_MOVE: i32 = 1;
const CHECK_STATUS_GO_TO_SCRIPT: i32 = 2;
const CHECK_STATUS_DONE: i32 = 3;

// enum ImmunityAbilityState
const IMMUNITY_ABILITY_STATE_START: i32 = 0;
const IMMUNITY_ABILITY_STATE_CHECK: i32 = 0;
const IMMUNITY_ABILITY_STATE_END: i32 = 1;

// enum BeforeMoveState
const BEFORE_MOVE_START: i32 = 0;
const BEFORE_MOVE_STATE_QUICK_CLAW: i32 = 0;
const BEFORE_MOVE_STATE_STATUS_DISRUPTION: i32 = 1;
const BEFORE_MOVE_STATE_CHECK_OBEDIENCE: i32 = 2;
const BEFORE_MOVE_STATE_DECREMENT_PP: i32 = 3;
const BEFORE_MOVE_STATE_CHECK_TARGET_EXISTS: i32 = 4;
const BEFORE_MOVE_STATE_CHECK_STOLEN: i32 = 5;
const BEFORE_MOVE_STATE_REDIRECT_TARGET: i32 = 6;

// enum TryMoveState
const TRY_MOVE_START: i32 = 0;
const TRY_MOVE_STATE_CHECK_VALID_TARGET: i32 = 0;
const TRY_MOVE_STATE_TRIGGER_REDIRECTION_ABILITIES: i32 = 1;
const TRY_MOVE_STATE_CHECK_MOVE_HITS: i32 = 2;
const TRY_MOVE_STATE_CHECK_MOVE_HIT_OVERRIDES: i32 = 3;
const TRY_MOVE_STATE_CHECK_TYPE_CHART: i32 = 4;
const TRY_MOVE_STATE_TRIGGER_IMMUNITY_ABILITIES: i32 = 5;
const TRY_MOVE_END: i32 = 6;

// enum AfterMoveMessageState
const AFTER_MOVE_MESSAGE_START: i32 = 0;
const ONE_HIT_CRITICAL: i32 = 0;
const ONE_HIT_STATUS: i32 = 1;
const ONE_HIT_TRIGGER_SECONDARY: i32 = 2;
const ONE_HIT_FORM_CHANGE: i32 = 3;
const ONE_HIT_RAGE: i32 = 4;
const ONE_HIT_TRIGGER_ABILITY: i32 = 5;
const ONE_HIT_EXTRA_FLINCH: i32 = 6;
const MULTI_HIT_CRITICAL: i32 = 0;
const MULTI_HIT_TRIGGER_SECONDARY: i32 = 1;
const MULTI_HIT_FORM_CHANGE: i32 = 2;
const MULTI_HIT_RAGE: i32 = 3;
const MULTI_HIT_TRIGGER_ABILITY: i32 = 4;
const MULTI_HIT_STATUS: i32 = 5;
const MULTI_HIT_EXTRA_FLINCH: i32 = 6;

// enum AfterMoveEffectState
const AFTER_MOVE_EFFECT_START: i32 = 0;
const AFTER_MOVE_EFFECT_TOGGLE_VANISH_FLAG: i32 = 0;
const AFTER_MOVE_EFFECT_SYNCHRONIZE_STATUS: i32 = 1;
const AFTER_MOVE_EFFECT_TRIGGER_SWITCH_IN_EFFECTS: i32 = 2;
const AFTER_MOVE_EFFECT_ATTACKER_ITEM: i32 = 3;
const AFTER_MOVE_EFFECT_DEFENDER_ITEM: i32 = 4;
const AFTER_MOVE_EFFECT_TRIGGER_ITEMS_ON_HIT: i32 = 5;
const AFTER_MOVE_EFFECT_THAW_DEFENDER: i32 = 6;
const AFTER_MOVE_EFFECT_HELD_ITEM_STATUS: i32 = 7;

// enum AfterMoveHitState
const AFTER_MOVE_HIT_STATE_RAGE: i32 = 0;
const AFTER_MOVE_HIT_STATE_SHELL_BELL: i32 = 1;
const AFTER_MOVE_HIT_STATE_LIFE_ORB: i32 = 2;
const AFTER_MOVE_HIT_STATE_END: i32 = 3;

// enum CountAbilityMode (battle_lib.h; consts.rs has only the first value)
const COUNT_ALIVE_BATTLERS_THEIR_SIDE: i32 = 3;
const COUNT_ALIVE_BATTLERS_THEIR_SIDE_FLAG: i32 = 4;
const COUNT_ALIVE_BATTLERS: i32 = 8;
const COUNT_ALIVE_BATTLERS_EXCEPT_ME: i32 = 9;

/// `RANGE_MY_SIDE` (constants/battle/moves.h).
const RANGE_MY_SIDE: i32 = RANGE_SINGLE_TARGET_SPECIAL | RANGE_USER | RANGE_FIELD | RANGE_USER_OR_ALLY;

/// `HitRateByStage` (data/hit_rate_stages.h): numerator, denominator.
const HIT_RATE_BY_STAGE: [(u8, u8); 13] = [
    (33, 100),
    (36, 100),
    (43, 100),
    (50, 100),
    (60, 100),
    (75, 100),
    (1, 1),
    (133, 100),
    (166, 100),
    (2, 1),
    (233, 100),
    (133, 50),
    (3, 1),
];

/// `LowestBit` (pokemon.c).
fn lowest_bit(flag: u32) -> i32 {
    let mut mask: u32 = 1;
    let mut i = 0;
    while i < 32 {
        if flag & mask != 0 {
            break;
        }
        mask <<= 1;
        i += 1;
    }
    i
}

/// `TrainerInfo_BadgeCount` (trainer_info.c).
fn trainer_info_badge_count(info: &TrainerInfo) -> i32 {
    let mut count = 0;
    let mut mask = info.badge_mask as u32;
    while mask != 0 {
        if mask & 1 != 0 {
            count += 1;
        }
        mask >>= 1;
    }
    count
}

impl<'e> Battle<'e> {
    // --- Local helpers -------------------------------------------------------------------------

    /// `MOVE_DATA(move)`.
    #[inline]
    fn sv_move_data(&self, mv: u32) -> MoveTable {
        self.ctx.ai_context.move_table[mv as usize]
    }

    /// `CURRENT_MOVE_DATA`.
    #[inline]
    fn sv_current_move_data(&self) -> MoveTable {
        self.ctx.ai_context.move_table[self.ctx.move_cur as usize]
    }

    /// `NO_CLOUD_NINE` (battle/common.h).
    fn sv_no_cloud_nine(&mut self) -> bool {
        self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) == 0
            && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) == 0
    }

    /// `BattleController_EmitSetAlertMessage` plus the client's answer: the buffer is cleared, and
    /// both the player's client (once the message is printed) and the AI's (at once) answer with
    /// `BattleController_EmitAlertMessageAck` (`BATTLE_COMMAND_SETUP_UI`). The message is display.
    fn emit_set_alert_message(&mut self, battler: i32) {
        self.battle_io_clear_buffer(battler);
        let b = battler as usize & 3;
        // SendMessage(COMM_RECIPIENT_SERVER, ...) copies only into an empty buffer.
        if self.ctx.io_buffer[b][0] == 0 {
            self.ctx.io_buffer[b][..4].copy_from_slice(&BATTLE_COMMAND_SETUP_UI.to_le_bytes());
        }
    }

    /// `BattleSystem_Record` (battle_system.c): the recorded input itself is not kept, only the
    /// write position in `BattleSystem`.
    fn battle_system_record(&mut self, battler: i32, action: u8) {
        let b = battler as usize & 3;
        if self.bs.tail.battle_status_mask & u::BATTLE_STATUS_RECORDING == 0 && self.bs.tail.recording_ack_pos[b] < 0x400 {
            self.bs.tail.recording_ack_pos[b] += 1;
        }
    }

    /// `BattleSystem_SetStopRecording` + `BattleSystem_IsRecordingStopped`: only reached while
    /// playing back a recorded battle.
    fn stop_recording(&mut self) -> ! {
        self.unsupported("stopping the playback of a recorded battle")
    }

    // --- The C file ------------------------------------------------------------------------------

    /// `BattleControllerPlayer_CheckMoveHit` (battle_controller_player.c:217).
    pub fn battle_controller_player_check_move_hit(&mut self, attacker: i32, defender: i32, move_: i32) {
        self.battle_controller_player_check_move_hit_accuracy(attacker, defender, move_);
        self.battle_controller_player_check_move_hit_overrides(attacker, defender, move_);
    }

    /// `BattleControllerPlayer_InitBattleMons` (battle_controller_player.c:223).
    pub(crate) fn battle_controller_player_init_battle_mons(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();
        for i in 0..max_battlers {
            let slot = self.ctx.selected_party_slot[i as usize] as i32;
            self.battle_system_init_battle_mon(i, slot);
        }

        self.ctx.hp_temp = self.ctx.battle_mons[BATTLER_THEM as usize].cur_hp as i16;
        self.ctx.command = BATTLE_CONTROL_START_ENCOUNTER;
    }

    /// `BattleControllerPlayer_StartEncounter` (battle_controller_player.c:234).
    pub(crate) fn battle_controller_player_start_encounter(&mut self) {
        self.load_subseq(subscript_start_encounter);
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_TRAINER_MESSAGE;
    }

    /// `BattleControllerPlayer_TrainerMessage` (battle_controller_player.c:241).
    pub(crate) fn battle_controller_player_trainer_message(&mut self) {
        if self.battle_system_check_trainer_message() {
            self.load_subseq(subscript_trainer_message);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_SHOW_BATTLE_MON;
        } else {
            self.ctx.command = BATTLE_CONTROL_SHOW_BATTLE_MON;
        }

        self.battle_system_sort_mon_speed_order();
    }

    /// `BattleControllerPlayer_ShowBattleMon` (battle_controller_player.c:254).
    pub(crate) fn battle_controller_player_show_battle_mon(&mut self) {
        let next_seq = self.battle_system_trigger_effect_on_switch();

        if next_seq != 0 {
            self.load_subseq(next_seq);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        } else {
            self.battle_system_sort_mon_speed_order();
            // display: BattleSystem_ShowStopPlaybackButton
            self.ctx.command = BATTLE_CONTROL_INIT_COMMAND_SELECTION;
        }
    }

    /// `BattleControllerPlayer_InitCommandSelection` (battle_controller_player.c:269).
    pub(crate) fn battle_controller_player_init_command_selection(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        for i in 0..max_battlers as usize {
            self.ctx.cur_command_state[i] = 0;
            self.ctx.battle_mons[i].move_effects_temp = self.ctx.battle_mons[i].move_effects_mask;
            self.ctx.recorded_command_flags[i] = 0;
        }

        self.battle_system_set_command_selection_flags(0);
        // display: BattleSystem_LoadFightOverlay(battleSys, TRUE)

        self.ctx.command = BATTLE_CONTROL_COMMAND_SELECTION_INPUT;
    }

    /// `SingleControllerForSide` (battle_controller_player.c:307).
    pub(crate) fn single_controller_for_side(&mut self, battler: i32, side: i32) -> bool {
        battler == side + 2 && self.ctx.cur_command_state[side as usize] as i32 != COMMAND_SELECTION_END
    }

    /// `BattleController_EmitSetCommandSelection`: the game's function clears the I/O buffer first
    /// (`BattleIO_ClearBuffer`), which `client_set_command_selection` does not do.
    fn emit_set_command_selection(&mut self, battler: i32, party_slot: i32) {
        self.battle_io_clear_buffer(battler);
        self.client_set_command_selection(battler, party_slot);
    }

    /// `BattleControllerPlayer_CommandSelectionInput` (battle_controller_player.c:312).
    pub(crate) fn battle_controller_player_command_selection_input(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();
        let battle_type = self.battle_system_get_battle_type() as i32;
        let mut battlers_done = 0;
        let mut msg = BattleMessage::default();

        for i in 0..max_battlers {
            let iu = i as usize;
            // The switch's value; a fall-through moves on to the next case.
            let mut case = self.ctx.cur_command_state[iu] as i32;
            loop {
                match case {
                    COMMAND_SELECTION_INIT => {
                        // No need to reinitialize if the same controller acts for both battlers on a side.
                        if (battle_type as u32 & u::BATTLE_TYPE_DOUBLES) != 0
                            && (battle_type as u32 & u::BATTLE_TYPE_2vs2) == 0
                            && (self.single_controller_for_side(i, BATTLE_SIDE_PLAYER) || self.single_controller_for_side(i, BATTLE_SIDE_ENEMY))
                        {
                            break;
                        }

                        if self.ctx.battlers_switching_mask as u32 & flag_index(i) != 0 {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                            self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;
                            break;
                        } else if !self.battler_can_pick_command(i) {
                            self.ctx.turn_flags[iu].set_pp_decremented(1);
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                            self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_FIGHT as u32;
                            break;
                        }

                        // Don't let slow AI processing delay the player from picking their action for the turn
                        if self.battler_data_get_boot_state(i) as i32 == BATTLER_BOOT_STATE_AI || self.ctx.total_turns != 0 {
                            let slot = self.ctx.selected_party_slot[iu] as i32;
                            self.emit_set_command_selection(i, slot);
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_SELECT as u8;
                        } else {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_SELECT2 as u8;
                        }

                        break;
                    }

                    COMMAND_SELECTION_SELECT2 => {
                        let mut j = 0;
                        while j < max_battlers {
                            if j == i || self.battler_data_get_boot_state(j) as i32 != BATTLER_BOOT_STATE_AI {
                                j += 1;
                                continue;
                            }

                            if self.ctx.cur_command_state[j as usize] as i32 != COMMAND_SELECTION_END {
                                break;
                            }
                            j += 1;
                        }

                        if j == max_battlers {
                            let slot = self.ctx.selected_party_slot[iu] as i32;
                            self.emit_set_command_selection(i, slot);
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_SELECT as u8;
                        } else {
                            break;
                        }
                        case = COMMAND_SELECTION_SELECT; // fall-through
                    }

                    COMMAND_SELECTION_SELECT => {
                        if self.battle_context_io_buffer_val(i) != 0 {
                            self.ctx.battler_actions[iu][BATTLE_ACTION_SELECTED_COMMAND as usize] = self.ctx.io_buffer[iu][0] as u32;

                            if battle_type as u32 & u::BATTLE_TYPE_PAL_PARK != 0 {
                                match self.battle_context_io_buffer_val(i) as i32 {
                                    PLAYER_INPUT_PAL_PARK_BALL => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = BATTLE_CONTROL_FIGHT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_SAFARI_BALL as u32;
                                    }
                                    PLAYER_INPUT_PAL_PARK_RUN => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = BATTLE_CONTROL_FIGHT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_RUN as u32;
                                    }
                                    _ => {}
                                }

                                break;
                            } else if battle_type as u32 & u::BATTLE_TYPE_SAFARI != 0 {
                                match self.battle_context_io_buffer_val(i) as i32 {
                                    PLAYER_INPUT_SAFARI_BALL => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_SAFARI_BALL as u32;
                                    }
                                    PLAYER_INPUT_SAFARI_BAIT => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_SAFARI_BAIT as u32;
                                    }
                                    PLAYER_INPUT_SAFARI_ROCK => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_SAFARI_ROCK as u32;
                                    }
                                    PLAYER_INPUT_SAFARI_RUN => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_RUN as u32;
                                    }
                                    PLAYER_INPUT_SAFARI_WAIT => {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_SAFARI_WAIT as u32;
                                    }
                                    _ => {}
                                }

                                break;
                            }

                            if self.battle_context_io_buffer_val(i) as i32 != PLAYER_INPUT_CANCEL {
                                self.ctx.recorded_command_flags[iu] |= RECORDED_CMD_FLAG_ACTION as u8;
                            }

                            match self.battle_context_io_buffer_val(i) as i32 {
                                PLAYER_INPUT_FIGHT => {
                                    if self.battle_system_check_invalid_moves(i, 0, CHECK_INVALID_ALL) == STRUGGLING_ALL {
                                        // Don't let the player select a move if they are out of PP on all moves
                                        self.ctx.turn_flags[iu].set_struggling(1);

                                        if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING != 0 {
                                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        } else {
                                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                            self.ctx.next_command_state[iu] = COMMAND_SELECTION_STRUGGLE_MESSAGE as u8;
                                        }
                                    } else if self.ctx.battle_mons[iu].move_effects_data.encored_move != 0 {
                                        // Don't let the player select a move if they are under the effect of Encore
                                        self.ctx.move_slot[iu] = self.ctx.battle_mons[iu].move_effects_data.encored_move_slot;
                                        self.ctx.move_selected[iu] = self.ctx.battle_mons[iu].move_effects_data.encored_move;
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_TEMP_VALUE as usize] = 0;

                                        if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING != 0 {
                                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        } else {
                                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_CLEAR_TOUCH_SCREEN as u8;
                                            self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                        }
                                    } else {
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_MOVE_SELECT_INIT as u8;
                                    }

                                    self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_FIGHT as u32;
                                }

                                PLAYER_INPUT_ITEM => {
                                    if self.battle_system_get_battle_type() & u::BATTLE_TYPE_FRONTIER_LINK != 0 {
                                        msg.id = 593; // "Items can't be used here."
                                        msg.tags = TAG_NONE as u8;
                                        self.emit_set_alert_message(i);

                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ALERT_MESSAGE_WAIT as u8;
                                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                                    } else {
                                        self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_ITEM as u32;
                                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ITEM_SELECT_INIT as u8;
                                    }
                                }

                                PLAYER_INPUT_PARTY => {
                                    self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_PARTY as u32;
                                    self.ctx.cur_command_state[iu] = COMMAND_SELECTION_PARTY_SELECT_INIT as u8;
                                }

                                PLAYER_INPUT_RUN => {
                                    self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_RUN as u32;
                                    self.ctx.cur_command_state[iu] = COMMAND_SELECTION_RUN_SELECT_INIT as u8;
                                }

                                PLAYER_INPUT_CANCEL => {
                                    if battle_type as u32 & u::BATTLE_TYPE_LINK != 0 {
                                        // display: BattleController_EmitStopGaugeAnimation
                                        self.ctx.cur_command_state[iu] = BATTLE_CONTROL_GET_BATTLE_MON as u8;
                                        let partner = self.battle_system_get_partner(i);
                                        self.ctx.cur_command_state[partner as usize] = BATTLE_CONTROL_GET_BATTLE_MON as u8;
                                    } else if (battle_type as u32 & u::BATTLE_TYPE_DOUBLES) != 0 && i == BATTLER_PLAYER_2 {
                                        // display: BattleController_EmitStopGaugeAnimation
                                        self.ctx.cur_command_state[BATTLER_PLAYER_1 as usize] = BATTLE_CONTROL_GET_BATTLE_MON as u8;
                                        self.ctx.cur_command_state[BATTLER_PLAYER_2 as usize] = BATTLE_CONTROL_GET_BATTLE_MON as u8;
                                    }
                                }

                                _ => {}
                            }
                        }
                        break;
                    }

                    COMMAND_SELECTION_MOVE_SELECT_INIT => {
                        self.client_show_move_select_menu(i);
                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_MOVE_SELECT as u8;
                        case = COMMAND_SELECTION_MOVE_SELECT; // fall-through
                    }

                    COMMAND_SELECTION_MOVE_SELECT => {
                        if self.battle_context_io_buffer_val(i) as i32 == PLAYER_INPUT_CANCEL {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                        } else if self.battle_context_io_buffer_val(i) != 0 {
                            let io = self.ctx.io_buffer[iu][0] as i32;
                            if io - 1 == 4 {
                                self.ctx.battler_actions[iu][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_RUN as u32;
                                self.ctx.cur_command_state[iu] = COMMAND_SELECTION_RUN_SELECT_INIT as u8;
                                break;
                            } else if !self.battle_system_can_use_move(i, io - 1, &mut msg) {
                                if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING != 0 {
                                    self.stop_recording();
                                } else {
                                    self.emit_set_alert_message(i);
                                    self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ALERT_MESSAGE_WAIT as u8;
                                    self.ctx.next_command_state[iu] = COMMAND_SELECTION_MOVE_SELECT_INIT as u8;
                                }
                            } else {
                                self.ctx.battler_actions[iu][2] = self.ctx.io_buffer[iu][0] as u32;
                                self.ctx.move_slot[iu] = (self.ctx.io_buffer[iu][0] as i32 - 1) as u16;
                                self.ctx.move_selected[iu] = self.ctx.battle_mons[iu].moves[self.ctx.move_slot[iu] as usize];
                                self.ctx.cur_command_state[iu] = COMMAND_SELECTION_TARGET_SELECT_INIT as u8;
                                self.ctx.recorded_command_flags[iu] |= RECORDED_CMD_FLAG_TARGET as u8;
                            }
                        }
                        break;
                    }

                    COMMAND_SELECTION_TARGET_SELECT_INIT => {
                        let mut target = 0;
                        let move_slot = self.ctx.move_slot[iu] as i32;
                        let mut action1 = self.ctx.battler_actions[iu][1];
                        let must = self.battle_controller_player_must_select_target(i as u8, battle_type as u32, &mut target, move_slot, &mut action1);
                        self.ctx.battler_actions[iu][1] = action1;
                        if must {
                            self.client_show_target_select_menu(i, target);
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_TARGET_SELECT as u8;
                        } else {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_TARGET_SELECT => {
                        if self.battle_context_io_buffer_val(i) as i32 == PLAYER_INPUT_CANCEL {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_MOVE_SELECT_INIT as u8;
                        } else if self.battle_context_io_buffer_val(i) != 0 {
                            self.ctx.battler_actions[iu][1] = (self.ctx.io_buffer[iu][0] as i32 - 1) as u32;
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;

                            self.ctx.recorded_command_flags[iu] |= RECORDED_CMD_FLAG_MOVE_SLOT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_ITEM_SELECT_INIT => {
                        self.client_show_bag_menu(i);
                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ITEM_SELECT as u8;
                        case = COMMAND_SELECTION_ITEM_SELECT; // fall-through
                    }

                    COMMAND_SELECTION_ITEM_SELECT => {
                        if self.battle_context_io_buffer_val(i) as i32 == PLAYER_INPUT_CANCEL {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                        } else if self.battle_context_io_buffer_val(i) != 0 {
                            // u32 *data = &battleCtx->ioBuffer[i][0];
                            let b = &self.ctx.io_buffer[iu];
                            let data = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                            self.ctx.battler_actions[iu][BATTLE_ACTION_TEMP_VALUE as usize] = data;
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_PARTY_SELECT_INIT => {
                        let mut doubles_selection = 6;
                        let can_switch = self.battler_is_trapped(i) as i32;

                        // Check the partner's selection in a double battle
                        let bt = self.battle_system_get_battler_type(i) as i32;
                        if (bt == BATTLER_TYPE_PLAYER_SIDE_SLOT_2 || bt == BATTLER_TYPE_ENEMY_SIDE_SLOT_2)
                            && (battle_type == BATTLE_TYPE_TRAINER_DOUBLES
                                || battle_type == BATTLE_TYPE_LINK_DOUBLES
                                || battle_type == BATTLE_TYPE_FRONTIER_DOUBLES
                                || (battle_type == BATTLE_TYPE_TAG_DOUBLES && bt == BATTLER_TYPE_PLAYER_SIDE_SLOT_2))
                        {
                            let partner = self.battle_system_get_partner(i);

                            if self.ctx.battler_actions[partner as usize][BATTLE_ACTION_PICK_COMMAND as usize] == BATTLE_CONTROL_PARTY as u32 {
                                doubles_selection = self.ctx.battler_actions[partner as usize][2] as i32;
                            }
                        }

                        self.client_show_party_menu(i, 0, can_switch, doubles_selection);
                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_PARTY_SELECT as u8;
                        case = COMMAND_SELECTION_PARTY_SELECT; // fall-through
                    }

                    COMMAND_SELECTION_PARTY_SELECT => {
                        if self.battle_context_io_buffer_val(i) as i32 == PLAYER_INPUT_CANCEL {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                        } else if self.battle_context_io_buffer_val(i) != 0 {
                            let v = self.ctx.io_buffer[iu][0] as i32 - 1;
                            self.ctx.battler_actions[iu][BATTLE_ACTION_TEMP_VALUE as usize] = v as u32;
                            self.ctx.switched_party_slot[iu] = v as u8;
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_RUN_SELECT_INIT => {
                        if battle_type as u32 & u::BATTLE_TYPE_FRONTIER != 0 {
                            // "Would you like to forfeit the match and quit now?"
                            self.client_show_yes_no_menu(i, 955, 0, 0, 0);
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_RUN_SELECT as u8;
                        } else if (battle_type as u32 & u::BATTLE_TYPE_TRAINER) != 0 && (battle_type as u32 & u::BATTLE_TYPE_LINK) == 0 {
                            if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING != 0 {
                                self.stop_recording();
                            } else {
                                msg.tags = 0;
                                msg.id = 793;
                                self.emit_set_alert_message(i);

                                self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ALERT_MESSAGE_WAIT as u8;
                                self.ctx.next_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                            }
                        } else if self.battler_is_trapped_msg(i, &mut msg) {
                            if self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_RECORDING != 0 {
                                self.stop_recording();
                            } else {
                                self.emit_set_alert_message(i);
                                self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ALERT_MESSAGE_WAIT as u8;
                                self.ctx.next_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                            }
                        } else {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_RUN_SELECT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_RUN_SELECT => {
                        if battle_type as u32 & u::BATTLE_TYPE_FRONTIER != 0 {
                            if self.battle_context_io_buffer_val(i) != 0 {
                                if self.battle_context_io_buffer_val(i) as i32 == PLAYER_INPUT_CANCEL {
                                    self.ctx.cur_command_state[iu] = COMMAND_SELECTION_INIT as u8;
                                } else {
                                    self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                                }
                            }
                        } else {
                            self.ctx.cur_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                        }

                        if (battle_type as u32 & u::BATTLE_TYPE_DOUBLES) != 0
                            && (battle_type as u32 & u::BATTLE_TYPE_2vs2) == 0
                            && self.ctx.cur_command_state[iu] as i32 == COMMAND_SELECTION_WAIT
                        {
                            let partner = self.battle_system_get_partner(i);
                            self.ctx.cur_command_state[partner as usize] = COMMAND_SELECTION_WAIT as u8;
                        }
                        break;
                    }

                    COMMAND_SELECTION_WAIT => {
                        // display: BattleController_EmitStopGaugeAnimation, the link wait message
                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_END as u8;
                        case = COMMAND_SELECTION_END; // fall-through
                    }

                    COMMAND_SELECTION_END => {
                        battlers_done += 1;
                        break;
                    }

                    COMMAND_SELECTION_ALERT_MESSAGE_WAIT => {
                        if self.battle_context_io_buffer_val(i) != 0 {
                            self.battle_io_clear_buffer(i);
                            self.ctx.cur_command_state[iu] = self.ctx.next_command_state[iu];
                        }
                        break;
                    }

                    COMMAND_SELECTION_STRUGGLE_MESSAGE => {
                        msg.tags = TAG_NICKNAME as u8;
                        msg.id = 608; // "{0} has no moves left!"
                        msg.params[0] = self.battle_system_nickname_tag(i);
                        self.emit_set_alert_message(i);

                        self.ctx.cur_command_state[iu] = COMMAND_SELECTION_ALERT_MESSAGE_WAIT as u8;
                        self.ctx.next_command_state[iu] = COMMAND_SELECTION_WAIT as u8;
                        break;
                    }

                    COMMAND_SELECTION_CLEAR_TOUCH_SCREEN => {
                        // display: BattleController_EmitClearTouchScreen
                        self.ctx.cur_command_state[iu] = self.ctx.next_command_state[iu];
                        break;
                    }

                    _ => break,
                }
            }
        }

        if battlers_done == max_battlers {
            self.battle_system_record_command();
            // display: BattleSystem_LoadFightOverlay(battleSys, FALSE)

            self.ctx.command = BATTLE_CONTROL_CALC_TURN_ORDER;
            for i in 0..max_battlers {
                if self.ctx.battler_actions[i as usize][BATTLE_ACTION_PICK_COMMAND as usize] == BATTLE_CONTROL_PARTY as u32 {
                    let slot = self.ctx.switched_party_slot[i as usize] as i32;
                    self.battle_system_switch_slots(i, slot);
                }
            }
        }
    }

    /// `BattleControllerPlayer_CalcTurnOrder` (battle_controller_player.c:707).
    pub(crate) fn battle_controller_player_calc_turn_order(&mut self) {
        let mut battler: i32 = 0;
        let max_battlers = self.battle_system_get_max_battlers();
        let battle_type = self.battle_system_get_battle_type();
        let mut order: i32 = 0;
        let sel = BATTLE_ACTION_SELECTED_COMMAND as usize;

        if battle_type & (u::BATTLE_TYPE_SAFARI | u::BATTLE_TYPE_PAL_PARK) != 0 {
            // The player always acts before a wild mon encountered in the Safari Zone or the Pal Park.
            battler = 0;
            while battler < max_battlers {
                self.ctx.battler_action_order[battler as usize] = battler as u8;
                battler += 1;
            }
        } else {
            if battle_type & u::BATTLE_TYPE_LINK != 0 {
                // Check if any battler decided to forfeit. If so, break out and process the forfeit first.
                battler = 0;
                while battler < max_battlers {
                    if self.ctx.battler_actions[battler as usize][sel] == PLAYER_INPUT_RUN as u32 {
                        order = 5;
                        break;
                    }
                    battler += 1;
                }
            } else {
                // If the player decided to Run using either of their mons, process that first.
                if self.ctx.battler_actions[BATTLER_PLAYER_1 as usize][sel] == PLAYER_INPUT_RUN as u32 {
                    battler = BATTLER_PLAYER_1;
                    order = 5;
                }

                if self.ctx.battler_actions[BATTLER_PLAYER_2 as usize][sel] == PLAYER_INPUT_RUN as u32 {
                    battler = BATTLER_PLAYER_2;
                    order = 5;
                }
            }

            if order == 5 {
                self.ctx.battler_action_order[0] = battler as u8;
                order = 1;

                // All other battlers should be defaulted to a position after the one running/forfeiting.
                for i in 0..max_battlers {
                    if i != battler {
                        self.ctx.battler_action_order[order as usize] = i as u8;
                        order += 1;
                    }
                }
            } else {
                // Items and switching are processed next.
                for battler in 0..max_battlers {
                    let c = self.ctx.battler_actions[battler as usize][sel];
                    if c == PLAYER_INPUT_ITEM as u32 || c == PLAYER_INPUT_PARTY as u32 {
                        self.ctx.battler_action_order[order as usize] = battler as u8;
                        order += 1;
                    }
                }

                // Fight is always processed last.
                for battler in 0..max_battlers {
                    let c = self.ctx.battler_actions[battler as usize][sel];
                    if c != PLAYER_INPUT_ITEM as u32 && c != PLAYER_INPUT_PARTY as u32 {
                        self.ctx.battler_action_order[order as usize] = battler as u8;
                        order += 1;
                    }
                }

                // Reorder battlers that chose to Fight according to their speed and priority.
                for i in 0..max_battlers - 1 {
                    for j in i + 1..max_battlers {
                        let battler1 = self.ctx.battler_action_order[i as usize] as i32;
                        let battler2 = self.ctx.battler_action_order[j as usize] as i32;

                        if self.ctx.battler_actions[battler1 as usize][sel] == self.ctx.battler_actions[battler2 as usize][sel] {
                            let skip_priority = self.ctx.battler_actions[battler1 as usize][sel] != PLAYER_INPUT_FIGHT as u32;
                            if self.battle_system_compare_battler_speed(battler1, battler2, skip_priority) != 0 {
                                self.ctx.battler_action_order[i as usize] = battler2 as u8;
                                self.ctx.battler_action_order[j as usize] = battler1 as u8;
                            }
                        }
                    }
                }
            }
        }

        self.ctx.command = BATTLE_CONTROL_CHECK_PRE_MOVE_ACTIONS;
    }

    /// `BattleControllerPlayer_CheckPreMoveActions` (battle_controller_player.c:803).
    pub(crate) fn battle_controller_player_check_pre_move_actions(&mut self) {
        let mut state = STATE_PROCESSING;
        let max_battlers = self.battle_system_get_max_battlers();

        loop {
            match self.ctx.turn_start_check_state {
                PRE_MOVE_ACTION_STATE_TIGHTEN_FOCUS => {
                    while self.ctx.turn_start_check_temp < max_battlers {
                        let battler = self.ctx.battler_action_order[self.ctx.turn_start_check_temp as usize] as i32;

                        if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
                            self.ctx.turn_start_check_temp += 1;
                            continue;
                        }

                        self.ctx.turn_start_check_temp += 1;

                        if self.ctx.battle_mons[battler as usize].status & u::MON_CONDITION_SLEEP == 0
                            && self.battler_selected_move(battler) as i32 == MOVE_FOCUS_PUNCH
                            && !self.battler_check_truant(battler)
                            && self.ctx.turn_flags[battler as usize].struggling() == 0
                        {
                            // display: BattleController_EmitClearMessageBox
                            self.ctx.msg_battler_temp = battler;

                            self.load_subseq(subscript_tighten_focus);
                            self.ctx.command_next = self.ctx.command;
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                            return;
                        }
                    }

                    self.ctx.turn_start_check_temp = 0;
                    self.ctx.turn_start_check_state += 1;
                }

                PRE_MOVE_ACTION_STATE_CHECK_RAGE_FLAG => {
                    for battler in 0..max_battlers {
                        if self.ctx.battle_mons[battler as usize].status_volatile & u::VOLATILE_CONDITION_RAGE != 0
                            && self.battler_selected_move(battler) as i32 != MOVE_RAGE
                        {
                            // bug: clears every volatile status except rage
                            self.ctx.battle_mons[battler as usize].status_volatile &= u::VOLATILE_CONDITION_RAGE;
                        }
                    }

                    self.ctx.turn_start_check_state += 1;
                }

                PRE_MOVE_ACTION_STATE_SPEED_RNG => {
                    for battler in 0..MAX_BATTLERS as usize {
                        self.ctx.speed_rand[battler] = self.rand_next("BattleControllerPlayer_CheckPreMoveActions");
                    }

                    self.ctx.turn_start_check_state += 1;
                }

                PRE_MOVE_ACTION_END => {
                    self.ctx.turn_start_check_state = 0;
                    state = STATE_DONE;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("pre-move action state {s}")),
            }
            if state != STATE_PROCESSING {
                break;
            }
        }

        if state == STATE_DONE {
            self.ctx.command = BATTLE_CONTROL_BRANCH_ACTIONS;
        }
    }

    /// `BattleControllerPlayer_BranchActions` (battle_controller_player.c:873).
    pub(crate) fn battle_controller_player_branch_actions(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        if self.battle_system_is_recording_stopped() {
            return;
        }

        self.ctx.waiting_battlers = 0;
        for i in 0..max_battlers as usize {
            if self.ctx.battler_actions[i][BATTLE_ACTION_PICK_COMMAND as usize] != BATTLE_CONTROL_MOVE_END as u32 {
                self.ctx.waiting_battlers += 1;
            }
        }

        self.battle_system_sort_mon_speed_order();
        if self.ctx.turn_order_counter == max_battlers {
            self.ctx.turn_order_counter = 0;
            self.ctx.command = BATTLE_CONTROL_CHECK_FIELD_CONDITIONS;
        } else {
            let b = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as usize;
            self.ctx.command = self.ctx.battler_actions[b][BATTLE_ACTION_PICK_COMMAND as usize] as i32;
        }
    }

    /// `PrepareSubroutineSequence` (battle_controller_player.c:917).
    pub(crate) fn prepare_subroutine_sequence(&mut self, script: i32) {
        self.load_subseq(script);
        self.ctx.command_next = self.ctx.command;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
    }

    /// `StepFieldConditionCheck` (battle_controller_player.c:924).
    pub(crate) fn step_field_condition_check(&mut self, state: i32) {
        if state == STATE_PROCESSING {
            self.ctx.field_condition_check_state += 1;
            self.ctx.field_condition_check_temp = 0;
        }
    }

    /// The Reflect / Light Screen / Mist / Safeguard cases of `CheckFieldConditions`: the side
    /// condition's `--turns == 0` on its 3-bit field.
    fn field_screen_case(&mut self, state: &mut i32, mask: u32, which: u8) {
        while self.ctx.field_condition_check_temp < NUM_BATTLE_SIDES {
            let side = self.ctx.field_condition_check_temp;
            let su = side as usize;

            if self.ctx.side_conditions_mask[su] & mask != 0 && {
                let sc = &mut self.ctx.side_conditions[su];
                match which {
                    0 => {
                        sc.set_reflect_turns(sc.reflect_turns().wrapping_sub(1));
                        sc.reflect_turns() == 0
                    }
                    1 => {
                        sc.set_light_screen_turns(sc.light_screen_turns().wrapping_sub(1));
                        sc.light_screen_turns() == 0
                    }
                    2 => {
                        sc.set_mist_turns(sc.mist_turns().wrapping_sub(1));
                        sc.mist_turns() == 0
                    }
                    _ => {
                        sc.set_safeguard_turns(sc.safeguard_turns().wrapping_sub(1));
                        sc.safeguard_turns() == 0
                    }
                }
            } {
                self.ctx.side_conditions_mask[su] &= !mask;
                match which {
                    0 => {
                        self.ctx.msg_move_temp = MOVE_REFLECT;
                        self.prepare_subroutine_sequence(subscript_move_effect_end);
                    }
                    1 => {
                        self.ctx.msg_move_temp = MOVE_LIGHT_SCREEN;
                        self.prepare_subroutine_sequence(subscript_move_effect_end);
                    }
                    2 => {
                        self.ctx.msg_move_temp = MOVE_MIST;
                        self.prepare_subroutine_sequence(subscript_move_effect_end);
                    }
                    _ => {
                        self.ctx.msg_battler_temp = self.ctx.side_conditions[su].safeguard_user() as i32;
                        self.prepare_subroutine_sequence(subscript_safeguard_end);
                    }
                }
                self.ctx.msg_battler_temp = self.battle_system_side_to_battler(side);
                *state = STATE_BREAK_OUT;
            }

            self.ctx.field_condition_check_temp += 1;
            if *state != 0 {
                break;
            }
        }

        self.step_field_condition_check(*state);
    }

    /// The weather cases of `CheckFieldConditions`.
    fn field_weather_case(&mut self, state: &mut i32, cond: u32, perm: u32, msg_id: u16, end_script: i32, anim: i32) {
        if self.ctx.field_conditions_mask & cond != 0 {
            if self.ctx.field_conditions_mask & perm != 0 {
                self.ctx.msg_buffer.id = msg_id;
                self.ctx.msg_buffer.tags = TAG_NONE as u8;

                self.prepare_subroutine_sequence(subscript_weather_continues);
            } else {
                self.ctx.field_conditions.weather_turns = self.ctx.field_conditions.weather_turns.wrapping_sub(1);
                if self.ctx.field_conditions.weather_turns == 0 {
                    self.prepare_subroutine_sequence(end_script);
                } else {
                    self.ctx.msg_buffer.id = msg_id;
                    self.ctx.msg_buffer.tags = TAG_NONE as u8;

                    self.prepare_subroutine_sequence(subscript_weather_continues);
                }
            }

            self.ctx.script_temp = anim;
            *state = STATE_BREAK_OUT;
        }

        self.ctx.field_condition_check_state += 1;
    }

    /// `BattleControllerPlayer_CheckFieldConditions` (battle_controller_player.c:932).
    pub(crate) fn battle_controller_player_check_field_conditions(&mut self) {
        let mut state = STATE_PROCESSING;
        let max_battlers = self.battle_system_get_max_battlers();

        loop {
            // Explicit `== TRUE` is needed to match on these
            let cmd = self.ctx.command;
            if self.battle_controller_player_any_fainted(cmd, cmd, true)
                || {
                    let cmd = self.ctx.command;
                    self.battle_controller_player_any_exp_payout(cmd, cmd)
                }
                || self.battle_controller_player_check_battle_over()
            {
                return;
            }

            match self.ctx.field_condition_check_state {
                FIELD_COND_CHECK_STATE_REFLECT => self.field_screen_case(&mut state, u::SIDE_CONDITION_REFLECT, 0),
                FIELD_COND_CHECK_STATE_LIGHT_SCREEN => self.field_screen_case(&mut state, u::SIDE_CONDITION_LIGHT_SCREEN, 1),
                FIELD_COND_CHECK_STATE_MIST => self.field_screen_case(&mut state, u::SIDE_CONDITION_MIST, 2),
                FIELD_COND_CHECK_STATE_SAFEGUARD => self.field_screen_case(&mut state, u::SIDE_CONDITION_SAFEGUARD, 3),

                FIELD_COND_CHECK_STATE_TAILWIND | FIELD_COND_CHECK_STATE_LUCKY_CHANT => {
                    let tailwind = self.ctx.field_condition_check_state == FIELD_COND_CHECK_STATE_TAILWIND;
                    let (mask, dec, script) = if tailwind {
                        (u::SIDE_CONDITION_TAILWIND, u::SIDE_CONDITION_TAILWIND_SHIFT, subscript_tailwind_end)
                    } else {
                        (u::SIDE_CONDITION_LUCKY_CHANT, u::SIDE_CONDITION_LUCKY_CHANT_SHIFT, subscript_lucky_chant_end)
                    };
                    while self.ctx.field_condition_check_temp < NUM_BATTLE_SIDES {
                        let side = self.ctx.field_condition_check_temp;
                        let su = side as usize;

                        if self.ctx.side_conditions_mask[su] & mask != 0 {
                            self.ctx.side_conditions_mask[su] = self.ctx.side_conditions_mask[su].wrapping_sub(dec);

                            if self.ctx.side_conditions_mask[su] & mask == 0 {
                                self.prepare_subroutine_sequence(script);
                                self.ctx.msg_battler_temp = self.battle_system_side_to_battler(side);
                                state = STATE_BREAK_OUT;
                            }
                        }

                        self.ctx.field_condition_check_temp += 1;
                        if state != 0 {
                            break;
                        }
                    }

                    self.step_field_condition_check(state);
                }

                FIELD_COND_CHECK_STATE_WISH => {
                    while self.ctx.field_condition_check_temp < max_battlers {
                        // actually a battler, but must reuse side var to match
                        let side = self.ctx.mon_speed_order[self.ctx.field_condition_check_temp as usize] as i32;
                        let su = side as usize;

                        if self.ctx.field_conditions.wish_turns[su] != 0
                            && {
                                self.ctx.field_conditions.wish_turns[su] = self.ctx.field_conditions.wish_turns[su].wrapping_sub(1);
                                self.ctx.field_conditions.wish_turns[su] == 0
                            }
                            && self.ctx.battle_mons[su].cur_hp != 0
                        {
                            self.ctx.msg_battler_temp = side;

                            self.ctx.msg_buffer.tags = TAG_NICKNAME as u8;
                            self.ctx.msg_buffer.id = 533; // "{0}'s wish came true!"
                            self.ctx.msg_buffer.params[0] = side | ((self.ctx.field_conditions.wish_target[su] as i32) << 8);

                            let max_hp = self.ctx.battle_mons[su].max_hp as i32;
                            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 2);

                            self.prepare_subroutine_sequence(subscript_wish_heal);
                            state = STATE_BREAK_OUT;
                        }

                        self.ctx.field_condition_check_temp += 1;
                        if state != 0 {
                            break;
                        }
                    }

                    self.step_field_condition_check(state);
                }

                FIELD_COND_CHECK_STATE_RAINING => self.field_weather_case(
                    &mut state,
                    u::FIELD_CONDITION_RAINING,
                    u::FIELD_CONDITION_RAINING_PERM,
                    801, // "Rain continues to fall."
                    subscript_raining_end,
                    BATTLE_ANIMATION_WEATHER_RAIN,
                ),

                FIELD_COND_CHECK_STATE_SANDSTORM => self.field_weather_case(
                    &mut state,
                    u::FIELD_CONDITION_SANDSTORM,
                    u::FIELD_CONDITION_SANDSTORM_PERM,
                    805, // "The sandstorm rages."
                    subscript_sandstorm_end,
                    BATTLE_ANIMATION_WEATHER_SAND,
                ),

                FIELD_COND_CHECK_STATE_SUNNY => self.field_weather_case(
                    &mut state,
                    u::FIELD_CONDITION_SUNNY,
                    u::FIELD_CONDITION_SUNNY_PERM,
                    808, // "The sunlight is strong."
                    subscript_sunny_end,
                    BATTLE_ANIMATION_WEATHER_SUN,
                ),

                FIELD_COND_CHECK_STATE_HAILING => self.field_weather_case(
                    &mut state,
                    u::FIELD_CONDITION_HAILING,
                    u::FIELD_CONDITION_HAILING_PERM,
                    811, // "Hail continues to fall."
                    subscript_hailing_end,
                    BATTLE_ANIMATION_WEATHER_HAIL,
                ),

                FIELD_COND_CHECK_STATE_DEEP_FOG => {
                    if self.ctx.field_conditions_mask & u::FIELD_CONDITION_DEEP_FOG != 0 {
                        self.ctx.msg_buffer.id = 813; // "The fog is deep..."
                        self.ctx.msg_buffer.tags = TAG_NONE as u8;

                        self.prepare_subroutine_sequence(subscript_weather_continues);

                        self.ctx.script_temp = BATTLE_ANIMATION_WEATHER_FOG;
                        state = STATE_BREAK_OUT;
                    }

                    self.ctx.field_condition_check_state += 1;
                }

                FIELD_COND_CHECK_STATE_GRAVITY => {
                    if self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY != 0 {
                        self.ctx.field_conditions_mask = self.ctx.field_conditions_mask.wrapping_sub(1 << FIELD_CONDITION_GRAVITY_SHIFT);

                        if self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY == 0 {
                            self.prepare_subroutine_sequence(subscript_gravity_end);
                            state = STATE_BREAK_OUT;
                        }
                    }

                    self.ctx.field_condition_check_state += 1;
                }

                FIELD_COND_CHECK_END => {
                    state = STATE_DONE;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("field condition check state {s}")),
            }
            if state != STATE_PROCESSING {
                break;
            }
        }

        if state == STATE_BREAK_OUT {
            // display: BattleController_EmitClearMessageBox
        }

        if state == STATE_DONE {
            self.ctx.field_condition_check_state = FIELD_COND_CHECK_START;
            self.ctx.command = BATTLE_CONTROL_CHECK_MON_CONDITIONS;
        }
    }

    /// `BattleControllerPlayer_CheckMonConditions` (battle_controller_player.c:1289).
    pub(crate) fn battle_controller_player_check_mon_conditions(&mut self) {
        let mut state: u8 = STATE_PROCESSING as u8;
        let max_battlers = self.battle_system_get_max_battlers();

        // Explicit `== TRUE` is needed to match on these.
        let cmd = self.ctx.command;
        if self.battle_controller_player_any_fainted(cmd, cmd, true)
            || {
                let cmd = self.ctx.command;
                self.battle_controller_player_any_exp_payout(cmd, cmd)
            }
            || self.battle_controller_player_check_battle_over()
        {
            return;
        }

        let mut i: i32;
        while self.ctx.mon_condition_check_temp < max_battlers {
            let battler = self.ctx.mon_speed_order[self.ctx.mon_condition_check_temp as usize] as i32;
            let bu = battler as usize;

            if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
                self.ctx.mon_condition_check_temp += 1;
                continue;
            }

            match self.ctx.mon_condition_check_state {
                MON_COND_CHECK_STATE_INGRAIN => {
                    let m = &self.ctx.battle_mons[bu];
                    if m.move_effects_mask & u::MOVE_EFFECT_INGRAIN != 0 && m.cur_hp as u32 != m.max_hp && m.cur_hp != 0 {
                        if m.move_effects_data.heal_block_turns() != 0 {
                            self.ctx.msg_battler_temp = battler;
                            self.load_subseq(subscript_cannot_heal);
                        } else {
                            self.ctx.msg_battler_temp = battler;
                            self.load_subseq(subscript_ingrain_heal);
                        }

                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_AQUA_RING => {
                    let m = &self.ctx.battle_mons[bu];
                    if m.move_effects_mask & u::MOVE_EFFECT_AQUA_RING != 0 && m.cur_hp as u32 != m.max_hp && m.cur_hp != 0 {
                        if m.move_effects_data.heal_block_turns() != 0 {
                            self.ctx.msg_battler_temp = battler;
                            self.load_subseq(subscript_cannot_heal);
                        } else {
                            self.ctx.msg_battler_temp = battler;
                            self.ctx.msg_move_temp = MOVE_AQUA_RING;
                            let max_hp = self.ctx.battle_mons[bu].max_hp as i32;
                            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 16);
                            self.load_subseq(subscript_aqua_ring_heal);
                        }

                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_ABILITY => {
                    if self.battle_system_trigger_turn_end_ability(battler) {
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_USE_ITEM => {
                    if self.battle_system_trigger_held_item(battler) {
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_LEFTOVERS => {
                    if self.battle_system_trigger_leftovers(battler) {
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_LEECH_SEED => {
                    let mask = self.ctx.battle_mons[bu].move_effects_mask;
                    let recipient = (mask & u::MOVE_EFFECT_LEECH_SEED_RECIPIENT) as usize;
                    if mask & u::MOVE_EFFECT_LEECH_SEED != 0
                        && self.ctx.battle_mons[recipient].cur_hp != 0
                        && self.battler_ability(battler) as i32 != ABILITY_MAGIC_GUARD
                        && self.ctx.battle_mons[bu].cur_hp != 0
                    {
                        self.ctx.msg_attacker = recipient as i32;
                        self.ctx.msg_defender = battler;

                        self.prepare_subroutine_sequence(subscript_leech_seed_effect);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_POISON => {
                    if self.ctx.battle_mons[bu].status & u::MON_CONDITION_POISON != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        self.ctx.msg_battler_temp = battler;
                        let v = self.ctx.battle_mons[bu].max_hp.wrapping_mul(u32::MAX) as i32; // maxHP * -1
                        self.ctx.hp_calc_temp = self.battle_system_divide(v, 8);

                        self.prepare_subroutine_sequence(subscript_poison_damage);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_TOXIC => {
                    if self.ctx.battle_mons[bu].status & u::MON_CONDITION_TOXIC != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        self.ctx.msg_battler_temp = battler;
                        let max_hp = self.ctx.battle_mons[bu].max_hp as i32;
                        self.ctx.hp_calc_temp = self.battle_system_divide(max_hp, 16);

                        // If we're not already at the maximum Toxic stage, increment the counter
                        if self.ctx.battle_mons[bu].status & u::MON_CONDITION_TOXIC_COUNTER != u::MON_CONDITION_TOXIC_COUNTER {
                            self.ctx.battle_mons[bu].status = self.ctx.battle_mons[bu].status.wrapping_add(u::MON_CONDITION_TOXIC_COUNT_INC);
                        }

                        let counter = (self.ctx.battle_mons[bu].status & u::MON_CONDITION_TOXIC_COUNTER) >> 8;
                        self.ctx.hp_calc_temp = (self.ctx.hp_calc_temp as u32).wrapping_mul(counter) as i32;
                        self.ctx.hp_calc_temp = self.ctx.hp_calc_temp.wrapping_mul(-1);

                        self.prepare_subroutine_sequence(subscript_poison_damage);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_BURN => {
                    if self.ctx.battle_mons[bu].status & u::MON_CONDITION_BURN != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_burn_damage);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_NIGHTMARE => {
                    if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_NIGHTMARE != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        if self.ctx.battle_mons[bu].status & u::MON_CONDITION_SLEEP != 0 {
                            self.ctx.msg_battler_temp = battler;

                            self.prepare_subroutine_sequence(subscript_nightmare_effect);
                            state = STATE_BREAK_OUT as u8;
                        } else {
                            self.ctx.battle_mons[bu].status_volatile &= !u::VOLATILE_CONDITION_NIGHTMARE;
                        }
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_CURSE => {
                    if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_CURSE != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_curse_damage);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_BIND => {
                    if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_BIND != 0 && self.ctx.battle_mons[bu].cur_hp != 0 {
                        self.ctx.battle_mons[bu].status_volatile = self.ctx.battle_mons[bu].status_volatile.wrapping_sub(1 << VOLATILE_CONDITION_BIND_SHIFT);

                        if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_BIND != 0 {
                            let v = self.ctx.battle_mons[bu].max_hp.wrapping_mul(u32::MAX) as i32;
                            self.ctx.hp_calc_temp = self.battle_system_divide(v, 16);
                            self.load_subseq(subscript_bind_effect);
                        } else {
                            self.load_subseq(subscript_bind_end);
                        }

                        self.ctx.msg_move_temp = self.ctx.battle_mons[bu].move_effects_data.binding_move as i32;
                        self.ctx.msg_battler_temp = battler;
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_BAD_DREAMS => {
                    self.ctx.script_temp = self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE_FLAG, battler, ABILITY_BAD_DREAMS);

                    if self.ctx.battle_mons[bu].status & u::MON_CONDITION_SLEEP != 0
                        && self.battler_ability(battler) as i32 != ABILITY_MAGIC_GUARD
                        && self.ctx.battle_mons[bu].cur_hp != 0
                        && self.ctx.script_temp != 0
                    {
                        let v = self.ctx.battle_mons[bu].max_hp.wrapping_mul(u32::MAX) as i32;
                        self.ctx.hp_calc_temp = self.battle_system_divide(v, 8);

                        self.load_subseq(subscript_bad_dreams);
                        self.ctx.battle_status_mask |= u::SYSCTL_SKIP_SPRITE_BLINK;
                        self.ctx.msg_battler_temp = battler;
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_UPROAR => 'uproar: {
                    if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_UPROAR != 0 {
                        let mut j: u8 = 0;
                        while (j as i32) < max_battlers {
                            let ju = j as usize;
                            if self.ctx.battle_mons[ju].status & u::MON_CONDITION_SLEEP != 0
                                && self.ctx.battle_mons[ju].cur_hp != 0
                                && self.battler_ability(j as i32) as i32 != ABILITY_SOUNDPROOF
                            {
                                self.ctx.msg_battler_temp = j as i32;
                                self.prepare_subroutine_sequence(subscript_wake_up);
                                break;
                            }
                            j += 1;
                        }

                        if j as i32 != max_battlers {
                            state = STATE_DONE as u8;
                            break 'uproar;
                        }

                        self.ctx.battle_mons[bu].status_volatile = self.ctx.battle_mons[bu].status_volatile.wrapping_sub(1 << VOLATILE_CONDITION_UPROAR_SHIFT);

                        if self.battle_context_move_failed(battler) {
                            i = subscript_uproar_end;
                            self.ctx.battle_mons[bu].status_volatile &= !u::VOLATILE_CONDITION_UPROAR;
                            self.ctx.field_conditions_mask &= (flag_index(battler) << FIELD_CONDITION_UPROAR_SHIFT) ^ 0xFFFFFFFF;
                        } else if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_UPROAR != 0 {
                            i = subscript_uproar_continues;
                        } else {
                            i = subscript_uproar_end;
                            self.ctx.battle_mons[bu].status_volatile &= !u::VOLATILE_CONDITION_UPROAR;
                            self.ctx.field_conditions_mask &= (flag_index(battler) << FIELD_CONDITION_UPROAR_SHIFT) ^ 0xFFFFFFFF;
                        }

                        self.ctx.msg_battler_temp = battler;
                        self.prepare_subroutine_sequence(i);
                        state = STATE_BREAK_OUT as u8;
                    }

                    if state as i32 != STATE_DONE {
                        self.ctx.mon_condition_check_state += 1;
                    }
                }

                MON_COND_CHECK_STATE_THRASH => {
                    if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_THRASH != 0 {
                        self.ctx.battle_mons[bu].status_volatile = self.ctx.battle_mons[bu].status_volatile.wrapping_sub(1 << VOLATILE_CONDITION_THRASH_SHIFT);

                        if self.battle_context_move_failed(battler) {
                            self.ctx.battle_mons[bu].status_volatile &= !u::VOLATILE_CONDITION_THRASH;
                        } else if self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_THRASH == 0
                            && self.ctx.battle_mons[bu].status_volatile & u::VOLATILE_CONDITION_CONFUSION == 0
                        {
                            self.ctx.side_effect_mon = battler;

                            self.prepare_subroutine_sequence(subscript_thrash_end);
                            state = STATE_BREAK_OUT as u8;
                        }
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_DISABLE => {
                    if self.ctx.battle_mons[bu].move_effects_data.disabled_move != 0 {
                        i = 0;
                        while i < MAX_BATTLERS {
                            if self.ctx.battle_mons[bu].move_effects_data.disabled_move == self.ctx.battle_mons[bu].moves[i as usize] {
                                break;
                            }
                            i += 1;
                        }

                        if i == MAX_BATTLERS {
                            self.ctx.battle_mons[bu].move_effects_data.set_disabled_turns(0);
                        }

                        let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                        if d.disabled_turns() != 0 {
                            d.set_disabled_turns(d.disabled_turns().wrapping_sub(1));
                        } else {
                            d.disabled_move = 0;
                            self.ctx.msg_battler_temp = battler;

                            self.prepare_subroutine_sequence(subscript_disable_end);
                            state = STATE_BREAK_OUT as u8;
                        }
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_ENCORE => {
                    if self.ctx.battle_mons[bu].move_effects_data.encored_move != 0 {
                        i = 0;
                        while i < MAX_BATTLERS {
                            if self.ctx.battle_mons[bu].move_effects_data.encored_move == self.ctx.battle_mons[bu].moves[i as usize] {
                                break;
                            }
                            i += 1;
                        }

                        // this chain is kind of ugly, but it does not match unless it is structured this way
                        if i == MAX_BATTLERS || (i != MAX_BATTLERS && self.ctx.battle_mons[bu].pp_cur[i as usize] == 0) {
                            self.ctx.battle_mons[bu].move_effects_data.set_encored_turns(0);
                        }

                        let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                        if d.encored_turns() != 0 {
                            d.set_encored_turns(d.encored_turns().wrapping_sub(1));
                        } else {
                            d.encored_move = 0;
                            self.ctx.msg_battler_temp = battler;

                            self.prepare_subroutine_sequence(subscript_encore_end);
                            state = STATE_BREAK_OUT as u8;
                        }
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_LOCK_ON => {
                    if self.ctx.battle_mons[bu].move_effects_mask & u::MOVE_EFFECT_LOCK_ON != 0 {
                        self.ctx.battle_mons[bu].move_effects_mask = self.ctx.battle_mons[bu].move_effects_mask.wrapping_sub(1 << MOVE_EFFECT_LOCK_ON_SHIFT);
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_CHARGE => {
                    let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                    if d.charged_turns() != 0 && {
                        d.set_charged_turns(d.charged_turns().wrapping_sub(1));
                        d.charged_turns() == 0
                    } {
                        self.ctx.battle_mons[bu].move_effects_mask &= !u::MOVE_EFFECT_CHARGE;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_TAUNT => {
                    let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                    if d.taunted_turns() != 0 && {
                        d.set_taunted_turns(d.taunted_turns().wrapping_sub(1));
                        d.taunted_turns() == 0
                    } {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_taunt_end);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_MAGNET_RISE => {
                    let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                    if d.magnet_rise_turns() != 0 && {
                        d.set_magnet_rise_turns(d.magnet_rise_turns().wrapping_sub(1));
                        d.magnet_rise_turns() == 0
                    } {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_magnet_rise_end);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_HEAL_BLOCK => {
                    let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                    if d.heal_block_turns() != 0 && {
                        d.set_heal_block_turns(d.heal_block_turns().wrapping_sub(1));
                        d.heal_block_turns() == 0
                    } {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_heal_block_end);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_EMBARGO => {
                    let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                    if d.embargo_turns() != 0 && {
                        d.set_embargo_turns(d.embargo_turns().wrapping_sub(1));
                        d.embargo_turns() == 0
                    } {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(subscript_embargo_end);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_YAWN => {
                    if self.ctx.battle_mons[bu].move_effects_mask & u::MOVE_EFFECT_YAWN != 0 {
                        self.ctx.battle_mons[bu].move_effects_mask = self.ctx.battle_mons[bu].move_effects_mask.wrapping_sub(1 << MOVE_EFFECT_YAWN_SHIFT);

                        if self.ctx.battle_mons[bu].move_effects_mask & u::MOVE_EFFECT_YAWN == 0 {
                            self.ctx.side_effect_mon = battler;
                            self.ctx.side_effect_type = SIDE_EFFECT_TYPE_MOVE_EFFECT;

                            self.prepare_subroutine_sequence(subscript_fall_asleep);
                            state = STATE_BREAK_OUT as u8;
                        }
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_ITEM_CONDITION => {
                    let mut next_seq = 0;
                    if self.battle_system_trigger_held_item_on_status(battler, &mut next_seq) {
                        self.ctx.msg_battler_temp = battler;

                        self.prepare_subroutine_sequence(next_seq);
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_STATE_ITEM_DETRIMENTAL_EFFECT => {
                    if self.battle_system_trigger_detrimental_held_item(battler) {
                        state = STATE_BREAK_OUT as u8;
                    }

                    self.ctx.mon_condition_check_state += 1;
                }

                MON_COND_CHECK_END => {
                    self.ctx.mon_condition_check_state = MON_COND_CHECK_START;
                    self.ctx.mon_condition_check_temp += 1;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("mon condition check state {s}")),
            }

            if state != 0 {
                // display: BattleController_EmitClearMessageBox
                return;
            }
        }

        self.ctx.mon_condition_check_state = MON_COND_CHECK_START;
        self.ctx.mon_condition_check_temp = 0;
        self.ctx.command = BATTLE_CONTROL_CHECK_SIDE_CONDITIONS;
    }

    /// `BattleControllerPlayer_CheckSideConditions` (battle_controller_player.c:1746).
    pub(crate) fn battle_controller_player_check_side_conditions(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        let cmd = self.ctx.command;
        if self.battle_controller_player_any_fainted(cmd, cmd, true) {
            return;
        }

        // display: BattleController_EmitClearMessageBox

        // The switch falls through from each case to the next.
        let s = self.ctx.side_condition_check_state;
        if s == SIDE_COND_CHECK_STATE_FUTURE_SIGHT {
            while self.ctx.side_condition_check_temp < max_battlers {
                let battler = self.ctx.mon_speed_order[self.ctx.side_condition_check_temp as usize] as i32;
                let bu = battler as usize;
                if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
                    self.ctx.side_condition_check_temp += 1;
                    continue;
                }

                self.ctx.side_condition_check_temp += 1;
                if self.ctx.field_conditions.future_sight_turns[bu] != 0
                    && {
                        self.ctx.field_conditions.future_sight_turns[bu] = self.ctx.field_conditions.future_sight_turns[bu].wrapping_sub(1);
                        self.ctx.field_conditions.future_sight_turns[bu] == 0
                    }
                    && self.ctx.battle_mons[bu].cur_hp != 0
                {
                    let side = self.battle_system_get_battler_side(battler) as usize;
                    self.ctx.side_conditions_mask[side] &= !u::SIDE_CONDITION_FUTURE_SIGHT;

                    self.ctx.msg_buffer.id = 475;
                    self.ctx.msg_buffer.tags = TAG_NICKNAME_MOVE as u8;
                    self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(battler);
                    self.ctx.msg_buffer.params[1] = self.ctx.field_conditions.future_sight_move[bu] as i32;

                    self.ctx.msg_battler_temp = battler;
                    self.ctx.msg_attacker = self.ctx.field_conditions.future_sight_attacker[bu];
                    self.ctx.msg_move_temp = self.ctx.field_conditions.future_sight_move[bu] as i32;
                    self.ctx.hp_calc_temp = self.ctx.field_conditions.future_sight_damage[bu];

                    self.prepare_subroutine_sequence(subscript_future_sight_damage);
                    return;
                }
            }

            self.ctx.side_condition_check_state += 1;
            self.ctx.side_condition_check_temp = 0;
        }
        if s == SIDE_COND_CHECK_STATE_FUTURE_SIGHT || s == SIDE_COND_CHECK_STATE_PERISH_SONG {
            while self.ctx.side_condition_check_temp < max_battlers {
                let battler = self.ctx.mon_speed_order[self.ctx.side_condition_check_temp as usize] as i32;
                let bu = battler as usize;
                if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
                    self.ctx.side_condition_check_temp += 1;
                    continue;
                }

                self.ctx.side_condition_check_temp += 1;
                if self.ctx.battle_mons[bu].move_effects_mask & u::MOVE_EFFECT_PERISH_SONG != 0 {
                    if self.ctx.battle_mons[bu].move_effects_data.perish_song_turns() == 0 {
                        self.ctx.battle_mons[bu].move_effects_mask &= !u::MOVE_EFFECT_PERISH_SONG;

                        self.ctx.msg_temp = self.ctx.battle_mons[bu].move_effects_data.perish_song_turns() as i32;
                        self.ctx.hp_calc_temp = self.ctx.battle_mons[bu].cur_hp.wrapping_mul(-1);
                        self.ctx.battle_status_mask |= u::SYSCTL_SKIP_SPRITE_BLINK;
                    } else {
                        self.ctx.msg_temp = self.ctx.battle_mons[bu].move_effects_data.perish_song_turns() as i32;
                        let d = &mut self.ctx.battle_mons[bu].move_effects_data;
                        d.set_perish_song_turns(d.perish_song_turns().wrapping_sub(1));
                    }

                    self.ctx.msg_battler_temp = battler;
                    self.prepare_subroutine_sequence(subscript_continue_perish_song);
                    return;
                }
            }

            self.ctx.side_condition_check_state += 1;
            self.ctx.side_condition_check_temp = 0;
        }
        if s == SIDE_COND_CHECK_STATE_FUTURE_SIGHT || s == SIDE_COND_CHECK_STATE_PERISH_SONG || s == SIDE_COND_CHECK_STATE_TRICK_ROOM {
            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_TRICK_ROOM != 0 {
                self.ctx.field_conditions_mask = self.ctx.field_conditions_mask.wrapping_sub(1 << FIELD_CONDITION_TRICK_ROOM_SHIFT);
                if self.ctx.field_conditions_mask & u::FIELD_CONDITION_TRICK_ROOM == 0 {
                    self.prepare_subroutine_sequence(subscript_trick_room_end);
                    return;
                }
            }

            self.ctx.side_condition_check_state += 1;
            self.ctx.side_condition_check_temp = 0;
        }

        self.ctx.side_condition_check_state = SIDE_COND_CHECK_START;
        self.ctx.side_condition_check_temp = 0;
        self.ctx.command = BATTLE_CONTROL_TURN_END;
    }

    /// `BattleControllerPlayer_TurnEnd` (battle_controller_player.c:1844).
    pub(crate) fn battle_controller_player_turn_end(&mut self) {
        let cmd = self.ctx.command;
        if self.battle_controller_player_any_exp_payout(cmd, cmd)
            || self.battle_controller_player_check_battle_over()
            || self.battle_controller_player_replace_fainted()
        {
            return;
        }

        self.ctx.total_turns += 1;
        self.ctx.me_first_turn_order += 1;

        self.battle_context_init();
        self.battle_system_setup_next_turn();

        self.ctx.command = BATTLE_CONTROL_TRAINER_MESSAGE;
    }

    /// `BattleControllerPlayer_FightCommand` (battle_controller_player.c:1861).
    pub(crate) fn battle_controller_player_fight_command(&mut self) {
        let mut randomize_target = false;
        self.ctx.attacker = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as i32;
        let a = self.ctx.attacker as usize;

        let encored_move = self.ctx.battle_mons[a].move_effects_data.encored_move;
        let encored_slot = self.ctx.battle_mons[a].move_effects_data.encored_move_slot as usize;
        if self.ctx.turn_flags[a].struggling() != 0 {
            self.ctx.move_temp = MOVE_STRUGGLE as u32;
            randomize_target = true;
        } else if encored_move != 0 && encored_move == self.ctx.battle_mons[a].moves[encored_slot] {
            // Attacker is locked into one of its moves by Encore
            self.ctx.move_temp = encored_move as u32;
            randomize_target = true;
        } else if encored_move != 0 && encored_move != self.ctx.battle_mons[a].moves[encored_slot] {
            // Attacker is Encored, but does not actually know the move in the Encored slot.
            self.ctx.move_temp = self.ctx.battle_mons[a].moves[encored_slot] as u32;
            let d = &mut self.ctx.battle_mons[a].move_effects_data;
            d.encored_move = MOVE_NONE as u16;
            d.encored_move_slot = 0;
            d.set_encored_turns(0);
            randomize_target = true;
        } else if !self.battler_can_pick_command(self.ctx.attacker) {
            // Relock the attacker into its move.
            self.ctx.move_temp = self.ctx.move_locked_into[a];
        } else if self.ctx.move_selected[a] != self.ctx.battle_mons[a].moves[self.ctx.move_slot[a] as usize] {
            // If the attacker somehow selected a move that it does not know, prefer the move that's
            // actually in the chosen slot.
            self.ctx.move_temp = self.ctx.battle_mons[a].moves[self.ctx.move_slot[a] as usize] as u32;
            randomize_target = true;
        } else {
            self.ctx.move_temp = self.ctx.battle_mons[a].moves[self.ctx.move_slot[a] as usize] as u32;
        }

        self.ctx.move_cur = self.ctx.move_temp;
        self.ctx.command = BATTLE_CONTROL_BEFORE_MOVE;
        let (attacker, move_temp) = (self.ctx.attacker, self.ctx.move_temp as u16);
        self.ctx.defender = self.battle_system_defender(attacker, move_temp, randomize_target, 0);

        // display: BattleController_EmitClearMessageBox
    }

    /// `BattleControllerPlayer_ItemCommand` (battle_controller_player.c:1905).
    pub(crate) fn battle_controller_player_item_command(&mut self) {
        self.ctx.attacker = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as i32;
        let attacker = self.ctx.attacker;
        self.ctx.defender = self.battle_system_random_opponent(attacker);

        // BattleItemUse *used = (BattleItemUse *)&battlerActions[attacker][BATTLE_ACTION_TEMP_VALUE]
        let used_raw = self.ctx.battler_actions[attacker as usize][BATTLE_ACTION_TEMP_VALUE as usize];
        let used_item = (used_raw & 0xFFFF) as u16;
        let used_category = ((used_raw >> 16) & 0xFF) as u8;
        let next_seq: i32;
        if self.battle_system_get_battler_side(attacker) != 0 {
            let k = (attacker >> 1) as usize;
            next_seq = match self.ctx.ai_context.used_item_type[k] as i32 {
                ITEM_AI_CATEGORY_FULL_RESTORE => subscript_use_full_restore,
                ITEM_AI_CATEGORY_RECOVER_HP => subscript_use_potion,
                ITEM_AI_CATEGORY_RECOVER_STATUS => {
                    let cond = self.ctx.ai_context.used_item_condition[k] as i32;
                    if (cond & ITEM_RECOVER_CONFUSION) != 0 && (cond & ITEM_RECOVER_FULL) != 0 {
                        self.ctx.msg_temp = 6;
                    } else {
                        self.ctx.msg_temp = lowest_bit(cond as u32);
                    }

                    subscript_use_status_recovery
                }
                ITEM_AI_CATEGORY_STAT_BOOSTER => {
                    self.ctx.msg_temp = self.ctx.ai_context.used_item_condition[k] as i32;
                    subscript_use_stat_booster
                }
                ITEM_AI_CATEGORY_GUARD_SPEC => subscript_use_guard_spec,
                t => self.unsupported(format!("the AI's item of category {t} (nextSeq is uninitialised in the C)")),
            };

            self.ctx.msg_item_temp = self.ctx.ai_context.used_item[k] as i32;
        } else {
            next_seq = match used_category as i32 {
                ITEM_BATTLE_CATEGORY_RECOVER_STATUS | ITEM_BATTLE_CATEGORY_RECOVER_HP | ITEM_BATTLE_CATEGORY_BATTLE_ITEMS => {
                    if used_item as i32 == ITEM_POKE_DOLL || used_item as i32 == ITEM_FLUFFY_TAIL {
                        subscript_escape_item
                    } else {
                        subscript_battle_item
                    }
                }
                ITEM_BATTLE_CATEGORY_POKE_BALLS => {
                    if self.battle_system_get_battle_type() & u::BATTLE_TYPE_TRAINER == 0
                        && self.battle_system_get_battle_type() & u::BATTLE_TYPE_CATCH_TUTORIAL == 0
                    {
                        // Bag_TryRemoveItem / Bag_SetLastBattleItemUsed: the player's bag is not modelled.
                    }
                    subscript_throw_pokeball
                }
                c => self.unsupported(format!("the player's item of battle category {c} (nextSeq is uninitialised in the C)")),
            };

            self.ctx.msg_item_temp = used_item as i32;
        }

        self.load_subseq(next_seq);
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
        self.ctx.move_status_flags |= u::MOVE_STATUS_NO_MORE_WORK;
    }

    /// `BattleControllerPlayer_SwitchCommand` (battle_controller_player.c:1977).
    pub(crate) fn battle_controller_player_switch_command(&mut self) {
        self.load_subseq(subscript_switch_pokemon);

        self.ctx.attacker = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as i32;
        self.ctx.switched_mon = self.ctx.attacker;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_CHECK_ANY_FAINTED;
        self.ctx.script_temp = 0;
        self.ctx.move_status_flags |= u::MOVE_STATUS_NO_MORE_WORK;
    }

    /// `BattleControllerPlayer_FleeCommand` (battle_controller_player.c:1989).
    pub(crate) fn battle_controller_player_flee_command(&mut self) {
        self.ctx.attacker = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as i32;
        let attacker = self.ctx.attacker;

        if self.battle_system_get_battler_side(attacker) != 0 && self.battle_system_get_battle_type() & u::BATTLE_TYPE_LINK == 0 {
            if self.ctx.battle_mons[attacker as usize].status_volatile & (u::VOLATILE_CONDITION_BIND | u::VOLATILE_CONDITION_MEAN_LOOK) != 0 {
                self.load_subseq(subscript_enemy_escape_failed);
                self.ctx.script_cursor = 0;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
            } else {
                self.load_subseq(subscript_enemy_escape);
                self.ctx.script_cursor = 0;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                self.ctx.command_next = BATTLE_CONTROL_FIGHT_END;
            }
        } else if self.battler_can_escape(attacker) {
            self.load_subseq(subscript_escape);
            self.ctx.script_cursor = 0;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_FIGHT_END;
        } else {
            self.load_subseq(subscript_escape_failed);
            self.ctx.script_cursor = 0;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
        }
    }

    /// `BattleControllerPlayer_SafariBallCommand` (battle_controller_player.c:2021).
    pub(crate) fn battle_controller_player_safari_ball_command(&mut self) {
        self.load_subseq(subscript_throw_safari_ball);

        self.ctx.attacker = BATTLER_US;
        self.ctx.defender = BATTLER_THEM;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
        self.ctx.msg_item_temp = ITEM_SAFARI_BALL;

        let balls = self.bs.tail.safari_balls - 1;
        self.bs.tail.safari_balls = balls;
        // display: BattleController_EmitRefreshHPGauge
    }

    /// `BattleControllerPlayer_SafariBaitCommand` (battle_controller_player.c:2036).
    pub(crate) fn battle_controller_player_safari_bait_command(&mut self) {
        self.load_subseq(subscript_safari_throw_bait);

        self.ctx.attacker = BATTLER_US;
        self.ctx.defender = BATTLER_THEM;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
        self.ctx.script_temp = (self.rand_next("BattleControllerPlayer_SafariBaitCommand") % 10) as i32;

        if (self.ctx.safari_catch_stage as i32) < SAFARI_STAGE_MAX {
            self.ctx.safari_catch_stage += 1;
        }

        if self.ctx.script_temp != 0 && (self.ctx.safari_escape_count as i32) < SAFARI_STAGE_MAX {
            self.ctx.safari_escape_count += 1;
        }
    }

    /// `BattleControllerPlayer_SafariRockCommand` (battle_controller_player.c:2057).
    pub(crate) fn battle_controller_player_safari_rock_command(&mut self) {
        self.load_subseq(subscript_safari_throw_rock);

        self.ctx.attacker = BATTLER_US;
        self.ctx.defender = BATTLER_THEM;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
        self.ctx.script_temp = (self.rand_next("BattleControllerPlayer_SafariRockCommand") % 10) as i32;

        if self.ctx.safari_escape_count != 0 {
            self.ctx.safari_escape_count -= 1;
        }

        if self.ctx.script_temp != 0 {
            self.ctx.msg_temp = 1;

            if self.ctx.safari_catch_stage != 0 {
                self.ctx.safari_catch_stage -= 1;
            }
        }
    }

    /// `BattleControllerPlayer_SafariFleeCommand` (battle_controller_player.c:2080).
    pub(crate) fn battle_controller_player_safari_flee_command(&mut self) {
        self.load_subseq(subscript_safari_escape);

        self.ctx.attacker = BATTLER_US;
        self.ctx.defender = BATTLER_THEM;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_MOVE_END;
    }

    /// `BattleControllerPlayer_CheckObedience` (battle_controller_player.c:2109).
    pub(crate) fn battle_controller_player_check_obedience(&mut self, next_seq: &mut i32) -> i32 {
        let mut rand1: i32;
        let mut rand2: i32;
        let mut max_level: u8 = 0;
        let battle_type = self.battle_system_get_battle_type();
        let hgss = self.engine.rom.game.hgss();
        let info = *self.battle_system_get_trainer_info(0);
        // HeartGold/SoulSilver: `PlayerProfile_CountBadges` counts the Johto and Kanto badges
        // (`kantoBadges` is the byte at 0x1F).
        let kanto = (info.padding >> 8) as u32;
        let badges = trainer_info_badge_count(&info) + if hgss { kanto.count_ones() as i32 } else { 0 };
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        // These separate sentinels do not match if chained into a single sentinel
        if battle_type & u::BATTLE_TYPE_FRONTIER_LINK != 0 {
            return OBEY_CHECK_SUCCESS;
        }
        if self.battle_system_get_battler_side(attacker) != 0 {
            return OBEY_CHECK_SUCCESS;
        }
        if battle_type & u::BATTLE_TYPE_AI != 0 && self.battle_system_get_battler_type(attacker) as i32 == BATTLER_TYPE_PLAYER_SIDE_SLOT_2 {
            return OBEY_CHECK_SUCCESS;
        }
        if self.battle_system_trainer_is_ot() {
            return OBEY_CHECK_SUCCESS;
        }
        if !self.battler_can_pick_command(attacker) {
            return OBEY_CHECK_SUCCESS;
        }
        if self.ctx.move_cur as i32 == MOVE_BIDE && self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN != 0 {
            return OBEY_CHECK_SUCCESS;
        }
        if badges >= 8 {
            return OBEY_CHECK_SUCCESS;
        }

        max_level = 10;
        if hgss {
            // HeartGold/SoulSilver: one badge 20, two 30, the Fog Badge (Johto 3) 50, the
            // Mineral Badge (Johto 5) 70.
            if badges >= 1 {
                max_level = 20;
            }
            if badges >= 2 {
                max_level = 30;
            }
            if info.badge_mask & (1 << 3) != 0 {
                max_level = 50;
            }
            if info.badge_mask & (1 << 5) != 0 {
                max_level = 70;
            }
        } else {
            if badges >= 2 {
                max_level = 30;
            }
            if badges >= 4 {
                max_level = 50;
            }
            if badges >= 6 {
                max_level = 70;
            }
        }

        if self.ctx.battle_mons[a].level <= max_level {
            return OBEY_CHECK_SUCCESS;
        }

        let r = self.rand_next("BattleControllerPlayer_CheckObedience") as i32;
        rand1 = ((r & 0xFF) * (self.ctx.battle_mons[a].level as i32 + max_level as i32)) >> 8;
        if rand1 < max_level as i32 {
            return OBEY_CHECK_SUCCESS;
        }

        if self.ctx.move_cur as i32 == MOVE_RAGE {
            self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_RAGE;
        }

        if self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP != 0
            && (self.ctx.move_cur as i32 == MOVE_SNORE || self.ctx.move_cur as i32 == MOVE_SLEEP_TALK)
        {
            *next_seq = subscript_disobey_while_asleep;
            return OBEY_CHECK_DO_NOTHING;
        }

        let r = self.rand_next("BattleControllerPlayer_CheckObedience") as i32;
        rand1 = ((r & 0xFF) * (self.ctx.battle_mons[a].level as i32 + max_level as i32)) >> 8;
        if rand1 < max_level as i32 {
            let slot = self.ctx.move_slot[a] as i32;
            rand1 = self.battle_system_check_invalid_moves(attacker, flag_index(slot) as i32, CHECK_INVALID_ALL);

            if rand1 == STRUGGLING_ALL {
                *next_seq = subscript_disobey_do_nothing;
                return OBEY_CHECK_DO_NOTHING;
            }

            loop {
                rand2 = (self.rand_next("BattleControllerPlayer_CheckObedience") & 3) as i32;
                if rand1 as u32 & flag_index(rand2) == 0 {
                    break;
                }
            }

            self.ctx.move_slot[a] = rand2 as u16;
            self.ctx.move_temp = self.ctx.battle_mons[a].moves[rand2 as usize] as u32;
            self.ctx.move_cur = self.ctx.move_temp;
            let move_temp = self.ctx.move_temp as u16;
            self.ctx.defender = self.battle_system_defender(attacker, move_temp, true, 0);

            if self.ctx.defender == BATTLER_NONE {
                let opp = self.battle_system_random_opponent(attacker);
                self.ctx.battler_actions[a][BATTLE_ACTION_CHOOSE_TARGET as usize] = opp as u32;
            } else {
                self.ctx.battler_actions[a][BATTLE_ACTION_CHOOSE_TARGET as usize] = self.ctx.defender as u32;
            }

            *next_seq = subscript_disobey_orders;
            self.ctx.multi_hit_check_flags |= u::SYSCTL_SKIP_OBEDIENCE_CHECK;
            return OBEY_CHECK_DIFFERENT_MOVE;
        }

        max_level = self.ctx.battle_mons[a].level.wrapping_sub(max_level);
        rand1 = (self.rand_next("BattleControllerPlayer_CheckObedience") & 0xFF) as i32;
        if (rand1 < max_level as i32 && self.ctx.battle_mons[a].status & u::MON_CONDITION_ANY == 0)
            && self.battler_ability(attacker) as i32 != ABILITY_VITAL_SPIRIT
            && self.battler_ability(attacker) as i32 != ABILITY_INSOMNIA
            && self.ctx.field_conditions_mask & u::FIELD_CONDITION_UPROAR == 0
        {
            *next_seq = subscript_disobey_sleep;
            return OBEY_CHECK_DO_NOTHING;
        }

        rand1 -= max_level as i32;
        if rand1 < max_level as i32 {
            self.ctx.defender = self.ctx.attacker;
            self.ctx.msg_battler_temp = self.ctx.defender;

            // CALC_SELF_HIT(MOVE_POUND, 40)
            self.ctx.hp_calc_temp = self.battle_system_calc_move_damage(MOVE_POUND, 0, 0, 40, 0, attacker as u8, attacker as u8, 1);
            let v = self.ctx.hp_calc_temp;
            self.ctx.hp_calc_temp = self.battle_system_calc_damage_variance(v);
            self.ctx.hp_calc_temp = self.ctx.hp_calc_temp.wrapping_mul(-1);

            *next_seq = subscript_disobey_hit_self;
            self.ctx.battle_status_mask |= u::SYSCTL_CHECK_LOOP_ONLY_ONCE;
            return OBEY_CHECK_HIT_SELF;
        }

        *next_seq = subscript_disobey_do_nothing;
        OBEY_CHECK_DO_NOTHING
    }

    /// `BattleControllerPlayer_DecrementPP` (battle_controller_player.c:2235).
    pub(crate) fn battle_controller_player_decrement_pp(&mut self) -> bool {
        let mut pp_cost: i32 = 1;
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        if self.ctx.self_turn_flags[a].skip_pressure_check() == 0 && self.ctx.defender != BATTLER_NONE {
            if self.ctx.move_temp as i32 == MOVE_IMPRISON {
                pp_cost += self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE, attacker, ABILITY_PRESSURE);
            } else {
                match self.sv_move_data(self.ctx.move_temp).range as i32 {
                    RANGE_ALL_ADJACENT | RANGE_FIELD => {
                        // Number of mons on the field with Pressure
                        pp_cost += self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_EXCEPT_ME, attacker, ABILITY_PRESSURE);
                    }

                    RANGE_ADJACENT_OPPONENTS | RANGE_OPPONENT_SIDE => {
                        // Number of mons on the enemy side with Pressure
                        pp_cost += self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE, attacker, ABILITY_PRESSURE);
                    }

                    RANGE_USER_SIDE | RANGE_USER | RANGE_USER_OR_ALLY | RANGE_ALLY => {}

                    _ => {
                        let defender = self.ctx.defender;
                        if attacker != defender && self.battler_ability(defender) as i32 == ABILITY_PRESSURE {
                            pp_cost += 1;
                        }
                    }
                }
            }
        }

        let move_slot = Self::battler_slot_for_move(&self.ctx.battle_mons[a], self.ctx.move_temp as u16);
        // `ppCur[moveSlot]` is read before `moveSlot < LEARNED_MOVES_MAX` in the C (past the array, into
        // ppUps, when the move is not known); the result is the same, so the slot is checked first here.
        let pp_cur = |c: &BattleContext| if move_slot < LEARNED_MOVES_MAX { c.battle_mons[a].pp_cur[move_slot as usize] } else { 0 };
        if self.ctx.turn_flags[a].pp_decremented() == 0 && self.ctx.turn_flags[a].struggling() == 0 {
            self.ctx.turn_flags[a].set_pp_decremented(1);

            if pp_cur(&self.ctx) != 0 && move_slot < LEARNED_MOVES_MAX {
                let pp = &mut self.ctx.battle_mons[a].pp_cur[move_slot as usize];
                if *pp as i32 > pp_cost {
                    *pp = (*pp as i32 - pp_cost) as u8;
                } else {
                    *pp = 0;
                }

                self.battle_mon_copy_to_party(attacker);
            } else {
                self.ctx.move_status_flags |= u::MOVE_STATUS_NO_PP;
            }
        } else if pp_cur(&self.ctx) == 0
            && self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN == 0
            && self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED == 0
            && self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_THRASH == 0
            && self.ctx.field_conditions_mask & (flag_index(attacker) << FIELD_CONDITION_UPROAR_SHIFT) == 0
            && move_slot < LEARNED_MOVES_MAX
        {
            self.ctx.move_status_flags |= u::MOVE_STATUS_NO_PP;
        }

        false
    }

    /// `BattleControllerPlayer_HasNoTarget` (battle_controller_player.c:2306).
    pub(crate) fn battle_controller_player_has_no_target(&mut self) -> bool {
        let mut result = false;
        let mut solar_move = false;
        let a = self.ctx.attacker as usize;
        let move_cur = self.ctx.move_cur as i32;

        // NO_TARGET = NO_TARGET_SINGLE_TURN || NO_TARGET_MULTI_TURN
        let no_target = (self.ctx.defender == BATTLER_NONE && !self.move_is_multi_turn(move_cur))
            || (self.ctx.defender == BATTLER_NONE
                && self.move_is_multi_turn(move_cur)
                && (self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED != 0
                    || self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN != 0));
        if no_target {
            self.load_subseq(subscript_no_target);
            self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            result = true;
        }

        // need this if-statement to match, even though it's a single assignment
        if self.sv_no_cloud_nine()
            && self.sv_current_move_data().effect as i32 == BATTLE_EFFECT_SKIP_CHARGE_TURN_IN_SUN
            && self.ctx.field_conditions_mask & u::FIELD_CONDITION_SUNNY != 0
        {
            solar_move = true;
        }

        // Don't alter the target for charge-turn moves that are just charging up this turn
        if self.ctx.defender == BATTLER_NONE
            && self.move_is_multi_turn(self.ctx.move_cur as i32)
            && !result
            && !solar_move
            && self.battler_held_item_effect(self.ctx.attacker) != HOLD_EFFECT_CHARGE_SKIP
            && self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_MOVE_LOCKED == 0
        {
            self.ctx.defender = self.ctx.attacker;
        }

        result
    }

    /// `BattleControllerPlayer_CheckTypeChart` (battle_controller_player.c:2350).
    pub(crate) fn battle_controller_player_check_type_chart(&mut self) -> i32 {
        let m = self.sv_current_move_data();
        if (m.range as i32 != RANGE_USER
            && m.range as i32 != RANGE_USER_SIDE
            && m.power != 0
            && self.ctx.battle_status_mask & u::SYSCTL_IGNORE_IMMUNITIES == 0
            && self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN == 0)
            || self.ctx.move_cur as i32 == MOVE_THUNDER_WAVE
        {
            let mut flags = self.ctx.move_status_flags;
            let (mv, ty, atk, def, dmg) = (self.ctx.move_cur as i32, self.ctx.move_type, self.ctx.attacker, self.ctx.defender, self.ctx.damage);
            self.ctx.damage = self.battle_system_apply_type_chart(mv, ty, atk, def, dmg, &mut flags);
            self.ctx.move_status_flags = flags;

            if self.ctx.move_status_flags & u::MOVE_STATUS_INEFFECTIVE != 0 {
                self.ctx.move_fail_flags[atk as usize].set_no_effect(1);
            }
        }

        0
    }

    /// `BattleControllerPlayer_CheckStatusDisruption` (battle_controller_player.c:2417).
    pub(crate) fn battle_controller_player_check_status_disruption(&mut self) -> bool {
        let move_effect = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].effect as i32;
        let mut result = CHECK_STATUS_LOOP_BACK;
        let attacker = self.ctx.attacker;
        let a = attacker as usize;

        loop {
            match self.ctx.status_check_state {
                CHECK_STATUS_START => {
                    self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_DESTINY_BOND;
                    self.ctx.battle_mons[a].move_effects_mask &= !u::MOVE_EFFECT_GRUDGE;
                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_SLEEP => {
                    if self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP != 0 {
                        if self.ctx.field_conditions_mask & u::FIELD_CONDITION_UPROAR != 0 && self.battler_ability(attacker) as i32 != ABILITY_SOUNDPROOF {
                            self.ctx.msg_battler_temp = attacker;

                            self.load_subseq(subscript_wake_up);
                            self.ctx.command_next = self.ctx.command;
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                            result = CHECK_STATUS_GO_TO_SCRIPT;
                        } else if !(self.ctx.move_cur as i32 != MOVE_SLEEP_TALK && self.ctx.move_temp as i32 == MOVE_SLEEP_TALK) {
                            let sleep_dec: u32 = if self.battler_ability(attacker) as i32 == ABILITY_EARLY_BIRD { 2 } else { 1 };

                            if self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP < sleep_dec {
                                self.ctx.battle_mons[a].status &= !u::MON_CONDITION_SLEEP;
                            } else {
                                self.ctx.battle_mons[a].status = self.ctx.battle_mons[a].status.wrapping_sub(sleep_dec);
                            }

                            if self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP != 0 {
                                if self.ctx.move_cur as i32 != MOVE_SNORE && self.ctx.move_temp as i32 != MOVE_SLEEP_TALK {
                                    self.load_subseq(subscript_sleeping);

                                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                                    self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                                    result = CHECK_STATUS_GO_TO_SCRIPT;
                                }
                            } else {
                                self.ctx.msg_battler_temp = attacker;

                                self.load_subseq(subscript_wake_up);
                                self.ctx.command_next = self.ctx.command;
                                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                                result = CHECK_STATUS_GO_TO_SCRIPT;
                            }
                        }
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_FREEZE => {
                    if self.ctx.battle_mons[a].status & u::MON_CONDITION_FREEZE != 0 {
                        if self.rand_next("BattleControllerPlayer_CheckStatusDisruption") % 5 != 0 {
                            if move_effect != BATTLE_EFFECT_THAW_AND_BURN_HIT && move_effect != BATTLE_EFFECT_RECOIL_BURN_HIT {
                                self.load_subseq(subscript_frozen);
                                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                                self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                                result = CHECK_STATUS_DISRUPT_MOVE;
                            }
                        } else {
                            self.ctx.msg_battler_temp = attacker;

                            self.load_subseq(subscript_thaw_out);
                            self.ctx.command_next = self.ctx.command;
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                            result = CHECK_STATUS_GO_TO_SCRIPT;
                        }
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_TRUANT => {
                    if self.battler_check_truant(attacker) {
                        self.load_subseq(subscript_loafing_around);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_RECHARGING => {
                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_RECHARGING != 0 {
                        self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_RECHARGING;

                        self.load_subseq(subscript_recharging);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_FLINCH => {
                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_FLINCH != 0 {
                        self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_FLINCH;
                        self.ctx.move_fail_flags[a].set_flinched(1);

                        self.load_subseq(subscript_flinched);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_DISABLE => {
                    if self.ctx.battle_mons[a].move_effects_data.disabled_move as u32 == self.ctx.move_temp {
                        self.ctx.move_fail_flags[a].set_disabled(1);

                        self.load_subseq(subscript_move_is_disabled);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_TAUNT => {
                    if self.ctx.battle_mons[a].move_effects_data.taunted_turns() != 0
                        && self.ctx.ai_context.move_table[self.ctx.move_cur as usize].power == 0
                    {
                        self.ctx.move_fail_flags[a].set_taunted(1);

                        self.load_subseq(subscript_move_fail_taunted);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_IMPRISON => {
                    if self.move_imprisoned(attacker, self.ctx.move_cur as i32) {
                        self.ctx.move_fail_flags[a].set_imprisoned(1);

                        self.load_subseq(subscript_move_is_imprisoned);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_GRAVITY => {
                    if self.move_fails_in_high_gravity(attacker, self.ctx.move_cur as i32) {
                        self.ctx.move_fail_flags[a].set_gravity(1);

                        self.load_subseq(subscript_move_fail_gravity);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_HEAL_BLOCK => {
                    if self.move_heal_blocked(attacker, self.ctx.move_cur as i32) {
                        self.ctx.move_fail_flags[a].set_heal_blocked(1);

                        self.load_subseq(subscript_move_is_heal_blocked);
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                        result = CHECK_STATUS_DISRUPT_MOVE;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_CONFUSION => {
                    self.ctx.status_check_state += 1;

                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0 {
                        self.ctx.battle_mons[a].status_volatile = self.ctx.battle_mons[a].status_volatile.wrapping_sub(1 << VOLATILE_CONDITION_CONFUSION_SHIFT);

                        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0 {
                            if self.rand_next("BattleControllerPlayer_CheckStatusDisruption") & 1 != 0 {
                                self.load_subseq(subscript_confused);
                                self.ctx.command_next = self.ctx.command;
                                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                                result = CHECK_STATUS_GO_TO_SCRIPT;
                            } else {
                                self.ctx.move_fail_flags[a].set_confused(1);
                                self.ctx.defender = self.ctx.attacker;
                                self.ctx.msg_battler_temp = self.ctx.defender;

                                // CALC_SELF_HIT(MOVE_STRUGGLE, 40)
                                self.ctx.hp_calc_temp = self.battle_system_calc_move_damage(MOVE_STRUGGLE, 0, 0, 40, 0, attacker as u8, attacker as u8, 1);
                                let v = self.ctx.hp_calc_temp;
                                self.ctx.hp_calc_temp = self.battle_system_calc_damage_variance(v);
                                self.ctx.hp_calc_temp = self.ctx.hp_calc_temp.wrapping_mul(-1);

                                self.load_subseq(subscript_hurt_self_in_confusion);
                                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                                self.ctx.command_next = BATTLE_CONTROL_LOOP_FAINTED;

                                result = CHECK_STATUS_DISRUPT_MOVE;
                            }
                        } else {
                            self.load_subseq(subscript_snap_out_of_confusion);
                            self.ctx.command_next = self.ctx.command;
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                            result = CHECK_STATUS_GO_TO_SCRIPT;
                        }
                    }
                }

                CHECK_STATUS_STATE_PARALYSIS => {
                    if self.ctx.battle_mons[a].status & u::MON_CONDITION_PARALYSIS != 0 && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD {
                        if self.rand_next("BattleControllerPlayer_CheckStatusDisruption") % 4 == 0 {
                            self.ctx.move_fail_flags[a].set_paralyzed(1);

                            self.load_subseq(subscript_fully_paralyzed);
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                            self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                            result = CHECK_STATUS_DISRUPT_MOVE;
                        }
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_ATTRACT => {
                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_ATTRACT != 0 {
                        self.ctx.msg_battler_temp =
                            lowest_bit((self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_ATTRACT) >> VOLATILE_CONDITION_ATTRACT_SHIFT);

                        if self.rand_next("BattleControllerPlayer_CheckStatusDisruption") & 1 != 0 {
                            self.load_subseq(subscript_infatuated);
                            self.ctx.command_next = self.ctx.command;
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                            result = CHECK_STATUS_GO_TO_SCRIPT;
                        } else {
                            self.ctx.move_fail_flags[a].set_infatuated(1);

                            self.load_subseq(subscript_immobilized_by_love);
                            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                            self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;

                            result = CHECK_STATUS_DISRUPT_MOVE;
                        }
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_STATE_BIDE => 'bide: {
                    self.ctx.status_check_state += 1;

                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_BIDE != 0 {
                        self.ctx.battle_mons[a].status_volatile = self.ctx.battle_mons[a].status_volatile.wrapping_sub(1 << VOLATILE_CONDITION_BIDE_SHIFT);

                        if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_BIDE == 0 && self.ctx.stored_damage[a] != 0 {
                            self.ctx.damage = self.ctx.stored_damage[a].wrapping_mul(2);

                            let last = self.ctx.last_hit_by_battler[a];
                            if self.ctx.battle_mons[last as usize].cur_hp != 0 {
                                self.ctx.defender = last;
                            } else {
                                self.ctx.defender = self.battle_system_random_opponent(attacker);

                                if self.ctx.battle_mons[self.ctx.defender as usize].cur_hp == 0 {
                                    self.load_subseq(subscript_bide_no_target);
                                    self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
                                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                                    result = CHECK_STATUS_GO_TO_SCRIPT;
                                    break 'bide;
                                }
                            }
                        }

                        self.load_subseq(subscript_bide_end);
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        result = CHECK_STATUS_GO_TO_SCRIPT;
                    }
                }

                CHECK_STATUS_STATE_SELF_THAW => {
                    if self.ctx.battle_mons[a].status & u::MON_CONDITION_FREEZE != 0
                        && (move_effect == BATTLE_EFFECT_THAW_AND_BURN_HIT || move_effect == BATTLE_EFFECT_RECOIL_BURN_HIT)
                    {
                        self.load_subseq(subscript_defrosted_by_move);
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        result = CHECK_STATUS_GO_TO_SCRIPT;
                    }

                    self.ctx.status_check_state += 1;
                }

                CHECK_STATUS_END => {
                    self.ctx.status_check_state = CHECK_STATUS_START;
                    result = CHECK_STATUS_DONE;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("status check state {s}")),
            }
            if result != CHECK_STATUS_LOOP_BACK {
                break;
            }
        }

        self.battle_mon_copy_to_party(attacker);

        if result == CHECK_STATUS_DISRUPT_MOVE {
            self.ctx.battle_status_mask |= u::SYSCTL_CHECK_LOOP_ONLY_ONCE;
            self.ctx.move_status_flags |= u::MOVE_STATUS_NO_MORE_WORK;
        }

        result != CHECK_STATUS_DONE
    }

    /// `BattleControllerPlayer_TriggerImmunityAbilities` (battle_controller_player.c:2782).
    pub(crate) fn battle_controller_player_trigger_immunity_abilities(&mut self) -> bool {
        let mut result = STATE_PROCESSING;

        loop {
            match self.ctx.ability_check_state {
                IMMUNITY_ABILITY_STATE_CHECK => {
                    let (atk, def) = (self.ctx.attacker, self.ctx.defender);
                    let next_seq = self.battle_system_trigger_immunity_ability(atk, def);

                    if (next_seq != 0 && self.ctx.move_status_flags & u::MOVE_STATUS_DID_NOT_HIT == 0) || next_seq == subscript_blocked_by_soundproof {
                        self.load_subseq(next_seq);
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.move_status_flags |= u::MOVE_STATUS_NO_MORE_WORK;

                        result = STATE_BREAK_OUT;
                    }

                    self.ctx.ability_check_state += 1;
                }

                IMMUNITY_ABILITY_STATE_END => {
                    self.ctx.ability_check_state = IMMUNITY_ABILITY_STATE_START;
                    result = STATE_DONE;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("immunity ability check state {s}")),
            }
            if result != STATE_PROCESSING {
                break;
            }
        }

        result != STATE_DONE
    }

    /// `BattleControllerPlayer_LoadQuickClawCheck` (battle_controller_player.c:2823).
    pub(crate) fn battle_controller_player_load_quick_claw_check(&mut self) -> bool {
        self.load_subseq(subscript_check_quick_claw);

        self.ctx.command_next = self.ctx.command;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

        true
    }

    /// `CalcMoveType` (battle_controller_player.c:2835).
    /// (Renamed: battle_lib.c has a static function of the same name.)
    pub(crate) fn controller_calc_move_type(&mut self, attacker: i32, move_: i32) -> i32 {
        if self.battler_ability(attacker) as i32 == ABILITY_NORMALIZE {
            return TYPE_NORMAL;
        } else if self.ctx.move_type != 0 {
            return self.ctx.move_type;
        }

        self.sv_move_data(move_ as u32).type_ as i32
    }

    /// `BattleControllerPlayer_CheckMoveHitAccuracy` (battle_controller_player.c:2865).
    pub(crate) fn battle_controller_player_check_move_hit_accuracy(&mut self, attacker: i32, defender: i32, move_: i32) -> i32 {
        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_CATCH_TUTORIAL != 0 {
            return 0;
        }

        let (au, du) = (attacker as usize, defender as usize);
        let move_type = self.controller_calc_move_type(attacker, move_) as u8;
        let move_class = self.sv_move_data(move_ as u32).class;
        let mut acc_stages: i8 = (self.ctx.battle_mons[au].stat_boosts[BATTLE_STAT_ACCURACY as usize] as i32 - 6) as i8;
        let mut eva_stages: i8 = (6 - self.ctx.battle_mons[du].stat_boosts[BATTLE_STAT_EVASION as usize] as i32) as i8;

        if self.battler_ability(attacker) as i32 == ABILITY_SIMPLE {
            acc_stages = (acc_stages as i32 * 2) as i8;
        }
        if self.battler_ignorable_ability(attacker, defender, ABILITY_SIMPLE) {
            eva_stages = (eva_stages as i32 * 2) as i8;
        }
        if self.battler_ignorable_ability(attacker, defender, ABILITY_UNAWARE) {
            acc_stages = 0;
        }
        if self.battler_ability(attacker) as i32 == ABILITY_UNAWARE {
            eva_stages = 0;
        }
        // MON_IS_IDENTIFIED(defender)
        if (self.ctx.battle_mons[du].status_volatile & u::VOLATILE_CONDITION_FORESIGHT != 0
            || self.ctx.battle_mons[du].move_effects_mask & u::MOVE_EFFECT_MIRACLE_EYE != 0)
            && eva_stages < 0
        {
            eva_stages = 0;
        }

        let mut sum_stages: i8 = (6 + eva_stages as i32 + acc_stages as i32) as i8;
        if sum_stages < 0 {
            sum_stages = 0;
        }
        if sum_stages > 12 {
            sum_stages = 12;
        }

        let mut hit_rate: u16 = self.sv_move_data(move_ as u32).accuracy as u16;
        if hit_rate == 0 {
            return 0;
        }

        // Charge-up moves don't consider accuracy on their first turn
        if self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN != 0 {
            return 0;
        }

        // These moves shouldn't use this formula
        if self.ctx.battle_status_mask & u::SYSCTL_NONSTANDARD_ACC_CHECK != 0 {
            return 0;
        }

        if self.sv_no_cloud_nine()
            && self.ctx.field_conditions_mask & u::FIELD_CONDITION_SUNNY != 0
            && self.sv_move_data(move_ as u32).effect as i32 == BATTLE_EFFECT_THUNDER
        {
            hit_rate = 50;
        }

        let (num, den) = HIT_RATE_BY_STAGE[sum_stages as usize];
        hit_rate = (hit_rate as i32 * num as i32) as u16;
        hit_rate = (hit_rate as i32 / den as i32) as u16;

        if self.battler_ability(attacker) as i32 == ABILITY_COMPOUND_EYES {
            hit_rate = (hit_rate as i32 * 130 / 100) as u16;
        }

        if self.sv_no_cloud_nine() {
            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_SANDSTORM != 0 && self.battler_ignorable_ability(attacker, defender, ABILITY_SAND_VEIL) {
                hit_rate = (hit_rate as i32 * 80 / 100) as u16;
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_HAILING != 0 && self.battler_ignorable_ability(attacker, defender, ABILITY_SNOW_CLOAK) {
                hit_rate = (hit_rate as i32 * 80 / 100) as u16;
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_DEEP_FOG != 0 {
                hit_rate = (hit_rate as i32 * 6 / 10) as u16;
            }
        }

        if self.battler_ability(attacker) as i32 == ABILITY_HUSTLE && move_class as i32 == CLASS_PHYSICAL {
            hit_rate = (hit_rate as i32 * 80 / 100) as u16;
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_TANGLED_FEET)
            && self.ctx.battle_mons[du].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0
        {
            hit_rate = (hit_rate as i32 * 50 / 100) as u16;
        }

        let mut item_effect = self.battler_held_item_effect(defender);
        let mut item_power = self.battler_held_item_power(defender, 0);

        if item_effect == HOLD_EFFECT_ACC_REDUCE {
            hit_rate = (hit_rate as i32 * (100 - item_power) / 100) as u16;
        }

        item_effect = self.battler_held_item_effect(attacker);
        item_power = self.battler_held_item_power(attacker, 0);

        if item_effect == HOLD_EFFECT_ACCURACY_UP {
            hit_rate = (hit_rate as i32 * (100 + item_power) / 100) as u16;
        }

        if item_effect == HOLD_EFFECT_ACCURACY_UP_SLOWER && self.battler_moved_this_turn(defender) {
            hit_rate = (hit_rate as i32 * (100 + item_power) / 100) as u16;
        }

        if self.ctx.battle_mons[au].move_effects_data.micle_berry() != 0 {
            self.ctx.battle_mons[au].move_effects_data.set_micle_berry(0);
            hit_rate = (hit_rate as i32 * 120 / 100) as u16;
        }

        if self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY != 0 {
            hit_rate = (hit_rate as i32 * 10 / 6) as u16;
        }

        if (self.rand_next("BattleControllerPlayer_CheckMoveHitAccuracy") as i32 % 100) + 1 > hit_rate as i32 {
            self.ctx.move_status_flags |= u::MOVE_STATUS_MISSED;
        }

        0
    }

    /// `BattleControllerPlayer_CheckMoveHitOverrides` (battle_controller_player.c:3001).
    pub(crate) fn battle_controller_player_check_move_hit_overrides(&mut self, attacker: i32, defender: i32, move_: i32) -> i32 {
        if self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN != 0 {
            return 0;
        }

        let du = defender as usize;
        if self.ctx.turn_flags[du].protecting() != 0
            && self.sv_move_data(move_ as u32).flags as i32 & MOVE_FLAG_CAN_PROTECT != 0
            && (move_ != MOVE_CURSE || self.move_is_ghost_curse(move_ as u16, attacker)) // Ghost-Curse can be Protected
            && (!self.move_is_multi_turn(move_) || self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN != 0)
        {
            self.battler_unlock_move_choice(attacker);
            self.ctx.move_status_flags |= u::MOVE_STATUS_PROTECTED;
            return 0;
        }

        // MON_IS_LOCKED_ONTO(attacker, defender)
        let locked_onto = self.ctx.battle_mons[du].move_effects_mask & u::MOVE_EFFECT_LOCK_ON != 0
            && self.ctx.battle_mons[du].move_effects_data.lock_on_target() as i32 == attacker;
        if self.ctx.battle_status_mask & u::SYSCTL_NONSTANDARD_ACC_CHECK == 0
            && (locked_onto
                || self.battler_ability(attacker) as i32 == ABILITY_NO_GUARD
                || self.battler_ability(defender) as i32 == ABILITY_NO_GUARD)
        {
            self.ctx.move_status_flags &= !u::MOVE_STATUS_MISSED;
            return 0;
        }

        if self.sv_no_cloud_nine() {
            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_RAINING != 0 && self.sv_move_data(move_ as u32).effect as i32 == BATTLE_EFFECT_THUNDER {
                self.ctx.move_status_flags &= !u::MOVE_STATUS_MISSED;
            }

            if self.ctx.field_conditions_mask & u::FIELD_CONDITION_HAILING != 0 && self.sv_move_data(move_ as u32).effect as i32 == BATTLE_EFFECT_BLIZZARD {
                self.ctx.move_status_flags &= !u::MOVE_STATUS_MISSED;
            }
        }

        let bsm = self.ctx.battle_status_mask;
        let dmask = self.ctx.battle_mons[du].move_effects_mask;
        if self.ctx.move_status_flags & u::MOVE_STATUS_BYPASSED_ACCURACY == 0
            && self.sv_current_move_data().range as i32 != RANGE_OPPONENT_SIDE
            && ((bsm & u::SYSCTL_HIT_DURING_FLY == 0 && dmask & u::MOVE_EFFECT_AIRBORNE != 0)
                || (bsm & u::SYSCTL_HIT_DURING_SHADOW_FORCE == 0 && dmask & u::MOVE_EFFECT_SHADOW_FORCE != 0)
                || (bsm & u::SYSCTL_HIT_DURING_DIG == 0 && dmask & u::MOVE_EFFECT_UNDERGROUND != 0)
                || (bsm & u::SYSCTL_HIT_DURING_DIVE == 0 && dmask & u::MOVE_EFFECT_UNDERWATER != 0))
        {
            self.ctx.move_status_flags |= u::MOVE_STATUS_SEMI_INVULNERABLE;
        }

        0
    }

    /// `BattleControllerPlayer_MoveStolen` (battle_controller_player.c:3059).
    pub(crate) fn battle_controller_player_move_stolen(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();

        if self.ctx.defender == BATTLER_NONE {
            return false;
        }

        let (a, d) = (self.ctx.attacker as usize, self.ctx.defender as usize);
        if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0
            && self.ctx.turn_flags[d].magic_coat() != 0
            && self.sv_current_move_data().flags as i32 & MOVE_FLAG_CAN_MAGIC_COAT != 0
        {
            self.ctx.turn_flags[d].set_magic_coat(0);

            self.ctx.move_protect[a] = 0;
            self.ctx.move_prev_by_battler[a] = self.ctx.move_temp as u16;
            self.ctx.move_prev = self.ctx.move_temp;

            self.ctx.battle_status_mask |= u::SYSCTL_REUSE_LAST_MOVE;

            self.load_subseq(subscript_magic_coat);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            let (atk, def) = (self.ctx.attacker, self.ctx.defender);
            self.battle_system_dec_pp_for_pressure(def, atk);
            return true;
        }

        for i in 0..max_battlers {
            let battler = self.ctx.mon_speed_order[i as usize] as i32;
            if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0
                && self.ctx.turn_flags[battler as usize].snatching() != 0
                && self.sv_current_move_data().flags as i32 & MOVE_FLAG_CAN_SNATCH != 0
            {
                self.ctx.msg_battler_temp = battler;
                self.ctx.turn_flags[battler as usize].set_snatching(0);

                if self.ctx.battle_status_mask & u::SYSCTL_REUSE_LAST_MOVE == 0 {
                    self.ctx.move_protect[a] = 0;
                    self.ctx.move_prev_by_battler[a] = self.ctx.move_temp as u16;
                    self.ctx.move_prev = self.ctx.move_temp;

                    self.ctx.battle_status_mask |= u::SYSCTL_REUSE_LAST_MOVE;
                }

                self.load_subseq(subscript_snatch);
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                let atk = self.ctx.attacker;
                self.battle_system_dec_pp_for_pressure(battler, atk);
                return true;
            }
        }

        false
    }

    /// `BattleControllerPlayer_ExecScript` (battle_controller_player.c:3115).
    pub(crate) fn battle_controller_player_exec_script(&mut self) {
        if self.battle_script_exec() {
            self.ctx.script_cursor = 0;
            self.ctx.command = self.ctx.command_next;
        }
    }

    /// `BattleControllerPlayer_BeforeMove` (battle_controller_player.c:3137).
    pub(crate) fn battle_controller_player_before_move(&mut self) {
        // The switch falls through from each case to the next.
        let s = self.ctx.before_move_check_state;
        if s == BEFORE_MOVE_STATE_QUICK_CLAW {
            self.battle_controller_player_load_quick_claw_check();
            self.ctx.before_move_check_state += 1;
            return;
        }
        let in_switch = (BEFORE_MOVE_STATE_STATUS_DISRUPTION..=BEFORE_MOVE_STATE_REDIRECT_TARGET).contains(&s);

        if in_switch && s <= BEFORE_MOVE_STATE_STATUS_DISRUPTION {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_STATUS_CHECK == 0 && self.battle_controller_player_check_status_disruption() {
                return;
            }
            self.ctx.before_move_check_state += 1;
        }

        if in_switch && s <= BEFORE_MOVE_STATE_CHECK_OBEDIENCE {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_OBEDIENCE_CHECK == 0 {
                // `nextSeq` is uninitialised in the C; it is set whenever the result is not SUCCESS.
                let mut next_seq = 0;
                let result = self.battle_controller_player_check_obedience(&mut next_seq);

                if result != 0 {
                    match result {
                        OBEY_CHECK_DO_NOTHING => self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS,
                        OBEY_CHECK_DIFFERENT_MOVE => self.ctx.command_next = self.ctx.command,
                        OBEY_CHECK_HIT_SELF => self.ctx.command_next = BATTLE_CONTROL_LOOP_FAINTED,
                        _ => {}
                    }

                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                    self.load_subseq(next_seq);

                    return;
                }
            }

            self.ctx.before_move_check_state += 1;
        }

        if in_switch && s <= BEFORE_MOVE_STATE_DECREMENT_PP {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_PP_DECREMENT == 0 && self.battle_controller_player_decrement_pp() {
                return;
            }

            self.ctx.before_move_check_state += 1;
        }

        if in_switch && s <= BEFORE_MOVE_STATE_CHECK_TARGET_EXISTS {
            if self.battle_controller_player_has_no_target() {
                return;
            }

            self.ctx.before_move_check_state += 1;
        }

        if in_switch && s <= BEFORE_MOVE_STATE_CHECK_STOLEN {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_STOLEN_CHECK == 0 && self.battle_controller_player_move_stolen() {
                return;
            }

            self.ctx.before_move_check_state += 1;
        }

        if in_switch {
            let (atk, mv) = (self.ctx.attacker, self.ctx.move_cur as u16);
            self.battle_system_check_redirection_abilities(atk, mv);
            self.ctx.before_move_check_state = BEFORE_MOVE_START;
        }

        if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS != 0 {
            self.ctx.command = BATTLE_CONTROL_MOVE_FAILED;
        } else {
            self.ctx.battle_status_mask2 |= u::SYSCTL_MOVE_SUCCEEDED;

            let mv = self.ctx.move_cur as i32;
            self.battle_system_load_script(NARC_INDEX_BATTLE__SKILL__WAZA_SEQ, mv);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_TRY_MOVE;

            self.battle_system_update_last_resort();
        }

        self.battle_system_update_metronome_count();
    }

    /// `BattleControllerPlayer_TryMove` (battle_controller_player.c:3237).
    pub(crate) fn battle_controller_player_try_move(&mut self) {
        // The switch falls through from each case to the next.
        let s = self.ctx.try_move_check_state;
        let in_switch = (TRY_MOVE_STATE_CHECK_VALID_TARGET..=TRY_MOVE_END).contains(&s);

        if in_switch && s <= TRY_MOVE_STATE_CHECK_VALID_TARGET {
            self.ctx.try_move_check_state += 1;

            if self.battle_controller_player_has_no_target() {
                return;
            }
        }

        if in_switch && s <= TRY_MOVE_STATE_TRIGGER_REDIRECTION_ABILITIES {
            self.ctx.try_move_check_state += 1;

            if self.battle_system_trigger_redirection_abilities() {
                return;
            }
        }

        if in_switch && s <= TRY_MOVE_STATE_CHECK_MOVE_HITS {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_ACCURACY_CHECK == 0 && self.ctx.defender != BATTLER_NONE && {
                let (a, d, m) = (self.ctx.attacker, self.ctx.defender, self.ctx.move_cur as i32);
                self.battle_controller_player_check_move_hit_accuracy(a, d, m) == 1
            } {
                return;
            }

            self.ctx.try_move_check_state += 1;
        }

        if in_switch && s <= TRY_MOVE_STATE_CHECK_MOVE_HIT_OVERRIDES {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_ACCURACY_OVERRIDES == 0 && self.ctx.defender != BATTLER_NONE && {
                let (a, d, m) = (self.ctx.attacker, self.ctx.defender, self.ctx.move_cur as i32);
                self.battle_controller_player_check_move_hit_overrides(a, d, m) == 1
            } {
                return;
            }

            self.ctx.try_move_check_state += 1;
        }

        if in_switch && s <= TRY_MOVE_STATE_CHECK_TYPE_CHART {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_TYPE_CHART_CHECK == 0
                && self.ctx.defender != BATTLER_NONE
                && self.battle_controller_player_check_type_chart() == 1
            {
                return;
            }

            self.ctx.try_move_check_state += 1;
        }

        if in_switch && s <= TRY_MOVE_STATE_TRIGGER_IMMUNITY_ABILITIES {
            if self.ctx.multi_hit_check_flags & u::SYSCTL_SKIP_IMMUNITY_TRIGGERS == 0
                && self.ctx.defender != BATTLER_NONE
                && self.battle_controller_player_trigger_immunity_abilities()
            {
                return;
            }

            self.ctx.try_move_check_state += 1;
        }

        if in_switch {
            self.ctx.try_move_check_state = TRY_MOVE_START;
        }

        self.ctx.command = BATTLE_CONTROL_PRIMARY_EFFECT;
    }

    /// `BattleControllerPlayer_PrimaryEffect` (battle_controller_player.c:3298).
    pub(crate) fn battle_controller_player_primary_effect(&mut self) {
        let mut next_seq = 0;
        if self.battle_system_trigger_primary_effect(&mut next_seq) {
            self.load_subseq(next_seq);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_MOVE_FAILED;

            return;
        }

        self.ctx.command = BATTLE_CONTROL_MOVE_FAILED;
    }

    /// `BattleControllerPlayer_CheckMoveFailure` (battle_controller_player.c:3312).
    pub(crate) fn battle_controller_player_check_move_failure(&mut self) {
        if self.ctx.move_status_flags & u::MOVE_STATUS_NO_MORE_WORK != 0 {
            self.ctx.command = BATTLE_CONTROL_LOOP_SPREAD_MOVES;
        } else if self.ctx.move_status_flags & u::MOVE_STATUS_NO_PP != 0 {
            self.load_subseq(subscript_no_pp);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
        } else if self.ctx.multi_hit_loop != 0 && self.ctx.move_status_flags & u::MOVE_STATUS_MISSED != 0 {
            // Thrashing moves have a special status flag.
            self.ctx.move_status_flags &= !u::MOVE_STATUS_MISSED;
            self.ctx.move_status_flags |= u::MOVE_STATUS_MULTI_HIT_DISRUPTED;
            self.ctx.command = BATTLE_CONTROL_AFTER_MOVE_MESSAGE;
        } else if self.ctx.move_status_flags & u::MOVE_STATUS_DID_NOT_HIT != 0 {
            self.load_subseq(subscript_missed);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_LOOP_FAINTED; // crash damage can kill
        } else {
            self.ctx.command = BATTLE_CONTROL_USE_MOVE;
        }
    }

    /// `BattleControllerPlayer_UseMove` (battle_controller_player.c:3334).
    pub(crate) fn battle_controller_player_use_move(&mut self) {
        self.load_subseq(subscript_use_move);
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        self.ctx.command_next = BATTLE_CONTROL_UPDATE_HP;
    }

    /// `BattleControllerPlayer_UpdateHP` (battle_controller_player.c:3341).
    pub(crate) fn battle_controller_player_update_hp(&mut self) {
        if self.ctx.move_status_flags & u::MOVE_STATUS_ONE_HIT_KO != 0 {
            let d = self.ctx.defender as usize;
            self.ctx.damage = self.ctx.battle_mons[d].max_hp.wrapping_mul(u32::MAX) as i32; // maxHP * -1
        }

        if self.ctx.damage != 0 {
            let (attacker, defender) = (self.ctx.attacker, self.ctx.defender);
            let (a, d) = (attacker as usize, defender as usize);
            let item_effect = self.battler_held_item_effect(defender);
            let item_power = self.battler_held_item_power(defender, 0);

            // GF_ASSERT(battleCtx->damage < 0)

            if self.battle_system_get_battler_side(attacker) == self.battle_system_get_battler_side(defender) {
                // display: BattleController_EmitIncrementRecord(RECORD_ATTACKED_ALLY) (game record)
            }

            self.ctx.last_hit_by_battler[d] = attacker;

            if self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_SUBSTITUTE != 0 && self.ctx.damage < 0 {
                let sub_hp = self.ctx.battle_mons[d].move_effects_data.substitute_hp;
                if sub_hp.wrapping_add(self.ctx.damage) <= 0 {
                    self.ctx.self_turn_flags[a].shell_bell_damage_dealt =
                        self.ctx.self_turn_flags[a].shell_bell_damage_dealt.wrapping_add(sub_hp.wrapping_mul(-1));
                    self.ctx.battle_mons[d].status_volatile &= !u::VOLATILE_CONDITION_SUBSTITUTE;
                    self.ctx.hit_damage = sub_hp.wrapping_mul(-1);
                    self.ctx.battle_mons[d].move_effects_data.substitute_hp = 0;
                } else {
                    self.ctx.self_turn_flags[a].shell_bell_damage_dealt = self.ctx.self_turn_flags[a].shell_bell_damage_dealt.wrapping_add(self.ctx.damage);
                    self.ctx.battle_mons[d].move_effects_data.substitute_hp = sub_hp.wrapping_add(self.ctx.damage);
                    self.ctx.hit_damage = self.ctx.damage;
                }

                self.ctx.self_turn_flags[d].status_flags |= SELF_TURN_FLAG_SUBSTITUTE_HIT;
                self.ctx.msg_battler_temp = defender;

                self.load_subseq(subscript_hit_substitute);
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                self.ctx.command_next = BATTLE_CONTROL_AFTER_MOVE_MESSAGE;

                return;
            }

            if self.sv_current_move_data().effect as i32 == BATTLE_EFFECT_LEAVE_WITH_1_HP && self.ctx.battle_mons[d].cur_hp.wrapping_add(self.ctx.damage) <= 0 {
                self.ctx.damage = (self.ctx.battle_mons[d].cur_hp - 1).wrapping_mul(-1);
            }

            if self.ctx.turn_flags[d].enduring() == 0 {
                if item_effect == HOLD_EFFECT_MAYBE_ENDURE && (self.rand_next("BattleControllerPlayer_UpdateHP") as i32 % 100) < item_power {
                    self.ctx.self_turn_flags[d].set_focus_item_activated(1);
                }

                if item_effect == HOLD_EFFECT_ENDURE && self.ctx.battle_mons[d].cur_hp as u32 == self.ctx.battle_mons[d].max_hp {
                    self.ctx.self_turn_flags[d].set_focus_item_activated(1);
                }
            }

            if (self.ctx.turn_flags[d].enduring() != 0 || self.ctx.self_turn_flags[d].focus_item_activated() != 0)
                && self.ctx.battle_mons[d].cur_hp.wrapping_add(self.ctx.damage) <= 0
            {
                self.ctx.damage = (self.ctx.battle_mons[d].cur_hp - 1).wrapping_mul(-1);

                if self.ctx.turn_flags[d].enduring() != 0 {
                    self.ctx.move_status_flags |= u::MOVE_STATUS_ENDURED;
                } else {
                    self.ctx.move_status_flags |= u::MOVE_STATUS_ENDURED_ITEM;
                }
            }

            self.ctx.stored_damage[d] = self.ctx.stored_damage[d].wrapping_add(self.ctx.damage);

            if self.ctx.battle_mons[d].times_damaged < 0xFF {
                self.ctx.battle_mons[d].times_damaged += 1;
            }

            let class = self.sv_current_move_data().class as i32;
            let damage = self.ctx.damage;
            if class == CLASS_PHYSICAL {
                let tf = &mut self.ctx.turn_flags[d];
                tf.physical_damage_taken_from[a] = damage;
                tf.physical_damage_last_attacker = attacker;
                tf.physical_damage_attacker_mask |= flag_index(attacker) as i32;
                self.ctx.self_turn_flags[d].physical_damage_taken = damage;
                self.ctx.self_turn_flags[d].physical_damage_last_attacker = attacker;
            } else if class == CLASS_SPECIAL {
                let tf = &mut self.ctx.turn_flags[d];
                tf.special_damage_taken_from[a] = damage;
                tf.special_damage_last_attacker = attacker;
                tf.special_damage_attacker_mask |= flag_index(attacker) as i32;
                self.ctx.self_turn_flags[d].special_damage_taken = damage;
                self.ctx.self_turn_flags[d].special_damage_last_attacker = attacker;
            }

            if self.ctx.battle_mons[d].cur_hp.wrapping_add(damage) <= 0 {
                self.ctx.self_turn_flags[a].shell_bell_damage_dealt =
                    self.ctx.self_turn_flags[a].shell_bell_damage_dealt.wrapping_add(self.ctx.battle_mons[d].cur_hp.wrapping_mul(-1));
            } else {
                self.ctx.self_turn_flags[a].shell_bell_damage_dealt = self.ctx.self_turn_flags[a].shell_bell_damage_dealt.wrapping_add(damage);
            }

            self.ctx.turn_flags[d].last_damage_taken = damage;
            self.ctx.turn_flags[d].last_attacker = attacker;
            self.ctx.msg_battler_temp = defender;
            self.ctx.hp_calc_temp = damage;

            self.load_subseq(subscript_update_hp);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_AFTER_MOVE_MESSAGE;
            self.ctx.battle_status_mask |= u::SYSCTL_MOVE_HIT;
        } else {
            self.ctx.command = BATTLE_CONTROL_AFTER_MOVE_MESSAGE;
        }
    }

    /// The ONE_HIT_TRIGGER_SECONDARY / MULTI_HIT_TRIGGER_SECONDARY case.
    fn after_move_message_secondary(&mut self) -> bool {
        let mut secondary_eff_seq = 0;
        self.ctx.after_move_message_state += 1;
        if self.battle_system_trigger_secondary_effect(&mut secondary_eff_seq) && self.ctx.move_status_flags & u::MOVE_STATUS_DID_NOT_HIT == 0 {
            self.load_subseq(secondary_eff_seq);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            return true;
        }
        false
    }

    /// The ONE_HIT_FORM_CHANGE / MULTI_HIT_FORM_CHANGE case (always returns).
    fn after_move_message_form_change(&mut self) {
        self.ctx.after_move_message_state += 1;

        // Shaymin changes forms from Sky to Land whenever it is Frozen.
        self.load_subseq(subscript_check_shaymin_form);
        self.ctx.command_next = self.ctx.command;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
    }

    /// The ONE_HIT_TRIGGER_ABILITY / MULTI_HIT_TRIGGER_ABILITY case.
    fn after_move_message_ability(&mut self) -> bool {
        let mut ability_seq = 0;

        self.ctx.after_move_message_state += 1;
        if self.battle_system_trigger_ability_on_hit(&mut ability_seq) {
            self.load_subseq(ability_seq);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            return true;
        }
        false
    }

    /// `BattleControllerPlayer_AfterMoveMessage` (battle_controller_player.c:3467).
    pub(crate) fn battle_controller_player_after_move_message(&mut self) {
        // The inner switches fall through from each case to the next.
        let s = self.ctx.after_move_message_state;
        match self.ctx.after_move_message_type {
            AFTER_MOVE_MESSAGE_ONE_HIT => 'sw: {
                if s < 0 {
                    break 'sw;
                }
                if s <= ONE_HIT_CRITICAL {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_critical_message() {
                        return;
                    }
                }
                if s <= ONE_HIT_STATUS {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_followup_message() {
                        return;
                    }
                }
                if s <= ONE_HIT_TRIGGER_SECONDARY && self.after_move_message_secondary() {
                    return;
                }
                if s <= ONE_HIT_FORM_CHANGE {
                    self.after_move_message_form_change();
                    return;
                }
                if s <= ONE_HIT_RAGE {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_rage_building() {
                        return;
                    }
                }
                if s <= ONE_HIT_TRIGGER_ABILITY && self.after_move_message_ability() {
                    return;
                }
                if s <= ONE_HIT_EXTRA_FLINCH {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_check_extra_flinch() {
                        return;
                    }
                }
            }

            AFTER_MOVE_MESSAGE_MULTI_HIT => 'sw: {
                if s < 0 {
                    break 'sw;
                }
                if s <= MULTI_HIT_CRITICAL {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_critical_message() {
                        return;
                    }
                }
                if s <= MULTI_HIT_TRIGGER_SECONDARY && self.after_move_message_secondary() {
                    return;
                }
                if s <= MULTI_HIT_FORM_CHANGE {
                    self.after_move_message_form_change();
                    return;
                }
                if s <= MULTI_HIT_RAGE {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_rage_building() {
                        return;
                    }
                }
                if s <= MULTI_HIT_TRIGGER_ABILITY && self.after_move_message_ability() {
                    return;
                }
                if s <= MULTI_HIT_STATUS {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_followup_message() {
                        return;
                    }
                }
                if s <= MULTI_HIT_EXTRA_FLINCH {
                    self.ctx.after_move_message_state += 1;
                    if self.battle_controller_player_check_extra_flinch() {
                        return;
                    }
                }
            }

            _ => {}
        }

        self.ctx.after_move_message_state = AFTER_MOVE_MESSAGE_START;
        self.ctx.command = BATTLE_CONTROL_AFTER_MOVE_EFFECT;
    }

    /// `BattleControllerPlayer_LeftoverState29` (battle_controller_player.c:3607).
    pub(crate) fn battle_controller_player_leftover_state29(&mut self) {}

    /// `CalcCurrentMoveType` (battle_controller_player.c:3612).
    pub(crate) fn calc_current_move_type(&mut self) -> i32 {
        if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_NORMALIZE {
            return TYPE_NORMAL;
        } else if self.ctx.move_type != 0 {
            return self.ctx.move_type;
        }

        self.sv_current_move_data().type_ as i32
    }

    /// `BattleControllerPlayer_AfterMoveEffects` (battle_controller_player.c:3638).
    pub(crate) fn battle_controller_player_after_move_effects(&mut self) {
        // The switch falls through from each case to the next.
        let s = self.ctx.after_move_effect_state;
        let in_switch = (AFTER_MOVE_EFFECT_TOGGLE_VANISH_FLAG..=AFTER_MOVE_EFFECT_HELD_ITEM_STATUS).contains(&s);

        if in_switch && s <= AFTER_MOVE_EFFECT_TOGGLE_VANISH_FLAG {
            let mut any_flipped = false;
            while self.ctx.after_move_effect_temp < self.battle_system_get_max_battlers() {
                let t = self.ctx.after_move_effect_temp as usize;
                if self.ctx.battle_mons[t].move_effects_mask & u::MOVE_EFFECT_SEMI_INVULNERABLE == 0
                    && self.ctx.battle_mons[t].move_effects_temp & u::MOVE_EFFECT_SEMI_INVULNERABLE != 0
                {
                    self.ctx.battle_mons[t].move_effects_temp &= !u::MOVE_EFFECT_SEMI_INVULNERABLE;

                    self.load_subseq(subscript_vanish_off);
                    self.ctx.msg_battler_temp = self.ctx.after_move_effect_temp;
                    self.ctx.command_next = self.ctx.command;
                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                    any_flipped = true;
                }

                self.ctx.after_move_effect_temp += 1;

                if any_flipped {
                    return;
                }
            }

            self.ctx.after_move_effect_state += 1;
            self.ctx.after_move_effect_temp = 0;
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_SYNCHRONIZE_STATUS {
            self.ctx.after_move_effect_state += 1;

            let cmd = self.ctx.command;
            if self.battle_system_synchronize_status(cmd) {
                return;
            }
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_TRIGGER_SWITCH_IN_EFFECTS {
            let switchin_seq = self.battle_system_trigger_effect_on_switch();
            if switchin_seq != 0 {
                self.load_subseq(switchin_seq);
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                return;
            }

            self.ctx.after_move_effect_state += 1;
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_ATTACKER_ITEM {
            self.ctx.after_move_effect_state += 1;

            let atk = self.ctx.attacker;
            if self.battle_system_trigger_held_item(atk) {
                return;
            }
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_DEFENDER_ITEM {
            self.ctx.after_move_effect_state += 1;

            let def = self.ctx.defender;
            if def != BATTLER_NONE && self.battle_system_trigger_held_item(def) {
                return;
            }
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_TRIGGER_ITEMS_ON_HIT {
            self.ctx.after_move_effect_state += 1;

            let mut item_seq = 0;
            if self.battle_system_trigger_held_item_on_hit(&mut item_seq) {
                self.load_subseq(item_seq);
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                return;
            }
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_THAW_DEFENDER {
            let move_type = self.calc_current_move_type();
            self.ctx.after_move_effect_state += 1;

            let defender = self.ctx.defender;
            if defender != BATTLER_NONE && {
                let d = defender as usize;
                self.ctx.battle_mons[d].status & u::MON_CONDITION_FREEZE != 0
                    && self.ctx.move_status_flags & u::MOVE_STATUS_MULTI_HIT_DISRUPTED == 0
                    && defender != self.ctx.attacker
                    && (self.ctx.self_turn_flags[d].physical_damage_taken != 0 || self.ctx.self_turn_flags[d].special_damage_taken != 0)
                    && self.ctx.battle_mons[d].cur_hp != 0
                    && move_type == TYPE_FIRE
            } {
                self.ctx.msg_battler_temp = defender;

                self.load_subseq(subscript_thaw_out);
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                return;
            }
        }

        if in_switch && s <= AFTER_MOVE_EFFECT_HELD_ITEM_STATUS {
            let mut result = false;
            let mut next_seq = 0;

            while self.ctx.after_move_effect_temp < self.battle_system_get_max_battlers() {
                let battler = self.ctx.mon_speed_order[self.ctx.after_move_effect_temp as usize] as i32;

                if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
                    self.ctx.after_move_effect_temp += 1;
                    continue;
                }

                self.ctx.after_move_effect_temp += 1;

                if self.battle_system_trigger_held_item_on_status(battler, &mut next_seq) {
                    self.ctx.msg_battler_temp = battler;

                    self.load_subseq(next_seq);
                    self.ctx.command_next = self.ctx.command;
                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                    result = true;
                    break;
                }
            }

            if !result {
                self.ctx.after_move_effect_state += 1;
                self.ctx.after_move_effect_temp = 0;
            }
            // break: the C goes on to the end below even when a script was loaded (its command is
            // then overwritten with LOOP_MULTI_HIT).
        }

        self.ctx.after_move_effect_state = AFTER_MOVE_EFFECT_START;
        self.ctx.after_move_effect_temp = 0;
        self.ctx.command = BATTLE_CONTROL_LOOP_MULTI_HIT;
    }

    /// `BattleControllerPlayer_LeftoverState32` (battle_controller_player.c:3772).
    pub(crate) fn battle_controller_player_leftover_state32(&mut self) {}

    /// `BattleControllerPlayer_LoopMultiHit` (battle_controller_player.c:3777).
    pub(crate) fn battle_controller_player_loop_multi_hit(&mut self) {
        let a = self.ctx.attacker as usize;
        if self.ctx.multi_hit_num_hits != 0 {
            if self.ctx.fainted_mon == BATTLER_NONE
                && self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP == 0 // e.g., Effect Spore
                && self.ctx.move_status_flags & u::MOVE_STATUS_MULTI_HIT_DISRUPTED == 0
            {
                self.ctx.multi_hit_counter = self.ctx.multi_hit_counter.wrapping_sub(1);
                if self.ctx.multi_hit_counter != 0 {
                    self.ctx.multi_hit_loop = 1;
                    self.battle_system_setup_loop();

                    self.ctx.battle_status_mask &= !u::SYSCTL_PLAYED_MOVE_ANIMATION; // force the animation to play again
                    self.ctx.multi_hit_check_flags = self.ctx.multi_hit_accuracy_check;

                    let mv = self.ctx.move_cur as i32;
                    self.battle_system_load_script(NARC_INDEX_BATTLE__SKILL__WAZA_SEQ, mv); // reload the move's script
                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                    self.ctx.command_next = BATTLE_CONTROL_TRY_MOVE;
                } else {
                    self.ctx.msg_temp = self.ctx.multi_hit_num_hits as i32;

                    self.load_subseq(subscript_hit_x_times);
                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                    self.ctx.command_next = BATTLE_CONTROL_LOOP_FAINTED;
                }
            } else {
                if self.ctx.fainted_mon != BATTLER_NONE || self.ctx.battle_mons[a].status & u::MON_CONDITION_SLEEP != 0 {
                    // If an effect (such as Effect Spore) puts the attacker to sleep or the target faints
                    // during the multi-hit loop, immediately terminate it.
                    self.ctx.msg_temp = self.ctx.multi_hit_num_hits as i32 - self.ctx.multi_hit_counter as i32 + 1;
                } else {
                    self.ctx.msg_temp = self.ctx.multi_hit_num_hits as i32 - self.ctx.multi_hit_counter as i32;
                }

                self.load_subseq(subscript_hit_x_times);
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                self.ctx.command_next = BATTLE_CONTROL_LOOP_FAINTED;
            }

            // display: BattleController_EmitClearMessageBox
        } else {
            self.ctx.command = BATTLE_CONTROL_LOOP_FAINTED;
        }
    }

    /// `BattleControllerPlayer_LoopWhileFainted` (battle_controller_player.c:3820).
    pub(crate) fn battle_controller_player_loop_while_fainted(&mut self) {
        if self.ctx.battle_status_mask & u::SYSCTL_MON_FAINTED != 0 {
            self.battle_controller_player_any_fainted(BATTLE_CONTROL_LOOP_FAINTED, BATTLE_CONTROL_LOOP_FAINTED, false);
        } else {
            self.ctx.command = BATTLE_CONTROL_LOOP_SPREAD_MOVES;
        }
    }

    /// `BattleControllerPlayer_LoopSpreadMoves` (battle_controller_player.c:3829).
    pub(crate) fn battle_controller_player_loop_spread_moves(&mut self) {
        if self.ctx.battle_status_mask2 & u::SYSCTL_MAGIC_COAT_REFLECTED != 0 {
            self.ctx.battle_status_mask2 &= !u::SYSCTL_MAGIC_COAT_REFLECTED;
            self.ctx.defender = self.ctx.attacker;
            self.ctx.attacker = self.ctx.magic_coat_mon;
        }

        self.battle_controller_player_update_flags_when_hit();

        let range = self.sv_current_move_data().range as i32;
        if range == RANGE_ADJACENT_OPPONENTS
            && self.ctx.battle_status_mask & u::SYSCTL_CHECK_LOOP_ONLY_ONCE == 0
            && (self.ctx.battler_counter as i32) < self.battle_system_get_max_battlers()
        {
            self.ctx.multi_hit_check_flags = u::SYSCTL_HIT_MULTIPLE_TARGETS;

            let battler_type = self.battle_system_get_battler_type(self.ctx.attacker) as i32;

            loop {
                let battler = self.ctx.mon_speed_order[self.ctx.battler_counter as usize] as i32;
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
                if self.ctx.battlers_switching_mask as u32 & flag_index(battler) == 0 && self.ctx.battle_mons[battler as usize].cur_hp != 0 {
                    let other_type = self.battle_system_get_battler_type(battler) as i32;

                    // Loop back to the start of the move if battlers are on opposite sides
                    if ((battler_type & BATTLER_THEM) != 0 && (other_type & BATTLER_THEM) == 0)
                        || ((battler_type & BATTLER_THEM) == 0 && (other_type & BATTLER_THEM) != 0)
                    {
                        self.battle_system_setup_loop();
                        self.ctx.defender = battler;
                        self.ctx.command = BATTLE_CONTROL_BEFORE_MOVE;
                        break;
                    }
                }
                if (self.ctx.battler_counter as i32) >= self.battle_system_get_max_battlers() {
                    break;
                }
            }

            // display: BattleController_EmitClearMessageBox
        } else if range == RANGE_ALL_ADJACENT
            && self.ctx.battle_status_mask & u::SYSCTL_CHECK_LOOP_ONLY_ONCE == 0
            && (self.ctx.battler_counter as i32) < self.battle_system_get_max_battlers()
        {
            self.ctx.multi_hit_check_flags = u::SYSCTL_HIT_MULTIPLE_TARGETS;

            loop {
                let battler = self.ctx.mon_speed_order[self.ctx.battler_counter as usize] as i32;
                self.ctx.battler_counter = self.ctx.battler_counter.wrapping_add(1);
                if self.ctx.battlers_switching_mask as u32 & flag_index(battler) == 0
                    && self.ctx.battle_mons[battler as usize].cur_hp != 0
                    && battler != self.ctx.attacker
                {
                    self.battle_system_setup_loop();
                    self.ctx.defender = battler;
                    self.ctx.command = BATTLE_CONTROL_BEFORE_MOVE;
                    break;
                }
                if (self.ctx.battler_counter as i32) >= self.battle_system_get_max_battlers() {
                    break;
                }
            }

            // display: BattleController_EmitClearMessageBox
        } else {
            self.ctx.command = BATTLE_CONTROL_FAINT_AFTER_SELFDESTRUCT;
        }
    }

    /// `BattleControllerPlayer_FaintAfterSelfdestruct` (battle_controller_player.c:3889).
    pub(crate) fn battle_controller_player_faint_after_selfdestruct(&mut self) {
        if self.ctx.battle_status_mask & u::SYSCTL_MON_SELFDESTRUCTED != 0 {
            self.ctx.fainted_mon = lowest_bit((self.ctx.battle_status_mask & u::SYSCTL_MON_SELFDESTRUCTED) >> SYSCTL_MON_SELFDESTRUCTED_SHIFT);
            self.ctx.battle_status_mask &= !u::SYSCTL_MON_SELFDESTRUCTED;

            self.load_subseq(subscript_after_selfdestruct);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_TRIGGER_AFTER_HIT_EFFECTS;
        } else {
            self.ctx.command = BATTLE_CONTROL_TRIGGER_AFTER_HIT_EFFECTS;
        }
    }

    /// `BattleControllerPlayer_TriggerAfterHitEffects` (battle_controller_player.c:3903).
    pub(crate) fn battle_controller_player_trigger_after_hit_effects(&mut self) {
        if self.battle_controller_player_trigger_after_move_hit_effects() {
            return;
        }

        self.ctx.command = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
    }

    /// `BattleControllerPlayer_LeftoverState37` (battle_controller_player.c:3912).
    pub(crate) fn battle_controller_player_leftover_state37(&mut self) {}

    /// `BattleControllerPlayer_UpdateMoveBuffers` (battle_controller_player.c:3917).
    pub(crate) fn battle_controller_player_update_move_buffers(&mut self) {
        let item_effect = self.battler_held_item_effect(self.ctx.attacker) as u8 as i32;
        let a = self.ctx.attacker as usize;

        if self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN != 0 || self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0 {
            if item_effect == HOLD_EFFECT_CHOICE_ATK || item_effect == HOLD_EFFECT_CHOICE_SPEED || item_effect == HOLD_EFFECT_CHOICE_SPATK {
                let mt = self.ctx.move_temp as i32;
                if mt != MOVE_STRUGGLE
                    && (mt != MOVE_U_TURN || self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE == 0)
                    && (mt != MOVE_BATON_PASS || self.ctx.battle_status_mask2 & u::SYSCTL_MOVE_SUCCEEDED == 0)
                {
                    self.ctx.battle_mons[a].move_effects_data.choice_locked_move = self.ctx.move_temp as u16;
                }
            } else {
                self.ctx.battle_mons[a].move_effects_data.choice_locked_move = MOVE_NONE as u16;
            }
        }

        if self.ctx.battle_status_mask & u::SYSCTL_REUSE_LAST_MOVE == 0 {
            if self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0 {
                self.ctx.move_protect[a] = self.ctx.move_cur as u16;
                self.ctx.move_prev = self.ctx.move_temp;
            } else {
                self.ctx.move_protect[a] = MOVE_NONE as u16;
                self.ctx.move_prev = MOVE_NONE as u32;
            }

            if self.ctx.battle_status_mask2 & u::SYSCTL_MOVE_SUCCEEDED != 0 {
                self.ctx.move_prev_by_battler[a] = self.ctx.move_temp as u16;
            } else {
                self.ctx.move_prev_by_battler[a] = MOVE_NONE as u16;
            }
        }

        if self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0 {
            self.ctx.move_sketched[a] = self.ctx.move_temp as u16;
        }

        self.battle_controller_player_update_flags_when_hit();
        self.battle_system_verify_metronome_count();

        self.ctx.command = BATTLE_CONTROL_MOVE_END;
    }

    /// `BattleControllerPlayer_MoveEnd` (battle_controller_player.c:3962).
    pub(crate) fn battle_controller_player_move_end(&mut self) {
        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_NO_MOVES == 0 {
            let (atk, def) = (self.ctx.attacker, self.ctx.defender);
            if self.battle_system_recover_status_by_ability(atk, 0)
                || (def != BATTLER_NONE && self.battle_system_recover_status_by_ability(def, 0))
                || {
                    let cmd = self.ctx.command;
                    self.battle_controller_player_any_exp_payout(cmd, cmd)
                }
                || self.battle_controller_player_check_battle_over()
            {
                return;
            }

            let next_seq = self.battle_system_trigger_effect_on_switch();
            if next_seq != 0 {
                self.load_subseq(next_seq);
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                return;
            }

            if self.battle_controller_player_toggle_semi_invuln_mons() {
                return;
            }

            self.battle_controller_player_clear_flags();
        }

        let b = self.ctx.battler_action_order[self.ctx.turn_order_counter as usize] as usize;
        self.ctx.battler_actions[b][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;
        if self.ctx.self_turn_flags[self.ctx.attacker as usize].trick_room_activated() != 0 {
            self.battle_system_sort_mon_action_order();
            self.battle_system_sort_mon_speed_order();
            self.ctx.turn_order_counter = 0;
        } else {
            self.ctx.turn_order_counter += 1;
        }

        self.battle_context_init();
        self.ctx.command = BATTLE_CONTROL_BRANCH_ACTIONS;
    }

    /// `BattleControllerPlayer_CheckAnyFainted` (battle_controller_player.c:4002).
    pub(crate) fn battle_controller_player_check_any_fainted(&mut self) {
        let cmd = self.ctx.command;
        if self.battle_controller_player_any_fainted(cmd, cmd, true) {
            return;
        }

        self.ctx.command = BATTLE_CONTROL_MOVE_END;
    }

    /// `BattleControllerPlayer_HandleResult` (battle_controller_player.c:4011).
    pub(crate) fn battle_controller_player_handle_result(&mut self) {
        let result = self.battle_system_get_result_mask() as i32;
        if result & BATTLE_RESULT_TRY_FLEE != 0 {
            self.ctx.command = BATTLE_CONTROL_FIGHT_END;
        } else if result == BATTLE_RESULT_LOSE || result == BATTLE_RESULT_DRAW {
            self.load_subseq(subscript_battle_lost);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_FIGHT_END;
        } else if result == BATTLE_RESULT_WIN {
            self.load_subseq(subscript_battle_won);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_FIGHT_END;
        } else if result == BATTLE_RESULT_CAPTURED_MON {
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = BATTLE_CONTROL_FIGHT_END;
        } else if result == BATTLE_RESULT_PLAYER_FLED {
            self.ctx.command = BATTLE_CONTROL_FIGHT_END;
        }

        self.ctx.battle_end_flag = 1;
    }

    /// `BattleControllerPlayer_ScreenWipe` (battle_controller_player.c:4034).
    pub(crate) fn battle_controller_player_screen_wipe(&mut self) {
        // IsScreenFadeDone: a wait, taken as done.
        self.ctx.command = BATTLE_CONTROL_FIGHT_END;
    }

    /// `BattleControllerPlayer_EndFight` (battle_controller_player.c:4041).
    pub(crate) fn battle_controller_player_end_fight(&mut self) {
        let battle_type = self.battle_system_get_battle_type();

        if battle_type & u::BATTLE_TYPE_LINK == 0 {
            // Pokemon_ApplyPokerus / Pokemon_ValidatePokerus on the player's party: after the battle,
            // drawn from the global LCRNG (not the battle's); not modelled.
        }

        // link: CommSys_SendMessage(22)

        self.ctx.command = BATTLE_CONTROL_END_WAIT;
    }

    /// `BattleControllerPlayer_EndWait` (battle_controller_player.c:4058).
    pub(crate) fn battle_controller_player_end_wait(&mut self) {}

    /// The HP of `battler`'s party (the loop of `ReplaceFainted` and `CheckBattleOver`): every
    /// non-egg mon's HP summed.
    fn party_total_hp(&self, battler: i32) -> i32 {
        let mut total = 0i32;
        for j in 0..self.battle_system_get_party_count(battler) {
            let species = self.party_mon_get(battler, j, MON_DATA_SPECIES_OR_EGG) as i32;
            if species != SPECIES_NONE && species != SPECIES_EGG {
                total = total.wrapping_add(self.party_mon_get(battler, j, MON_DATA_HP) as i32);
            }
        }
        total
    }

    /// `BattleControllerPlayer_ReplaceFainted` (battle_controller_player.c:4070).
    pub(crate) fn battle_controller_player_replace_fainted(&mut self) -> bool {
        let mut result = false;
        let max_battlers = self.battle_system_get_max_battlers();
        let battle_type = self.battle_system_get_battle_type();
        let ret_command = self.ctx.command;

        for i in 0..max_battlers {
            let iu = i as usize;
            self.ctx.battler_status_flags[iu] &= !u::BATTLER_STATUS_SWITCHING;

            if (battle_type & u::BATTLE_TYPE_DOUBLES != 0 && battle_type & u::BATTLE_TYPE_2vs2_TAG == 0)
                || (battle_type & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_side(i) == 0)
            {
                // If both of this side's mons have been defeated, replace slot 1 first.
                if self.ctx.battle_mons[iu].cur_hp == 0 && self.ctx.battle_mons[iu ^ 2].cur_hp == 0 && (i & 2) != 0 {
                    continue;
                }

                if self.ctx.battle_mons[iu].cur_hp == 0 {
                    let mut total_hp = 0i32;
                    let mut mons_alive = 0;

                    // Check that there are still living mons in the party.
                    for j in 0..self.battle_system_get_party_count(i) {
                        let species = self.party_mon_get(i, j, MON_DATA_SPECIES_OR_EGG) as i32;
                        if species != 0 && species != SPECIES_EGG {
                            let cur_hp = self.party_mon_get(i, j, MON_DATA_HP) as i32;
                            if cur_hp != 0 {
                                mons_alive += 1;
                                if self.ctx.selected_party_slot[iu ^ 2] as i32 != j {
                                    total_hp = total_hp.wrapping_add(cur_hp);
                                }
                            }
                        }
                    }

                    if total_hp == 0 {
                        self.ctx.battlers_switching_mask |= flag_index(i) as u8;
                        self.ctx.selected_party_slot[iu] = 6;
                    } else {
                        self.ctx.command_next = ret_command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                        self.ctx.battler_status_flags[iu] |= u::BATTLER_STATUS_SWITCHING;
                    }
                }
            } else if self.ctx.battle_mons[iu].cur_hp == 0 {
                let cur_hp = self.party_total_hp(i);

                if cur_hp == 0 {
                    self.ctx.battlers_switching_mask |= flag_index(i) as u8;
                    self.ctx.selected_party_slot[iu] = 6;
                } else {
                    self.ctx.command_next = ret_command;
                    self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
                    self.ctx.battler_status_flags[iu] |= u::BATTLER_STATUS_SWITCHING;
                }
            }
        }

        if self.ctx.command == BATTLE_CONTROL_EXEC_SCRIPT {
            if battle_type & u::BATTLE_TYPE_FORCED_SET_MODE == 0
                && self.battle_system_get_battle_style() == OPTIONS_BATTLE_STYLE_SHIFT
                && (self.ctx.battler_status_flags[0] & u::BATTLER_STATUS_SWITCHING == 0 || self.ctx.battler_status_flags[1] & u::BATTLER_STATUS_SWITCHING == 0)
                && self.battle_system_any_replacement_mons(BATTLER_US)
            {
                // If the player is flagged as replacing a fainted mon, then inform the script
                // to skip ahead to showing the party list without prompt.
                if self.ctx.battler_status_flags[0] & u::BATTLER_STATUS_SWITCHING != 0 {
                    self.ctx.script_temp = 0;
                } else {
                    self.ctx.script_temp = 1;
                }

                self.load_subseq(subscript_replace_fainted);
            } else {
                self.load_subseq(subscript_show_party_list);
            }

            result = true;
        }

        result
    }

    /// `BattleControllerPlayer_CheckBattleOver` (battle_controller_player.c:4181).
    pub(crate) fn battle_controller_player_check_battle_over(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();
        let battle_type = self.battle_system_get_battle_type();
        let mut battle_result: u8 = BATTLE_IN_PROGRESS as u8;

        for i in 0..max_battlers {
            let iu = i as usize;
            if (battle_type == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER || battle_type == u::BATTLE_TYPE_AI_PARTNER)
                && self.battle_system_get_battler_side(i) as i32 == BATTLER_US
            {
                // If the player has no more usable Pokemon in a tag battle with an AI-controlled partner,
                // flag the battle as lost.
                if self.battle_system_get_battler_type(i) as i32 == BATTLER_TYPE_PLAYER_SIDE_SLOT_1 && self.ctx.battle_mons[iu].cur_hp == 0 {
                    let total_party_hp = self.party_total_hp(i);

                    if total_party_hp == 0 {
                        battle_result |= BATTLE_RESULT_LOSE as u8;
                    }
                }
            } else if battle_type & u::BATTLE_TYPE_2vs2 != 0 || (battle_type & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_side(i) != 0) {
                if self.ctx.battle_mons[iu].cur_hp == 0 {
                    let partner = self.battle_system_get_partner(i);
                    let total_party_hp = self.party_total_hp(i).wrapping_add(self.party_total_hp(partner));

                    if total_party_hp == 0 {
                        if self.battle_system_get_battler_type(i) as i32 & BATTLER_THEM != 0 {
                            battle_result |= BATTLE_RESULT_WIN as u8;
                        } else {
                            battle_result |= BATTLE_RESULT_LOSE as u8;
                        }
                    }
                }
            } else if self.ctx.battle_mons[iu].cur_hp == 0 {
                let total_party_hp = self.party_total_hp(i);

                if total_party_hp == 0 {
                    if self.battle_system_get_battler_type(i) as i32 & BATTLER_THEM != 0 {
                        battle_result |= BATTLE_RESULT_WIN as u8;
                    } else {
                        battle_result |= BATTLE_RESULT_LOSE as u8;
                    }
                }
            }
        }

        // We win a trainer/frontier battle and it's not a link battle.
        if (battle_result as i32 == BATTLE_RESULT_WIN && battle_type & u::BATTLE_TYPE_TRAINER != 0 && battle_type & u::BATTLE_TYPE_LINK == 0)
            || (battle_result as i32 == BATTLE_RESULT_WIN && battle_type & u::BATTLE_TYPE_FRONTIER != 0 && battle_type & u::BATTLE_TYPE_LINK == 0)
        {
            // display: the victory music for the trainer class (Sound_PlayBGM),
            // BattleSystem_SetRedHPSoundFlag(battleSys, 2)
        }

        if battle_result != 0 {
            self.battle_system_set_result_mask(battle_result);
        }

        battle_result != 0
    }

    /// `BattleControllerPlayer_MustSelectTarget` (battle_controller_player.c:4342).
    pub(crate) fn battle_controller_player_must_select_target(&mut self, battler: u8, battle_type: u32, range: &mut i32, move_slot: i32, target: &mut u32) -> bool {
        let b = battler as usize;
        let mv = self.ctx.battle_mons[b].moves[move_slot as usize];
        if mv as i32 == MOVE_CURSE && !self.move_is_ghost_curse(mv, battler as i32) {
            *range = RANGE_USER;
        } else {
            *range = self.sv_move_data(mv as u32).range as i32;
        }

        if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            if *range == RANGE_ALLY {
                let partner = self.battle_system_get_partner(battler as i32);
                if self.ctx.battlers_switching_mask as u32 & flag_index(partner) == 0 {
                    return true;
                }

                return false;
            }

            return true;
        }

        if *range & RANGE_MY_SIDE != 0 {
            *target = battler as u32;
        } else {
            *target = (battler ^ 1) as u32;
        }

        false
    }

    /// `BattleControllerPlayer_ClearFlags` (battle_controller_player.c:4379).
    pub(crate) fn battle_controller_player_clear_flags(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        for i in 0..max_battlers as usize {
            self.ctx.battle_mons[i].status_volatile &= self.ctx.clear_volatile_status[i] ^ 0xFFFFFFFF;
            self.ctx.clear_volatile_status[i] = VOLATILE_CONDITION_NONE as u32;
        }

        let a = self.ctx.attacker as usize;
        self.ctx.move_hit[a] = MOVE_NONE as u16;
        self.ctx.conversion2_move[a] = MOVE_NONE as u16;
    }

    /// `BattleControllerPlayer_AnyFainted` (battle_controller_player.c:4409).
    pub(crate) fn battle_controller_player_any_fainted(&mut self, next_cmd: i32, next_cmd_no_fainted: i32, only_faint: bool) -> bool {
        let mut i = 0usize;
        let mut battler_bit = flag_index(self.ctx.mon_speed_order[i] as i32) << SYSCTL_MON_FAINTED_SHIFT;
        if self.ctx.battle_status_mask & u::SYSCTL_MON_FAINTED != 0 {
            // Faint battlers in speed order
            while self.ctx.battle_status_mask & battler_bit == 0 {
                i += 1;
                if i >= 4 {
                    self.unsupported("AnyFainted: a fainted battler is not in monSpeedOrder (the C reads past the array)");
                }
                battler_bit = flag_index(self.ctx.mon_speed_order[i] as i32) << SYSCTL_MON_FAINTED_SHIFT;
            }

            self.ctx.battle_status_mask &= battler_bit ^ 0xFFFFFFFF;
            self.ctx.fainted_mon = lowest_bit(battler_bit >> SYSCTL_MON_FAINTED_SHIFT);

            if only_faint {
                self.load_subseq(subscript_faint_mon);
            } else {
                self.load_subseq(subscript_faint_check_destiny_bond);
            }

            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = next_cmd;
            let f = self.ctx.fainted_mon as usize;
            self.ctx.battler_actions[f][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;

            return true;
        }

        self.ctx.command = next_cmd_no_fainted;
        false
    }

    /// `BattleControllerPlayer_AnyExpPayout` (battle_controller_player.c:4449).
    pub(crate) fn battle_controller_player_any_exp_payout(&mut self, next_cmd: i32, next_cmd_no_exp: i32) -> bool {
        if self.ctx.battle_status_mask2 & u::SYSCTL_PAYOUT_EXP != 0 {
            // `int battler`: the shift right below is arithmetic on an int in the C.
            let mut battler: i32 = 1 << SYSCTL_PAYOUT_EXP_SHIFT;
            while self.ctx.battle_status_mask2 & battler as u32 == 0 {
                battler = battler.wrapping_shl(1);
            }

            self.ctx.battle_status_mask2 &= battler as u32 ^ 0xFFFFFFFF;
            self.ctx.fainted_mon = lowest_bit((battler >> SYSCTL_PAYOUT_EXP_SHIFT) as u32);

            self.load_subseq(subscript_grant_exp);
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            self.ctx.command_next = next_cmd;

            return true;
        }

        self.ctx.command = next_cmd_no_exp;
        false
    }

    /// `BattleControllerPlayer_UpdateFlagsWhenHit` (battle_controller_player.c:4477).
    pub(crate) fn battle_controller_player_update_flags_when_hit(&mut self) {
        let move_type = self.calc_current_move_type();
        let (attacker, defender) = (self.ctx.attacker, self.ctx.defender);
        if self.sv_move_data(self.ctx.move_temp).flags as i32 & MOVE_FLAG_CAN_MIRROR_MOVE != 0
            && self.ctx.battle_status_mask & u::SYSCTL_REUSE_LAST_MOVE == 0
            && defender != BATTLER_NONE
            && self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0
        {
            self.ctx.move_copied[defender as usize] = self.ctx.move_temp as u16;
            self.ctx.move_copied_hit[defender as usize][attacker as usize] = self.ctx.move_temp as u16;
        }

        if defender != BATTLER_NONE {
            let d = defender as usize;
            let item_effect = self.battler_held_item_effect(defender) as u8 as i32;
            if (self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN != 0 || self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0)
                && (item_effect != HOLD_EFFECT_CHOICE_ATK && item_effect != HOLD_EFFECT_CHOICE_SPEED && item_effect != HOLD_EFFECT_CHOICE_SPATK)
            {
                self.ctx.battle_mons[d].move_effects_data.choice_locked_move = MOVE_NONE as u16;
            }

            if self.ctx.battle_status_mask & u::SYSCTL_REUSE_LAST_MOVE == 0 {
                if self.ctx.battle_status_mask2 & u::SYSCTL_ATTACK_MESSAGE_SHOWN != 0 {
                    self.ctx.move_hit[d] = self.ctx.move_cur as u16;
                    self.ctx.move_hit_battler[d] = attacker as u16;
                    self.ctx.move_hit_type[d] = move_type as u16;
                    self.ctx.move_prev = self.ctx.move_temp;
                } else {
                    self.ctx.move_hit[d] = MOVE_NONE as u16;
                    self.ctx.move_hit_battler[d] = BATTLER_NONE as u16;
                    self.ctx.move_hit_type[d] = TYPE_NORMAL as u16;
                    self.ctx.move_prev = MOVE_NONE as u32;
                }

                if self.ctx.battle_status_mask2 & u::SYSCTL_MOVE_SUCCEEDED != 0 && self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0 {
                    match self.sv_current_move_data().range as i32 {
                        RANGE_USER | RANGE_USER_SIDE | RANGE_FIELD | RANGE_OPPONENT_SIDE | RANGE_ALLY | RANGE_USER_OR_ALLY => {
                            self.ctx.conversion2_move[d] = MOVE_NONE as u16;
                            self.ctx.conversion2_battler[d] = BATTLER_NONE as u16;
                            self.ctx.conversion2_type[d] = TYPE_NORMAL as u16;
                        }

                        _ => {
                            self.ctx.conversion2_move[d] = self.ctx.move_cur as u16;
                            self.ctx.conversion2_battler[d] = attacker as u16;
                            self.ctx.conversion2_type[d] = move_type as u16;
                        }
                    }
                } else {
                    self.ctx.conversion2_move[d] = MOVE_NONE as u16;
                    self.ctx.conversion2_battler[d] = BATTLER_NONE as u16;
                    self.ctx.conversion2_type[d] = TYPE_NORMAL as u16;
                }
            }
        }
    }

    /// `BattleControllerPlayer_CriticalMessage` (battle_controller_player.c:4547).
    pub(crate) fn battle_controller_player_critical_message(&mut self) -> bool {
        self.load_subseq(subscript_critical_hit);
        self.ctx.command_next = self.ctx.command;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

        true
    }

    /// `BattleControllerPlayer_FollowupMessage` (battle_controller_player.c:4567).
    pub(crate) fn battle_controller_player_followup_message(&mut self) -> bool {
        let mut result = false;
        if self.ctx.move_status_flags != 0 {
            if self.ctx.multi_hit_num_hits != 0 {
                if self.ctx.fainted_mon != BATTLER_NONE
                    || self.ctx.multi_hit_counter == 1
                    || self.ctx.move_status_flags & u::MOVE_STATUS_MULTI_HIT_DISRUPTED != 0
                {
                    result = true;
                }
            } else {
                result = true;
            }
        }

        if result {
            self.load_subseq(subscript_move_followup_message);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
        }

        result
    }

    /// `BattleControllerPlayer_RageBuilding` (battle_controller_player.c:4598).
    pub(crate) fn battle_controller_player_rage_building(&mut self) -> bool {
        let mut result = false;
        if self.ctx.defender == BATTLER_NONE {
            return result;
        }

        let d = self.ctx.defender as usize;
        if self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_RAGE != 0
            && self.ctx.move_status_flags & u::MOVE_STATUS_MULTI_HIT_DISRUPTED == 0
            && self.ctx.defender != self.ctx.attacker
            && self.ctx.battle_mons[d].cur_hp != 0
            && (self.ctx.self_turn_flags[d].physical_damage_taken != 0 || self.ctx.self_turn_flags[d].special_damage_taken != 0)
            && self.ctx.battle_mons[d].stat_boosts[BATTLE_STAT_ATTACK as usize] < 12
        {
            self.ctx.battle_mons[d].stat_boosts[BATTLE_STAT_ATTACK as usize] += 1;

            self.load_subseq(subscript_rage_is_building);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
            result = true;
        }

        result
    }

    /// `BattleControllerPlayer_CheckExtraFlinch` (battle_controller_player.c:4630).
    pub(crate) fn battle_controller_player_check_extra_flinch(&mut self) -> bool {
        let mut result = false;
        let item_effect = self.battler_held_item_effect(self.ctx.attacker);
        let item_power = self.battler_held_item_power(self.ctx.attacker, 0);

        let defender = self.ctx.defender;
        if defender != BATTLER_NONE
            && item_effect == HOLD_EFFECT_SOMETIMES_FLINCH
            && self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS == 0
            && (self.ctx.self_turn_flags[defender as usize].physical_damage_taken != 0 || self.ctx.self_turn_flags[defender as usize].special_damage_taken != 0)
            && (self.rand_next("BattleControllerPlayer_CheckExtraFlinch") as i32 % 100) < item_power
            && self.sv_current_move_data().flags as i32 & MOVE_FLAG_TRIGGERS_KINGS_ROCK != 0
            && self.ctx.battle_mons[defender as usize].cur_hp != 0
        {
            self.ctx.side_effect_mon = defender;
            self.ctx.side_effect_type = SIDE_EFFECT_TYPE_INDIRECT;

            self.load_subseq(subscript_flinch_mon);
            self.ctx.command_next = self.ctx.command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            result = true;
        }

        result
    }

    /// `BattleControllerPlayer_ToggleSemiInvulnMons` (battle_controller_player.c:4664).
    pub(crate) fn battle_controller_player_toggle_semi_invuln_mons(&mut self) -> bool {
        let mut result = false;
        while self.ctx.vanished_check_temp < self.battle_system_get_max_battlers() {
            let t = self.ctx.vanished_check_temp as usize;
            if self.ctx.battle_mons[t].move_effects_mask & u::MOVE_EFFECT_SEMI_INVULNERABLE == 0
                && self.ctx.battle_mons[t].move_effects_temp & u::MOVE_EFFECT_SEMI_INVULNERABLE != 0
            {
                self.ctx.battle_mons[t].move_effects_temp &= !u::MOVE_EFFECT_SEMI_INVULNERABLE;

                self.load_subseq(subscript_vanish_off);
                self.ctx.msg_battler_temp = self.ctx.vanished_check_temp;
                self.ctx.command_next = self.ctx.command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                result = true;
            }

            self.ctx.vanished_check_temp += 1;
            if result {
                break;
            }
        }

        if !result {
            self.ctx.vanished_check_temp = 0;
        }

        result
    }

    /// `BattleControllerPlayer_TriggerAfterMoveHitEffects` (battle_controller_player.c:4715).
    pub(crate) fn battle_controller_player_trigger_after_move_hit_effects(&mut self) -> bool {
        let mut machine_state = STATE_PROCESSING;
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let item_effect = self.battler_held_item_effect(attacker);
        let item_power = self.battler_held_item_power(attacker, 0);

        let cmd = self.ctx.command;
        if self.battle_controller_player_any_fainted(cmd, cmd, true) {
            return true;
        }

        loop {
            match self.ctx.after_move_hit_check_state {
                AFTER_MOVE_HIT_STATE_RAGE => {
                    if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_RAGE != 0 && self.ctx.move_cur as i32 != MOVE_RAGE {
                        self.ctx.battle_mons[a].status_volatile &= !u::VOLATILE_CONDITION_RAGE;
                    }

                    self.ctx.after_move_hit_check_state += 1;
                }

                AFTER_MOVE_HIT_STATE_SHELL_BELL => {
                    if self.ctx.defender != BATTLER_NONE
                        && item_effect == HOLD_EFFECT_HP_RESTORE_ON_DMG
                        && self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE == 0
                        && self.ctx.battle_status_mask & u::SYSCTL_MOVE_HIT != 0
                        && self.ctx.self_turn_flags[a].shell_bell_damage_dealt != 0
                        && attacker != self.ctx.defender
                        && (self.ctx.battle_mons[a].cur_hp as u32) < self.ctx.battle_mons[a].max_hp
                        && self.ctx.battle_mons[a].cur_hp != 0
                    {
                        let v = self.ctx.self_turn_flags[a].shell_bell_damage_dealt.wrapping_mul(-1);
                        self.ctx.hp_calc_temp = self.battle_system_divide(v, item_power);
                        self.ctx.msg_battler_temp = attacker;

                        self.load_subseq(subscript_restore_a_little_hp);
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        machine_state = STATE_BREAK_OUT;
                    }

                    self.ctx.after_move_hit_check_state += 1;
                }

                AFTER_MOVE_HIT_STATE_LIFE_ORB => {
                    if item_effect == HOLD_EFFECT_HP_DRAIN_ON_ATK
                        && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
                        && self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE == 0
                        && self.ctx.battle_status_mask & u::SYSCTL_MOVE_HIT != 0
                        && self.sv_current_move_data().class as i32 != CLASS_STATUS
                        && self.ctx.battle_mons[a].cur_hp != 0
                    {
                        let v = self.ctx.battle_mons[a].max_hp.wrapping_mul(u32::MAX) as i32; // maxHP * -1
                        self.ctx.hp_calc_temp = self.battle_system_divide(v, 10);
                        self.ctx.msg_battler_temp = attacker;

                        self.load_subseq(subscript_lose_hp_from_item);
                        self.ctx.command_next = self.ctx.command;
                        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                        machine_state = STATE_BREAK_OUT;
                    }

                    self.ctx.after_move_hit_check_state += 1;
                }

                AFTER_MOVE_HIT_STATE_END => {
                    self.ctx.after_move_hit_check_state = 0;
                    self.ctx.after_move_hit_check_temp = 0;
                    machine_state = STATE_DONE;
                }

                // The C loops forever here; not reachable.
                s => self.unsupported(format!("after-move-hit check state {s}")),
            }
            if machine_state != STATE_PROCESSING {
                break;
            }
        }

        machine_state == STATE_BREAK_OUT
    }

    /// `BattleControllerPlayer_InitAI` (battle_controller_player.c:4796).
    pub(crate) fn battle_controller_player_init_ai(&mut self) {
        let battle_type = self.battle_system_get_battle_type();
        // MI_CpuClear32(&battleCtx->aiContext, sizeof(AIContext))
        // SAFETY: `AIContext` is `repr(C)` and made only of integers; all zeroes is a valid value.
        self.ctx.ai_context = unsafe { std::mem::zeroed() };

        if battle_type & u::BATTLE_TYPE_TRAINER != 0 && battle_type & u::BATTLE_TYPE_NO_AI_ITEMS == 0 {
            for battler in 0..MAX_BATTLERS {
                if battler & BATTLER_THEM != 0 {
                    // Only enemy AI can use items
                    for i in 0..MAX_TRAINER_ITEMS {
                        let item = self.battle_system_get_trainer_item(battler, i);
                        if item as i32 != ITEM_NONE {
                            let k = (battler >> 1) as usize;
                            let n = self.ctx.ai_context.trainer_item_counts[k] as usize;
                            self.ctx.ai_context.trainer_items[k][n] = item;
                            self.ctx.ai_context.trainer_item_counts[k] += 1;
                        }
                    }
                }
            }
        }

        self.ctx.ai_script_temp = self.engine.rom.ai_script_base;
    }

    /// `BattleSystem_RecordCommand` (battle_controller_player.c:4819).
    pub(crate) fn battle_system_record_command(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();
        let mut recorded_action: u8;

        for battler in 0..max_battlers {
            let b = battler as usize;
            if self.ctx.battler_actions[b][0] != BATTLE_CONTROL_MOVE_END as u32 {
                if self.ctx.recorded_command_flags[b] as i32 & RECORDED_CMD_FLAG_ACTION != 0 {
                    recorded_action = (self.ctx.battler_actions[b][0].wrapping_sub(BATTLE_CONTROL_FIGHT as u32)).wrapping_add(1) as u8;
                    self.battle_system_record(battler, recorded_action);
                }

                match self.ctx.battler_actions[b][0] as i32 {
                    BATTLE_CONTROL_FIGHT => {
                        if self.ctx.recorded_command_flags[b] as i32 & RECORDED_CMD_FLAG_TARGET != 0 {
                            recorded_action = self.ctx.battler_actions[b][2] as u8;
                            self.battle_system_record(battler, recorded_action);
                        }

                        if self.ctx.recorded_command_flags[b] as i32 & RECORDED_CMD_FLAG_MOVE_SLOT != 0 {
                            recorded_action = self.ctx.battler_actions[b][1].wrapping_add(1) as u8;
                            self.battle_system_record(battler, recorded_action);
                        }
                    }
                    BATTLE_CONTROL_ITEM => {
                        recorded_action = (self.ctx.battler_actions[b][2] & 0xff) as u8;
                        self.battle_system_record(battler, recorded_action);
                        recorded_action = ((self.ctx.battler_actions[b][2] & 0xff00) >> 16) as u8;
                        self.battle_system_record(battler, recorded_action);
                    }
                    BATTLE_CONTROL_PARTY => {
                        recorded_action = self.ctx.battler_actions[b][2].wrapping_add(1) as u8;
                        self.battle_system_record(battler, recorded_action);
                    }
                    BATTLE_CONTROL_RUN => {
                        self.battle_system_record(battler, 1);
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowest_bit_matches_pokemon_c() {
        assert_eq!(lowest_bit(0), 32);
        assert_eq!(lowest_bit(1), 0);
        assert_eq!(lowest_bit(0b1000), 3);
        assert_eq!(lowest_bit(0x8000_0000), 31);
    }

    #[test]
    fn badge_count() {
        let mut info = TrainerInfo::default();
        assert_eq!(trainer_info_badge_count(&info), 0);
        info.badge_mask = 0b1010_0101;
        assert_eq!(trainer_info_badge_count(&info), 4);
        info.badge_mask = 0xFF;
        assert_eq!(trainer_info_badge_count(&info), 8);
    }

    #[test]
    fn hit_rate_table_is_neutral_at_six() {
        assert_eq!(HIT_RATE_BY_STAGE[6], (1, 1));
        assert_eq!(RANGE_MY_SIDE, 0x251);
    }
}
