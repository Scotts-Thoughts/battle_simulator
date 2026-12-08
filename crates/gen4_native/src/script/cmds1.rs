//! Port of `src/battle/battle_script.c` (Platinum), lines 1-4050. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
//!
//! `BattleScript_GetExpTask` (battle_script.c:9685) is a system task the game starts from
//! `BtlCmd_StartGetExpTask` and the script then waits on; it is ported here as synchronous code
//! run where it is started (`battle_script_get_exp_task`), with the `pokemon.c` functions it needs
//! (private helpers at the end of this file).
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;
use crate::script::cmds3::BattleMessageParams;

/// `CHECK_HAVE` (`battle/btlcmd.h`; `CHECK_NOT_HAVE` is 1).
const CHECK_HAVE: i32 = 0;
/// `BTLSCR_MSG_TEMP` (`battle/btlcmd.h`).
const BTLSCR_MSG_TEMP: i32 = 0xFF;

/// `LEARNSET_*` (`struct_defs/species.h`).
const LEARNSET_NO_MOVE_TO_LEARN: u16 = 0;
const LEARNSET_MOVE_ALREADY_KNOWN: u16 = 0xFFFE;
const LEARNSET_ALL_SLOTS_FILLED: u16 = 0xFFFF;
const LEARNSET_SENTINEL_ENTRY: u16 = 0xFFFF;

/// `MONEY_MAX` (trainer_info.c).
const MONEY_MAX: u32 = 999_999;
/// `FATEFUL_ENCOUNTER_LOCATION` (pokemon.c).
const FATEFUL_ENCOUNTER_LOCATION: u32 = 3002;
/// `gGameLanguage` (`GAME_LANGUAGE=LANGUAGE_ENGLISH`).
const GAME_LANGUAGE: u32 = 2;

/// `BattleStrings_Text_*` (res/text/battle_strings.json: the message's index).
mod msg {
    pub const POKEMONS_STAT_WONT_GO_HIGHER_ALLY: i32 = 142;
    pub const POKEMONS_STAT_WONT_GO_LOWER_ALLY: i32 = 145;
    pub const POKEMON_IS_PROTECTED_BY_MIST_ALLY: i32 = 273;
    pub const POKEMONS_ABILITY_RAISED_ITS_STAT_ALLY: i32 = 622;
    pub const POKEMONS_ABILITY_CUTS_POKEMONS_STAT_ALLY_ALLY: i32 = 662;
    pub const POKEMONS_ABILITY_PREVENTS_STAT_LOSS_ALLY: i32 = 669;
    pub const POKEMONS_ABILITY_PREVENTS_BUFFER_STAT_LOSS: i32 = 704;
    pub const POKEMONS_ABILITY_SUPPRESSED_POKEMONS_ABILITY_ALLY_ALLY: i32 = 727;
    pub const POKEMONS_STAT_ROSE_ALLY: i32 = 750;
    pub const POKEMONS_STAT_SHARPLY_ROSE_ALLY: i32 = 753;
    pub const THE_ITEM_RAISED_POKEMONS_STAT_ALLY: i32 = 756;
    pub const POKEMONS_STAT_FELL_ALLY: i32 = 762;
    pub const POKEMONS_STAT_HARSHLY_FELL_ALLY: i32 = 765;
}

/// `sTrainerClassPrizeMul` (include/data/trainer_class_prize_mul.h), by trainer class.
const TRAINER_CLASS_PRIZE_MUL: [u8; 105] = [
    0, 0, 4, 4, 4, 4, 4, 8, 4, 8, 4, 8, 8, 8, 6, 12, 12, 12, 4, 8, 16, 16, 2, 16, 15, 15, 8, 20, 2, 8, 8, 30, 40, 40, 50,
    50, 14, 16, 10, 15, 15, 12, 4, 4, 1, 1, 8, 5, 12, 8, 8, 30, 6, 15, 15, 8, 8, 6, 6, 10, 5, 5, 30, 25, 30, 30, 30, 30,
    30, 50, 14, 10, 20, 10, 30, 30, 30, 30, 30, 30, 8, 8, 18, 8, 10, 18, 45, 20, 20, 10, 30, 30, 30, 30, 30, 25, 25, 0,
    10, 0, 0, 0, 0, 0, 0,
];

/// `badgeMul` in `BattleSystem_CalcMoneyPenalty` (battle_system.c).
const BADGE_MUL: [u8; 9] = [2, 4, 6, 9, 12, 16, 20, 25, 30];

/// `sNatureStatAffinities` (pokemon.c): per nature, Attack, Defense, Speed, Sp. Atk, Sp. Def.
const NATURE_STAT_AFFINITIES: [[i8; 5]; 25] = [
    [0, 0, 0, 0, 0], [1, -1, 0, 0, 0], [1, 0, -1, 0, 0], [1, 0, 0, -1, 0], [1, 0, 0, 0, -1],
    [-1, 1, 0, 0, 0], [0, 0, 0, 0, 0], [0, 1, -1, 0, 0], [0, 1, 0, -1, 0], [0, 1, 0, 0, -1],
    [-1, 0, 1, 0, 0], [0, -1, 1, 0, 0], [0, 0, 0, 0, 0], [0, 0, 1, -1, 0], [0, 0, 1, 0, -1],
    [-1, 0, 0, 1, 0], [0, -1, 0, 1, 0], [0, 0, -1, 1, 0], [0, 0, 0, 0, 0], [0, 0, 0, 1, -1],
    [-1, 0, 0, 0, 1], [0, -1, 0, 0, 1], [0, 0, -1, 0, 1], [0, 0, 0, -1, 1], [0, 0, 0, 0, 0],
];

/// `sFriendshipChangeTable` (pokemon.c), `FRIENDSHIP_EVENT_MAX` rows.
const FRIENDSHIP_CHANGE_TABLE: [[i8; 3]; 10] = [
    [5, 3, 2],
    [5, 3, 2],
    [1, 1, 0],
    [3, 2, 1],
    [1, 1, 0],
    [1, 1, 1],
    [-1, -1, -1],
    [-5, -5, -10],
    [-5, -5, -10],
    [3, 2, 1],
];

/// `enum GetExpTaskState`.
mod get_exp {
    pub const START: i32 = 0;
    pub const WAIT_MESSAGE_PRINT: i32 = 1;
    pub const WAIT_MESSAGE_DELAY: i32 = 2;
    pub const GAUGE: i32 = 3;
    pub const WAIT_GAUGE: i32 = 4;
    pub const CHECK_LEVEL_UP: i32 = 5;
    pub const WAIT_LEVEL_UP_EFFECT: i32 = 6;
    pub const WAIT_LEVEL_UP_MESSAGE_PRINT: i32 = 7;
    pub const LEVEL_UP_SUMMARY_LOAD_ICON: i32 = 8;
    pub const LEVEL_UP_SUMMARY_INIT: i32 = 9;
    pub const LEVEL_UP_SUMMARY_PRINT_DIFF: i32 = 10;
    pub const LEVEL_UP_SUMMARY_PRINT_DIFF_WAIT: i32 = 11;
    pub const LEVEL_UP_SUMMARY_PRINT_TRUE: i32 = 12;
    pub const LEVEL_UP_SUMMARY_PRINT_TRUE_WAIT: i32 = 13;
    pub const LEVEL_UP_CLEAR: i32 = 14;
    pub const CHECK_LEARN_MOVE: i32 = 15;
    pub const WANTS_TO_LEARN_MOVE_PRINT: i32 = 16;
    pub const WANTS_TO_LEARN_MOVE_PRINT_WAIT: i32 = 17;
    pub const CANT_LEARN_MORE_MOVES_PRINT: i32 = 18;
    pub const CANT_LEARN_MORE_MOVES_PRINT_WAIT: i32 = 19;
    pub const MAKE_IT_FORGET_PROMPT: i32 = 20;
    pub const MAKE_IT_FORGET_ANSWER: i32 = 21;
    pub const MAKE_IT_FORGET_WAIT: i32 = 22;
    pub const MAKE_IT_FORGET_INPUT_TAKEN: i32 = 23;
    pub const ONE_TWO_POOF: i32 = 24;
    pub const ONE_TWO_POOF_WAIT: i32 = 25;
    pub const FORGOT_HOW_TO_USE: i32 = 26;
    pub const FORGOT_HOW_TO_USE_WAIT: i32 = 27;
    pub const AND_DOTDOTDOT: i32 = 28;
    pub const AND_DOTDOTDOT_WAIT: i32 = 29;
    pub const LEARNED_MOVE: i32 = 30;
    pub const MAKE_IT_FORGET_CANCELLED: i32 = 31;
    pub const MAKE_IT_FORGET_CANCELLED_WAIT: i32 = 32;
    pub const GIVE_UP_LEARNING_PROMPT: i32 = 33;
    pub const GIVE_UP_LEARNING_ANSWER: i32 = 34;
    pub const GIVE_UP_LEARNING_WAIT: i32 = 35;
    pub const LEARNED_MOVE_WAIT: i32 = 36;
    pub const CHECK_DONE: i32 = 37;
    pub const DONE: i32 = 38;
}

/// `enum GetExpTaskDataIndex` (the ones the battle logic uses).
const GET_EXP_LEARNSET_INDEX: usize = 2;
const GET_EXP_MOVE: usize = 4;
const GET_EXP_MOVE_SLOT: usize = 5;
const GET_EXP_PARTY_SLOT: usize = 6;

/// The yes/no menu's answers (`sYesNoButtonResults`, battle_subscreen.c).
const YES_NO_YES: i32 = 1;
const YES_NO_NO: i32 = 0xFF;

/// `x << n` as the ARM's register shift does it (a shift of 32 or more gives 0).
fn arm_lsl(x: i32, n: i32) -> i32 {
    let s = n as u32 & 0xFF;
    if s >= 32 { 0 } else { ((x as u32) << s) as i32 }
}

/// `x >> n` for a u32 as the ARM's register shift does it.
fn arm_lsr(x: u32, n: i32) -> u32 {
    let s = n as u32 & 0xFF;
    if s >= 32 { 0 } else { x >> s }
}

impl<'e> Battle<'e> {
    /// C's `int / int`. A zero divisor gives the dividend: the games' `_s32_div_f` (the same code in
    /// Platinum, HeartGold and SoulSilver) skips the division and returns `r0` as it was. Seen in
    /// `BtlCmd_CalcExpGain`, when the knockout also felled every Pokémon that would gain experience
    /// (recoil).
    fn c_div(&self, a: i32, b: i32) -> i32 {
        if b == 0 {
            return a;
        }
        a.wrapping_div(b)
    }

    /// The arithmetic shared by `UpdateVar`, `UpdateMonData`, `UpdateVarFromVar` and
    /// `UpdateMonDataFromVar`: `lhs op= rhs` (`OPCODE_GET` and unknown opcodes leave `lhs`).
    fn update_opcode(&self, op: i32, lhs: i32, rhs: i32) -> i32 {
        match op {
            OPCODE_SET => rhs,
            OPCODE_ADD => lhs.wrapping_add(rhs),
            OPCODE_SUB => lhs.wrapping_sub(rhs),
            OPCODE_FLAG_ON => lhs | rhs,
            OPCODE_FLAG_OFF => lhs & !rhs,
            OPCODE_MUL => lhs.wrapping_mul(rhs),
            OPCODE_DIV => self.c_div(lhs, rhs),
            OPCODE_LEFT_SHIFT => arm_lsl(lhs, rhs),
            OPCODE_RIGHT_SHIFT => arm_lsr(lhs as u32, rhs) as i32,
            OPCODE_FLAG_INDEX => flag_index(rhs) as i32,
            OPCODE_SUB_TO_ZERO => {
                let v = lhs.wrapping_sub(rhs);
                if v < 0 { 0 } else { v }
            }
            OPCODE_BITWISE_XOR => lhs ^ rhs,
            OPCODE_BITWISE_AND => lhs & rhs,
            _ => lhs, // GF_ASSERT
        }
    }

    /// The comparison of `CompareVarToValue` / `CompareMonDataToValue` (signed): whether the
    /// jump is kept.
    fn compare_signed(op: i32, data: i32, compare_to: i32) -> bool {
        match op {
            OPCODE_EQU => data == compare_to,
            OPCODE_NEQ => data != compare_to,
            OPCODE_GT => data > compare_to,
            OPCODE_LTE => data <= compare_to,
            OPCODE_FLAG_SET => data & compare_to != 0,
            OPCODE_FLAG_NOT => data & compare_to == 0,
            OPCODE_AND => data & compare_to == compare_to,
            _ => true, // GF_ASSERT(TRUE): the jump stays
        }
    }

    fn is_solo_enemy(&self, battler: i32) -> bool {
        self.battle_system_get_battler_type(battler) as i32 & BATTLER_TYPE_SOLO_ENEMY != 0
    }

    /// `BtlCmd_PlayEncounterAnimation` (battle_script.c:370).
    pub(crate) fn btl_cmd_play_encounter_animation(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitSetupBattleUI
        false
    }

    /// `BtlCmd_SetPokemonEncounter` (battle_script.c:390).
    pub(crate) fn btl_cmd_set_pokemon_encounter(&mut self) -> bool {
        self.battle_script_iter(1);
        let _battler_in = self.battle_script_read();
        // display: BattleController_EmitSetEncounter, BattleSystem_DexFlagSeen
        false
    }

    /// The exp-gain flags `PokemonSlideIn` and `PokemonSendOut` set for the battler shown.
    fn flag_exp_gain_for_shown(&mut self, battler: i32) {
        if !self.is_solo_enemy(battler) {
            self.battle_system_flag_battler_exp_gain(BATTLER_ENEMY_1);
            self.battle_system_flag_battler_exp_gain(BATTLER_ENEMY_2);
        } else {
            self.battle_system_clear_side_exp_gain(battler);
            self.battle_system_flag_battler_exp_gain(battler);
        }
        // display: BattleSystem_DexFlagSeen and the controller's show
    }

    /// The body shared by `PokemonSlideIn` and `PokemonSendOut` (they differ only in what they
    /// show).
    fn show_mons(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        match battler_in {
            BTLSCR_PLAYER => {
                // display: the player's battlers are shown
                self.battle_system_flag_battler_exp_gain(BATTLER_ENEMY_1);
                self.battle_system_flag_battler_exp_gain(BATTLER_ENEMY_2);
            }
            BTLSCR_ENEMY => {
                for i in 0..max_battlers {
                    if self.is_solo_enemy(i) {
                        self.battle_system_clear_side_exp_gain(i);
                        self.battle_system_flag_battler_exp_gain(i);
                        // display
                    }
                }
            }
            BTLSCR_ATTACKER => {
                let b = self.ctx.attacker;
                self.flag_exp_gain_for_shown(b);
            }
            BTLSCR_DEFENDER => {
                let b = self.ctx.defender;
                self.flag_exp_gain_for_shown(b);
            }
            BTLSCR_SWITCHED_MON => {
                let b = self.ctx.switched_mon;
                self.flag_exp_gain_for_shown(b);
            }
            _ => {
                // BTLSCR_ALL_BATTLERS and default: display only
            }
        }
        // BattleController_EmitShowEncounter / EmitShowPokemon mark the shown battlers' party
        // slots in battleParticipantMask.
        let shown: Vec<i32> = match battler_in {
            BTLSCR_PLAYER => (0..max_battlers).filter(|&i| !self.is_solo_enemy(i)).collect(),
            BTLSCR_ENEMY => (0..max_battlers).filter(|&i| self.is_solo_enemy(i)).collect(),
            BTLSCR_ATTACKER => vec![self.ctx.attacker],
            BTLSCR_DEFENDER => vec![self.ctx.defender],
            BTLSCR_SWITCHED_MON => vec![self.ctx.switched_mon],
            _ => (0..max_battlers).collect(),
        };
        for b in shown {
            let slot = self.ctx.selected_party_slot[b as usize & 3] as i32;
            self.battle_system_get_battle_participant_mask(b, slot);
        }
    }

    /// `BtlCmd_PokemonSlideIn` (battle_script.c:437).
    pub(crate) fn btl_cmd_pokemon_slide_in(&mut self) -> bool {
        self.show_mons();
        false
    }

    /// `BtlCmd_PokemonSendOut` (battle_script.c:543).
    pub(crate) fn btl_cmd_pokemon_send_out(&mut self) -> bool {
        self.show_mons();
        false
    }

    /// `BtlCmd_RecallPokemon` (battle_script.c:647).
    pub(crate) fn btl_cmd_recall_pokemon(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        match battler_in {
            BTLSCR_ALL_BATTLERS | BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display
            _ => {
                let _i = self.battle_script_battler(battler_in);
                // display: BattleController_EmitReturnPokemon
            }
        }
        false
    }

    /// `BtlCmd_DeletePokemon` (battle_script.c:702).
    pub(crate) fn btl_cmd_delete_pokemon(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        let _battler = self.battle_script_battler(battler_in);
        // display: BattleController_EmitDeletePokemon
        false
    }

    /// `BtlCmd_SetTrainerEncounter` (battle_script.c:724).
    pub(crate) fn btl_cmd_set_trainer_encounter(&mut self) -> bool {
        self.battle_script_iter(1);
        let _battler_in = self.battle_script_read();
        // display: BattleController_EmitSetTrainerEncounter
        false
    }

    /// `BtlCmd_ThrowPokeball` (battle_script.c:806).
    pub(crate) fn btl_cmd_throw_pokeball(&mut self) -> bool {
        self.battle_script_iter(1);
        let _battler_in = self.battle_script_read();
        let _ball_type_in = self.battle_script_read();
        // display: BattleController_EmitThrowTrainerBall
        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_TrainerSlideOut` (battle_script.c:877).
    pub(crate) fn btl_cmd_trainer_slide_out(&mut self) -> bool {
        self.battle_script_iter(1);
        let _battler_in = self.battle_script_read();
        // display: BattleController_EmitSlideTrainerOut
        false
    }

    /// `BtlCmd_TrainerSlideIn` (battle_script.c:994).
    pub(crate) fn btl_cmd_trainer_slide_in(&mut self) -> bool {
        self.battle_script_iter(1);
        let _battler_in = self.battle_script_read();
        let _pos_in = self.battle_script_read();
        // display: BattleController_EmitSlideTrainerIn
        false
    }

    /// `BtlCmd_BackgroundSlideIn` (battle_script.c:1096).
    pub(crate) fn btl_cmd_background_slide_in(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitSlideInPanel
        false
    }

    /// `BtlCmd_HealthBoxSlideIn` (battle_script.c:1120).
    pub(crate) fn btl_cmd_health_box_slide_in(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        match battler_in {
            BTLSCR_ALL_BATTLERS | BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display
            _ => {
                let _i = self.battle_script_battler(battler_in);
                // display: BattleController_EmitSlideHealthBoxIn
            }
        }
        false
    }

    /// `BtlCmd_HealthBoxSlideInDelay` (battle_script.c:1177).
    pub(crate) fn btl_cmd_health_box_slide_in_delay(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        match battler_in {
            BTLSCR_ALL_BATTLERS | BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display
            _ => {
                let _i = self.battle_script_battler(battler_in);
                // display: BattleController_EmitSlideHealthBoxIn
            }
        }
        false
    }

    /// `BtlCmd_HealthBoxSlideOut` (battle_script.c:1236).
    pub(crate) fn btl_cmd_health_box_slide_out(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler_in = self.battle_script_read();
        match battler_in {
            BTLSCR_ALL_BATTLERS | BTLSCR_PLAYER | BTLSCR_ENEMY => {} // display
            _ => {
                let _i = self.battle_script_battler(battler_in);
                // display: BattleController_EmitSlideHealthBoxOut
            }
        }
        false
    }

    /// `BtlCmd_Wait` (battle_script.c:1298).
    pub(crate) fn btl_cmd_wait(&mut self) -> bool {
        if self.battle_io_queue_is_empty() {
            self.battle_script_iter(1);
        }
        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_CalcDamage` (battle_script.c:1380).
    pub(crate) fn btl_cmd_calc_damage(&mut self) -> bool {
        self.battle_script_iter(1);
        self.battle_script_calc_move_damage();
        self.ctx.damage = self.battle_system_calc_damage_variance(self.ctx.damage);
        self.ctx.damage = self.ctx.damage.wrapping_mul(-1);
        false
    }

    /// `BtlCmd_CalcMaxDamage` (battle_script.c:1402).
    pub(crate) fn btl_cmd_calc_max_damage(&mut self) -> bool {
        self.battle_script_iter(1);
        self.battle_script_calc_move_damage();
        self.ctx.damage = self.ctx.damage.wrapping_mul(-1);
        false
    }

    /// `BtlCmd_PrintAttackMessage` (battle_script.c:1423).
    pub(crate) fn btl_cmd_print_attack_message(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitPrintAttackMessage (when SYSCTL_SKIP_ATTACK_MESSAGE is clear)
        self.ctx.battle_status_mask |= SYSCTL_SKIP_ATTACK_MESSAGE as u32;
        self.ctx.battle_status_mask2 |= SYSCTL_ATTACK_MESSAGE_SHOWN as u32;
        false
    }

    /// `BattleMessageParams_Make` + `BattleMessage_Make` into a local message.
    fn make_local_message(&mut self) -> BattleMessage {
        let mut msg_params = BattleMessageParams::default();
        self.battle_message_params_make(&mut msg_params);
        let mut msg = BattleMessage::default();
        self.battle_message_make(&mut msg_params, &mut msg);
        msg
    }

    /// `BtlCmd_PrintMessage` (battle_script.c:1449).
    pub(crate) fn btl_cmd_print_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let _msg = self.make_local_message();
        // display: BattleController_EmitPrintMessage
        false
    }

    /// `BtlCmd_PrintGlobalMessage` (battle_script.c:1480).
    pub(crate) fn btl_cmd_print_global_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut msg = self.make_local_message();
        msg.tags |= TAG_GLOBAL_MESSAGE as u8;
        // display: BattleController_EmitPrintMessage
        false
    }

    /// `BtlCmd_PrintBufferedMessage` (battle_script.c:1505).
    pub(crate) fn btl_cmd_print_buffered_message(&mut self) -> bool {
        self.battle_script_iter(1);
        // BattleController_EmitPrintMessage(&battleCtx->msgBuffer) marks the message as a print
        // command (the rest is display).
        self.ctx.msg_buffer.command_code = BATTLE_COMMAND_PRINT_MESSAGE as u8;
        false
    }

    /// `BtlCmd_BufferMessage` (battle_script.c:1529).
    pub(crate) fn btl_cmd_buffer_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut msg_params = BattleMessageParams::default();
        self.battle_message_params_make(&mut msg_params);
        // BattleMessage_Make writes into battleCtx->msgBuffer: start from what it holds, so the
        // fields Make leaves alone keep their values.
        let mut msg = self.ctx.msg_buffer;
        self.battle_message_make(&mut msg_params, &mut msg);
        self.ctx.msg_buffer = msg;
        false
    }

    /// `BtlCmd_BufferLocalMessage` (battle_script.c:1553).
    pub(crate) fn btl_cmd_buffer_local_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let mut msg = self.make_local_message();
        msg.tags |= TAG_SIDE_LOCAL_MESSAGE as u8;
        msg.battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitPrintMessage
        false
    }

    /// The animation part shared by `PlayMoveAnimation` and `PlayMoveAnimationOnMons`.
    fn play_move_animation(&mut self, mv: u16) {
        if (self.ctx.battle_status_mask & SYSCTL_PLAYED_MOVE_ANIMATION as u32 == 0 && self.battle_system_are_animations_on())
            || mv as i32 == MOVE_TRANSFORM
        {
            self.ctx.battle_status_mask |= SYSCTL_PLAYED_MOVE_ANIMATION as u32;
            // display: BattleController_EmitPlayMoveAnimation(A2D)
        }

        if !self.battle_system_are_animations_on() {
            self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_wait_move_animation);
        }
    }

    /// `BtlCmd_PlayMoveAnimation` (battle_script.c:1583).
    pub(crate) fn btl_cmd_play_move_animation(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_move_source = self.battle_script_read();
        let mv: u16 = if in_move_source == BTLSCR_MSG_TEMP { self.ctx.msg_move_temp as u16 } else { self.ctx.move_cur as u16 };
        self.play_move_animation(mv);
        false
    }

    /// `BtlCmd_PlayMoveAnimationOnMons` (battle_script.c:1623).
    pub(crate) fn btl_cmd_play_move_animation_on_mons(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_move_source = self.battle_script_read();
        let in_attacker = self.battle_script_read();
        let in_defender = self.battle_script_read();
        let mv: u16 = if in_move_source == BTLSCR_MSG_TEMP { self.ctx.msg_move_temp as u16 } else { self.ctx.move_cur as u16 };
        let _attacker = self.battle_script_battler(in_attacker);
        let _defender = self.battle_script_battler(in_defender);
        self.play_move_animation(mv);
        false
    }

    /// `BtlCmd_FlickerMon` (battle_script.c:1660).
    pub(crate) fn btl_cmd_flicker_mon(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitFlickerBattlerSprite
        false
    }

    /// `BtlCmd_UpdateHealthBarValue` (battle_script.c:1694).
    pub(crate) fn btl_cmd_update_health_bar_value(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        // Cap the hit damage to the battler's current HP
        let battler = self.battle_script_battler(in_battler);
        let b = battler as usize;
        if self.ctx.battle_mons[b].cur_hp.wrapping_add(self.ctx.hp_calc_temp) <= 0 {
            self.ctx.hit_damage = self.ctx.battle_mons[b].cur_hp.wrapping_mul(-1);
        } else {
            self.ctx.hit_damage = self.ctx.hp_calc_temp;
        }

        // Accumulate the hit damage into this battler's total taken damage
        if self.ctx.hit_damage < 0 {
            self.ctx.total_damage[b] = self.ctx.total_damage[b].wrapping_add(self.ctx.hit_damage.wrapping_mul(-1));
        }

        let hp_calc_temp = self.ctx.hp_calc_temp;
        let mon = &mut self.ctx.battle_mons[b];
        mon.cur_hp = mon.cur_hp.wrapping_add(hp_calc_temp);
        if mon.cur_hp < 0 {
            mon.cur_hp = 0;
        } else if mon.cur_hp as u32 > mon.max_hp {
            mon.cur_hp = mon.max_hp as i32;
        }

        self.battle_mon_copy_to_party(battler);
        false
    }

    /// `BtlCmd_UpdateHealthBar` (battle_script.c:1735).
    pub(crate) fn btl_cmd_update_health_bar(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitUpdateHPGauge
        false
    }

    /// `BtlCmd_TryFaintMon` (battle_script.c:1763).
    pub(crate) fn btl_cmd_try_faint_mon(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        if self.ctx.battle_mons[battler as usize].cur_hp == 0 {
            self.ctx.fainted_mon = battler;
            self.ctx.battle_status_mask |= flag_index(battler) << SYSCTL_MON_FAINTED_SHIFT;
            self.ctx.total_fainted[battler as usize] = self.ctx.total_fainted[battler as usize].wrapping_add(1);

            self.battle_script_update_friendship(battler);
        }
        false
    }

    /// `BtlCmd_PlayFaintAnimation` (battle_script.c:1794).
    pub(crate) fn btl_cmd_play_faint_animation(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitPlayFaintingSequence
        let fainted = self.ctx.fainted_mon;
        self.ctx.battle_status_mask &= (flag_index(fainted) << SYSCTL_MON_FAINTED_SHIFT) ^ 0xFFFF_FFFF;
        self.ctx.battle_status_mask2 |= flag_index(fainted) << SYSCTL_PAYOUT_EXP_SHIFT;
        self.ctx.battler_actions[fainted as usize][BATTLE_ACTION_PICK_COMMAND as usize] = BATTLE_CONTROL_MOVE_END as u32;

        self.battle_system_cleanup_fainted_mon(fainted);
        false
    }

    /// `BtlCmd_WaitButtonABTime` (battle_script.c:1823). The game comes back to this command
    /// every frame (`BattleScript_Iter(-2)`, `waitCounter += 1 or 2`) until `frames` frames have
    /// passed or a button is pressed; this is the state it leaves when that is over: past its
    /// argument, `waitCounter` 0.
    pub(crate) fn btl_cmd_wait_button_ab_time(&mut self) -> bool {
        self.battle_script_iter(1);
        let _frames = self.battle_script_read();
        self.ctx.wait_counter = 0;
        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_PlaySound` (battle_script.c:1867).
    pub(crate) fn btl_cmd_play_sound(&mut self) -> bool {
        self.battle_script_iter(1);
        let battler = self.battle_script_read();
        let _sdat_id = self.battle_script_read();
        let _b = self.battle_script_battler(battler);
        // sound: BattleController_EmitPlaySound
        false
    }

    /// `BtlCmd_CompareVarToValue` (battle_script.c:1891).
    pub(crate) fn btl_cmd_compare_var_to_value(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let src_var = self.battle_script_read();
        let compare_to = self.battle_script_read();
        let mut jump = self.battle_script_read();

        let data = self.script_var(src_var);
        if !Self::compare_signed(op, data, compare_to) {
            jump = 0;
        }

        if jump != 0 {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_CompareMonDataToValue` (battle_script.c:1970).
    pub(crate) fn btl_cmd_compare_mon_data_to_value(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let src_param = self.battle_script_read();
        let compare_to = self.battle_script_read();
        let mut jump = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let data = self.battle_mon_get(battler, src_param);
        if !Self::compare_signed(op, data, compare_to) {
            jump = 0;
        }

        if jump != 0 {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_FadeOutBattle` (battle_script.c:2045).
    pub(crate) fn btl_cmd_fade_out_battle(&mut self) -> bool {
        self.battle_script_iter(1);
        // display: BattleController_EmitFadeOut
        false
    }

    /// `BtlCmd_GoToSubscript` (battle_script.c:2063).
    pub(crate) fn btl_cmd_go_to_subscript(&mut self) -> bool {
        self.battle_script_iter(1);
        let subseq = self.battle_script_read();
        self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subseq);
        false
    }

    /// `BtlCmd_GoToEffectScript` (battle_script.c:2080).
    pub(crate) fn btl_cmd_go_to_effect_script(&mut self) -> bool {
        self.battle_script_iter(1);
        let effect = self.ctx.ai_context.move_table[self.ctx.move_cur as usize].effect as i32;
        self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__BE_SEQ, effect);
        false
    }

    /// `BtlCmd_GoToMoveScript` (battle_script.c:2111).
    pub(crate) fn btl_cmd_go_to_move_script(&mut self) -> bool {
        self.battle_script_iter(1);
        let target_is_set = self.battle_script_read();

        self.ctx.battle_status_mask &= !(SYSCTL_SKIP_ATTACK_MESSAGE as u32);
        self.ctx.battle_status_mask &= !(SYSCTL_PLAYED_MOVE_ANIMATION as u32);
        self.ctx.move_cur = self.ctx.msg_move_temp as u32;

        if target_is_set == 0 {
            let (attacker, mv) = (self.ctx.attacker, self.ctx.msg_move_temp);
            self.ctx.defender = self.battle_system_defender(attacker, mv as u16, true, 0);
            self.battle_system_check_redirection_abilities(attacker, mv as u16);
            let a = self.ctx.attacker as usize;
            self.ctx.battler_actions[a][BATTLE_ACTION_CHOOSE_TARGET as usize] = self.ctx.defender as u32;
        }

        if self.ctx.defender == BATTLER_NONE {
            self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
            self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_no_target);
        } else {
            let mv = self.ctx.move_cur as i32;
            self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__WAZA_SEQ, mv);
        }
        false
    }

    /// `BtlCmd_CalcCrit` (battle_script.c:2150).
    pub(crate) fn btl_cmd_calc_crit(&mut self) -> bool {
        self.battle_script_iter(1);

        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_CATCH_TUTORIAL != 0
            || self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_FIRST_BATTLE != 0
        {
            self.ctx.critical_mul = 1;
        } else {
            let (attacker, defender, boosts) = (self.ctx.attacker, self.ctx.defender, self.ctx.critical_boosts);
            let side_conditions = self.battle_context_get(BATTLECTX_SIDE_CONDITIONS_MASK, defender);
            self.ctx.critical_mul = self.battle_system_calc_critical_multi(attacker, defender, boosts, side_conditions as u32);
        }
        false
    }

    /// `BtlCmd_CalcExpGain` (battle_script.c:2187).
    pub(crate) fn btl_cmd_calc_exp_gain(&mut self) -> bool {
        let battle_type = self.battle_system_get_battle_type();
        let fainted = self.ctx.fainted_mon;
        let battler_type = self.battle_system_get_battler_type(fainted) as i32;

        self.battle_script_iter(1);
        let jump = self.battle_script_read();

        if battler_type & BATTLER_TYPE_SOLO_ENEMY != 0 && battle_type & BATTLE_TYPE_NO_EXPERIENCE as u32 == 0 {
            let mut total_mons_gaining_exp: i32 = 0;
            let mut total_mons_with_exp_share: i32 = 0;

            let count = self.battle_system_get_party_count(BATTLER_US);
            for i in 0..count {
                let species = self.party_mon_get(BATTLER_US, i, MON_DATA_SPECIES);
                if species != 0 && self.party_mon_get(BATTLER_US, i, MON_DATA_HP) != 0 {
                    if self.ctx.side_get_exp_mask[((fainted >> 1) & 1) as usize] & flag_index(i) != 0 {
                        total_mons_gaining_exp += 1;
                    }

                    let item = self.party_mon_get(BATTLER_US, i, MON_DATA_HELD_ITEM) as u16;
                    if self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT) == HOLD_EFFECT_EXP_SHARE {
                        total_mons_with_exp_share += 1;
                    }
                }
            }

            let f = fainted as usize;
            let mut exp: u16 = self.species_data_get_species_value(self.ctx.battle_mons[f].species as i32, SPECIES_DATA_BASE_EXP_REWARD) as u16;
            exp = ((exp as i32 * self.ctx.battle_mons[f].level as i32) / 7) as u16;

            if total_mons_with_exp_share != 0 {
                self.ctx.gained_exp = self.c_div(exp as i32 / 2, total_mons_gaining_exp);
                if self.ctx.gained_exp == 0 {
                    self.ctx.gained_exp = 1;
                }

                self.ctx.shared_exp = (exp as i32 / 2) / total_mons_with_exp_share;
                if self.ctx.shared_exp == 0 {
                    self.ctx.shared_exp = 1;
                }
            } else {
                self.ctx.gained_exp = self.c_div(exp as i32, total_mons_gaining_exp);
                if self.ctx.gained_exp == 0 {
                    self.ctx.gained_exp = 1;
                }

                self.ctx.shared_exp = 0;
            }
        } else {
            self.battle_script_iter(jump);
        }
        false
    }

    /// `BtlCmd_StartGetExpTask` (battle_script.c:2315). The task runs here to its end (the
    /// script then waits on it in `WaitGetExpTask`).
    pub(crate) fn btl_cmd_start_get_exp_task(&mut self) -> bool {
        self.battle_script_iter(1);
        // taskData = Heap_Alloc(...); seqNum = SEQ_GET_EXP_START; tmpData[GET_EXP_PARTY_SLOT] = 0;
        // SysTask_Start(BattleScript_GetExpTask)
        self.battle_script_get_exp_task();
        false
    }

    /// `BtlCmd_WaitGetExpTask` (battle_script.c:2340).
    pub(crate) fn btl_cmd_wait_get_exp_task(&mut self) -> bool {
        if self.ctx.task_data == 0 {
            self.battle_script_iter(1);
        }
        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_Dummy2A` (battle_script.c:2360).
    pub(crate) fn btl_cmd_dummy2_a(&mut self) -> bool {
        self.battle_script_iter(1);
        self.battle_script_read();
        false
    }

    /// `BtlCmd_ShowParty` (battle_script.c:2378).
    pub(crate) fn btl_cmd_show_party(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();
        self.battle_script_iter(1);

        let mut switching_mask: u32 = 0;
        for battler in 0..max_battlers {
            if self.ctx.battler_status_flags[battler as usize] & BATTLER_STATUS_SWITCHING as u32 != 0 {
                switching_mask |= flag_index(battler);
                self.client_show_party_menu(battler, 1, 0, 6);
            }
        }

        // display: BattleController_EmitPrintLinkWaitMessage for the others (the loop changes
        // only its local mask)

        for battler in 0..max_battlers {
            if self.ctx.battler_status_flags[battler as usize] & BATTLER_STATUS_SWITCHING as u32 != 0 {
                self.ctx.switched_mon = battler;
                break;
            }
        }
        false
    }

    /// `BtlCmd_WaitMonSelection` (battle_script.c:2429).
    pub(crate) fn btl_cmd_wait_mon_selection(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();
        let mut total_switching = 0;

        for battler in 0..max_battlers {
            if self.ctx.battler_status_flags[battler as usize] & BATTLER_STATUS_SWITCHING as u32 != 0 {
                total_switching += 1;
            }
        }

        for battler in 0..max_battlers {
            let b = battler as usize;
            if self.ctx.battler_status_flags[b] & BATTLER_STATUS_SWITCHING as u32 != 0 && self.battle_context_io_buffer_val(battler) != 0 {
                self.ctx.switched_party_slot[b] = self.ctx.io_buffer[b][0].wrapping_sub(1);
                total_switching -= 1;

                if self.ctx.battle_status_mask2 & (flag_index(battler) << SYSCTL_LINK_WAITING_SHIFT) == 0 {
                    self.ctx.battle_status_mask2 |= flag_index(battler) << SYSCTL_LINK_WAITING_SHIFT;
                    // display: BattleController_EmitPrintLinkWaitMessage
                }
            }
        }

        if total_switching == 0 {
            // recording: BattleSystem_Record of each switching battler's answer
            self.ctx.battle_status_mask2 &= !(SYSCTL_LINK_WAITING as u32);
            self.battle_script_iter(1);
        }

        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_SwitchAndUpdateMon` (battle_script.c:2488).
    pub(crate) fn btl_cmd_switch_and_update_mon(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let battler = match in_battler {
            BTLSCR_ATTACKER => self.ctx.attacker,
            BTLSCR_SWITCHED_MON => self.ctx.switched_mon,
            BTLSCR_FORCED_OUT => self.ctx.defender,
            _ => self.unsupported(format!("SwitchAndUpdateMon with battler {in_battler} (the C reads an uninitialised variable)")),
        };
        let b = battler as usize;

        self.ctx.battler_status_flags[b] &= !(BATTLER_STATUS_SWITCHING as u32);
        self.ctx.battlers_switching_mask &= !(flag_index(battler) as u8);
        self.ctx.selected_party_slot[b] = self.ctx.switched_party_slot[b];
        self.ctx.switched_party_slot[b] = MAX_PARTY_SIZE as u8;

        let slot = self.ctx.selected_party_slot[b] as i32;
        self.battle_system_init_battle_mon(battler, slot);
        let slot = self.ctx.selected_party_slot[b] as i32;
        self.battle_system_switch_slots(battler, slot);

        // cache the enemy's current HP (used for force-out moves like Whirlwind?)
        self.ctx.hp_temp = self.ctx.battle_mons[BATTLER_ENEMY_1 as usize].cur_hp as i16;

        self.battle_system_update_after_switch(battler);
        false
    }

    /// `BtlCmd_GoToIfAnySwitches` (battle_script.c:2537).
    pub(crate) fn btl_cmd_go_to_if_any_switches(&mut self) -> bool {
        let max_battlers = self.battle_system_get_max_battlers();
        self.battle_script_iter(1);
        let jump = self.battle_script_read();

        for i in 0..max_battlers {
            if self.ctx.battler_status_flags[i as usize] & BATTLER_STATUS_SWITCHING as u32 != 0 {
                self.ctx.switched_mon = i;
                self.battle_script_iter(jump);
                break;
            }
        }
        false
    }

    /// `BtlCmd_StartCatchMonTask` (battle_script.c:2570).
    pub(crate) fn btl_cmd_start_catch_mon_task(&mut self) -> bool {
        // BattleScript_CatchMonTask (ball throw, shakes, Pokédex, nickname, PC) is not ported.
        self.unsupported("throwing a Poké Ball (BattleScript_CatchMonTask)")
    }

    /// `BtlCmd_WaitCatchMonTask` (battle_script.c:2597).
    pub(crate) fn btl_cmd_wait_catch_mon_task(&mut self) -> bool {
        if self.ctx.task_data == 0 {
            self.battle_script_iter(1);
        }
        self.ctx.set_battle_progress_flag(1);
        false
    }

    /// `BtlCmd_SetMultiHit` (battle_script.c:2634).
    pub(crate) fn btl_cmd_set_multi_hit(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut hits = self.battle_script_read();
        let flags = self.battle_script_read();

        if self.ctx.multi_hit_num_hits == 0 {
            if hits == 0 {
                if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_SKILL_LINK {
                    hits = 5;
                } else {
                    hits = (self.rand_next("BtlCmd_SetMultiHit") & 3) as i32;
                    if hits < 2 {
                        // 2 or 3 hits
                        hits += 2;
                    } else {
                        // 4 or 5 hits
                        hits = (self.rand_next("BtlCmd_SetMultiHit") & 3) as i32 + 2;
                    }
                }
            }

            self.ctx.multi_hit_counter = hits as u8;
            self.ctx.multi_hit_num_hits = hits as u8;
            self.ctx.multi_hit_accuracy_check = flags as u32;
        }
        false
    }

    /// `BtlCmd_UpdateVar` (battle_script.c:2675).
    pub(crate) fn btl_cmd_update_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let dst_var = self.battle_script_read();
        let src_val = self.battle_script_read();

        let var = self.script_var(dst_var);
        match op {
            OPCODE_SET..=OPCODE_FLAG_INDEX | OPCODE_SUB_TO_ZERO..=OPCODE_BITWISE_AND => {
                let v = self.update_opcode(op, var, src_val);
                self.set_script_var(dst_var, v);
            }
            _ => {} // OPCODE_GET and default: GF_ASSERT(FALSE)
        }
        false
    }

    /// `AbilityBlocksSpecificStatReduction` (battle_script.c:2755).
    pub(crate) fn ability_blocks_specific_stat_reduction(&mut self, stat_offset: i32, ability: i32, stat: i32) -> bool {
        let (attacker, side_effect_mon) = (self.ctx.attacker, self.ctx.side_effect_mon);
        self.battler_ignorable_ability(attacker, side_effect_mon, ability) && BATTLE_STAT_ATTACK + stat_offset == stat
    }

    /// `SetupNicknameStatMsg` (battle_script.c:2761).
    pub(crate) fn setup_nickname_stat_msg(&mut self, msg_id: i32, stat_offset: i32) {
        self.ctx.msg_buffer.id = msg_id as u16;
        self.ctx.msg_buffer.tags = TAG_NICKNAME_STAT as u8;
        self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(self.ctx.side_effect_mon);
        self.ctx.msg_buffer.params[1] = BATTLE_STAT_ATTACK + stat_offset;
    }

    /// `SetupNicknameAbilityStatMsg` (battle_script.c:2769).
    pub(crate) fn setup_nickname_ability_stat_msg(&mut self, msg_id: i32, stat_offset: i32) {
        self.ctx.msg_buffer.id = msg_id as u16;
        self.ctx.msg_buffer.tags = TAG_NICKNAME_ABILITY_STAT as u8;
        self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(self.ctx.side_effect_mon);
        self.ctx.msg_buffer.params[1] = self.ctx.battle_mons[self.ctx.side_effect_mon as usize].ability as i32;
        self.ctx.msg_buffer.params[2] = BATTLE_STAT_ATTACK + stat_offset;
    }

    /// `SetupNicknameAbilityNicknameAbilityMsg` (battle_script.c:2778).
    pub(crate) fn setup_nickname_ability_nickname_ability_msg(&mut self, msg_id: i32) {
        self.ctx.msg_buffer.id = msg_id as u16;
        self.ctx.msg_buffer.tags = TAG_NICKNAME_ABILITY_NICKNAME_ABILITY as u8;
        self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(self.ctx.side_effect_mon);
        self.ctx.msg_buffer.params[1] = self.ctx.battle_mons[self.ctx.side_effect_mon as usize].ability as i32;
        self.ctx.msg_buffer.params[2] = self.battle_system_nickname_tag(self.ctx.attacker);
        self.ctx.msg_buffer.params[3] = self.ctx.battle_mons[self.ctx.attacker as usize].ability as i32;
    }

    /// `BtlCmd_ChangeStatStage` (battle_script.c:2804).
    pub(crate) fn btl_cmd_change_stat_stage(&mut self) -> bool {
        let mon = self.ctx.side_effect_mon as usize;

        self.battle_script_iter(1);

        let jump_no_change = self.battle_script_read();
        let jump_blocked = self.battle_script_read();
        let jump_blocked_by_substitute = self.battle_script_read();
        let mut result = 0;

        self.ctx.battle_status_mask &= !(SYSCTL_FAIL_STAT_STAGE_CHANGE as u32);

        let stat_offset;
        let stage_change: i32;
        let p = self.ctx.side_effect_param;
        if p >= MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_2_STAGES {
            stat_offset = p - MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_2_STAGES;
            stage_change = -2;
            self.ctx.script_temp = BATTLE_ANIMATION_STAT_DROP;
        } else if p >= MOVE_SUBSCRIPT_PTR_ATTACK_UP_2_STAGES {
            stat_offset = p - MOVE_SUBSCRIPT_PTR_ATTACK_UP_2_STAGES;
            stage_change = 2;
            self.ctx.script_temp = BATTLE_ANIMATION_STAT_BOOST;
        } else if p >= MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_1_STAGE {
            stat_offset = p - MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_1_STAGE;
            stage_change = -1;
            self.ctx.script_temp = BATTLE_ANIMATION_STAT_DROP;
        } else {
            stat_offset = p - MOVE_SUBSCRIPT_PTR_ATTACK_UP_1_STAGE;
            stage_change = 1;
            self.ctx.script_temp = BATTLE_ANIMATION_STAT_BOOST;
        }

        let stat = (BATTLE_STAT_ATTACK + stat_offset) as usize;
        if stat >= 8 {
            self.unsupported(format!("ChangeStatStage on stat {stat} (past statBoosts)"));
        }
        let side_effect_type = self.ctx.side_effect_type;

        if stage_change > 0 {
            if self.ctx.battle_mons[mon].stat_boosts[stat] as i32 == MAX_STAT_STAGE {
                self.ctx.battle_status_mask |= SYSCTL_FAIL_STAT_STAGE_CHANGE as u32;

                if side_effect_type == SIDE_EFFECT_TYPE_INDIRECT || side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                    self.battle_script_iter(jump_blocked);
                } else {
                    self.setup_nickname_stat_msg(msg::POKEMONS_STAT_WONT_GO_HIGHER_ALLY, stat_offset);
                    self.battle_script_iter(jump_no_change);
                }
            } else {
                if side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                    self.setup_nickname_ability_stat_msg(msg::POKEMONS_ABILITY_RAISED_ITS_STAT_ALLY, stat_offset);
                } else if side_effect_type == SIDE_EFFECT_TYPE_HELD_ITEM {
                    self.ctx.msg_buffer.id = msg::THE_ITEM_RAISED_POKEMONS_STAT_ALLY as u16;
                    self.ctx.msg_buffer.tags = TAG_NICKNAME_ITEM_STAT as u8;
                    self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(self.ctx.side_effect_mon);
                    self.ctx.msg_buffer.params[1] = self.ctx.msg_item_temp;
                    self.ctx.msg_buffer.params[2] = BATTLE_STAT_ATTACK + stat_offset;
                } else {
                    self.setup_nickname_stat_msg(
                        if stage_change == 1 { msg::POKEMONS_STAT_ROSE_ALLY } else { msg::POKEMONS_STAT_SHARPLY_ROSE_ALLY },
                        stat_offset,
                    );
                }

                let b = &mut self.ctx.battle_mons[mon].stat_boosts[stat];
                *b = b.wrapping_add(stage_change as i8);
                if *b as i32 > MAX_STAT_STAGE {
                    *b = MAX_STAT_STAGE as i8;
                }
            }
        } else {
            if self.ctx.side_effect_flags & MOVE_SIDE_EFFECT_CANNOT_PREVENT == 0 {
                if self.ctx.attacker != self.ctx.side_effect_mon {
                    let side = self.battle_system_get_battler_side(self.ctx.side_effect_mon) as usize;
                    let attacker = self.ctx.attacker;
                    let sem = self.ctx.side_effect_mon;
                    if self.ctx.side_conditions[side].mist_turns() != 0 {
                        self.ctx.msg_buffer.id = msg::POKEMON_IS_PROTECTED_BY_MIST_ALLY as u16;
                        self.ctx.msg_buffer.tags = TAG_NICKNAME as u8;
                        self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(sem);

                        result = 1;
                    } else if self.battler_ignorable_ability(attacker, sem, ABILITY_CLEAR_BODY)
                        || self.battler_ignorable_ability(attacker, sem, ABILITY_WHITE_SMOKE)
                    {
                        if side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                            self.setup_nickname_ability_nickname_ability_msg(msg::POKEMONS_ABILITY_SUPPRESSED_POKEMONS_ABILITY_ALLY_ALLY);
                        } else {
                            self.ctx.msg_buffer.id = msg::POKEMONS_ABILITY_PREVENTS_STAT_LOSS_ALLY as u16;
                            self.ctx.msg_buffer.tags = TAG_NICKNAME_ABILITY as u8;
                            self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(sem);
                            self.ctx.msg_buffer.params[1] = self.ctx.battle_mons[sem as usize].ability as i32;
                        }

                        result = 1;
                    } else if self.ability_blocks_specific_stat_reduction(stat_offset, ABILITY_KEEN_EYE, BATTLE_STAT_ACCURACY)
                        || self.ability_blocks_specific_stat_reduction(stat_offset, ABILITY_HYPER_CUTTER, BATTLE_STAT_ATTACK)
                    {
                        if side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                            self.setup_nickname_ability_nickname_ability_msg(msg::POKEMONS_ABILITY_SUPPRESSED_POKEMONS_ABILITY_ALLY_ALLY);
                        } else {
                            self.setup_nickname_ability_stat_msg(msg::POKEMONS_ABILITY_PREVENTS_BUFFER_STAT_LOSS, stat_offset);
                        }

                        result = 1;
                    } else if self.ctx.battle_mons[mon].stat_boosts[stat] as i32 == MIN_STAT_STAGE {
                        self.ctx.battle_status_mask |= SYSCTL_FAIL_STAT_STAGE_CHANGE as u32;

                        if side_effect_type == SIDE_EFFECT_TYPE_INDIRECT || side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                            self.battle_script_iter(jump_blocked);
                            return false;
                        } else {
                            self.setup_nickname_stat_msg(msg::POKEMONS_STAT_WONT_GO_LOWER_ALLY, stat_offset);
                            self.battle_script_iter(jump_no_change);
                            return false;
                        }
                    } else if self.battler_ignorable_ability(attacker, sem, ABILITY_SHIELD_DUST) && side_effect_type == SIDE_EFFECT_TYPE_INDIRECT {
                        result = 1;
                    } else if self.ctx.battle_mons[sem as usize].status_volatile & VOLATILE_CONDITION_SUBSTITUTE as u32 != 0 {
                        result = 2;
                    }
                } else if self.ctx.battle_mons[mon].stat_boosts[stat] as i32 == MIN_STAT_STAGE {
                    self.ctx.battle_status_mask |= SYSCTL_FAIL_STAT_STAGE_CHANGE as u32;

                    if side_effect_type == SIDE_EFFECT_TYPE_INDIRECT || side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                        self.battle_script_iter(jump_blocked);
                        return false;
                    } else {
                        self.setup_nickname_stat_msg(msg::POKEMONS_STAT_WONT_GO_LOWER_ALLY, stat_offset);
                        self.battle_script_iter(jump_no_change);
                        return false;
                    }
                }

                if result == 2 && side_effect_type == SIDE_EFFECT_TYPE_DIRECT {
                    self.battle_script_iter(jump_blocked_by_substitute);
                    return false;
                } else if result != 0 && side_effect_type == SIDE_EFFECT_TYPE_INDIRECT {
                    self.battle_script_iter(jump_blocked);
                    return false;
                } else if result != 0 {
                    self.battle_script_iter(jump_no_change);
                    return false;
                }
            }

            if side_effect_type == SIDE_EFFECT_TYPE_ABILITY {
                let (attacker, sem) = (self.ctx.attacker, self.ctx.side_effect_mon);
                self.ctx.msg_buffer.id = msg::POKEMONS_ABILITY_CUTS_POKEMONS_STAT_ALLY_ALLY as u16;
                self.ctx.msg_buffer.tags = TAG_NICKNAME_ABILITY_NICKNAME_STAT as u8;
                self.ctx.msg_buffer.params[0] = self.battle_system_nickname_tag(attacker);
                self.ctx.msg_buffer.params[1] = self.ctx.battle_mons[attacker as usize].ability as i32;
                self.ctx.msg_buffer.params[2] = self.battle_system_nickname_tag(sem);
                self.ctx.msg_buffer.params[3] = BATTLE_STAT_ATTACK + stat_offset;
            } else {
                self.setup_nickname_stat_msg(
                    if stage_change == -1 { msg::POKEMONS_STAT_FELL_ALLY } else { msg::POKEMONS_STAT_HARSHLY_FELL_ALLY },
                    stat_offset,
                );
            }

            let b = &mut self.ctx.battle_mons[mon].stat_boosts[stat];
            *b = b.wrapping_add(stage_change as i8);
            if (*b as i32) < MIN_STAT_STAGE {
                *b = MIN_STAT_STAGE as i8;
            }
        }
        false
    }

    /// `BtlCmd_UpdateMonData` (battle_script.c:2994).
    pub(crate) fn btl_cmd_update_mon_data(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let param_id = self.battle_script_read();
        let src_val = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let mut mon_data = self.battle_mon_get(battler, param_id);
        mon_data = self.update_opcode(op, mon_data, src_val);

        if param_id == BATTLEMON_ABILITY {
            self.battle_ai_set_ability(battler as u8, mon_data as u8);
        }

        self.battle_mon_set(battler, param_id, mon_data);
        self.battle_mon_copy_to_party(battler);
        false
    }

    /// `BtlCmd_ClearVolatileStatus` (battle_script.c:3094).
    pub(crate) fn btl_cmd_clear_volatile_status(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let vol_status = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        self.ctx.clear_volatile_status[battler as usize] |= vol_status as u32;
        false
    }

    /// `BtlCmd_ToggleVanish` (battle_script.c:3116).
    pub(crate) fn btl_cmd_toggle_vanish(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _toggle = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitToggleVanish
        false
    }

    /// `BtlCmd_CheckAbility` (battle_script.c:3145).
    pub(crate) fn btl_cmd_check_ability(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let ability = self.battle_script_read();
        let jump = self.battle_script_read();

        if in_battler == BTLSCR_ALL_BATTLERS {
            let max_battlers = self.battle_system_get_max_battlers();
            for battler in 0..max_battlers {
                if op == CHECK_HAVE {
                    if self.battler_ability(battler) as i32 == ability {
                        self.battle_script_iter(jump);
                        self.ctx.ability_mon = battler;
                        break;
                    }
                } else if self.battler_ability(battler) as i32 == ability {
                    break;
                }
            }
        } else {
            let battler = self.battle_script_battler(in_battler);
            if op == CHECK_HAVE {
                if self.battler_ability(battler) as i32 == ability {
                    self.battle_script_iter(jump);
                    self.ctx.ability_mon = battler;
                }
            } else if self.battler_ability(battler) as i32 != ability {
                self.battle_script_iter(jump);
                self.ctx.ability_mon = battler;
            }
        }
        false
    }

    /// `BtlCmd_Random` (battle_script.c:3200).
    pub(crate) fn btl_cmd_random(&mut self) -> bool {
        self.battle_script_iter(1);
        let mut range = self.battle_script_read();
        range = range.wrapping_add(1);
        let offset = self.battle_script_read();

        let r = self.rand_next("BtlCmd_Random") as i32;
        if range == 0 {
            self.unsupported("BtlCmd_Random with a range of 0 (division by zero)");
        }
        self.ctx.calc_temp = (r % range).wrapping_add(offset);
        false
    }

    /// `BtlCmd_UpdateVarFromVar` (battle_script.c:3225).
    pub(crate) fn btl_cmd_update_var_from_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let dst_var = self.battle_script_read();
        let src_var = self.battle_script_read();

        let dst = self.script_var(dst_var);
        let src = self.script_var(src_var);
        match op {
            OPCODE_GET => self.set_script_var(src_var, dst),
            OPCODE_SET..=OPCODE_FLAG_INDEX | OPCODE_SUB_TO_ZERO..=OPCODE_BITWISE_AND => {
                let v = self.update_opcode(op, dst, src);
                self.set_script_var(dst_var, v);
            }
            _ => {} // GF_ASSERT(FALSE)
        }
        false
    }

    /// `BtlCmd_UpdateMonDataFromVar` (battle_script.c:3321).
    pub(crate) fn btl_cmd_update_mon_data_from_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let in_battler = self.battle_script_read();
        let param_id = self.battle_script_read();
        let var = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let mut mon_data = self.battle_mon_get(battler, param_id);
        let var_data = self.script_var(var);

        if op == OPCODE_GET {
            self.set_script_var(var, mon_data);
        } else {
            mon_data = self.update_opcode(op, mon_data, var_data);
        }

        if op != OPCODE_GET {
            if param_id == BATTLEMON_ABILITY {
                self.battle_ai_set_ability(battler as u8, mon_data as u8);
            }

            self.battle_mon_set(battler, param_id, mon_data);
            self.battle_mon_copy_to_party(battler);
        }
        false
    }

    /// `BtlCmd_GoTo` (battle_script.c:3423).
    pub(crate) fn btl_cmd_go_to(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump = self.battle_script_read();
        self.battle_script_iter(jump);
        false
    }

    /// `BtlCmd_Call` (battle_script.c:3444).
    pub(crate) fn btl_cmd_call(&mut self) -> bool {
        self.battle_script_iter(1);
        let subseq = self.battle_script_read();
        self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subseq);
        false
    }

    /// `BtlCmd_CallFromVar` (battle_script.c:3465).
    pub(crate) fn btl_cmd_call_from_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let var = self.battle_script_read();
        let subseq = self.script_var(var);
        self.battle_script_call(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subseq);
        false
    }

    /// `BtlCmd_SetMirrorMove` (battle_script.c:3483).
    pub(crate) fn btl_cmd_set_mirror_move(&mut self) -> bool {
        let mut mv: i32 = MOVE_NONE;
        let battle_type = self.battle_system_get_battle_type();

        self.battle_script_iter(1);

        let a = self.ctx.attacker as usize;
        if self.ctx.move_copied[a] != 0 {
            mv = self.ctx.move_copied[a] as i32;
        } else if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            // In double battles, choose randomly.
            let hit = self.ctx.move_copied_hit[a];
            mv = hit[0] as i32 + hit[1] as i32 + hit[2] as i32 + hit[3] as i32;

            if mv != 0 {
                loop {
                    let r = self.rand_next("BtlCmd_SetMirrorMove") % 4;
                    mv = self.ctx.move_copied_hit[a][r as usize] as i32;
                    if mv != MOVE_NONE {
                        break;
                    }
                }
            }
        }

        // Mirror Move shares a legality table with Encore
        if mv != 0 && self.move_can_be_encored(mv as u16) {
            self.ctx.battle_status_mask &= !(SYSCTL_SKIP_ATTACK_MESSAGE as u32);
            self.ctx.battle_status_mask &= !(SYSCTL_PLAYED_MOVE_ANIMATION as u32);
            self.ctx.move_cur = mv as u32;
            let attacker = self.ctx.attacker;
            self.ctx.defender = self.battle_system_defender(attacker, mv as u16, true, RANGE_SINGLE_TARGET);

            if self.ctx.defender == BATTLER_NONE {
                self.ctx.command_next = BATTLE_CONTROL_UPDATE_MOVE_BUFFERS;
                self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, subscript_no_target);
            } else {
                let a = self.ctx.attacker as usize;
                self.ctx.battler_actions[a][BATTLE_ACTION_CHOOSE_TARGET as usize] = self.ctx.defender as u32;
                self.battle_script_jump(NARC_INDEX_BATTLE__SKILL__WAZA_SEQ, mv);
            }
        } else {
            let a = self.ctx.attacker as usize;
            self.ctx.self_turn_flags[a].set_skip_pressure_check(1);
        }
        false
    }

    /// `BtlCmd_ResetAllStatChanges` (battle_script.c:3534).
    pub(crate) fn btl_cmd_reset_all_stat_changes(&mut self) -> bool {
        self.battle_script_iter(1);

        let max_battlers = self.battle_system_get_max_battlers();
        for i in 0..max_battlers as usize {
            for j in BATTLE_STAT_HP as usize..BATTLE_STAT_MAX as usize {
                self.ctx.battle_mons[i].stat_boosts[j] = DEFAULT_STAT_STAGE as i8;
            }
            self.ctx.battle_mons[i].status_volatile &= !(VOLATILE_CONDITION_FOCUS_ENERGY as u32);
        }
        false
    }

    /// `BtlCmd_LockMoveChoice` (battle_script.c:3563).
    pub(crate) fn btl_cmd_lock_move_choice(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        self.battler_lock_move_choice(battler);
        false
    }

    /// `BtlCmd_UnlockMoveChoice` (battle_script.c:3587).
    pub(crate) fn btl_cmd_unlock_move_choice(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let battler = self.battle_script_battler(in_battler);
        self.battler_unlock_move_choice(battler);
        false
    }

    /// `BtlCmd_SetHealthBoxStatusIcon` (battle_script.c:3609).
    pub(crate) fn btl_cmd_set_health_box_status_icon(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _status = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitSetStatusIcon
        false
    }

    /// `BtlCmd_PrintTrainerMessage` (battle_script.c:3632).
    pub(crate) fn btl_cmd_print_trainer_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _msg_type = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitTrainerMessage
        false
    }

    /// `BtlCmd_PayPrizeMoney` (battle_script.c:3705).
    pub(crate) fn btl_cmd_pay_prize_money(&mut self) -> bool {
        self.battle_script_iter(1);

        // BattleSystem_GetTrainerInfo(battleSys, BATTLER_US) is trainerInfo[0] in every battle type.
        let money: u32;
        if self.bs.tail.result_mask as i32 == BATTLE_RESULT_WIN {
            let mut m = self.battle_script_calc_prize_money(BATTLER_ENEMY_1);
            let bt = self.bs.battle_type;
            if bt & u::BATTLE_TYPE_TAG != 0 || bt == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER {
                m = m.wrapping_add(self.battle_script_calc_prize_money(BATTLER_ENEMY_2));
            }
            money = m;

            // TrainerInfo_GiveMoney
            let info = &mut self.bs.trainer_info[0];
            if money > MONEY_MAX {
                info.money = MONEY_MAX;
            } else {
                info.money = info.money.wrapping_add(money);
            }
            if info.money > MONEY_MAX {
                info.money = MONEY_MAX;
            }
        } else {
            money = self.battle_system_calc_money_penalty();
            // TrainerInfo_TakeMoney
            let info = &mut self.bs.trainer_info[0];
            if info.money < money {
                info.money = 0;
            } else {
                info.money -= money;
            }
        }

        if money != 0 {
            self.ctx.msg_temp = money as i32;
        } else {
            self.ctx.msg_temp = 0;
        }
        false
    }

    /// `BattleSystem_CalcMoneyPenalty(battleSys->parties[BATTLER_US], battleSys->trainerInfo[BATTLER_US])`
    /// (battle_system.c), with `Party_GetMaxLevel` and `TrainerInfo_BadgeCount`.
    fn battle_system_calc_money_penalty(&self) -> u32 {
        let info = &self.bs.trainer_info[0];
        let badges = info.badge_mask.count_ones() as usize;

        // Party_GetMaxLevel
        let party = &self.parties[0];
        let mut max_level: u8 = 1;
        for i in 0..party.count.clamp(0, 6) as usize {
            let mon = &party.mons[i];
            if mon.get_value(self.engine, MON_DATA_SPECIES) != 0 && mon.get_value(self.engine, MON_DATA_IS_EGG) == 0 {
                let lv = mon.get_value(self.engine, MON_DATA_LEVEL) as u8;
                if lv > max_level {
                    max_level = lv;
                }
            }
        }

        let mut penalty = max_level as u32 * 4 * BADGE_MUL[badges] as u32;
        let cur_money = info.money;
        if penalty > cur_money {
            penalty = cur_money;
        }
        penalty
    }

    /// The condition `PlayBattleAnimation` and `PlayBattleAnimationOnMons` play under.
    fn battle_animation_plays(&self, effect: i32) -> bool {
        self.battle_system_are_animations_on()
            || effect == BATTLE_ANIMATION_SUB_OUT
            || effect == BATTLE_ANIMATION_SUB_IN
            || effect == BATTLE_ANIMATION_SUBSTITUTE_OUT
            || effect == BATTLE_ANIMATION_SUBSTITUTE_IN
    }

    /// `BtlCmd_PlayBattleAnimation` (battle_script.c:3748).
    pub(crate) fn btl_cmd_play_battle_animation(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let effect = self.battle_script_read();

        if self.battle_animation_plays(effect) {
            let battler = self.battle_script_battler(in_battler);
            let _show = self.battle_system_should_show_status_effect(battler, effect);
            // display: BattleController_EmitPlayStatusEffect
        }
        false
    }

    /// `BtlCmd_PlayBattleAnimationOnMons` (battle_script.c:3783).
    pub(crate) fn btl_cmd_play_battle_animation_on_mons(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_attacker = self.battle_script_read();
        let in_defender = self.battle_script_read();
        let effect = self.battle_script_read();

        if self.battle_animation_plays(effect) {
            let attacker = self.battle_script_battler(in_attacker);
            let defender = self.battle_script_battler(in_defender);
            if self.battle_system_should_show_status_effect(attacker, effect) {
                let _show = self.battle_system_should_show_status_effect(defender, effect);
            }
            // display: BattleController_EmitPlayStatusEffectAToD
        }
        false
    }

    /// `BtlCmd_PlayBattleAnimationFromVar` (battle_script.c:3818).
    pub(crate) fn btl_cmd_play_battle_animation_from_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let var = self.battle_script_read();

        let battler = self.battle_script_battler(in_battler);
        let effect = self.script_var(var);

        // (sic: the game compares `var`, not `*effect`, with the first two)
        if self.battle_system_are_animations_on()
            || var == BATTLE_ANIMATION_SUB_OUT
            || var == BATTLE_ANIMATION_SUB_IN
            || effect == BATTLE_ANIMATION_SUBSTITUTE_OUT
            || effect == BATTLE_ANIMATION_SUBSTITUTE_IN
        {
            let _show = self.battle_system_should_show_status_effect(battler, effect);
            // display: BattleController_EmitPlayStatusEffect
        }
        false
    }

    /// `BtlCmd_PrintRecallMessage` (battle_script.c:3849).
    pub(crate) fn btl_cmd_print_recall_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitRecallMessage
        false
    }

    /// `BtlCmd_PrintSendOutMessage` (battle_script.c:3870).
    pub(crate) fn btl_cmd_print_send_out_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitSendOutMessage
        false
    }

    /// `BtlCmd_PrintEncounterMessage` (battle_script.c:3892).
    pub(crate) fn btl_cmd_print_encounter_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitBattleStartMessage
        false
    }

    /// `BtlCmd_PrintFirstSendOutMessage` (battle_script.c:3913).
    pub(crate) fn btl_cmd_print_first_send_out_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitLeadMonMessage
        false
    }

    /// `BtlCmd_PrintBufferedTrainerMessage` (battle_script.c:3934).
    pub(crate) fn btl_cmd_print_buffered_trainer_message(&mut self) -> bool {
        self.battle_script_iter(1);
        let in_battler = self.battle_script_read();
        let _battler = self.battle_script_battler(in_battler);
        // display: BattleController_EmitTrainerMessage
        false
    }

    /// `MON_HAS_TYPE(battler, type)`.
    fn c1_mon_has_type(&self, battler: i32, ty: i32) -> bool {
        self.battle_mon_get(battler, BATTLEMON_TYPE_1) == ty || self.battle_mon_get(battler, BATTLEMON_TYPE_2) == ty
    }

    /// `MOVE_DATA(ATTACKING_MON.moves[i]).type`, with Curse's Mystery type as Ghost for a Ghost
    /// type and Normal otherwise (`BtlCmd_TryConversion`).
    fn conversion_move_type(&self, attacker: i32, i: i32) -> i32 {
        let mv = self.ctx.battle_mons[attacker as usize].moves[i as usize];
        let mut move_type = self.ctx.ai_context.move_table[mv as usize].type_ as i32;
        if move_type == TYPE_MYSTERY {
            move_type = if self.c1_mon_has_type(attacker, TYPE_GHOST) { TYPE_GHOST } else { TYPE_NORMAL };
        }
        move_type
    }

    /// `BtlCmd_TryConversion` (battle_script.c:3955).
    pub(crate) fn btl_cmd_try_conversion(&mut self) -> bool {
        self.battle_script_iter(1);
        let jump_on_fail = self.battle_script_read();

        if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_MULTITYPE {
            self.battle_script_iter(jump_on_fail);
            return false;
        }

        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let mut num_moves = 0;
        while num_moves < LEARNED_MOVES_MAX {
            if self.ctx.battle_mons[a].moves[num_moves as usize] as i32 == MOVE_NONE {
                break;
            }
            num_moves += 1;
        }

        // First, check if there are any non-Conversion moves which have a type different from the
        // source Pokemon's types.
        let mut i = 0;
        while i < num_moves {
            if self.ctx.battle_mons[a].moves[i as usize] as i32 == MOVE_CONVERSION {
                i += 1;
                continue;
            }
            let move_type = self.conversion_move_type(attacker, i);
            // MON_IS_NOT_TYPE
            if self.battle_mon_get(attacker, BATTLEMON_TYPE_1) != move_type && self.battle_mon_get(attacker, BATTLEMON_TYPE_2) != move_type {
                break;
            }
            i += 1;
        }

        if i == num_moves {
            // no such moves
            self.battle_script_iter(jump_on_fail);
        } else {
            let mut move_type;
            loop {
                // Get a random non-Conversion move
                loop {
                    i = self.rand_next("BtlCmd_TryConversion") as i32 % num_moves;
                    if self.ctx.battle_mons[a].moves[i as usize] as i32 != MOVE_CONVERSION {
                        break;
                    }
                }
                move_type = self.conversion_move_type(attacker, i);
                if !self.c1_mon_has_type(attacker, move_type) {
                    break;
                }
            }

            self.ctx.battle_mons[a].type1 = move_type as u8;
            self.ctx.battle_mons[a].type2 = move_type as u8;
            self.ctx.msg_temp = move_type;
        }
        false
    }

    /// `BtlCmd_CompareVarToVar` (battle_script.c:4036): an unsigned comparison.
    pub(crate) fn btl_cmd_compare_var_to_var(&mut self) -> bool {
        self.battle_script_iter(1);
        let op = self.battle_script_read();
        let lhs_var = self.battle_script_read();
        let rhs_var = self.battle_script_read();
        let mut jump = self.battle_script_read();

        let lhs = self.script_var(lhs_var) as u32;
        let rhs = self.script_var(rhs_var) as u32;

        let keep = match op {
            OPCODE_EQU => lhs == rhs,
            OPCODE_NEQ => lhs != rhs,
            OPCODE_GT => lhs > rhs,
            OPCODE_LTE => lhs <= rhs,
            OPCODE_FLAG_SET => lhs & rhs != 0,
            OPCODE_FLAG_NOT => lhs & rhs == 0,
            OPCODE_AND => lhs & rhs == rhs,
            _ => true, // GF_ASSERT(TRUE)
        };
        if !keep {
            jump = 0;
        }

        if jump != 0 {
            self.battle_script_iter(jump);
        }
        false
    }

    // --- BattleScript_GetExpTask (battle_script.c:9685) -----------------------------------------

    /// The player's answer to a yes/no menu or the forget-move screen: the Emit clears the
    /// buffer, the client's `SendMessage(COMM_RECIPIENT_SERVER, ...)` copies an int into it.
    fn exp_task_answer(&mut self, battler: i32, value: i32) {
        let b = battler as usize & 3;
        self.battle_io_clear_buffer(battler);
        if self.ctx.io_buffer[b][0] == 0 {
            self.ctx.io_buffer[b][..4].copy_from_slice(&value.to_le_bytes());
        }
    }

}

// --- pokemon.c functions the get-exp task needs ---------------------------------------------------

/// `MON_DATA_EGG_LOCATION` (not in `Pokemon::get_value`): block D's DP location, or block B's
/// Platinum one when the DP one is the fateful-encounter placeholder.
fn pokemon_egg_location(mon: &Pokemon) -> u32 {
    let d = u16::from_le_bytes([mon.blocks[96 + 0x16], mon.blocks[96 + 0x17]]) as u32;
    let b = u16::from_le_bytes([mon.blocks[32 + 0x1C], mon.blocks[32 + 0x1D]]) as u32;
    if d == FATEFUL_ENCOUNTER_LOCATION && b != 0 { b } else { d }
}

/// `Pokemon_ShouldLevelUp` (pokemon.c:3501): sets the level when the experience reaches the next.
fn pokemon_should_level_up(engine: &Engine, mon: &mut Pokemon) -> bool {
    let species = mon.get_value(engine, MON_DATA_SPECIES) as u16;
    let next_level = (mon.get_value(engine, MON_DATA_LEVEL) as u8).wrapping_add(1);
    let mut exp = mon.get_value(engine, MON_DATA_EXPERIENCE);
    let exp_rate = engine.species_value(species as i32, 0, SPECIES_DATA_EXP_RATE);
    let mut max_exp = engine.exp_at(exp_rate, MAX_POKEMON_LEVEL);

    if exp > max_exp {
        exp = max_exp;
        mon.set_value(engine, MON_DATA_EXPERIENCE, exp);
    }

    if next_level as i32 > MAX_POKEMON_LEVEL {
        return false;
    }

    max_exp = engine.exp_at(exp_rate, next_level as i32);
    if exp >= max_exp {
        mon.set_value(engine, MON_DATA_LEVEL, next_level as u32);
        return true;
    }
    false
}

/// `Pokemon_UpdateFriendship` (pokemon.c:2635), for the events other than the walk cycle (which
/// draws from the field LCG).
fn pokemon_update_friendship(engine: &Engine, mon: &mut Pokemon, friendship_event: i32, map_id: u16) {
    if friendship_event == FRIENDSHIP_EVENT_WALK_CYCLE {
        std::panic::panic_any(crate::battle::UnsupportedPanic("Pokemon_UpdateFriendship(FRIENDSHIP_EVENT_WALK_CYCLE)".into()));
    }

    let species_egg = mon.get_value(engine, MON_DATA_SPECIES_OR_EGG) as u16;
    if species_egg as i32 == SPECIES_NONE || species_egg as i32 == SPECIES_EGG {
        return;
    }

    let held_item = mon.get_value(engine, MON_DATA_HELD_ITEM) as u16;
    let item_hold_effect = engine.item_param(held_item as i32, ITEM_PARAM_HOLD_EFFECT) as u8;
    let mut tier = 0usize;
    let mut friendship = mon.get_value(engine, MON_DATA_FRIENDSHIP) as i16;

    if friendship as i32 >= LOW_FRIENDSHIP_LIMIT {
        tier += 1;
    }
    if friendship as i32 >= MED_FRIENDSHIP_LIMIT {
        tier += 1;
    }

    let mut change: i8 = FRIENDSHIP_CHANGE_TABLE[friendship_event as usize][tier];

    if change > 0 && mon.get_value(engine, MON_DATA_POKEBALL) as i32 == ITEM_LUXURY_BALL {
        change += 1;
    }

    if change > 0 && pokemon_egg_location(mon) == map_id as u32 {
        change += 1;
    }

    if change > 0 && item_hold_effect as i32 == HOLD_EFFECT_FRIENDSHIP_UP {
        change = (change as i32 * 150 / 100) as i8;
    }

    friendship = friendship.wrapping_add(change as i16);
    if friendship < 0 {
        friendship = 0;
    }
    if friendship as i32 > MAX_FRIENDSHIP_VALUE {
        friendship = MAX_FRIENDSHIP_VALUE as i16;
    }

    mon.set_value(engine, MON_DATA_FRIENDSHIP, friendship as u32);
}

/// `Pokemon_GetNatureStatValue` (pokemon.c:2593).
fn nature_stat_value(nature: u8, stat_value: u16, stat_type: u8) -> u16 {
    if !(1..=5).contains(&stat_type) {
        return stat_value;
    }
    match NATURE_STAT_AFFINITIES[nature as usize][stat_type as usize - 1] {
        1 => ((stat_value as u32 * 110) as u16) / 100,
        -1 => ((stat_value as u32 * 90) as u16) / 100,
        _ => stat_value,
    }
}

/// `Pokemon_CalcStats` (pokemon.c:564).
fn pokemon_calc_stats(engine: &Engine, mon: &mut Pokemon) {
    let g = |m: &Pokemon, p: i32| m.get_value(engine, p) as i32;
    let level = g(mon, MON_DATA_LEVEL);
    let max_hp = g(mon, MON_DATA_MAX_HP);
    let mut cur_hp = g(mon, MON_DATA_HP);

    let (hp_iv, hp_ev) = (g(mon, MON_DATA_HP_IV), g(mon, MON_DATA_HP_EV));
    let (atk_iv, atk_ev) = (g(mon, MON_DATA_ATK_IV), g(mon, MON_DATA_ATK_EV));
    let (def_iv, def_ev) = (g(mon, MON_DATA_DEF_IV), g(mon, MON_DATA_DEF_EV));
    let (spe_iv, spe_ev) = (g(mon, MON_DATA_SPEED_IV), g(mon, MON_DATA_SPEED_EV));
    let (spa_iv, spa_ev) = (g(mon, MON_DATA_SPATK_IV), g(mon, MON_DATA_SPATK_EV));
    let (spd_iv, spd_ev) = (g(mon, MON_DATA_SPDEF_IV), g(mon, MON_DATA_SPDEF_EV));

    let form = g(mon, MON_DATA_FORM);
    let species = g(mon, MON_DATA_SPECIES);
    let base = |p: i32| engine.species_value(species, form, p);

    let new_max_hp = if species == SPECIES_SHEDINJA { 1 } else { (2 * base(SPECIES_DATA_BASE_HP) + hp_iv + hp_ev / 4) * level / 100 + level + 10 };
    mon.set_value(engine, MON_DATA_MAX_HP, new_max_hp as u32);

    let nature = mon.nature();
    let stat = |b: i32, iv: i32, ev: i32, st: i32| -> u32 {
        let v = (2 * b + iv + ev / 4) * level / 100 + 5;
        nature_stat_value(nature, v as u16, st as u8) as u32
    };
    let atk = stat(base(SPECIES_DATA_BASE_ATK), atk_iv, atk_ev, STAT_ATTACK);
    mon.set_value(engine, MON_DATA_ATK, atk);
    let def = stat(base(SPECIES_DATA_BASE_DEF), def_iv, def_ev, STAT_DEFENSE);
    mon.set_value(engine, MON_DATA_DEF, def);
    let spe = stat(base(SPECIES_DATA_BASE_SPEED), spe_iv, spe_ev, STAT_SPEED);
    mon.set_value(engine, MON_DATA_SPEED, spe);
    let spa = stat(base(SPECIES_DATA_BASE_SP_ATK), spa_iv, spa_ev, STAT_SPECIAL_ATTACK);
    mon.set_value(engine, MON_DATA_SP_ATK, spa);
    let spd = stat(base(SPECIES_DATA_BASE_SP_DEF), spd_iv, spd_ev, STAT_SPECIAL_DEFENSE);
    mon.set_value(engine, MON_DATA_SP_DEF, spd);

    if cur_hp != 0 || max_hp == 0 {
        if species == SPECIES_SHEDINJA {
            cur_hp = 1;
        } else if cur_hp == 0 {
            cur_hp = new_max_hp;
        } else {
            cur_hp += new_max_hp - max_hp;
        }
    }

    if cur_hp != 0 {
        mon.set_value(engine, MON_DATA_HP, cur_hp as u32);
    }
}

/// `Pokemon_SetMoveSlot` (pokemon.c:3920): the move, and its PP at the maximum for its PP Ups.
fn pokemon_set_move_slot(engine: &Engine, mon: &mut Pokemon, move_id: u16, move_slot: u8) {
    mon.set_value(engine, MON_DATA_MOVE1 + move_slot as i32, move_id as u32);
    let pp_ups = mon.get_value(engine, MON_DATA_MOVE1_PP_UPS + move_slot as i32) as u8;
    let max_pp = engine.move_max_pp(move_id, pp_ups);
    mon.set_value(engine, MON_DATA_MOVE1_PP + move_slot as i32, max_pp as u32);
}

/// `Pokemon_AddMove` (pokemon.c:3845).
fn pokemon_add_move(engine: &Engine, mon: &mut Pokemon, move_id: u16) -> u16 {
    let mut result = LEARNSET_ALL_SLOTS_FILLED;
    for i in 0..LEARNED_MOVES_MAX {
        let slot_move = mon.get_value(engine, MON_DATA_MOVE1 + i) as u16;
        if slot_move as i32 == MOVE_NONE {
            pokemon_set_move_slot(engine, mon, move_id, i as u8);
            result = move_id;
            break;
        } else if slot_move == move_id {
            result = LEARNSET_MOVE_ALREADY_KNOWN;
            break;
        }
    }
    result
}

/// `Pokemon_LevelUpMove` (pokemon.c:3935). The learnset ends at its `0xFFFF` entry (or at the
/// end of the ROM's list).
fn pokemon_level_up_move(engine: &Engine, mon: &mut Pokemon, index: &mut i32, move_id: &mut u16) -> u16 {
    let mut result = MOVE_NONE as u16;
    let species = mon.get_value(engine, MON_DATA_SPECIES) as u16;
    let form = mon.get_value(engine, MON_DATA_FORM) as i32;
    let level = mon.get_value(engine, MON_DATA_LEVEL) as u8;

    let moves = engine.learnset(species as i32, form);
    let at = |i: i32| -> u16 { if i < 0 { LEARNSET_SENTINEL_ENTRY } else { moves.get(i as usize).copied().unwrap_or(LEARNSET_SENTINEL_ENTRY) } };

    if at(*index) == LEARNSET_SENTINEL_ENTRY {
        return MOVE_NONE as u16;
    }

    while (at(*index) as i32 & 0xFE00) != (level as i32) << 9 {
        *index += 1;
        if at(*index) == LEARNSET_SENTINEL_ENTRY {
            return MOVE_NONE as u16;
        }
    }

    if (at(*index) as i32 & 0xFE00) == (level as i32) << 9 {
        *move_id = at(*index) & 0x1FF;
        *index += 1;
        result = pokemon_add_move(engine, mon, *move_id);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nature_table_is_the_usual_one() {
        // Nature n raises stat n / 5 and lowers stat n % 5 (Attack, Defense, Speed, Sp. Atk, Sp. Def).
        for n in 0..25usize {
            for s in 0..5usize {
                let want = if n / 5 == n % 5 { 0 } else if s == n / 5 { 1 } else if s == n % 5 { -1 } else { 0 };
                assert_eq!(NATURE_STAT_AFFINITIES[n][s], want, "nature {n} stat {s}");
            }
        }
    }

    #[test]
    fn nature_stat_value_truncates_like_the_game() {
        assert_eq!(nature_stat_value(1, 100, 1), 110);
        assert_eq!(nature_stat_value(1, 100, 2), 90);
        assert_eq!(nature_stat_value(1, 101, 1), 111);
        assert_eq!(nature_stat_value(1, 101, 2), 90);
        // the u16 product wraps above 595 (110 * 596 > 65535)
        assert_eq!(nature_stat_value(1, 600, 1), ((600u32 * 110) as u16) / 100);
        assert_eq!(nature_stat_value(0, 77, 3), 77);
    }

    #[test]
    fn arm_shifts() {
        assert_eq!(arm_lsl(1, 31), i32::MIN);
        assert_eq!(arm_lsl(1, 32), 0);
        assert_eq!(arm_lsr(0x8000_0000, 31), 1);
        assert_eq!(arm_lsr(0x8000_0000, 40), 0);
    }

    #[test]
    fn prize_table_covers_every_class() {
        assert_eq!(TRAINER_CLASS_PRIZE_MUL.len(), 105);
        assert_eq!(TRAINER_CLASS_PRIZE_MUL[2], 4); // Youngster
        assert_eq!(TRAINER_CLASS_PRIZE_MUL[63], 25); // Rival
    }
}
