//! The battle's own structs, laid out byte for byte like the C (`include/battle/battle_context.h`,
//! `battle_mon.h`, `ai_context.h`), so the snapshot's bytes are the engine's state and the
//! comparison with the game is a byte comparison. Field names are the C names in snake case;
//! C bitfields are kept as their storage word with a getter and a `set_` setter per field.
//! Pointers are kept as `u32` and never followed.

#![allow(clippy::too_many_arguments)]

use crate::consts::*;

/// Getters and setters for the bitfields packed into one storage word.
macro_rules! bits {
    ($ty:ty, $word:ident { $( $get:ident, $set:ident : $shift:literal, $width:literal; )* }) => {
        $(
            #[inline]
            pub fn $get(&self) -> u32 {
                ((self.$word as u32) >> $shift) & ((1u32 << $width) - 1)
            }
            #[inline]
            pub fn $set(&mut self, v: u32) {
                let m: u32 = ((1u32 << $width) - 1) << $shift;
                self.$word = (((self.$word as u32) & !m) | ((v << $shift) & m)) as $ty;
            }
        )*
    };
}

/// `MoveTable`: one move's data (16 bytes), as the ROM and `aiContext.moveTable` hold it.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveTable {
    pub effect: u16,
    pub class: u8,
    pub power: u8,
    pub type_: u8,
    pub accuracy: u8,
    pub pp: u8,
    pub effect_chance: u8,
    pub range: u16,
    pub priority: i8,
    pub flags: u8,
    /// `MoveContestData`: effect, type, two bytes of padding.
    pub contest: [u8; 4],
}

/// `BattleMessage`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BattleMessage {
    pub command_code: u8,
    pub tags: u8,
    pub id: u16,
    pub params: [i32; 6],
    pub digits: i32,
    pub battler: i32,
}

/// `FieldConditions`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldConditions {
    pub weather_turns: u32,
    pub future_sight_turns: [u8; 4],
    pub wish_turns: [u8; 4],
    pub future_sight_move: [u16; 4],
    pub future_sight_attacker: [i32; 4],
    pub future_sight_damage: [i32; 4],
    pub wish_target: [u8; 4],
}

/// `SideConditions`: two words of bitfields.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SideConditions {
    pub bits0: u32,
    pub bits1: u32,
}

impl SideConditions {
    bits!(u32, bits0 {
        reflect_user, set_reflect_user: 0, 2;
        reflect_turns, set_reflect_turns: 2, 3;
        light_screen_user, set_light_screen_user: 5, 2;
        light_screen_turns, set_light_screen_turns: 7, 3;
        mist_user, set_mist_user: 10, 2;
        mist_turns, set_mist_turns: 12, 3;
        safeguard_user, set_safeguard_user: 15, 2;
        safeguard_turns, set_safeguard_turns: 17, 3;
        follow_me, set_follow_me: 20, 1;
        follow_me_user, set_follow_me_user: 21, 2;
        knocked_off_items_mask, set_knocked_off_items_mask: 23, 6;
    });
    bits!(u32, bits1 {
        spikes_layers, set_spikes_layers: 0, 2;
        toxic_spikes_layers, set_toxic_spikes_layers: 2, 2;
    });
}

/// `TurnFlags`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnFlags {
    pub bits: u32,
    pub physical_damage_taken_from: [i32; 4],
    pub physical_damage_last_attacker: i32,
    pub physical_damage_attacker_mask: i32,
    pub special_damage_taken_from: [i32; 4],
    pub special_damage_last_attacker: i32,
    pub special_damage_attacker_mask: i32,
    pub last_damage_taken: i32,
    pub last_attacker: i32,
    pub assurance_damage_mask: i32,
}

impl TurnFlags {
    bits!(u32, bits {
        struggling, set_struggling: 0, 1;
        pp_decremented, set_pp_decremented: 1, 1;
        protecting, set_protecting: 2, 1;
        helping_hand, set_helping_hand: 3, 1;
        magic_coat, set_magic_coat: 4, 1;
        snatching, set_snatching: 5, 1;
        roosting, set_roosting: 6, 1;
        fleeing, set_fleeing: 7, 2;
        enduring, set_enduring: 9, 1;
    });
}

/// `SelfTurnFlags`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SelfTurnFlags {
    pub bits: u32,
    pub physical_damage_taken: i32,
    pub physical_damage_last_attacker: i32,
    pub special_damage_taken: i32,
    pub special_damage_last_attacker: i32,
    pub status_flags: i32,
    pub shell_bell_damage_dealt: i32,
}

impl SelfTurnFlags {
    bits!(u32, bits {
        skip_pressure_check, set_skip_pressure_check: 0, 1;
        lightning_rod_activated, set_lightning_rod_activated: 1, 1;
        storm_drain_activated, set_storm_drain_activated: 2, 1;
        mold_breaker_activated, set_mold_breaker_activated: 3, 1;
        trick_room_activated, set_trick_room_activated: 4, 1;
        focus_item_activated, set_focus_item_activated: 5, 1;
        repeated_move_count, set_repeated_move_count: 6, 3;
    });
}

/// `MoveFailFlags`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveFailFlags {
    pub bits: u32,
}

impl MoveFailFlags {
    bits!(u32, bits {
        paralyzed, set_paralyzed: 0, 1;
        no_effect, set_no_effect: 1, 1;
        imprisoned, set_imprisoned: 2, 1;
        infatuated, set_infatuated: 3, 1;
        disabled, set_disabled: 4, 1;
        taunted, set_taunted: 5, 1;
        flinched, set_flinched: 6, 1;
        confused, set_confused: 7, 1;
        gravity, set_gravity: 8, 1;
        heal_blocked, set_heal_blocked: 9, 1;
    });
}

/// `MoveEffectsData` (0x38 bytes).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveEffectsData {
    pub bits0: u32,
    pub bits1: u32,
    pub recharge_turn_number: i32,
    pub fake_out_turn_number: i32,
    pub slow_start_turn_number: i32,
    pub me_first_turn_number: i32,
    pub substitute_hp: i32,
    pub transformed_pid: u32,
    pub disabled_move: u16,
    pub binding_move: u16,
    pub encored_move: u16,
    pub encored_move_slot: u16,
    pub last_resort_moves: [u16; 4],
    pub choice_locked_move: u16,
    pub transformed_gender: u16,
    pub item_hp_recovery: i32,
}

impl MoveEffectsData {
    bits!(u32, bits0 {
        disabled_turns, set_disabled_turns: 0, 3;
        encored_turns, set_encored_turns: 3, 3;
        charged_turns, set_charged_turns: 6, 2;
        taunted_turns, set_taunted_turns: 8, 3;
        protect_success_turns, set_protect_success_turns: 11, 2;
        perish_song_turns, set_perish_song_turns: 13, 2;
        rollout_count, set_rollout_count: 15, 3;
        fury_cutter_count, set_fury_cutter_count: 18, 3;
        stockpile_count, set_stockpile_count: 21, 3;
        stockpile_def_boosts, set_stockpile_def_boosts: 24, 3;
        stockpile_sp_def_boosts, set_stockpile_sp_def_boosts: 27, 3;
        truant, set_truant: 30, 1;
        flash_fire, set_flash_fire: 31, 1;
    });
    bits!(u32, bits1 {
        lock_on_target, set_lock_on_target: 0, 2;
        mimicked_move_slot, set_mimicked_move_slot: 2, 4;
        bind_target, set_bind_target: 6, 2;
        mean_look_target, set_mean_look_target: 8, 2;
        last_resort_count, set_last_resort_count: 10, 3;
        magnet_rise_turns, set_magnet_rise_turns: 13, 3;
        heal_block_turns, set_heal_block_turns: 16, 3;
        embargo_turns, set_embargo_turns: 19, 3;
        can_unburden, set_can_unburden: 22, 1;
        metronome_turns, set_metronome_turns: 23, 4;
        micle_berry, set_micle_berry: 27, 1;
        custap_berry, set_custap_berry: 28, 1;
        quick_claw, set_quick_claw: 29, 1;
        me_first, set_me_first: 30, 1;
    });
}

/// `BattleMon` (0xC0 bytes).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BattleMon {
    pub species: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
    pub sp_attack: u16,
    pub sp_defense: u16,
    pub moves: [u16; 4],
    /// hpIV:5 attackIV:5 defenseIV:5 speedIV:5 spAttackIV:5 spDefenseIV:5 isEgg:1 hasNickname:1.
    pub iv_bits: u32,
    pub stat_boosts: [i8; 8],
    pub weight: i32,
    pub type1: u8,
    pub type2: u8,
    /// formNum:5 isShiny:1.
    pub form_bits: u8,
    pub ability: u8,
    /// weatherAbilityAnnounced ... pressureAnnounced (11 flags).
    pub announced_bits: u32,
    pub pp_cur: [u8; 4],
    pub pp_ups: [u8; 4],
    pub level: u8,
    pub friendship: u8,
    pub nickname: [u16; 11],
    pub cur_hp: i32,
    pub max_hp: u32,
    pub ot_name: [u16; 8],
    pub exp: u32,
    pub personality: u32,
    pub status: u32,
    pub status_volatile: u32,
    pub ot_id: u32,
    pub held_item: u16,
    pub padding007a: u16,
    pub times_damaged: u8,
    pub trainer_message_flags: u8,
    /// gender:4 OTGender:4.
    pub gender_bits: u8,
    pub captured_ball: u8,
    pub move_effects_mask: u32,
    pub move_effects_temp: u32,
    pub move_effects_data: MoveEffectsData,
}

impl BattleMon {
    bits!(u32, iv_bits {
        hp_iv, set_hp_iv: 0, 5;
        attack_iv, set_attack_iv: 5, 5;
        defense_iv, set_defense_iv: 10, 5;
        speed_iv, set_speed_iv: 15, 5;
        sp_attack_iv, set_sp_attack_iv: 20, 5;
        sp_defense_iv, set_sp_defense_iv: 25, 5;
        is_egg, set_is_egg: 30, 1;
        has_nickname, set_has_nickname: 31, 1;
    });
    bits!(u8, form_bits {
        form_num, set_form_num: 0, 5;
        is_shiny, set_is_shiny: 5, 1;
    });
    bits!(u32, announced_bits {
        weather_ability_announced, set_weather_ability_announced: 0, 1;
        intimidate_announced, set_intimidate_announced: 1, 1;
        trace_announced, set_trace_announced: 2, 1;
        download_announced, set_download_announced: 3, 1;
        anticipation_announced, set_anticipation_announced: 4, 1;
        forewarn_announced, set_forewarn_announced: 5, 1;
        slow_start_announced, set_slow_start_announced: 6, 1;
        slow_start_finished, set_slow_start_finished: 7, 1;
        frisk_announced, set_frisk_announced: 8, 1;
        mold_breaker_announced, set_mold_breaker_announced: 9, 1;
        pressure_announced, set_pressure_announced: 10, 1;
    });
    bits!(u8, gender_bits {
        gender, set_gender: 0, 4;
        ot_gender, set_ot_gender: 4, 4;
    });
}

/// `AIContext` (0x1DE0 bytes), with its copy of the move table.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AIContext {
    pub eval_step: u8,
    pub move_slot: u8,
    pub move_: u16,
    pub move_score: [i8; 4],
    pub calc_temp: i32,
    pub thinking_mask: u32,
    pub state_flags: u8,
    pub thinking_bit_shift: u8,
    pub padding0012: u8,
    pub padding0013: u8,
    pub padding0014: i32,
    pub move_damage_rolls: [u8; 4],
    pub battler_moves: [[u16; 4]; 4],
    pub battler_abilities: [u8; 4],
    pub battler_held_items: [u16; 4],
    pub trainer_items: [[u16; 4]; 2],
    pub script_stack_pointer: [u32; 8],
    pub script_stack_size: u8,
    pub trainer_item_counts: [u8; 2],
    pub attacker: u8,
    pub defender: u8,
    pub used_item_type: [u8; 2],
    pub used_item_condition: [u8; 2],
    pub used_item: [u16; 2],
    pub selected_target: [u8; 4],
    pub move_table: [MoveTable; MAX_MOVES as usize],
    /// `ItemData *itemTable`: a heap pointer, never followed (item data come from the ROM).
    pub item_table: u32,
    pub padding1dd0: [u16; 4],
    pub padding1dd8: [u16; 4],
}

/// `BattleContext` (0x3158 bytes): the battle server's whole state.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BattleContext {
    pub cur_command_state: [u8; 4],
    pub next_command_state: [u8; 4],
    pub command: i32,
    pub command_next: i32,
    pub field_condition_check_state: i32,
    pub field_condition_check_temp: i32,
    pub mon_condition_check_state: i32,
    pub mon_condition_check_temp: i32,
    pub side_condition_check_state: i32,
    pub side_condition_check_temp: i32,
    pub turn_start_check_state: i32,
    pub turn_start_check_temp: i32,
    pub after_move_hit_check_state: i32,
    pub after_move_hit_check_temp: i32,
    pub after_move_message_type: i32,
    pub after_move_message_state: i32,
    pub after_move_effect_state: i32,
    pub after_move_effect_temp: i32,
    pub before_move_check_state: i32,
    pub try_move_check_state: i32,
    pub status_check_state: i32,
    pub ability_check_state: i32,
    pub switch_in_check_state: i32,
    pub vanished_check_temp: i32,
    pub padding0060: i32,
    pub attacker: i32,
    pub attacker_temp: i32,
    pub defender: i32,
    pub defender_temp: i32,
    pub fainted_mon: i32,
    pub switched_mon: i32,
    pub switched_mon_temp: i32,
    pub ability_mon: i32,
    pub magic_coat_mon: i32,
    pub side_effect_type: i32,
    pub side_effect_param: i32,
    pub side_effect_flags: i32,
    pub side_effect_mon: i32,
    pub last_battler_id: i32,
    pub gained_exp: i32,
    pub shared_exp: i32,
    pub side_get_exp_mask: [u32; 2],
    pub script_narc: i32,
    pub script_file: i32,
    pub script_cursor: i32,
    pub script_stack_pointer: i32,
    pub script_stack_narc: [i32; 4],
    pub script_stack_file: [i32; 4],
    pub script_stack_cursor: [i32; 4],
    pub turn_order_counter: i32,
    pub wait_counter: i32,
    pub msg_buffer: BattleMessage,
    pub msg_battler_temp: i32,
    pub msg_attacker: i32,
    pub msg_defender: i32,
    pub msg_move_temp: i32,
    pub msg_item_temp: i32,
    pub msg_ability_temp: i32,
    pub msg_temp: i32,
    pub calc_temp: i32,
    pub script_temp: i32,
    pub battler_status_flags: [u32; 4],
    pub pay_day_count: u32,
    pub total_turns: i32,
    pub total_fainted: [i32; 4],
    pub total_damage: [i32; 4],
    pub me_first_turn_order: i32,
    /// `BattleScriptTaskData *taskData`.
    pub task_data: u32,
    /// `void *tmpData`.
    pub tmp_data: u32,
    pub field_conditions_mask: u32,
    pub field_conditions: FieldConditions,
    pub side_conditions_mask: [u32; 2],
    pub side_conditions: [SideConditions; 2],
    pub turn_flags: [TurnFlags; 4],
    pub self_turn_flags: [SelfTurnFlags; 4],
    pub move_fail_flags: [MoveFailFlags; 4],
    pub ai_context: AIContext,
    /// `u32 *aiScriptTemp`: the AI script's base address (`gTrainerAITable`).
    pub ai_script_temp: u32,
    pub ai_script_cursor: u32,
    pub battle_status_mask: u32,
    pub battle_status_mask2: u32,
    pub damage: i32,
    pub hit_damage: i32,
    pub critical_boosts: i32,
    pub critical_mul: i32,
    pub move_power: i32,
    pub power_mul: i32,
    pub hp_calc_temp: i32,
    pub move_type: i32,
    pub move_effect_chance: i32,
    pub prize_money_mul: i32,
    pub move_status_flags: u32,
    pub side_effect_direct_flags: u32,
    pub side_effect_indirect_flags: u32,
    pub side_effect_ability_flags: u32,
    pub multi_hit_counter: u8,
    pub multi_hit_num_hits: u8,
    pub battler_counter: u8,
    pub beat_up_counter: u8,
    pub multi_hit_loop: i32,
    pub multi_hit_check_flags: u32,
    pub multi_hit_accuracy_check: u32,
    pub clear_volatile_status: [u32; 4],
    pub selected_party_slot: [u8; 4],
    pub switched_party_slot: [u8; 4],
    pub ai_switched_party_slot: [u8; 4],
    pub battler_actions: [[u32; 4]; 4],
    pub battler_action_order: [u8; 4],
    pub mon_speed_order: [u8; 4],
    pub mon_speed_values: [u32; 4],
    pub io_queue: [[[u8; 16]; 4]; 4],
    pub io_buffer: [[u8; 256]; 4],
    pub battle_script: [i32; 400],
    pub battle_mons: [BattleMon; 4],
    pub move_temp: u32,
    pub move_cur: u32,
    pub move_prev: u32,
    pub move_locked_into: [u32; 4],
    pub move_protect: [u16; 4],
    pub move_hit: [u16; 4],
    pub move_hit_battler: [u16; 4],
    pub move_hit_type: [u16; 4],
    pub move_prev_by_battler: [u16; 4],
    pub move_copied: [u16; 4],
    pub move_copied_hit: [[u16; 4]; 4],
    pub move_sketched: [u16; 4],
    pub move_selected: [u16; 4],
    pub move_slot: [u16; 4],
    pub conversion2_move: [u16; 4],
    pub conversion2_battler: [u16; 4],
    pub conversion2_type: [u16; 4],
    pub metronome_move: [u16; 4],
    pub stored_damage: [i32; 4],
    pub last_hit_by_battler: [i32; 4],
    pub battler_speed_temp: i32,
    pub battlers_switching_mask: u8,
    pub level_up_mons: u8,
    pub padding310a: u16,
    pub speed_rand: [u16; 4],
    pub fling_temp: i32,
    pub fling_script: i32,
    pub safari_catch_stage: u8,
    pub safari_escape_count: u8,
    pub run_attempts: u8,
    pub battle_end_flag: u8,
    pub magnitude: u8,
    pub field_weather_checked: u8,
    pub hp_temp: i16,
    pub recycle_item: [u16; 4],
    pub party_order: [[u8; 6]; 4],
    pub exp_jingle_played: i32,
    pub link_battle_timeout: i32,
    pub recorded_command_flags: [u8; 4],
    pub waiting_battlers: i32,
    /// battleProgressFlag:1.
    pub progress_bits: u32,
}

impl BattleContext {
    bits!(u32, progress_bits {
        battle_progress_flag, set_battle_progress_flag: 0, 1;
    });

    /// The context as bytes (for comparing with the game's).
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: `BattleContext` is `repr(C)` and made only of integers, with no padding the
        // asserts below have not accounted for (every field is naturally aligned).
        unsafe { std::slice::from_raw_parts(self as *const Self as *const u8, std::mem::size_of::<Self>()) }
    }

    /// The context from the game's bytes (at least `size_of::<BattleContext>()` of them).
    pub fn from_bytes(bytes: &[u8]) -> Box<BattleContext> {
        assert!(bytes.len() >= std::mem::size_of::<Self>(), "a BattleContext is {:#x} bytes", std::mem::size_of::<Self>());
        let mut b: Box<std::mem::MaybeUninit<BattleContext>> = Box::new_uninit();
        // SAFETY: every bit pattern is a valid `BattleContext` (integers only), and the source is
        // long enough.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), b.as_mut_ptr() as *mut u8, std::mem::size_of::<Self>());
            b.assume_init()
        }
    }
}

impl BattleMon {
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: as for `BattleContext`.
        unsafe { std::slice::from_raw_parts(self as *const Self as *const u8, std::mem::size_of::<Self>()) }
    }
}

/// The context's size in the game.
pub const BATTLE_CONTEXT_SIZE: usize = 0x3158;

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<MoveTable>() == 16);
    assert!(size_of::<BattleMessage>() == 0x24);
    assert!(size_of::<MoveEffectsData>() == 0x38);
    assert!(size_of::<BattleMon>() == 0xC0);
    assert!(offset_of!(BattleMon, cur_hp) == 0x4C);
    assert!(offset_of!(BattleMon, personality) == 0x68);
    assert!(offset_of!(BattleMon, held_item) == 0x78);
    assert!(offset_of!(BattleMon, move_effects_mask) == 0x80);
    assert!(offset_of!(BattleMon, move_effects_data) == 0x88);
    assert!(size_of::<TurnFlags>() == 0x40);
    assert!(size_of::<AIContext>() == 0x1DE0);
    assert!(offset_of!(AIContext, padding1dd0) == 0x1DD0);
    assert!(offset_of!(AIContext, move_table) == 0x8A);
    assert!(offset_of!(BattleContext, attacker) == 0x64);
    assert!(offset_of!(BattleContext, defender) == 0x6C);
    assert!(offset_of!(BattleContext, total_turns) == 0x150);
    assert!(offset_of!(BattleContext, field_conditions_mask) == 0x180);
    assert!(offset_of!(BattleContext, side_conditions_mask) == 0x1BC);
    assert!(offset_of!(BattleContext, turn_flags) == 0x1D4);
    assert!(offset_of!(BattleContext, damage) == 0x2144);
    assert!(offset_of!(BattleContext, critical_mul) == 0x2150);
    assert!(offset_of!(BattleContext, move_type) == 0x2160);
    assert!(offset_of!(BattleContext, move_status_flags) == 0x216C);
    assert!(offset_of!(BattleContext, selected_party_slot) == 0x219C);
    assert!(offset_of!(BattleContext, battler_actions) == 0x21A8);
    assert!(offset_of!(BattleContext, mon_speed_values) == 0x21F0);
    assert!(offset_of!(BattleContext, battle_mons) == 0x2D40);
    assert!(offset_of!(BattleContext, move_cur) == 0x3044);
    assert!(offset_of!(BattleContext, move_prev_by_battler) == 0x307C);
    assert!(offset_of!(BattleContext, move_selected) == 0x30B4);
    assert!(offset_of!(BattleContext, move_slot) == 0x30BC);
    assert!(offset_of!(BattleContext, speed_rand) == 0x310C);
    assert!(offset_of!(BattleContext, battle_end_flag) == 0x311F);
    assert!(offset_of!(BattleContext, party_order) == 0x312C);
    assert!(size_of::<BattleContext>() == BATTLE_CONTEXT_SIZE);
};
