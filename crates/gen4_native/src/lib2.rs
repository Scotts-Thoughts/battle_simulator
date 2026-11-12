//! Port of `src/battle/battle_lib.c` (Platinum), lines 4101-8205. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

// Enum members `tools/gen_consts.py` left out of `consts.rs` (it keeps only an enum's first one).
/// `enum CountAbilityMode` (battle_lib.h).
const COUNT_ALIVE_BATTLERS_OUR_SIDE: i32 = 1;
const COUNT_ALIVE_BATTLERS_THEIR_SIDE: i32 = 3;
const COUNT_ALIVE_BATTLERS: i32 = 8;
/// `enum HeldItemPowerOp` (battle_lib.h).
const ITEM_POWER_CHECK_NONE: i32 = 1;
const ITEM_POWER_CHECK_EMBARGO: i32 = 2;
/// `MSGCOND_*` (battle/btlcmd.h).
const MSGCOND_SLEEP: i32 = 0;
const MSGCOND_POISON: i32 = 1;
const MSGCOND_BURN: i32 = 2;
const MSGCOND_PARALYSIS: i32 = 3;
const MSGCOND_FREEZE: i32 = 4;
const MSGCOND_CONFUSION: i32 = 5;
const MSGCOND_INFATUATION: i32 = 6;
/// `enum Flavor` (constants/flavor.h).
const FLAVOR_SPICY: i32 = 0;
const FLAVOR_DRY: i32 = 1;
const FLAVOR_SWEET: i32 = 2;
const FLAVOR_BITTER: i32 = 3;
const FLAVOR_SOUR: i32 = 4;
/// `enum BarColor` (unk_0208C098.h).
const BARCOLOR_EMPTY: u8 = 0;
const BARCOLOR_RED: u8 = 1;
const BARCOLOR_YELLOW: u8 = 2;
const BARCOLOR_GREEN: u8 = 3;
const BARCOLOR_MAX: u8 = 4;
/// `enum PokemonCryMod` (constants/sound.h).
const POKECRY_NORMAL: i32 = 0;
const POKECRY_PINCH_NORMAL: i32 = 11;
/// `CHAR_EOS`.
const CHAR_EOS: u16 = 0xFFFF;
/// `ENEMY_IN_SLOT_*` (battle/battle_system.h).
const ENEMY_IN_SLOT_RIGHT: i32 = 0;
const ENEMY_IN_SLOT_LEFT: i32 = 2;

/// `sNatureFlavorAffinities` (pokemon.c), by nature then flavor.
const S_NATURE_FLAVOR_AFFINITIES: [[i8; 5]; 25] = [
    [0, 0, 0, 0, 0],
    [1, 0, 0, 0, -1],
    [1, 0, -1, 0, 0],
    [1, -1, 0, 0, 0],
    [1, 0, 0, -1, 0],
    [-1, 0, 0, 0, 1],
    [0, 0, 0, 0, 0],
    [0, 0, -1, 0, 1],
    [0, -1, 0, 0, 1],
    [0, 0, 0, -1, 1],
    [-1, 0, 1, 0, 0],
    [0, 0, 1, 0, -1],
    [0, 0, 0, 0, 0],
    [0, -1, 1, 0, 0],
    [0, 0, 1, -1, 0],
    [-1, 1, 0, 0, 0],
    [0, 1, 0, 0, -1],
    [0, 1, -1, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 1, 0, -1, 0],
    [-1, 0, 0, 1, 0],
    [0, 0, 0, 1, -1],
    [0, 0, -1, 1, 0],
    [0, -1, 0, 1, 0],
    [0, 0, 0, 0, 0],
];

/// `Pokemon_GetFlavorAffinityOf` (pokemon.c).
pub fn pokemon_get_flavor_affinity_of(personality: u32, flavor: i32) -> i8 {
    let nature = (personality % 25) as usize;
    S_NATURE_FLAVOR_AFFINITIES[nature][flavor as usize]
}

/// `Pokemon_GetArceusTypeOf` (pokemon.c).
pub fn pokemon_get_arceus_type_of(item_hold_effect: u16) -> u8 {
    let t = match item_hold_effect as i32 {
        HOLD_EFFECT_ARCEUS_FIRE => TYPE_FIRE,
        HOLD_EFFECT_ARCEUS_WATER => TYPE_WATER,
        HOLD_EFFECT_ARCEUS_ELECTRIC => TYPE_ELECTRIC,
        HOLD_EFFECT_ARCEUS_GRASS => TYPE_GRASS,
        HOLD_EFFECT_ARCEUS_ICE => TYPE_ICE,
        HOLD_EFFECT_ARCEUS_FIGHTING => TYPE_FIGHTING,
        HOLD_EFFECT_ARCEUS_POISON => TYPE_POISON,
        HOLD_EFFECT_ARCEUS_GROUND => TYPE_GROUND,
        HOLD_EFFECT_ARCEUS_FLYING => TYPE_FLYING,
        HOLD_EFFECT_ARCEUS_PSYCHIC => TYPE_PSYCHIC,
        HOLD_EFFECT_ARCEUS_BUG => TYPE_BUG,
        HOLD_EFFECT_ARCEUS_ROCK => TYPE_ROCK,
        HOLD_EFFECT_ARCEUS_GHOST => TYPE_GHOST,
        HOLD_EFFECT_ARCEUS_DRAGON => TYPE_DRAGON,
        HOLD_EFFECT_ARCEUS_DARK => TYPE_DARK,
        HOLD_EFFECT_ARCEUS_STEEL => TYPE_STEEL,
        _ => TYPE_NORMAL,
    };
    t as u8
}

/// The type of Judgment for a hold effect (the switch `CalcMoveType`, `Move_CalcVariableType` and
/// `Battler_MonType` share; they list the plates in other orders, with the same result).
fn judgment_type(hold_effect: i32) -> i32 {
    match hold_effect {
        HOLD_EFFECT_ARCEUS_FIGHTING => TYPE_FIGHTING,
        HOLD_EFFECT_ARCEUS_FLYING => TYPE_FLYING,
        HOLD_EFFECT_ARCEUS_POISON => TYPE_POISON,
        HOLD_EFFECT_ARCEUS_GROUND => TYPE_GROUND,
        HOLD_EFFECT_ARCEUS_ROCK => TYPE_ROCK,
        HOLD_EFFECT_ARCEUS_BUG => TYPE_BUG,
        HOLD_EFFECT_ARCEUS_GHOST => TYPE_GHOST,
        HOLD_EFFECT_ARCEUS_STEEL => TYPE_STEEL,
        HOLD_EFFECT_ARCEUS_FIRE => TYPE_FIRE,
        HOLD_EFFECT_ARCEUS_WATER => TYPE_WATER,
        HOLD_EFFECT_ARCEUS_GRASS => TYPE_GRASS,
        HOLD_EFFECT_ARCEUS_ELECTRIC => TYPE_ELECTRIC,
        HOLD_EFFECT_ARCEUS_PSYCHIC => TYPE_PSYCHIC,
        HOLD_EFFECT_ARCEUS_ICE => TYPE_ICE,
        HOLD_EFFECT_ARCEUS_DRAGON => TYPE_DRAGON,
        HOLD_EFFECT_ARCEUS_DARK => TYPE_DARK,
        _ => TYPE_NORMAL,
    }
}

/// `Item_IsBerry` (item.c): `sBerryItemIDs` is the items whose field use is a berry, which in
/// Platinum are Cheri Berry to Rowap Berry in id order.
pub fn item_is_berry(item: u16) -> bool {
    (ITEM_CHERI_BERRY..=ITEM_ROWAP_BERRY).contains(&(item as i32))
}

/// `CharCode_CompareNumChars` (charcode_util.c).
pub fn char_code_compare_num_chars(str1: &[u16], str2: &[u16], mut num: u32) -> i32 {
    let mut k = 0;
    while str1[k] == str2[k] {
        if num == 0 {
            return 0;
        }
        if str1[k] == CHAR_EOS && str2[k] == CHAR_EOS {
            return 0;
        }
        num -= 1;
        k += 1;
    }
    1
}

/// `App_PixelCount` (unk_0208C098.c).
fn app_pixel_count(cur: u32, max: u32, max_pixels: u8) -> u8 {
    let mut pixels = udiv(cur.wrapping_mul(max_pixels as u32), max) as u8;
    if pixels == 0 && cur > 0 {
        pixels = 1;
    }
    pixels
}

/// `App_BarColor` (unk_0208C098.c).
fn app_bar_color(cur: u32, max: u32) -> u8 {
    let cur = cur << 8;
    let max = max << 8;
    if cur > max / 2 {
        return BARCOLOR_GREEN;
    }
    if cur > max / 5 {
        return BARCOLOR_YELLOW;
    }
    if cur > 0 {
        return BARCOLOR_RED;
    }
    BARCOLOR_EMPTY
}

/// `HealthBar_Color` (unk_0208C098.c).
fn health_bar_color(cur_hp: u16, max_hp: u16, bar_size: u32) -> u8 {
    if cur_hp == max_hp {
        return BARCOLOR_MAX;
    }
    app_bar_color(app_pixel_count(cur_hp as u32, max_hp as u32, bar_size as u8) as u32, bar_size)
}

/// `Battle::unsupported` for code without a `Battle` at hand.
#[cold]
#[track_caller]
fn unsupported_here(why: &str) -> ! {
    std::panic::panic_any(crate::battle::UnsupportedPanic(why.into()))
}

/// C's unsigned division; a division by zero (which the ARM runtime does not trap) is not ported.
#[track_caller]
fn udiv(a: u32, b: u32) -> u32 {
    if b == 0 {
        unsupported_here("unsigned division by zero");
    }
    a / b
}

/// C's signed division (truncating); a division by zero is not ported.
#[track_caller]
fn sdiv(a: i32, b: i32) -> i32 {
    if b == 0 {
        unsupported_here("signed division by zero");
    }
    a.wrapping_div(b)
}

/// `sSideEffectSubscripts` (data/move_side_effect_subscripts.h).
const S_SIDE_EFFECT_SUBSCRIPTS: [i32; 145] = side_effect_subscripts();

const fn side_effect_subscripts() -> [i32; 145] {
    let mut t = [0i32; 145];
    t[MOVE_SUBSCRIPT_PTR_NONE as usize] = 0;
    t[MOVE_SUBSCRIPT_PTR_SLEEP as usize] = subscript_fall_asleep;
    t[MOVE_SUBSCRIPT_PTR_POISON as usize] = subscript_poison;
    t[MOVE_SUBSCRIPT_PTR_BURN as usize] = subscript_burn;
    t[MOVE_SUBSCRIPT_PTR_FREEZE as usize] = subscript_freeze;
    t[MOVE_SUBSCRIPT_PTR_PARALYZE as usize] = subscript_paralyze;
    t[MOVE_SUBSCRIPT_PTR_BADLY_POISON as usize] = subscript_badly_poison;
    t[MOVE_SUBSCRIPT_PTR_CONFUSE as usize] = subscript_confuse;
    t[MOVE_SUBSCRIPT_PTR_FLINCH as usize] = subscript_flinch_mon;
    t[MOVE_SUBSCRIPT_PTR_REST as usize] = subscript_rest;
    t[MOVE_SUBSCRIPT_PTR_UPROAR as usize] = subscript_uproar;
    t[MOVE_SUBSCRIPT_PTR_PAY_DAY as usize] = subscript_pay_day;
    t[MOVE_SUBSCRIPT_PTR_VANISH_CHARGE_TURN as usize] = subscript_vanish_on_charge_turn;
    t[MOVE_SUBSCRIPT_PTR_BIND_TARGET as usize] = subscript_bind_start;
    t[MOVE_SUBSCRIPT_PTR_QUARTER_RECOIL as usize] = subscript_recoil_1_4;
    t[MOVE_SUBSCRIPT_PTR_ATTACK_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_DEFENSE_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SPEED_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_ATTACK_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_DEFENSE_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ACCURACY_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_EVASION_UP_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_DEFENSE_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SPEED_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_ATTACK_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_DEFENSE_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ACCURACY_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_EVASION_DOWN_1_STAGE as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_RECHARGE_TURN as usize] = subscript_recharge_turn;
    t[MOVE_SUBSCRIPT_PTR_SET_RAGE_FLAG as usize] = subscript_set_rage_flag;
    t[MOVE_SUBSCRIPT_PTR_STEAL_ITEM as usize] = subscript_steal_item;
    t[MOVE_SUBSCRIPT_PTR_MEAN_LOOK as usize] = subscript_mean_look;
    t[MOVE_SUBSCRIPT_PTR_NIGHTMARE_START as usize] = subscript_nightmare_start;
    t[MOVE_SUBSCRIPT_PTR_BOOST_ALL_STATS as usize] = subscript_boost_all_stats;
    t[MOVE_SUBSCRIPT_PTR_RAPID_SPIN as usize] = subscript_rapid_spin;
    t[MOVE_SUBSCRIPT_PTR_HEAL_TARGET_PARALYSIS as usize] = subscript_heal_target_paralysis;
    t[MOVE_SUBSCRIPT_PTR_USER_ATK_AND_DEF_DOWN_1_STAGE as usize] = subscript_user_atk_and_def_down_1_stage;
    t[MOVE_SUBSCRIPT_PTR_RECOIL_1_3 as usize] = subscript_recoil_1_3;
    t[MOVE_SUBSCRIPT_PTR_ATTACK_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_DEFENSE_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SPEED_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_ATTACK_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_DEFENSE_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ACCURACY_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_EVASION_UP_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ATTACK_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_DEFENSE_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SPEED_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_ATTACK_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_SP_DEFENSE_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_ACCURACY_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_EVASION_DOWN_2_STAGES as usize] = subscript_update_stat_stage;
    t[MOVE_SUBSCRIPT_PTR_THRASH as usize] = subscript_thrash;
    t[MOVE_SUBSCRIPT_PTR_KNOCK_OFF as usize] = subscript_knock_off;
    t[MOVE_SUBSCRIPT_PTR_USER_DEF_AND_SPDEF_UP_1_STAGE as usize] = subscript_user_def_and_spdef_up_1_stage;
    t[MOVE_SUBSCRIPT_PTR_USER_ATK_AND_DEF_UP_1_STAGE as usize] = subscript_user_atk_and_def_up_1_stage;
    t[MOVE_SUBSCRIPT_PTR_TARGET_ATK_AND_DEF_DOWN_1_STAGE as usize] = subscript_target_atk_and_def_down_1_stage;
    t[MOVE_SUBSCRIPT_PTR_USER_SPATK_AND_SPDEF_UP_1_STAGE as usize] = subscript_user_spatk_and_spdef_up_1_stage;
    t[MOVE_SUBSCRIPT_PTR_USER_ATK_AND_SPEED_UP_1_STAGE as usize] = subscript_user_atk_and_speed_up_1_stage;
    t[MOVE_SUBSCRIPT_PTR_DRAIN_HALF_DAMAGE_DEALT as usize] = subscript_drain_half_damage_dealt;
    t[MOVE_SUBSCRIPT_PTR_DREAM_EATER as usize] = subscript_dream_eater;
    t[MOVE_SUBSCRIPT_PTR_RESET_ALL_STAT_STAGES as usize] = subscript_reset_all_stat_stages;
    t[MOVE_SUBSCRIPT_PTR_BIDE_START as usize] = subscript_bide_start;
    t[MOVE_SUBSCRIPT_PTR_STRUGGLE as usize] = subscript_struggle;
    t[MOVE_SUBSCRIPT_PTR_CONVERSION as usize] = subscript_conversion;
    t[MOVE_SUBSCRIPT_PTR_RECOVER_HALF_MAX_HP as usize] = subscript_recover_half_max_hp;
    t[MOVE_SUBSCRIPT_PTR_LIGHT_SCREEN as usize] = subscript_light_screen;
    t[MOVE_SUBSCRIPT_PTR_REFLECT as usize] = subscript_reflect;
    t[MOVE_SUBSCRIPT_PTR_MIST as usize] = subscript_mist;
    t[MOVE_SUBSCRIPT_PTR_FOCUS_ENERGY as usize] = subscript_focus_energy;
    t[MOVE_SUBSCRIPT_PTR_MIMIC as usize] = subscript_mimic;
    t[MOVE_SUBSCRIPT_PTR_LEECH_SEED_START as usize] = subscript_leech_seed_start;
    t[MOVE_SUBSCRIPT_PTR_DISABLE_START as usize] = subscript_disable_start;
    t[MOVE_SUBSCRIPT_PTR_ENCORE_START as usize] = subscript_encore_start;
    t[MOVE_SUBSCRIPT_PTR_PAIN_SPLIT as usize] = subscript_pain_split;
    t[MOVE_SUBSCRIPT_PTR_CONVERSION_2 as usize] = subscript_conversion_2;
    t[MOVE_SUBSCRIPT_PTR_LOCK_ON as usize] = subscript_lock_on;
    t[MOVE_SUBSCRIPT_PTR_SKETCH as usize] = subscript_sketch;
    t[MOVE_SUBSCRIPT_PTR_FEINT as usize] = subscript_feint;
    t[MOVE_SUBSCRIPT_PTR_DESTINY_BOND as usize] = subscript_destiny_bond;
    t[MOVE_SUBSCRIPT_PTR_REDUCE_TARGET_PP as usize] = subscript_reduce_target_pp;
    t[MOVE_SUBSCRIPT_PTR_PROTECT as usize] = subscript_protect;
    t[MOVE_SUBSCRIPT_PTR_HEAL_BELL as usize] = subscript_heal_bell;
    t[MOVE_SUBSCRIPT_PTR_TRY_SUBSTITUTE as usize] = subscript_try_substitute;
    t[MOVE_SUBSCRIPT_PTR_FORCE_TARGET_TO_SWITCH_OR_FLEE as usize] = subscript_force_target_to_switch_or_flee;
    t[MOVE_SUBSCRIPT_PTR_TRANSFORM_INTO_TARGET as usize] = subscript_transform_into_target;
    t[MOVE_SUBSCRIPT_PTR_MINIMIZE as usize] = subscript_minimize;
    t[MOVE_SUBSCRIPT_PTR_CURSE_NORMAL as usize] = subscript_curse_normal;
    t[MOVE_SUBSCRIPT_PTR_CURSE_GHOST as usize] = subscript_curse_ghost;
    t[MOVE_SUBSCRIPT_PTR_PRINT_MESSAGE_AND_PLAY_ANIMATION as usize] = subscript_print_message_and_play_animation;
    t[MOVE_SUBSCRIPT_PTR_FORESIGHT as usize] = subscript_foresight;
    t[MOVE_SUBSCRIPT_PTR_PERISH_SONG_START as usize] = subscript_perish_song_start;
    t[MOVE_SUBSCRIPT_PTR_WEATHER_START as usize] = subscript_weather_start;
    t[MOVE_SUBSCRIPT_PTR_SWAGGER as usize] = subscript_swagger;
    t[MOVE_SUBSCRIPT_PTR_INFATUATE as usize] = subscript_infatuate;
    t[MOVE_SUBSCRIPT_PTR_SAFEGUARD_START as usize] = subscript_safeguard_start;
    t[MOVE_SUBSCRIPT_PTR_PRESENT_HEAL as usize] = subscript_present_heal;
    t[MOVE_SUBSCRIPT_PTR_MAGNITUDE as usize] = subscript_magnitude;
    t[MOVE_SUBSCRIPT_PTR_BATON_PASS as usize] = subscript_baton_pass;
    t[MOVE_SUBSCRIPT_PTR_BELLY_DRUM as usize] = subscript_belly_drum;
    t[MOVE_SUBSCRIPT_PTR_TELEPORT as usize] = subscript_teleport;
    t[MOVE_SUBSCRIPT_PTR_FUTURE_SIGHT_START as usize] = subscript_future_sight_start;
    t[MOVE_SUBSCRIPT_PTR_STOCKPILE as usize] = subscript_stockpile;
    t[MOVE_SUBSCRIPT_PTR_SWALLOW as usize] = subscript_swallow;
    t[MOVE_SUBSCRIPT_PTR_TORMENT_START as usize] = subscript_torment_start;
    t[MOVE_SUBSCRIPT_PTR_FLATTER as usize] = subscript_flatter;
    t[MOVE_SUBSCRIPT_PTR_MEMENTO as usize] = subscript_memento;
    t[MOVE_SUBSCRIPT_PTR_CHARGE as usize] = subscript_charge;
    t[MOVE_SUBSCRIPT_PTR_TAUNT_START as usize] = subscript_taunt_start;
    t[MOVE_SUBSCRIPT_PTR_EXCHANGE_ITEMS as usize] = subscript_exchange_items;
    t[MOVE_SUBSCRIPT_PTR_COPY_ABILITY as usize] = subscript_copy_ability;
    t[MOVE_SUBSCRIPT_PTR_BREAK_SCREENS as usize] = subscript_break_screens;
    t[MOVE_SUBSCRIPT_PTR_YAWN as usize] = subscript_yawn;
    t[MOVE_SUBSCRIPT_PTR_EXCHANGE_ABILITIES as usize] = subscript_exchange_abilities;
    t[MOVE_SUBSCRIPT_PTR_RECOVER_PSN_PRZ_BRN as usize] = subscript_recover_psn_prz_brn;
    t[MOVE_SUBSCRIPT_PTR_ROOST as usize] = subscript_roost;
    t[MOVE_SUBSCRIPT_PTR_HEAL_TARGET_SLEEP as usize] = subscript_heal_target_sleep;
    t[MOVE_SUBSCRIPT_PTR_GRAVITY_START as usize] = subscript_gravity_start;
    t[MOVE_SUBSCRIPT_PTR_MIRACLE_EYE as usize] = subscript_miracle_eye;
    t[MOVE_SUBSCRIPT_PTR_HEALING_WISH as usize] = subscript_healing_wish;
    t[MOVE_SUBSCRIPT_PTR_TAILWIND_START as usize] = subscript_tailwind_start;
    t[MOVE_SUBSCRIPT_PTR_USER_DEF_AND_SPDEF_DOWN_1_STAGE as usize] = subscript_user_def_and_spdef_down_1_stage;
    t[MOVE_SUBSCRIPT_PTR_USER_SWAP_ATK_AND_DEF as usize] = subscript_user_swap_atk_and_def;
    t[MOVE_SUBSCRIPT_PTR_SUPPRESS_TARGET_ABILITY as usize] = subscript_suppress_target_ability;
    t[MOVE_SUBSCRIPT_PTR_LUCKY_CHANT_START as usize] = subscript_lucky_chant_start;
    t[MOVE_SUBSCRIPT_PTR_EXCHANGE_ATK_AND_SPATK_STAGES as usize] = subscript_exchange_atk_and_spatk_stages;
    t[MOVE_SUBSCRIPT_PTR_EXCHANGE_DEF_AND_SPDEF_STAGES as usize] = subscript_exchange_def_and_spdef_stages;
    t[MOVE_SUBSCRIPT_PTR_GIVE_TARGET_INSOMNIA as usize] = subscript_give_target_insomnia;
    t[MOVE_SUBSCRIPT_PTR_EXCHANGE_ALL_STAT_STAGES as usize] = subscript_exchange_all_stat_stages;
    t[MOVE_SUBSCRIPT_PTR_RECOIL_1_3_CHANCE_TO_BURN as usize] = subscript_recoil_1_3_chance_to_burn;
    t[MOVE_SUBSCRIPT_PTR_DEFOG as usize] = subscript_defog;
    t[MOVE_SUBSCRIPT_PTR_HEAL_BLOCK_START as usize] = subscript_heal_block_start;
    t[MOVE_SUBSCRIPT_PTR_ATTACK_THEN_SWITCH_OUT as usize] = subscript_attack_then_switch_out;
    t[MOVE_SUBSCRIPT_PTR_EMBARGO_START as usize] = subscript_embargo_start;
    t[MOVE_SUBSCRIPT_PTR_PLUCK as usize] = subscript_pluck;
    t[MOVE_SUBSCRIPT_PTR_FLING as usize] = subscript_fling;
    t[MOVE_SUBSCRIPT_PTR_RECOIL_1_3_CHANCE_TO_PARALYZE as usize] = subscript_recoil_1_3_chance_to_paralyze;
    t[MOVE_SUBSCRIPT_PTR_RECOIL_1_2 as usize] = subscript_recoil_1_2;
    t[MOVE_SUBSCRIPT_PTR_BURN_OR_FLINCH as usize] = subscript_burn_or_flinch;
    t[MOVE_SUBSCRIPT_PTR_FREEZE_OR_FLINCH as usize] = subscript_freeze_or_flinch;
    t[MOVE_SUBSCRIPT_PTR_PARALYZE_OR_FLINCH as usize] = subscript_paralyze_or_flinch;
    t[MOVE_SUBSCRIPT_PTR_CHATTER as usize] = subscript_chatter;
    t[MOVE_SUBSCRIPT_PTR_LUNAR_DANCE as usize] = subscript_lunar_dance;
    t[MOVE_SUBSCRIPT_PTR_GIVE_TARGET_OWN_STATUS as usize] = subscript_give_target_own_status;
    t
}

/// `sTypeBoostingItems` (battle_lib.c:6514): (hold effect, type).
const S_TYPE_BOOSTING_ITEMS: [(u8, u8); 33] = [
    (HOLD_EFFECT_STRENGTHEN_BUG as u8, TYPE_BUG as u8),
    (HOLD_EFFECT_STRENGTHEN_STEEL as u8, TYPE_STEEL as u8),
    (HOLD_EFFECT_STRENGTHEN_GROUND as u8, TYPE_GROUND as u8),
    (HOLD_EFFECT_STRENGTHEN_ROCK as u8, TYPE_ROCK as u8),
    (HOLD_EFFECT_STRENGTHEN_GRASS as u8, TYPE_GRASS as u8),
    (HOLD_EFFECT_STRENGTHEN_DARK as u8, TYPE_DARK as u8),
    (HOLD_EFFECT_STRENGTHEN_FIGHT as u8, TYPE_FIGHTING as u8),
    (HOLD_EFFECT_STRENGTHEN_ELECTRIC as u8, TYPE_ELECTRIC as u8),
    (HOLD_EFFECT_STRENGTHEN_WATER as u8, TYPE_WATER as u8),
    (HOLD_EFFECT_STRENGTHEN_FLYING as u8, TYPE_FLYING as u8),
    (HOLD_EFFECT_STRENGTHEN_POISON as u8, TYPE_POISON as u8),
    (HOLD_EFFECT_STRENGTHEN_ICE as u8, TYPE_ICE as u8),
    (HOLD_EFFECT_STRENGTHEN_GHOST as u8, TYPE_GHOST as u8),
    (HOLD_EFFECT_STRENGTHEN_PSYCHIC as u8, TYPE_PSYCHIC as u8),
    (HOLD_EFFECT_STRENGTHEN_FIRE as u8, TYPE_FIRE as u8),
    (HOLD_EFFECT_STRENGTHEN_DRAGON as u8, TYPE_DRAGON as u8),
    (HOLD_EFFECT_STRENGTHEN_NORMAL as u8, TYPE_NORMAL as u8),
    (HOLD_EFFECT_ARCEUS_FIRE as u8, TYPE_FIRE as u8),
    (HOLD_EFFECT_ARCEUS_WATER as u8, TYPE_WATER as u8),
    (HOLD_EFFECT_ARCEUS_ELECTRIC as u8, TYPE_ELECTRIC as u8),
    (HOLD_EFFECT_ARCEUS_GRASS as u8, TYPE_GRASS as u8),
    (HOLD_EFFECT_ARCEUS_ICE as u8, TYPE_ICE as u8),
    (HOLD_EFFECT_ARCEUS_FIGHTING as u8, TYPE_FIGHTING as u8),
    (HOLD_EFFECT_ARCEUS_POISON as u8, TYPE_POISON as u8),
    (HOLD_EFFECT_ARCEUS_GROUND as u8, TYPE_GROUND as u8),
    (HOLD_EFFECT_ARCEUS_FLYING as u8, TYPE_FLYING as u8),
    (HOLD_EFFECT_ARCEUS_PSYCHIC as u8, TYPE_PSYCHIC as u8),
    (HOLD_EFFECT_ARCEUS_BUG as u8, TYPE_BUG as u8),
    (HOLD_EFFECT_ARCEUS_ROCK as u8, TYPE_ROCK as u8),
    (HOLD_EFFECT_ARCEUS_GHOST as u8, TYPE_GHOST as u8),
    (HOLD_EFFECT_ARCEUS_DRAGON as u8, TYPE_DRAGON as u8),
    (HOLD_EFFECT_ARCEUS_DARK as u8, TYPE_DARK as u8),
    (HOLD_EFFECT_ARCEUS_STEEL as u8, TYPE_STEEL as u8),
];

/// `sStatStageBoosts` (battle_lib.c:6550): (numerator, denominator) by stage.
const S_STAT_STAGE_BOOSTS: [(u8, u8); 13] = [
    (10, 40),
    (10, 35),
    (10, 30),
    (10, 25),
    (10, 20),
    (10, 15),
    (10, 10),
    (15, 10),
    (20, 10),
    (25, 10),
    (30, 10),
    (35, 10),
    (40, 10),
];

/// `sPunchingMoves` (battle_lib.c:6566).
const S_PUNCHING_MOVES: [u16; 15] = [
    MOVE_ICE_PUNCH as u16,
    MOVE_FIRE_PUNCH as u16,
    MOVE_THUNDER_PUNCH as u16,
    MOVE_MACH_PUNCH as u16,
    MOVE_FOCUS_PUNCH as u16,
    MOVE_DIZZY_PUNCH as u16,
    MOVE_DYNAMIC_PUNCH as u16,
    MOVE_HAMMER_ARM as u16,
    MOVE_MEGA_PUNCH as u16,
    MOVE_COMET_PUNCH as u16,
    MOVE_METEOR_MASH as u16,
    MOVE_SHADOW_PUNCH as u16,
    MOVE_DRAIN_PUNCH as u16,
    MOVE_BULLET_PUNCH as u16,
    MOVE_SKY_UPPERCUT as u16,
];

/// `DamageCalcParams` (battle_lib.c:6584).
#[derive(Copy, Clone, Default)]
struct DamageCalcParams {
    species: u16,
    cur_hp: i16,
    max_hp: u16,
    held_item_effect: i32,
    held_item_power: i32,
    status_mask: u32,
    ability: u8,
    gender: u8,
    type1: u8,
    type2: u8,
}

/// `sCriticalStageRates` (battle_lib.c:7097).
const S_CRITICAL_STAGE_RATES: [u8; 5] = [16, 8, 4, 3, 2];

const FORBIDDEN_BY_MIMIC_DELIM: u16 = 0xFFFE;
const FORBIDDEN_BY_METRONOME_DELIM: u16 = 0xFFFF;

/// `sCannotMetronomeMoves` (battle_lib.c:7152).
const S_CANNOT_METRONOME_MOVES: [u16; 27] = [
    MOVE_METRONOME as u16,
    MOVE_STRUGGLE as u16,
    MOVE_SKETCH as u16,
    MOVE_MIMIC as u16,
    MOVE_CHATTER as u16,
    FORBIDDEN_BY_MIMIC_DELIM,
    MOVE_SLEEP_TALK as u16,
    MOVE_ASSIST as u16,
    MOVE_MIRROR_MOVE as u16,
    MOVE_COUNTER as u16,
    MOVE_MIRROR_COAT as u16,
    MOVE_PROTECT as u16,
    MOVE_DETECT as u16,
    MOVE_ENDURE as u16,
    MOVE_DESTINY_BOND as u16,
    MOVE_THIEF as u16,
    MOVE_FOLLOW_ME as u16,
    MOVE_SNATCH as u16,
    MOVE_HELPING_HAND as u16,
    MOVE_COVET as u16,
    MOVE_TRICK as u16,
    MOVE_FOCUS_PUNCH as u16,
    MOVE_FEINT as u16,
    MOVE_COPYCAT as u16,
    MOVE_ME_FIRST as u16,
    MOVE_SWITCHEROO as u16,
    FORBIDDEN_BY_METRONOME_DELIM,
];

/// `sCannotEncoreMoves` (battle_lib.c:7212).
const S_CANNOT_ENCORE_MOVES: [u16; 6] = [
    MOVE_TRANSFORM as u16,
    MOVE_MIMIC as u16,
    MOVE_SKETCH as u16,
    MOVE_MIRROR_MOVE as u16,
    MOVE_ENCORE as u16,
    MOVE_STRUGGLE as u16,
];

/// `sCannotMeFirstMoves` (battle_lib.c:7233).
const S_CANNOT_ME_FIRST_MOVES: [u16; 6] = [
    MOVE_COUNTER as u16,
    MOVE_MIRROR_COAT as u16,
    MOVE_THIEF as u16,
    MOVE_COVET as u16,
    MOVE_FOCUS_PUNCH as u16,
    MOVE_CHATTER as u16,
];

/// `sEffectsAlwaysShown` (battle_lib.c:7304).
const S_EFFECTS_ALWAYS_SHOWN: [i32; 10] = [
    BATTLE_ANIMATION_SUB_OUT,
    BATTLE_ANIMATION_SUB_IN,
    BATTLE_ANIMATION_ITEM_ESCAPE,
    BATTLE_ANIMATION_WEATHER_FOG,
    BATTLE_ANIMATION_WEATHER_RAIN,
    BATTLE_ANIMATION_WEATHER_HAIL,
    BATTLE_ANIMATION_WEATHER_SAND,
    BATTLE_ANIMATION_WEATHER_SUN,
    BATTLE_ANIMATION_SUBSTITUTE_IN,
    BATTLE_ANIMATION_SUBSTITUTE_OUT,
];

/// `sMovesCannotTriggerAnticipation` (battle_lib.c:7783).
const S_MOVES_CANNOT_TRIGGER_ANTICIPATION: [u16; 6] = [
    BATTLE_EFFECT_40_DAMAGE_FLAT as u16,
    BATTLE_EFFECT_LEVEL_DAMAGE_FLAT as u16,
    BATTLE_EFFECT_RANDOM_DAMAGE_1_TO_150_LEVEL as u16,
    BATTLE_EFFECT_COUNTER as u16,
    BATTLE_EFFECT_MIRROR_COAT as u16,
    BATTLE_EFFECT_METAL_BURST as u16,
];

impl<'e> Battle<'e> {
    // --- Helpers for the port (the macros of battle/common.h) -------------------------------------

    /// `CURRENT_MOVE_DATA`.
    #[inline]
    fn l2_current_move_data(&self) -> MoveTable {
        self.ctx.ai_context.move_table[self.ctx.move_cur as usize]
    }

    /// `MOVE_DATA(move)`.
    #[inline]
    fn l2_move_data(&self, move_: i32) -> MoveTable {
        self.ctx.ai_context.move_table[move_ as usize]
    }

    /// `battleCtx->battleMons[battler]`.
    #[inline]
    fn bmon(&self, battler: i32) -> &BattleMon {
        &self.ctx.battle_mons[battler as usize]
    }

    #[inline]
    fn bmon_mut(&mut self, battler: i32) -> &mut BattleMon {
        &mut self.ctx.battle_mons[battler as usize]
    }

    /// `X_SELF_TURN_FLAGS.physicalDamageTaken || X_SELF_TURN_FLAGS.specialDamageTaken`.
    #[inline]
    fn took_damage(&self, battler: i32) -> bool {
        let f = &self.ctx.self_turn_flags[battler as usize];
        f.physical_damage_taken != 0 || f.special_damage_taken != 0
    }

    /// `NO_CLOUD_NINE`.
    fn l2_no_cloud_nine(&mut self) -> bool {
        self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) == 0
            && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) == 0
    }

    /// `MON_HAS_TYPE(mon, type)`.
    fn l2_mon_has_type(&self, battler: i32, type_: i32) -> bool {
        self.battle_mon_get(battler, BATTLEMON_TYPE_1) == type_ || self.battle_mon_get(battler, BATTLEMON_TYPE_2) == type_
    }

    /// `MON_IS_NOT_TYPE(mon, type)`.
    fn l2_mon_is_not_type(&self, battler: i32, type_: i32) -> bool {
        self.battle_mon_get(battler, BATTLEMON_TYPE_1) != type_ && self.battle_mon_get(battler, BATTLEMON_TYPE_2) != type_
    }

    /// `LOAD_SUBSEQ(subscript); commandNext = command; command = BATTLE_CONTROL_EXEC_SCRIPT;`
    fn run_subseq_next(&mut self, subscript: i32) {
        self.load_subseq(subscript);
        self.ctx.command_next = self.ctx.command;
        self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;
    }

    // --- battle_lib.c -------------------------------------------------------------------------------

    /// `BattleSystem_RandomOpponent` (battle_lib.c:4177).
    pub fn battle_system_random_opponent(&mut self, attacker: i32) -> i32 {
        let mut opponents = [0i32; 2];
        let battle_type = self.battle_system_get_battle_type();

        let mut chosen;
        if battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            opponents[0] = self.battle_system_get_enemy_in_slot(attacker, ENEMY_IN_SLOT_RIGHT);
            opponents[1] = self.battle_system_get_enemy_in_slot(attacker, ENEMY_IN_SLOT_LEFT);

            let rnd = (self.rand_next("BattleSystem_RandomOpponent") & 1) as usize;
            chosen = opponents[rnd];

            if self.ctx.battle_mons[chosen as usize].cur_hp == 0 {
                chosen = opponents[rnd ^ 1];
            }
        } else {
            chosen = attacker ^ 1;
        }

        chosen
    }

    /// `BattleSystem_TriggerAbilityOnHit` (battle_lib.c:4200).
    pub fn battle_system_trigger_ability_on_hit(&mut self, subscript: &mut i32) -> bool {
        const F: &str = "BattleSystem_TriggerAbilityOnHit";
        let mut result = false;

        // These two sentinels must be separate to match
        if self.ctx.defender == BATTLER_NONE {
            return result;
        }

        if self.battler_substitute_was_hit(self.ctx.defender) {
            return result;
        }

        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let no_effects = self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS != 0;
        let first_of_multi_turn = self.ctx.battle_status_mask & u::SYSCTL_FIRST_OF_MULTI_TURN != 0;
        let uturn = self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE != 0;
        let contact = self.l2_current_move_data().flags as u32 & u::MOVE_FLAG_MAKES_CONTACT != 0;

        match self.battler_ability(defender) as i32 {
            ABILITY_STATIC => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).status == u::MON_CONDITION_NONE
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                    && self.rand_next(F) % 10 < 3
                {
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = attacker;
                    self.ctx.msg_battler_temp = defender;

                    *subscript = subscript_paralyze;
                    result = true;
                }
            }

            ABILITY_COLOR_CHANGE => {
                let move_type: u8 = if self.battler_ability(attacker) as i32 == ABILITY_NORMALIZE {
                    TYPE_NORMAL as u8
                } else if self.ctx.move_type != 0 {
                    self.ctx.move_type as u8
                } else {
                    self.l2_current_move_data().type_
                };

                if self.bmon(defender).cur_hp != 0
                    && !no_effects
                    && self.ctx.move_cur != MOVE_STRUGGLE as u32
                    && self.took_damage(defender)
                    && !uturn
                    && self.l2_current_move_data().power != 0
                    && self.battle_mon_get(defender, BATTLEMON_TYPE_1) != move_type as i32
                    && self.battle_mon_get(defender, BATTLEMON_TYPE_2) != move_type as i32
                {
                    *subscript = subscript_color_change;
                    self.ctx.msg_temp = move_type as i32;
                    result = true;
                }
            }

            ABILITY_ROUGH_SKIN => {
                if self.bmon(attacker).cur_hp != 0
                    && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                {
                    let max_hp = self.bmon(attacker).max_hp;
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, 8);
                    self.ctx.msg_battler_temp = attacker;

                    *subscript = subscript_rough_skin;
                    result = true;
                }
            }

            ABILITY_EFFECT_SPORE => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).status == u::MON_CONDITION_NONE
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                    && self.rand_next(F) % 10 < 3
                {
                    *subscript = match self.rand_next(F) % 3 {
                        1 => subscript_paralyze,
                        2 => subscript_fall_asleep,
                        _ => subscript_poison,
                    };

                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = attacker;
                    self.ctx.msg_battler_temp = defender;

                    result = true;
                }
            }

            ABILITY_POISON_POINT => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).status == u::MON_CONDITION_NONE
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                    && self.rand_next(F) % 10 < 3
                {
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = attacker;
                    self.ctx.msg_battler_temp = defender;

                    *subscript = subscript_poison;
                    result = true;
                }
            }

            ABILITY_FLAME_BODY => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).status == u::MON_CONDITION_NONE
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                    && self.rand_next(F) % 10 < 3
                {
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = attacker;
                    self.ctx.msg_battler_temp = defender;

                    *subscript = subscript_burn;
                    result = true;
                }
            }

            ABILITY_CUTE_CHARM => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).status_volatile & u::VOLATILE_CONDITION_ATTRACT == 0
                    && !no_effects
                    && !first_of_multi_turn
                    && !uturn
                    && self.took_damage(defender)
                    && contact
                    && self.bmon(defender).cur_hp != 0
                    && self.rand_next(F) % 10 < 3
                {
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;
                    self.ctx.side_effect_mon = attacker;
                    self.ctx.msg_battler_temp = defender;

                    *subscript = subscript_infatuate;
                    result = true;
                }
            }

            ABILITY_AFTERMATH => {
                if defender == self.ctx.fainted_mon
                    && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
                    && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_DAMP) == 0
                    && !uturn
                    && self.bmon(attacker).cur_hp != 0
                    && !no_effects
                    && contact
                {
                    let max_hp = self.bmon(attacker).max_hp;
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, 4);
                    self.ctx.msg_battler_temp = attacker;

                    *subscript = subscript_aftermath;
                    result = true;
                }
            }

            _ => {}
        }

        result
    }

    /// `BattleSystem_RecoverStatusByAbility` (battle_lib.c:4378).
    pub fn battle_system_recover_status_by_ability(&mut self, battler: i32, skip_load: i32) -> bool {
        let mut result = false;
        let status = self.bmon(battler).status;
        let status_volatile = self.bmon(battler).status_volatile;

        match self.battler_ability(battler) as i32 {
            ABILITY_IMMUNITY => {
                if status & u::MON_CONDITION_ANY_POISON != 0 {
                    self.ctx.msg_temp = MSGCOND_POISON;
                    result = true;
                }
            }
            ABILITY_OWN_TEMPO => {
                if status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0 {
                    self.ctx.msg_temp = MSGCOND_CONFUSION;
                    result = true;
                }
            }
            ABILITY_LIMBER => {
                if status & u::MON_CONDITION_PARALYSIS != 0 {
                    self.ctx.msg_temp = MSGCOND_PARALYSIS;
                    result = true;
                }
            }
            ABILITY_INSOMNIA | ABILITY_VITAL_SPIRIT => {
                if status & u::MON_CONDITION_SLEEP != 0 {
                    self.ctx.msg_temp = MSGCOND_SLEEP;
                    result = true;
                }
            }
            ABILITY_WATER_VEIL => {
                if status & u::MON_CONDITION_BURN != 0 {
                    self.ctx.msg_temp = MSGCOND_BURN;
                    result = true;
                }
            }
            ABILITY_MAGMA_ARMOR => {
                if status & u::MON_CONDITION_FREEZE != 0 {
                    self.ctx.msg_temp = MSGCOND_FREEZE;
                    result = true;
                }
            }
            ABILITY_OBLIVIOUS => {
                if status_volatile & u::VOLATILE_CONDITION_ATTRACT != 0 {
                    self.ctx.msg_temp = MSGCOND_INFATUATION;
                    result = true;
                }
            }
            ABILITY_UNBURDEN => {
                if self.bmon(battler).held_item != 0 {
                    self.bmon_mut(battler).move_effects_data.set_can_unburden(1);
                }
            }
            _ => {}
        }

        if result {
            self.ctx.msg_battler_temp = battler;
            self.ctx.msg_ability_temp = self.battler_ability(battler) as i32;

            if skip_load == 0 {
                self.run_subseq_next(subscript_ability_forbids_status);
            }
        }

        result
    }

    /// `Ability_ForbidsStatus` (battle_lib.c:4454).
    pub fn ability_forbids_status(&mut self, ability: i32, status: i32) -> bool {
        let status = status as u32;
        match ability {
            ABILITY_IMMUNITY => status & u::MON_CONDITION_ANY_POISON != 0,
            ABILITY_LIMBER => status & u::MON_CONDITION_PARALYSIS != 0,
            ABILITY_INSOMNIA | ABILITY_VITAL_SPIRIT => status & u::MON_CONDITION_SLEEP != 0,
            ABILITY_WATER_VEIL => status & u::MON_CONDITION_BURN != 0,
            ABILITY_MAGMA_ARMOR => status & u::MON_CONDITION_FREEZE != 0,
            _ => false,
        }
    }

    /// `BattleSystem_SynchronizeStatus` (battle_lib.c:4494).
    pub fn battle_system_synchronize_status(&mut self, controller_command: i32) -> bool {
        let mut result = false;
        let mut next_seq = 0;

        if self.ctx.defender != BATTLER_NONE
            && self.battler_ability(self.ctx.defender) as i32 == ABILITY_SYNCHRONIZE
            && self.ctx.defender == self.ctx.side_effect_mon
            && self.ctx.battle_status_mask & u::SYSCTL_TRY_SYNCHRONIZE_STATUS != 0
        {
            self.ctx.msg_battler_temp = self.ctx.defender;
            self.ctx.side_effect_mon = self.ctx.attacker;
            result = true;
        } else if self.battler_ability(self.ctx.attacker) as i32 == ABILITY_SYNCHRONIZE
            && self.ctx.attacker == self.ctx.side_effect_mon
            && self.ctx.battle_status_mask & u::SYSCTL_TRY_SYNCHRONIZE_STATUS != 0
        {
            // This will try to synchronize a status applied from an ability or item held by the
            // defender, e.g. Static.
            self.ctx.msg_battler_temp = self.ctx.attacker;
            self.ctx.side_effect_mon = self.ctx.defender;
            result = true;
        }

        if result {
            let status = self.bmon(self.ctx.msg_battler_temp).status;
            if status & u::MON_CONDITION_ANY_POISON != 0 {
                next_seq = subscript_poison;
            } else if status & u::MON_CONDITION_BURN != 0 {
                next_seq = subscript_burn;
            } else if status & u::MON_CONDITION_PARALYSIS != 0 {
                next_seq = subscript_paralyze;
            }

            if next_seq != 0 {
                self.ctx.side_effect_type = SIDE_EFFECT_TYPE_ABILITY;

                self.load_subseq(next_seq);
                self.ctx.command_next = controller_command;
                self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

                return result;
            }
        }

        // Check for Freeze application to Shaymin-Sky (which would revert to Shaymin-Land).
        result = self.battle_system_trigger_form_change(&mut next_seq);
        if result {
            self.load_subseq(next_seq);
            self.ctx.command_next = controller_command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            return result;
        }

        if self.ctx.defender != BATTLER_NONE
            && self.battler_held_item_effect(self.ctx.defender) == HOLD_EFFECT_RECIPROCATE_INFAT
            && self.ctx.defender == self.ctx.side_effect_mon
            && self.ctx.self_turn_flags[self.ctx.defender as usize].status_flags & SELF_TURN_FLAG_INFATUATED != 0
        {
            self.ctx.msg_battler_temp = self.ctx.defender;
            self.ctx.side_effect_mon = self.ctx.attacker;
            result = true;
        } else if self.battler_held_item_effect(self.ctx.attacker) == HOLD_EFFECT_RECIPROCATE_INFAT
            && self.ctx.attacker == self.ctx.side_effect_mon
            && self.ctx.self_turn_flags[self.ctx.attacker as usize].status_flags & SELF_TURN_FLAG_INFATUATED != 0
        {
            // This should only happen if the defender triggered Cute Charm.
            self.ctx.msg_battler_temp = self.ctx.attacker;
            self.ctx.side_effect_mon = self.ctx.defender;
            result = true;
        }

        if result {
            next_seq = subscript_infatuate;
            self.ctx.side_effect_type = SIDE_EFFECT_TYPE_HELD_ITEM;

            self.load_subseq(next_seq);
            self.ctx.command_next = controller_command;
            self.ctx.command = BATTLE_CONTROL_EXEC_SCRIPT;

            return result;
        }

        false
    }

    /// The `switch (itemEffect)` that `BattleSystem_TriggerHeldItem` and
    /// `BattleSystem_TriggerHeldItemOnStatus` share (the same cases with the same bodies, in
    /// another order): sets `*subscript` and returns `result`.
    fn held_item_restore_switch(&mut self, battler: i32, item_effect: i32, mut item_power: i32, subscript: &mut i32, caller: &'static str) -> bool {
        let mut result = false;
        let b = battler as usize;
        let cur_hp = self.ctx.battle_mons[b].cur_hp;
        let max_hp = self.ctx.battle_mons[b].max_hp;
        // `curHP <= maxHP / 2`: an int against a u32, so compared unsigned.
        let below_half = (cur_hp as u32) <= max_hp / 2;

        match item_effect {
            HOLD_EFFECT_HP_RESTORE => {
                if below_half {
                    self.ctx.hp_calc_temp = item_power;
                    *subscript = subscript_held_item_hp_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_HP_PCT_RESTORE => {
                if below_half {
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_mul(item_power as u32) as i32, 100);
                    *subscript = subscript_held_item_hp_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_PRZ_RESTORE => {
                if self.ctx.battle_mons[b].status & u::MON_CONDITION_PARALYSIS != 0 {
                    *subscript = subscript_held_item_prz_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_SLP_RESTORE => {
                if self.ctx.battle_mons[b].status & u::MON_CONDITION_SLEEP != 0 {
                    *subscript = subscript_held_item_slp_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_PSN_RESTORE => {
                if self.ctx.battle_mons[b].status & u::MON_CONDITION_ANY_POISON != 0 {
                    *subscript = subscript_held_item_psn_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_BRN_RESTORE => {
                if self.ctx.battle_mons[b].status & u::MON_CONDITION_BURN != 0 {
                    *subscript = subscript_held_item_brn_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_FRZ_RESTORE => {
                if self.ctx.battle_mons[b].status & u::MON_CONDITION_FREEZE != 0 {
                    *subscript = subscript_held_item_frz_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_PP_RESTORE => {
                let mut i = 0;
                while i < LEARNED_MOVES_MAX as usize {
                    if self.ctx.battle_mons[b].moves[i] != 0 && self.ctx.battle_mons[b].pp_cur[i] == 0 {
                        break;
                    }
                    i += 1;
                }

                if i != LEARNED_MOVES_MAX as usize {
                    Self::battle_mon_add_val(self.engine, &mut self.ctx.battle_mons[b], BATTLEMON_CUR_PP_1 + i as i32, item_power);
                    self.battle_mon_copy_to_party(battler);
                    self.ctx.msg_move_temp = self.ctx.battle_mons[b].moves[i] as i32;
                    *subscript = subscript_held_item_pp_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_CONFUSE_RESTORE => {
                if self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0 {
                    *subscript = subscript_held_item_cnf_restore;
                    result = true;
                }
            }

            HOLD_EFFECT_STATUS_RESTORE => {
                let status = self.ctx.battle_mons[b].status;
                let confused = self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0;
                if status & u::MON_CONDITION_ANY != 0 || confused {
                    if status & u::MON_CONDITION_PARALYSIS != 0 {
                        *subscript = subscript_held_item_prz_restore;
                    }
                    if status & u::MON_CONDITION_SLEEP != 0 {
                        *subscript = subscript_held_item_slp_restore;
                    }
                    if status & u::MON_CONDITION_ANY_POISON != 0 {
                        *subscript = subscript_held_item_psn_restore;
                    }
                    if status & u::MON_CONDITION_BURN != 0 {
                        *subscript = subscript_held_item_brn_restore;
                    }
                    if status & u::MON_CONDITION_FREEZE != 0 {
                        *subscript = subscript_held_item_frz_restore;
                    }
                    if confused {
                        *subscript = subscript_held_item_cnf_restore;
                    }
                    if status & u::MON_CONDITION_ANY != 0 && confused {
                        *subscript = subscript_held_item_multi_restore;
                    }

                    result = true;
                }
            }

            HOLD_EFFECT_HP_RESTORE_SPICY | HOLD_EFFECT_HP_RESTORE_DRY | HOLD_EFFECT_HP_RESTORE_SWEET | HOLD_EFFECT_HP_RESTORE_BITTER | HOLD_EFFECT_HP_RESTORE_SOUR => {
                let flavor = match item_effect {
                    HOLD_EFFECT_HP_RESTORE_SPICY => FLAVOR_SPICY,
                    HOLD_EFFECT_HP_RESTORE_DRY => FLAVOR_DRY,
                    HOLD_EFFECT_HP_RESTORE_SWEET => FLAVOR_SWEET,
                    HOLD_EFFECT_HP_RESTORE_BITTER => FLAVOR_BITTER,
                    _ => FLAVOR_SOUR,
                };
                if below_half {
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, item_power);
                    self.ctx.msg_temp = flavor;

                    if pokemon_get_flavor_affinity_of(self.ctx.battle_mons[b].personality, flavor) == -1 {
                        *subscript = subscript_held_item_dislike_flavor;
                    } else {
                        *subscript = subscript_held_item_hp_restore;
                    }

                    result = true;
                }
            }

            HOLD_EFFECT_PINCH_ATK_UP | HOLD_EFFECT_PINCH_DEF_UP | HOLD_EFFECT_PINCH_SPEED_UP | HOLD_EFFECT_PINCH_SPATK_UP | HOLD_EFFECT_PINCH_SPDEF_UP => {
                let stat = match item_effect {
                    HOLD_EFFECT_PINCH_ATK_UP => BATTLE_STAT_ATTACK,
                    HOLD_EFFECT_PINCH_DEF_UP => BATTLE_STAT_DEFENSE,
                    HOLD_EFFECT_PINCH_SPEED_UP => BATTLE_STAT_SPEED,
                    HOLD_EFFECT_PINCH_SPATK_UP => BATTLE_STAT_SP_ATTACK,
                    _ => BATTLE_STAT_SP_DEFENSE,
                };
                if self.battler_ability(battler) as i32 == ABILITY_GLUTTONY {
                    item_power /= 2;
                }

                // `curHP <= maxHP / itemPower`: unsigned (itemPower converts to u32).
                if (cur_hp as u32) <= udiv(max_hp, item_power as u32) && (self.ctx.battle_mons[b].stat_boosts[stat as usize] as i32) < MAX_STAT_STAGE {
                    self.ctx.msg_temp = stat;
                    *subscript = subscript_held_item_raise_stat;
                    result = true;
                }
            }

            HOLD_EFFECT_PINCH_CRITRATE_UP => {
                if self.battler_ability(battler) as i32 == ABILITY_GLUTTONY {
                    item_power /= 2;
                }

                if (cur_hp as u32) <= udiv(max_hp, item_power as u32) && self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_FOCUS_ENERGY == 0 {
                    *subscript = subscript_held_item_raise_crit;
                    result = true;
                }
            }

            HOLD_EFFECT_PINCH_RANDOM_UP => {
                if self.battler_ability(battler) as i32 == ABILITY_GLUTTONY {
                    item_power /= 2;
                }

                if (cur_hp as u32) <= udiv(max_hp, item_power as u32) {
                    let mut i = 0;
                    while i < 5 {
                        if (self.ctx.battle_mons[b].stat_boosts[(BATTLE_STAT_ATTACK + i) as usize] as i32) < MAX_STAT_STAGE {
                            break;
                        }
                        i += 1;
                    }

                    if i != 5 {
                        loop {
                            i = (self.rand_next(caller) % 5) as i32;
                            if self.ctx.battle_mons[b].stat_boosts[(BATTLE_STAT_ATTACK + i) as usize] as i32 != MAX_STAT_STAGE {
                                break;
                            }
                        }

                        self.ctx.msg_temp = BATTLE_STAT_ATTACK + i;
                        *subscript = subscript_held_item_sharply_raise_stat;
                        result = true;
                    }
                }
            }

            HOLD_EFFECT_STATDOWN_RESTORE => {
                for i in BATTLE_STAT_HP..BATTLE_STAT_MAX {
                    if (self.ctx.battle_mons[b].stat_boosts[i as usize] as i32) < DEFAULT_STAT_STAGE {
                        self.ctx.battle_mons[b].stat_boosts[i as usize] = DEFAULT_STAT_STAGE as i8;
                        result = true;
                    }
                }

                if result {
                    *subscript = subscript_held_item_statdown_restore;
                }
            }

            HOLD_EFFECT_HEAL_INFATUATION => {
                if self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_ATTRACT != 0 {
                    self.ctx.msg_temp = MSGCOND_INFATUATION;
                    *subscript = subscript_held_item_heal_infatuation;
                    result = true;
                }
            }

            HOLD_EFFECT_PINCH_ACC_UP => {
                if self.battler_ability(battler) as i32 == ABILITY_GLUTTONY {
                    item_power /= 2;
                }

                if (cur_hp as u32) <= udiv(max_hp, item_power as u32) {
                    *subscript = subscript_held_item_temp_acc_up;
                    result = true;
                }
            }

            _ => {}
        }

        result
    }

    /// `BattleSystem_TriggerHeldItem` (battle_lib.c:4576).
    pub fn battle_system_trigger_held_item(&mut self, battler: i32) -> bool {
        let mut result = false;
        let mut subscript: i32 = 0;
        let item_effect = self.battler_held_item_effect(battler);
        let item_power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_ALL);

        if self.bmon(battler).cur_hp != 0 {
            result = self.held_item_restore_switch(battler, item_effect, item_power, &mut subscript, "BattleSystem_TriggerHeldItem");

            if result {
                self.ctx.msg_battler_temp = battler;
                self.ctx.msg_item_temp = self.battler_held_item(battler) as i32;

                self.run_subseq_next(subscript);
            }
        }

        result
    }

    /// `BattleSystem_TriggerLeftovers` (battle_lib.c:4922).
    pub fn battle_system_trigger_leftovers(&mut self, battler: i32) -> bool {
        let mut result = false;
        let mut subscript: i32 = 0;
        let item_effect = self.battler_held_item_effect(battler);
        let item_power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_ALL);

        if self.bmon(battler).cur_hp != 0 {
            let cur_hp = self.bmon(battler).cur_hp;
            let max_hp = self.bmon(battler).max_hp;
            match item_effect {
                HOLD_EFFECT_HP_RESTORE_GRADUAL => {
                    if (cur_hp as u32) < max_hp {
                        self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, 16);
                        subscript = subscript_restore_a_little_hp;
                        result = true;
                    }
                }

                HOLD_EFFECT_HP_RESTORE_PSN_TYPE => {
                    if self.l2_mon_has_type(battler, TYPE_POISON) {
                        if (cur_hp as u32) < max_hp {
                            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, 16);
                            subscript = subscript_restore_a_little_hp;
                            result = true;
                        }
                    } else if self.battler_ability(battler) as i32 != ABILITY_MAGIC_GUARD {
                        self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, 8);
                        subscript = subscript_lose_hp_from_item_with_message;
                        result = true;
                    }
                }

                _ => {}
            }

            if result {
                self.ctx.msg_battler_temp = battler;
                self.ctx.msg_item_temp = self.battler_held_item(battler) as i32;

                self.run_subseq_next(subscript);
            }
        }

        result
    }

    /// `BattleSystem_TriggerHeldItemOnStatus` (battle_lib.c:4967).
    pub fn battle_system_trigger_held_item_on_status(&mut self, battler: i32, subscript: &mut i32) -> bool {
        let mut result = false;
        let item_effect = self.battler_held_item_effect(battler);
        let item_power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_ALL);

        if self.bmon(battler).cur_hp != 0 {
            result = self.held_item_restore_switch(battler, item_effect, item_power, subscript, "BattleSystem_TriggerHeldItemOnStatus");

            if result {
                self.ctx.msg_item_temp = self.battler_held_item(battler) as i32;
            }
        }

        result
    }

    /// `BattleSystem_TriggerDetrimentalHeldItem` (battle_lib.c:5307).
    pub fn battle_system_trigger_detrimental_held_item(&mut self, battler: i32) -> bool {
        let mut result = false;
        let mut subscript: i32 = 0;
        let item_effect = self.battler_held_item_effect(battler);
        let item_power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_ALL);

        if self.bmon(battler).cur_hp != 0 {
            match item_effect {
                HOLD_EFFECT_PSN_USER => {
                    self.ctx.side_effect_mon = battler;
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_HELD_ITEM;
                    subscript = subscript_badly_poison;
                    result = true;
                }

                HOLD_EFFECT_BRN_USER => {
                    self.ctx.side_effect_mon = battler;
                    self.ctx.side_effect_type = SIDE_EFFECT_TYPE_HELD_ITEM;
                    subscript = subscript_burn;
                    result = true;
                }

                HOLD_EFFECT_DMG_USER_CONTACT_XFR => {
                    if self.battler_ability(battler) as i32 != ABILITY_MAGIC_GUARD {
                        let max_hp = self.bmon(battler).max_hp;
                        self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, item_power);
                        subscript = subscript_lose_hp_from_item_with_message;
                        result = true;
                    }
                }

                _ => {}
            }

            if result {
                self.ctx.msg_battler_temp = battler;
                self.ctx.msg_item_temp = self.battler_held_item(battler) as i32;

                self.run_subseq_next(subscript);
            }
        }

        result
    }

    /// `Battler_HeldItem` (battle_lib.c:5352).
    pub fn battler_held_item(&mut self, battler: i32) -> u16 {
        if self.battler_ability(battler) as i32 == ABILITY_KLUTZ {
            return ITEM_NONE as u16;
        }

        if self.bmon(battler).move_effects_data.embargo_turns() != 0 {
            return ITEM_NONE as u16;
        }

        self.bmon(battler).held_item
    }

    /// `Battler_MovedThisTurn` (battle_lib.c:5365).
    pub fn battler_moved_this_turn(&mut self, battler: i32) -> bool {
        self.ctx.battler_actions[battler as usize][BATTLE_ACTION_PICK_COMMAND as usize] == BATTLE_CONTROL_MOVE_END as u32
    }

    /// `BattleSystem_TriggerHeldItemOnHit` (battle_lib.c:5370).
    pub fn battle_system_trigger_held_item_on_hit(&mut self, subscript: &mut i32) -> bool {
        let mut result = false;

        if self.ctx.defender == BATTLER_NONE {
            return result;
        }

        if self.battler_substitute_was_hit(self.ctx.defender) {
            return result;
        }

        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let item_effect = self.battler_held_item_effect(defender);
        let item_power = self.battler_held_item_power(defender, ITEM_POWER_CHECK_ALL);
        let side = self.battle_system_get_battler_side(attacker) as usize;

        match item_effect {
            HOLD_EFFECT_DMG_USER_CONTACT_XFR => {
                if self.bmon(attacker).cur_hp != 0
                    && self.bmon(attacker).held_item == ITEM_NONE as u16
                    && self.ctx.side_conditions[side].knocked_off_items_mask() & flag_index(self.ctx.selected_party_slot[attacker as usize] as i32) == 0
                    && self.ctx.move_cur != MOVE_KNOCK_OFF as u32
                    && self.took_damage(defender)
                    && self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE == 0
                    && self.l2_current_move_data().flags as u32 & u::MOVE_FLAG_MAKES_CONTACT != 0
                {
                    *subscript = subscript_transfer_sticky_barb;
                    result = true;
                }
            }

            HOLD_EFFECT_RECOIL_PHYSICAL => {
                if self.bmon(attacker).cur_hp != 0
                    && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
                    && self.ctx.battle_status_mask2 & u::SYSCTL_UTURN_ACTIVE == 0
                    && self.ctx.self_turn_flags[defender as usize].physical_damage_taken != 0
                {
                    let max_hp = self.bmon(attacker).max_hp;
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, item_power);
                    *subscript = subscript_held_item_recoil_when_hit;
                    result = true;
                }
            }

            HOLD_EFFECT_RECOIL_SPECIAL => {
                if self.bmon(attacker).cur_hp != 0
                    && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
                    && self.ctx.self_turn_flags[defender as usize].special_damage_taken != 0
                {
                    let max_hp = self.bmon(attacker).max_hp;
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, item_power);
                    *subscript = subscript_held_item_recoil_when_hit;
                    result = true;
                }
            }

            HOLD_EFFECT_HP_RESTORE_SE => {
                if self.bmon(defender).cur_hp != 0 && self.ctx.move_status_flags & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                    let max_hp = self.bmon(defender).max_hp;
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, item_power);
                    *subscript = subscript_held_item_hp_restore;
                    self.ctx.msg_battler_temp = defender;
                    self.ctx.msg_item_temp = self.bmon(defender).held_item as i32;
                    result = true;
                }
            }

            _ => {}
        }

        result
    }

    /// `Battler_HeldItemEffect` (battle_lib.c:5438).
    pub fn battler_held_item_effect(&mut self, battler: i32) -> i32 {
        let item = self.battler_held_item(battler);
        self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT)
    }

    /// `Battler_HeldItemPower` (battle_lib.c:5444).
    pub fn battler_held_item_power(&mut self, battler: i32, opcode: i32) -> i32 {
        let item: u16 = match opcode {
            ITEM_POWER_CHECK_ALL => self.battler_held_item(battler),
            ITEM_POWER_CHECK_EMBARGO | ITEM_POWER_CHECK_NONE => {
                // CHECK_EMBARGO falls through to CHECK_NONE.
                if opcode == ITEM_POWER_CHECK_EMBARGO && self.bmon(battler).move_effects_data.embargo_turns() != 0 {
                    return 0;
                }
                self.bmon(battler).held_item
            }
            _ => self.unsupported(format!("Battler_HeldItemPower with opcode {opcode}: the item is uninitialised")),
        };

        self.battle_system_get_item_data(item, ITEM_PARAM_EFFECT_PARAM)
    }

    /// `Battler_NaturalGiftPower` (battle_lib.c:5465).
    pub fn battler_natural_gift_power(&mut self, battler: i32) -> i32 {
        let item = self.battler_held_item(battler);
        self.battle_system_get_item_data(item, ITEM_PARAM_NATURAL_GIFT_POWER)
    }

    /// `Battler_NaturalGiftType` (battle_lib.c:5471).
    pub fn battler_natural_gift_type(&mut self, battler: i32) -> i32 {
        let item = self.battler_held_item(battler);
        self.battle_system_get_item_data(item, ITEM_PARAM_NATURAL_GIFT_TYPE)
    }

    /// `Battler_ItemPluckEffect` (battle_lib.c:5477).
    pub fn battler_item_pluck_effect(&mut self, battler: i32) -> i32 {
        let item = self.bmon(battler).held_item;
        self.battle_system_get_item_data(item, ITEM_PARAM_PLUCK_EFFECT)
    }

    /// `Battler_ItemFlingEffect` (battle_lib.c:5482).
    pub fn battler_item_fling_effect(&mut self, battler: i32) -> i32 {
        if self.bmon(battler).move_effects_data.embargo_turns() != 0 {
            return FLING_EFFECT_NONE;
        }

        let item = self.bmon(battler).held_item;
        self.battle_system_get_item_data(item, ITEM_PARAM_FLING_EFFECT)
    }

    /// `Battler_ItemFlingPower` (battle_lib.c:5491).
    pub fn battler_item_fling_power(&mut self, battler: i32) -> i32 {
        if self.bmon(battler).move_effects_data.embargo_turns() != 0 {
            return 0;
        }

        let item = self.bmon(battler).held_item;
        self.battle_system_get_item_data(item, ITEM_PARAM_FLING_POWER)
    }

    /// `BattlerIsGrounded` (battle_lib.c:5500).
    pub(crate) fn battler_is_grounded(&mut self, battler: i32) -> bool {
        (self.battler_ability(battler) as i32 != ABILITY_LEVITATE && self.bmon(battler).move_effects_data.magnet_rise_turns() == 0 && self.l2_mon_is_not_type(battler, TYPE_FLYING))
            || self.battler_held_item_effect(battler) == HOLD_EFFECT_SPEED_DOWN_GROUNDED
            || self.ctx.field_conditions_mask & u::FIELD_CONDITION_GRAVITY != 0
    }

    /// `CountAbilityTheirSide` (battle_lib.c:5509).
    pub(crate) fn count_ability_their_side(&mut self, battler: i32, ability: i32) -> i32 {
        self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_THEIR_SIDE, battler, ability)
    }

    /// `Battler_IsTrapped` (battle_lib.c:5514).
    pub fn battler_is_trapped(&mut self, battler: i32) -> bool {
        let mut result = false;

        if self.battler_held_item_effect(battler) == HOLD_EFFECT_SWITCH {
            return false;
        }

        if self.bmon(battler).status_volatile & u::VOLATILE_CONDITION_TRAPPED != 0 || self.bmon(battler).move_effects_mask & u::MOVE_EFFECT_INGRAIN != 0 {
            result = true;
        }

        if (self.battler_ability(battler) as i32 != ABILITY_SHADOW_TAG && self.count_ability_their_side(battler, ABILITY_SHADOW_TAG) != 0)
            || (self.l2_mon_has_type(battler, TYPE_STEEL) && self.count_ability_their_side(battler, ABILITY_MAGNET_PULL) != 0)
        {
            result = true;
        }

        if self.battler_is_grounded(battler) && self.count_ability_their_side(battler, ABILITY_ARENA_TRAP) != 0 {
            result = true;
        }

        result
    }

    /// `BattleSystem_PluckBerry` (battle_lib.c:5539).
    pub fn battle_system_pluck_berry(&mut self, battler: i32) -> bool {
        let mut result = false;
        let mut next_seq = 0;
        let effect = self.battler_item_pluck_effect(battler);
        let power = self.battler_held_item_power(battler, ITEM_POWER_CHECK_NONE);

        if self.battler_substitute_was_hit(self.ctx.defender) {
            return result;
        }

        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        let cur_hp = self.ctx.battle_mons[a].cur_hp;
        let max_hp = self.ctx.battle_mons[a].max_hp;
        let status = self.ctx.battle_mons[a].status;
        let confused = self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0;
        // `curHP != maxHP`: an int against a u32.
        let not_full = cur_hp as u32 != max_hp;

        match effect {
            PLUCK_EFFECT_HP_RESTORE => {
                if not_full {
                    self.ctx.hp_calc_temp = power;
                    next_seq = subscript_held_item_hp_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_HP_PCT_RESTORE => {
                if not_full {
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_mul(power as u32) as i32, 100);
                    next_seq = subscript_held_item_hp_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_PRZ_RESTORE => {
                if status & u::MON_CONDITION_PARALYSIS != 0 {
                    next_seq = subscript_held_item_prz_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_SLP_RESTORE => {
                if status & u::MON_CONDITION_SLEEP != 0 {
                    next_seq = subscript_held_item_slp_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_PSN_RESTORE => {
                if status & u::MON_CONDITION_ANY_POISON != 0 {
                    next_seq = subscript_held_item_psn_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_BRN_RESTORE => {
                if status & u::MON_CONDITION_BURN != 0 {
                    next_seq = subscript_held_item_brn_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_FRZ_RESTORE => {
                if status & u::MON_CONDITION_FREEZE != 0 {
                    next_seq = subscript_held_item_frz_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_PP_RESTORE => {
                // Find the move that has the highest difference between its current and maximum PP.
                let mut max_diff = 0;
                let mut slot: Option<usize> = None;
                for i in 0..LEARNED_MOVES_MAX as usize {
                    let m = &self.ctx.battle_mons[a];
                    if m.moves[i] != 0 {
                        let diff = self.engine.move_max_pp(m.moves[i], m.pp_ups[i]) as i32 - m.pp_cur[i] as i32;

                        if diff > max_diff {
                            max_diff = diff;
                            slot = Some(i);
                        }
                    }
                }

                // With every move at full PP the C uses `slot` uninitialised.
                let Some(slot) = slot else {
                    self.unsupported("Pluck of a Leppa Berry with every move at full PP: the slot is uninitialised");
                };

                Self::battle_mon_add_val(self.engine, &mut self.ctx.battle_mons[a], BATTLEMON_CUR_PP_1 + slot as i32, power);
                self.battle_mon_copy_to_party(attacker);
                self.ctx.msg_move_temp = self.ctx.battle_mons[a].moves[slot] as i32;
                next_seq = subscript_held_item_pp_restore;

                result = true;
            }

            PLUCK_EFFECT_CNF_RESTORE => {
                if confused {
                    next_seq = subscript_held_item_cnf_restore;
                }
                result = true;
            }

            PLUCK_EFFECT_ALL_RESTORE => {
                if status & u::MON_CONDITION_ANY != 0 || confused {
                    if status & u::MON_CONDITION_PARALYSIS != 0 {
                        next_seq = subscript_held_item_prz_restore;
                    }
                    if status & u::MON_CONDITION_SLEEP != 0 {
                        next_seq = subscript_held_item_slp_restore;
                    }
                    if status & u::MON_CONDITION_ANY_POISON != 0 {
                        next_seq = subscript_held_item_psn_restore;
                    }
                    if status & u::MON_CONDITION_BURN != 0 {
                        next_seq = subscript_held_item_brn_restore;
                    }
                    if status & u::MON_CONDITION_FREEZE != 0 {
                        next_seq = subscript_held_item_frz_restore;
                    }
                    if confused {
                        next_seq = subscript_held_item_cnf_restore;
                    }
                    if status & u::MON_CONDITION_ANY != 0 && confused {
                        next_seq = subscript_held_item_multi_restore;
                    }
                }
                result = true;
            }

            PLUCK_EFFECT_HP_RESTORE_SPICY | PLUCK_EFFECT_HP_RESTORE_DRY | PLUCK_EFFECT_HP_RESTORE_SWEET | PLUCK_EFFECT_HP_RESTORE_BITTER | PLUCK_EFFECT_HP_RESTORE_SOUR => {
                let flavor = match effect {
                    PLUCK_EFFECT_HP_RESTORE_SPICY => FLAVOR_SPICY,
                    PLUCK_EFFECT_HP_RESTORE_DRY => FLAVOR_DRY,
                    PLUCK_EFFECT_HP_RESTORE_SWEET => FLAVOR_SWEET,
                    PLUCK_EFFECT_HP_RESTORE_BITTER => FLAVOR_BITTER,
                    _ => FLAVOR_SOUR,
                };
                if not_full {
                    self.ctx.hp_calc_temp = self.battle_system_divide(max_hp as i32, power);
                    self.ctx.msg_temp = flavor;

                    if pokemon_get_flavor_affinity_of(self.ctx.battle_mons[a].personality, flavor) == -1 {
                        next_seq = subscript_held_item_dislike_flavor;
                    } else {
                        next_seq = subscript_held_item_hp_restore;
                    }
                }
                result = true;
            }

            PLUCK_EFFECT_ATK_UP | PLUCK_EFFECT_DEF_UP | PLUCK_EFFECT_SPEED_UP | PLUCK_EFFECT_SPATK_UP | PLUCK_EFFECT_SPDEF_UP => {
                let stat = match effect {
                    PLUCK_EFFECT_ATK_UP => BATTLE_STAT_ATTACK,
                    PLUCK_EFFECT_DEF_UP => BATTLE_STAT_DEFENSE,
                    PLUCK_EFFECT_SPEED_UP => BATTLE_STAT_SPEED,
                    PLUCK_EFFECT_SPATK_UP => BATTLE_STAT_SP_ATTACK,
                    _ => BATTLE_STAT_SP_DEFENSE,
                };
                if (self.ctx.battle_mons[a].stat_boosts[stat as usize] as i32) < MAX_STAT_STAGE {
                    self.ctx.msg_temp = stat;
                    next_seq = subscript_held_item_raise_stat;
                }
                result = true;
            }

            PLUCK_EFFECT_RANDOM_UP2 => {
                let mut stat = 0;
                while stat < 5 {
                    if (self.ctx.battle_mons[a].stat_boosts[(BATTLE_STAT_ATTACK + stat) as usize] as i32) < MAX_STAT_STAGE {
                        break;
                    }
                    stat += 1;
                }

                if stat != 5 {
                    loop {
                        stat = (self.rand_next("BattleSystem_PluckBerry") % 5) as i32;
                        if self.ctx.battle_mons[a].stat_boosts[(BATTLE_STAT_ATTACK + stat) as usize] as i32 != MAX_STAT_STAGE {
                            break;
                        }
                    }

                    self.ctx.msg_temp = BATTLE_STAT_ATTACK + stat;
                    next_seq = subscript_held_item_sharply_raise_stat;
                }
                result = true;
            }

            PLUCK_EFFECT_CRIT_UP => {
                if self.ctx.battle_mons[a].status_volatile & u::VOLATILE_CONDITION_FOCUS_ENERGY == 0 {
                    next_seq = subscript_held_item_raise_crit;
                }
                result = true;
            }

            PLUCK_EFFECT_TEMP_ACC_UP => {
                next_seq = subscript_held_item_temp_acc_up;
                result = true;
            }

            _ => {
                if item_is_berry(self.bmon(battler).held_item) {
                    result = true;
                }
            }
        }

        if result {
            if self.battler_ability(attacker) as i32 == ABILITY_KLUTZ || self.ctx.battle_mons[a].move_effects_mask & u::MOVE_EFFECT_EMBARGO != 0 {
                self.ctx.script_temp = 0;
            } else {
                self.ctx.script_temp = next_seq;
            }

            self.ctx.msg_item_temp = self.bmon(battler).held_item as i32;
            self.ctx.self_turn_flags[a].status_flags |= SELF_TURN_FLAG_PLUCK_BERRY;
        }

        result
    }

    /// `BattleSystem_FlingItem` (battle_lib.c:5854).
    pub fn battle_system_fling_item(&mut self, battler: i32) -> bool {
        let effect = self.battler_item_fling_effect(battler);
        // The C passes ITEM_PARAM_EFFECT_PARAM (2) as the opcode: ITEM_POWER_CHECK_EMBARGO.
        let effect_power = self.battler_held_item_power(battler, ITEM_PARAM_EFFECT_PARAM);

        self.ctx.move_power = self.battler_item_fling_power(battler);
        self.ctx.fling_script = 0;
        self.ctx.side_effect_type = SIDE_EFFECT_TYPE_NONE;

        if self.ctx.move_power == 0 {
            return false;
        }

        let defender = self.ctx.defender;
        let d = defender as usize;
        let max_hp = self.ctx.battle_mons[d].max_hp;
        let status = self.ctx.battle_mons[d].status;
        let confused = self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0;

        match effect {
            FLING_EFFECT_HP_RESTORE => {
                self.ctx.fling_temp = effect_power;
                self.ctx.fling_script = subscript_held_item_hp_restore;
            }

            FLING_EFFECT_HP_PCT_RESTORE => {
                self.ctx.fling_temp = self.battle_system_divide(max_hp.wrapping_mul(effect_power as u32) as i32, 100);
                self.ctx.fling_script = subscript_held_item_hp_restore;
            }

            FLING_EFFECT_PRZ_RESTORE => {
                if status & u::MON_CONDITION_PARALYSIS != 0 {
                    self.ctx.fling_script = subscript_held_item_prz_restore;
                }
            }

            FLING_EFFECT_SLP_RESTORE => {
                if status & u::MON_CONDITION_SLEEP != 0 {
                    self.ctx.fling_script = subscript_held_item_slp_restore;
                }
            }

            FLING_EFFECT_PSN_RESTORE => {
                if status & u::MON_CONDITION_ANY_POISON != 0 {
                    self.ctx.fling_script = subscript_held_item_psn_restore;
                }
            }

            FLING_EFFECT_BRN_RESTORE => {
                if status & u::MON_CONDITION_BURN != 0 {
                    self.ctx.fling_script = subscript_held_item_brn_restore;
                }
            }

            FLING_EFFECT_FRZ_RESTORE => {
                if status & u::MON_CONDITION_FREEZE != 0 {
                    self.ctx.fling_script = subscript_held_item_frz_restore;
                }
            }

            FLING_EFFECT_PP_RESTORE => {
                // Find the move that has the highest difference between its current and maximum PP.
                let mut max_diff = 0;
                let mut slot = 0usize;
                for i in 0..LEARNED_MOVES_MAX as usize {
                    let m = &self.ctx.battle_mons[d];
                    if m.moves[i] != 0 {
                        let diff = self.engine.move_max_pp(m.moves[i], m.pp_ups[i]) as i32 - m.pp_cur[i] as i32;

                        if diff > max_diff {
                            max_diff = diff;
                            slot = i;
                        }
                    }
                }

                // `slot` is set whenever `maxDiff` is.
                if max_diff != 0 {
                    Self::battle_mon_add_val(self.engine, &mut self.ctx.battle_mons[d], BATTLEMON_CUR_PP_1 + slot as i32, effect_power);
                    self.battle_mon_copy_to_party(defender);
                    self.ctx.msg_move_temp = self.ctx.battle_mons[d].moves[slot] as i32;
                    self.ctx.fling_script = subscript_held_item_pp_restore;
                }
            }

            FLING_EFFECT_CNF_RESTORE => {
                if confused {
                    self.ctx.fling_script = subscript_held_item_cnf_restore;
                }
            }

            FLING_EFFECT_ALL_RESTORE => {
                if status & u::MON_CONDITION_ANY != 0 || confused {
                    if status & u::MON_CONDITION_PARALYSIS != 0 {
                        self.ctx.fling_script = subscript_held_item_prz_restore;
                    }
                    if status & u::MON_CONDITION_SLEEP != 0 {
                        self.ctx.fling_script = subscript_held_item_slp_restore;
                    }
                    if status & u::MON_CONDITION_ANY_POISON != 0 {
                        self.ctx.fling_script = subscript_held_item_psn_restore;
                    }
                    if status & u::MON_CONDITION_BURN != 0 {
                        self.ctx.fling_script = subscript_held_item_brn_restore;
                    }
                    if status & u::MON_CONDITION_FREEZE != 0 {
                        self.ctx.fling_script = subscript_held_item_frz_restore;
                    }
                    if confused {
                        self.ctx.fling_script = subscript_held_item_cnf_restore;
                    }
                    if status & u::MON_CONDITION_ANY != 0 && confused {
                        self.ctx.fling_script = subscript_held_item_multi_restore;
                    }
                }
            }

            FLING_EFFECT_HP_RESTORE_SPICY | FLING_EFFECT_HP_RESTORE_DRY | FLING_EFFECT_HP_RESTORE_SWEET | FLING_EFFECT_HP_RESTORE_BITTER | FLING_EFFECT_HP_RESTORE_SOUR => {
                let flavor = match effect {
                    FLING_EFFECT_HP_RESTORE_SPICY => FLAVOR_SPICY,
                    FLING_EFFECT_HP_RESTORE_DRY => FLAVOR_DRY,
                    FLING_EFFECT_HP_RESTORE_SWEET => FLAVOR_SWEET,
                    FLING_EFFECT_HP_RESTORE_BITTER => FLAVOR_BITTER,
                    _ => FLAVOR_SOUR,
                };
                self.ctx.fling_temp = self.battle_system_divide(max_hp as i32, effect_power);
                self.ctx.msg_temp = flavor;

                if pokemon_get_flavor_affinity_of(self.ctx.battle_mons[d].personality, flavor) == -1 {
                    self.ctx.fling_script = subscript_held_item_dislike_flavor;
                } else {
                    self.ctx.fling_script = subscript_held_item_hp_restore;
                }
            }

            FLING_EFFECT_STATDOWN_RESTORE => {
                for i in BATTLE_STAT_HP..BATTLE_STAT_MAX {
                    if (self.ctx.battle_mons[d].stat_boosts[i as usize] as i32) < DEFAULT_STAT_STAGE {
                        self.ctx.battle_mons[d].stat_boosts[i as usize] = DEFAULT_STAT_STAGE as i8;
                        self.ctx.fling_script = subscript_held_item_statdown_restore;
                    }
                }
            }

            FLING_EFFECT_HEAL_INFATUATION => {
                if self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_ATTRACT != 0 {
                    self.ctx.msg_temp = MSGCOND_INFATUATION;
                    self.ctx.fling_script = subscript_held_item_heal_infatuation;
                }
            }

            FLING_EFFECT_FLINCH | FLING_EFFECT_PARALYZE | FLING_EFFECT_POISON | FLING_EFFECT_BADLY_POISON | FLING_EFFECT_BURN => {
                self.ctx.side_effect_mon = battler;
                self.ctx.side_effect_type = SIDE_EFFECT_TYPE_INDIRECT;
                self.ctx.fling_script = match effect {
                    FLING_EFFECT_FLINCH => subscript_flinch_mon,
                    FLING_EFFECT_PARALYZE => subscript_paralyze,
                    FLING_EFFECT_POISON => subscript_poison,
                    FLING_EFFECT_BADLY_POISON => subscript_badly_poison,
                    _ => subscript_burn,
                };
            }

            FLING_EFFECT_ATK_UP | FLING_EFFECT_DEF_UP | FLING_EFFECT_SPEED_UP | FLING_EFFECT_SPATK_UP | FLING_EFFECT_SPDEF_UP => {
                let stat = match effect {
                    FLING_EFFECT_ATK_UP => BATTLE_STAT_ATTACK,
                    FLING_EFFECT_DEF_UP => BATTLE_STAT_DEFENSE,
                    FLING_EFFECT_SPEED_UP => BATTLE_STAT_SPEED,
                    FLING_EFFECT_SPATK_UP => BATTLE_STAT_SP_ATTACK,
                    _ => BATTLE_STAT_SP_DEFENSE,
                };
                if (self.ctx.battle_mons[d].stat_boosts[stat as usize] as i32) < MAX_STAT_STAGE {
                    self.ctx.msg_temp = stat;
                    self.ctx.fling_script = subscript_held_item_raise_stat;
                }
            }

            FLING_EFFECT_RANDOM_UP2 => {
                let mut stat = 0;
                while stat < 5 {
                    if (self.ctx.battle_mons[d].stat_boosts[(BATTLE_STAT_ATTACK + stat) as usize] as i32) < MAX_STAT_STAGE {
                        break;
                    }
                    stat += 1;
                }

                if stat != 5 {
                    loop {
                        stat = (self.rand_next("BattleSystem_FlingItem") % 5) as i32;
                        if self.ctx.battle_mons[d].stat_boosts[(BATTLE_STAT_ATTACK + stat) as usize] as i32 != MAX_STAT_STAGE {
                            break;
                        }
                    }

                    self.ctx.msg_temp = BATTLE_STAT_ATTACK + stat;
                    self.ctx.fling_script = subscript_held_item_sharply_raise_stat;
                }
            }

            FLING_EFFECT_CRIT_UP => {
                if self.ctx.battle_mons[d].status_volatile & u::VOLATILE_CONDITION_FOCUS_ENERGY == 0 {
                    self.ctx.fling_script = subscript_held_item_raise_crit;
                }
            }

            FLING_EFFECT_TEMP_ACC_UP => {
                self.ctx.fling_script = subscript_held_item_temp_acc_up;
            }

            _ => {}
        }

        if self.ctx.battle_mons[d].move_effects_mask & u::MOVE_EFFECT_EMBARGO != 0 {
            self.ctx.fling_script = 0;
        } else {
            self.ctx.msg_item_temp = self.bmon(battler).held_item as i32;

            if self.ctx.side_effect_type == SIDE_EFFECT_TYPE_NONE && self.ctx.fling_script != 0 {
                let a = self.ctx.attacker as usize;
                self.ctx.self_turn_flags[a].status_flags |= SELF_TURN_FLAG_PLUCK_BERRY;
            }

            self.ctx.msg_battler_temp = self.ctx.defender;
        }

        true
    }

    /// `BattleSystem_UpdateMetronomeCount` (battle_lib.c:6160).
    pub fn battle_system_update_metronome_count(&mut self) {
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        if self.battler_held_item_effect(attacker) == HOLD_EFFECT_BOOST_REPEATED {
            let vol = self.ctx.battle_mons[a].status_volatile;
            if vol & u::VOLATILE_CONDITION_THRASH == 0
                && vol & u::VOLATILE_CONDITION_UPROAR == 0
                && self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN == 0
                && vol & u::VOLATILE_CONDITION_MOVE_LOCKED == 0
            {
                if self.ctx.metronome_move[a] as u32 == self.ctx.move_temp {
                    let turns = self.ctx.battle_mons[a].move_effects_data.metronome_turns();
                    if turns < 10 {
                        self.ctx.battle_mons[a].move_effects_data.set_metronome_turns(turns + 1);
                    }
                } else {
                    self.ctx.battle_mons[a].move_effects_data.set_metronome_turns(0);
                    self.ctx.metronome_move[a] = self.ctx.move_temp as u16;
                }
            }
        } else {
            self.ctx.battle_mons[a].move_effects_data.set_metronome_turns(0);
        }
    }

    /// `BattleSystem_VerifyMetronomeCount` (battle_lib.c:6181).
    pub fn battle_system_verify_metronome_count(&mut self) {
        let attacker = self.ctx.attacker;
        let a = attacker as usize;
        if self.battler_held_item_effect(attacker) == HOLD_EFFECT_BOOST_REPEATED {
            let vol = self.ctx.battle_mons[a].status_volatile;
            let turns = self.ctx.battle_mons[a].move_effects_data.metronome_turns();
            if self.ctx.move_status_flags & u::MOVE_STATUS_NO_EFFECTS != 0
                && self.ctx.metronome_move[a] as u32 == self.ctx.move_temp
                && turns != 0
                && self.ctx.self_turn_flags[a].repeated_move_count() == 0
                && vol & u::VOLATILE_CONDITION_THRASH == 0
                && vol & u::VOLATILE_CONDITION_UPROAR == 0
                && self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN == 0
                && vol & u::VOLATILE_CONDITION_MOVE_LOCKED == 0
            {
                self.ctx.battle_mons[a].move_effects_data.set_metronome_turns(turns - 1);
            }
        } else {
            self.ctx.battle_mons[a].move_effects_data.set_metronome_turns(0);
        }
    }

    /// `Battler_CryModulation` (battle_lib.c:6199). Only picks the sound of a cry.
    pub fn battler_cry_modulation(&mut self, battler: i32, battler_type: i32, encounter: bool) -> i32 {
        let doubles = encounter && (battler_type == BATTLER_TYPE_PLAYER_SIDE_SLOT_1 || battler_type == BATTLER_TYPE_ENEMY_SIDE_SLOT_1);

        let mut cry_mod = POKECRY_NORMAL;
        if doubles {
            // conditional must stay to match, even though it's superfluous
            cry_mod = POKECRY_NORMAL;
        }

        // `HealthBar_Color(u16 curHP, u16 maxHP, ...)`.
        let m = self.bmon(battler);
        let hp_color = health_bar_color(m.cur_hp as u16, m.max_hp as u16, 8 * 6);

        if m.status & u::MON_CONDITION_ANY != 0 || (hp_color != BARCOLOR_MAX && hp_color != BARCOLOR_GREEN) {
            cry_mod = POKECRY_PINCH_NORMAL;
        }

        cry_mod
    }

    /// `Battler_CanPickCommand` (battle_lib.c:6224).
    pub fn battler_can_pick_command(&mut self, battler: i32) -> bool {
        let vol = self.bmon(battler).status_volatile;
        !(vol & u::VOLATILE_CONDITION_RECHARGING != 0
            || vol & u::VOLATILE_CONDITION_THRASH != 0
            || vol & u::VOLATILE_CONDITION_UPROAR != 0
            || vol & u::VOLATILE_CONDITION_MOVE_LOCKED != 0)
    }

    /// `BattleSystem_SetPokemonCatchData` (battle_lib.c:6238).
    pub fn battle_system_set_pokemon_catch_data(&mut self, mon: &mut Pokemon) {
        // `Pokemon_SetCatchData` writes the met location, date, level, ball and the trainer's
        // name, ID and gender, which the party Pokémon port does not cover.
        self.unsupported("BattleSystem_SetPokemonCatchData (Pokemon_SetCatchData)");
    }

    /// `Battler_SubstituteWasHit` (battle_lib.c:6259).
    pub fn battler_substitute_was_hit(&mut self, battler: i32) -> bool {
        self.ctx.self_turn_flags[battler as usize].status_flags as u32 & u::SELF_TURN_FLAG_SUBSTITUTE_HIT != 0
    }

    /// `BattleSystem_TrainerIsOT` (battle_lib.c:6270).
    pub fn battle_system_trainer_is_ot(&mut self) -> bool {
        let tr_info = *self.battle_system_get_trainer_info(BATTLER_US);
        let tr_id = tr_info.id;
        let tr_gender = tr_info.gender as u32;
        let m = self.bmon(self.ctx.attacker);

        tr_id == m.ot_id && tr_gender == m.ot_gender() && char_code_compare_num_chars(&tr_info.name, &m.ot_name, TRAINER_NAME_LEN as u32) == 0
    }

    /// `BattleSystem_PokemonIsOT` (battle_lib.c:6286).
    pub fn battle_system_pokemon_is_ot(&self, mon: &Pokemon) -> bool {
        let tr_info = self.battle_system_get_trainer_info(BATTLER_US);
        let tr_id = tr_info.id;
        let tr_gender = tr_info.gender as u32;

        let mon_ot_name = mon.ot_name();

        tr_id == mon.get_value(self.engine, MON_DATA_OT_ID)
            && tr_gender == mon.get_value(self.engine, MON_DATA_OT_GENDER)
            && char_code_compare_num_chars(&tr_info.name, &mon_ot_name, TRAINER_NAME_LEN as u32) == 0
    }

    /// `BattleSystem_TriggerFormChange` (battle_lib.c:6305).
    pub fn battle_system_trigger_form_change(&mut self, subscript: &mut i32) -> bool {
        let mut result = false;

        let mut i = 0;
        while i < self.battle_system_get_max_battlers() {
            self.ctx.msg_battler_temp = self.ctx.mon_speed_order[i as usize] as i32;
            let b = self.ctx.msg_battler_temp;
            let bi = b as usize;

            if self.ctx.battle_mons[bi].species == SPECIES_CASTFORM as u16 && self.ctx.battle_mons[bi].cur_hp != 0 && self.battler_ability(b) as i32 == ABILITY_FORECAST {
                let (t1, t2) = (self.ctx.battle_mons[bi].type1 as i32, self.ctx.battle_mons[bi].type2 as i32);
                let fcm = self.ctx.field_conditions_mask;
                if self.l2_no_cloud_nine() {
                    let new = if fcm & u::FIELD_CONDITION_CASTFORM == 0 && t1 != TYPE_NORMAL && t2 != TYPE_NORMAL {
                        Some((TYPE_NORMAL, CASTFORM_FORM_NORMAL))
                    } else if fcm & u::FIELD_CONDITION_SUNNY != 0 && t1 != TYPE_FIRE && t2 != TYPE_FIRE {
                        Some((TYPE_FIRE, CASTFORM_FORM_SUNNY))
                    } else if fcm & u::FIELD_CONDITION_RAINING != 0 && t1 != TYPE_WATER && t2 != TYPE_WATER {
                        Some((TYPE_WATER, CASTFORM_FORM_RAINY))
                    } else if fcm & u::FIELD_CONDITION_HAILING != 0 && t1 != TYPE_ICE && t2 != TYPE_ICE {
                        Some((TYPE_ICE, CASTFORM_FORM_SNOWY))
                    } else {
                        None
                    };
                    if let Some((t, form)) = new {
                        let m = &mut self.ctx.battle_mons[bi];
                        m.type1 = t as u8;
                        m.type2 = t as u8;
                        m.set_form_num(form as u32);
                        *subscript = subscript_form_change;
                        result = true;
                        break;
                    }
                } else if t1 != TYPE_NORMAL && t2 != TYPE_NORMAL {
                    let m = &mut self.ctx.battle_mons[bi];
                    m.type1 = TYPE_NORMAL as u8;
                    m.type2 = TYPE_NORMAL as u8;
                    m.set_form_num(CASTFORM_FORM_NORMAL as u32);
                    *subscript = subscript_form_change;
                    result = true;
                    break;
                }
            }

            if self.ctx.battle_mons[bi].species == SPECIES_CHERRIM as u16 && self.ctx.battle_mons[bi].cur_hp != 0 {
                let form = self.ctx.battle_mons[bi].form_num() as i32;
                let fcm = self.ctx.field_conditions_mask;
                if self.l2_no_cloud_nine() {
                    let new = if fcm & u::FIELD_CONDITION_CASTFORM == 0 && form == CHERRIM_FORM_SUNSHINE {
                        Some(CHERRIM_FORM_OVERCAST)
                    } else if fcm & u::FIELD_CONDITION_SUNNY != 0 && form == CHERRIM_FORM_OVERCAST {
                        Some(CHERRIM_FORM_SUNSHINE)
                    } else if fcm & u::FIELD_CONDITION_RAINING != 0 && form == CHERRIM_FORM_SUNSHINE {
                        Some(CHERRIM_FORM_OVERCAST)
                    } else if fcm & u::FIELD_CONDITION_HAILING != 0 && form == CHERRIM_FORM_SUNSHINE {
                        Some(CHERRIM_FORM_OVERCAST)
                    } else {
                        None
                    };
                    if let Some(form) = new {
                        self.ctx.battle_mons[bi].set_form_num(form as u32);
                        *subscript = subscript_form_change;
                        result = true;
                        break;
                    }
                } else if form == 1 {
                    self.ctx.battle_mons[bi].set_form_num(CHERRIM_FORM_OVERCAST as u32);
                    *subscript = subscript_form_change;
                    result = true;
                    break;
                }
            }

            if self.ctx.battle_mons[bi].species == SPECIES_ARCEUS as u16 && self.ctx.battle_mons[bi].cur_hp != 0 && self.battler_ability(b) as i32 == ABILITY_MULTITYPE {
                let held_item = self.ctx.battle_mons[bi].held_item;
                let arceus_form = pokemon_get_arceus_type_of(self.item_load_param(held_item as i32, ITEM_PARAM_HOLD_EFFECT) as u16) as u32;

                if self.ctx.battle_mons[bi].form_num() != arceus_form {
                    self.ctx.battle_mons[bi].set_form_num(arceus_form);
                    *subscript = subscript_form_change;
                    result = true;
                    break;
                }
            }

            if self.ctx.battle_mons[bi].species == SPECIES_GIRATINA as u16
                && self.ctx.battle_mons[bi].cur_hp != 0
                && self.ctx.battle_mons[bi].form_num() as i32 == GIRATINA_FORM_ORIGIN
                && (self.ctx.battle_mons[bi].status_volatile & u::VOLATILE_CONDITION_TRANSFORM != 0
                    || (self.battle_system_get_battle_status_mask() & u::BATTLE_STATUS_DISTORTION == 0 && self.ctx.battle_mons[bi].held_item != ITEM_GRISEOUS_ORB as u16))
            {
                if self.ctx.battle_mons[bi].status_volatile & u::VOLATILE_CONDITION_TRANSFORM != 0 {
                    // Recomputes the stats of a copy of the target's party Pokémon as
                    // Giratina-Altered (Pokemon_SetGiratinaFormByHeldItem, Pokemon_CalcLevelAndStats).
                    self.unsupported("BattleSystem_TriggerFormChange: a transformed Giratina-Origin reverting");
                } else {
                    *subscript = subscript_giratina_form_change;
                    result = true;
                    break;
                }
            }

            i += 1;
        }

        result
    }

    /// `BattleSystem_InitPartyOrder` (battle_lib.c:6465).
    pub fn battle_system_init_party_order(&mut self) {
        for i in 0..self.battle_system_get_max_battlers() {
            for j in 0..MAX_PARTY_SIZE as usize {
                self.ctx.party_order[i as usize][j] = j as u8;
            }

            let slot = self.ctx.selected_party_slot[i as usize] as i32;
            self.battle_system_switch_slots(i, slot);
        }
    }

    /// `BattleSystem_SwitchSlots` (battle_lib.c:6476).
    pub fn battle_system_switch_slots(&mut self, mut battler: i32, party_slot: i32) {
        let target_slot;
        let battle_type = self.battle_system_get_battle_type();

        if (battle_type & u::BATTLE_TYPE_DOUBLES != 0 && battle_type & u::BATTLE_TYPE_2vs2_TAG == 0)
            || (battle_type & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_TYPE_SOLO_ENEMY == 0)
        {
            let t = self.battle_system_get_battler_type(battler) as i32;
            if t == BATTLER_TYPE_PLAYER_SIDE_SLOT_2 || t == BATTLER_TYPE_ENEMY_SIDE_SLOT_2 {
                target_slot = 1;
            } else {
                target_slot = 0;
            }

            battler &= 1;
        } else {
            target_slot = 0;
        }

        let b = battler as usize;
        let mut i = 0;
        while i < MAX_PARTY_SIZE as usize {
            if self.ctx.party_order[b][i] as i32 == party_slot {
                break;
            }
            i += 1;
        }

        if i == MAX_PARTY_SIZE as usize {
            // The C reads and writes partyOrder[battler][6], the next row's first entry.
            self.unsupported("BattleSystem_SwitchSlots: the party slot is not in the party order");
        }

        let tmp = self.ctx.party_order[b][target_slot];
        self.ctx.party_order[b][target_slot] = self.ctx.party_order[b][i];
        self.ctx.party_order[b][i] = tmp;
    }

    /// `BattleSystem_CalcMoveDamage` (battle_lib.c:6601).
    pub fn battle_system_calc_move_damage(&mut self, move_: i32, side_conditions: u32, field_conditions: u32, in_power: u16, in_type: u8, attacker: u8, defender: u8, critical_mul: u8) -> i32 {
        let attacker = attacker as i32;
        let defender = defender as i32;
        let mut damage: i32 = 0;
        let mut stage_divisor: i32 = 0;
        let move_type: u8;
        let move_class: u8;
        let mut move_power: u16;
        let mut attacker_params = DamageCalcParams::default();
        let mut defender_params = DamageCalcParams::default();

        let mut attack_stat = self.battle_mon_get(attacker, BATTLEMON_ATTACK) as u16;
        let mut defense_stat = self.battle_mon_get(defender, BATTLEMON_DEFENSE) as u16;
        let mut sp_attack_stat = self.battle_mon_get(attacker, BATTLEMON_SP_ATTACK) as u16;
        let mut sp_defense_stat = self.battle_mon_get(defender, BATTLEMON_SP_DEFENSE) as u16;
        let mut attack_stage = (self.battle_mon_get(attacker, BATTLEMON_ATTACK_STAGE) - DEFAULT_STAT_STAGE) as i8;
        let mut defense_stage = (self.battle_mon_get(defender, BATTLEMON_DEFENSE_STAGE) - DEFAULT_STAT_STAGE) as i8;
        let mut sp_attack_stage = (self.battle_mon_get(attacker, BATTLEMON_SP_ATTACK_STAGE) - DEFAULT_STAT_STAGE) as i8;
        let mut sp_defense_stage = (self.battle_mon_get(defender, BATTLEMON_SP_DEFENSE_STAGE) - DEFAULT_STAT_STAGE) as i8;
        let attacker_level = self.battle_mon_get(attacker, BATTLEMON_LEVEL) as u8;

        attacker_params.species = self.battle_mon_get(attacker, BATTLEMON_SPECIES) as u16;
        defender_params.species = self.battle_mon_get(defender, BATTLEMON_SPECIES) as u16;
        attacker_params.cur_hp = self.battle_mon_get(attacker, BATTLEMON_CUR_HP) as i16;
        defender_params.cur_hp = self.battle_mon_get(defender, BATTLEMON_CUR_HP) as i16;
        attacker_params.max_hp = self.battle_mon_get(attacker, BATTLEMON_MAX_HP) as u16;
        defender_params.max_hp = self.battle_mon_get(defender, BATTLEMON_MAX_HP) as u16;
        attacker_params.status_mask = self.battle_mon_get(attacker, BATTLEMON_STATUS) as u32;
        defender_params.status_mask = self.battle_mon_get(defender, BATTLEMON_STATUS) as u32;
        attacker_params.ability = self.battler_ability(attacker);
        defender_params.ability = self.battler_ability(defender);
        attacker_params.gender = self.battle_mon_get(attacker, BATTLEMON_GENDER) as u8;
        defender_params.gender = self.battle_mon_get(defender, BATTLEMON_GENDER) as u8;
        attacker_params.type1 = self.battle_mon_get(attacker, BATTLEMON_TYPE_1) as u8;
        defender_params.type1 = self.battle_mon_get(defender, BATTLEMON_TYPE_1) as u8;
        attacker_params.type2 = self.battle_mon_get(attacker, BATTLEMON_TYPE_2) as u8;
        defender_params.type2 = self.battle_mon_get(defender, BATTLEMON_TYPE_2) as u8;

        let mut item_tmp = self.battler_held_item(attacker);
        attacker_params.held_item_effect = self.battle_system_get_item_data(item_tmp, ITEM_PARAM_HOLD_EFFECT);
        attacker_params.held_item_power = self.battle_system_get_item_data(item_tmp, ITEM_PARAM_EFFECT_PARAM);

        item_tmp = self.battler_held_item(defender);
        defender_params.held_item_effect = self.battle_system_get_item_data(item_tmp, ITEM_PARAM_HOLD_EFFECT);
        defender_params.held_item_power = self.battle_system_get_item_data(item_tmp, ITEM_PARAM_EFFECT_PARAM);

        let battle_type = self.battle_system_get_battle_type();
        let md = self.l2_move_data(move_);

        // Assign power; prefer the input power (used by variable-power moves, e.g. Gyro Ball)
        if in_power == 0 {
            move_power = md.power as u16;
        } else {
            move_power = in_power;
        }

        if attacker_params.ability as i32 == ABILITY_NORMALIZE {
            move_type = TYPE_NORMAL as u8;
        } else if in_type as i32 == TYPE_NORMAL {
            move_type = md.type_;
        } else {
            move_type = in_type & 0x3F;
        }
        let move_type_i = move_type as i32;

        // `u16 = u16 * int / int` and the like: computed in int, stored truncated.
        let scale16 = |v: u16, num: i32, den: i32| -> u16 { sdiv((v as i32).wrapping_mul(num), den) as u16 };

        move_power = scale16(move_power, self.ctx.power_mul, 10);

        if self.ctx.battle_mons[attacker as usize].move_effects_mask & u::MOVE_EFFECT_CHARGE != 0 && move_type_i == TYPE_ELECTRIC {
            move_power = move_power.wrapping_mul(2);
        }

        if self.ctx.turn_flags[attacker as usize].helping_hand() != 0 {
            move_power = scale16(move_power, 15, 10);
        }

        if attacker_params.ability as i32 == ABILITY_TECHNICIAN && move_ != MOVE_STRUGGLE && move_power <= 60 {
            move_power = scale16(move_power, 15, 10);
        }

        move_class = md.class;

        if attacker_params.ability as i32 == ABILITY_HUGE_POWER || attacker_params.ability as i32 == ABILITY_PURE_POWER {
            attack_stat = attack_stat.wrapping_mul(2);
        }
        if attacker_params.ability as i32 == ABILITY_SLOW_START
            && self.battle_context_get(BATTLECTX_TOTAL_TURNS, 0).wrapping_sub(self.battle_mon_get(attacker, BATTLEMON_SLOW_START_TURN_NUMBER)) < 5
        {
            attack_stat /= 2;
        }

        for &(item_effect, type_) in S_TYPE_BOOSTING_ITEMS.iter() {
            if attacker_params.held_item_effect == item_effect as i32 && move_type == type_ {
                move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
                break;
            }
        }

        if attacker_params.held_item_effect == HOLD_EFFECT_CHOICE_ATK {
            attack_stat = scale16(attack_stat, 150, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_CHOICE_SPATK {
            sp_attack_stat = scale16(sp_attack_stat, 150, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_LATI_SPECIAL
            && battle_type & u::BATTLE_TYPE_FRONTIER == 0
            && (attacker_params.species as i32 == SPECIES_LATIOS || attacker_params.species as i32 == SPECIES_LATIAS)
        {
            sp_attack_stat = scale16(sp_attack_stat, 150, 100);
        }
        if defender_params.held_item_effect == HOLD_EFFECT_LATI_SPECIAL
            && battle_type & u::BATTLE_TYPE_FRONTIER == 0
            && (defender_params.species as i32 == SPECIES_LATIOS || defender_params.species as i32 == SPECIES_LATIAS)
        {
            sp_defense_stat = scale16(sp_defense_stat, 150, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_CLAMPERL_SPATK && attacker_params.species as i32 == SPECIES_CLAMPERL {
            sp_attack_stat = sp_attack_stat.wrapping_mul(2);
        }
        if defender_params.held_item_effect == HOLD_EFFECT_CLAMPERL_SPDEF && defender_params.species as i32 == SPECIES_CLAMPERL {
            sp_defense_stat = sp_defense_stat.wrapping_mul(2);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_PIKA_SPATK_UP && attacker_params.species as i32 == SPECIES_PIKACHU {
            move_power = move_power.wrapping_mul(2);
        }
        if defender_params.held_item_effect == HOLD_EFFECT_DITTO_DEF_UP && defender_params.species as i32 == SPECIES_DITTO {
            defense_stat = defense_stat.wrapping_mul(2);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_CUBONE_ATK_UP && (attacker_params.species as i32 == SPECIES_CUBONE || attacker_params.species as i32 == SPECIES_MAROWAK) {
            attack_stat = attack_stat.wrapping_mul(2);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_DIALGA_BOOST && (move_type_i == TYPE_DRAGON || move_type_i == TYPE_STEEL) && attacker_params.species as i32 == SPECIES_DIALGA {
            move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_PALKIA_BOOST && (move_type_i == TYPE_DRAGON || move_type_i == TYPE_WATER) && attacker_params.species as i32 == SPECIES_PALKIA {
            move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_GIRATINA_BOOST
            && (move_type_i == TYPE_DRAGON || move_type_i == TYPE_GHOST)
            && self.battle_mon_get(attacker, BATTLEMON_VOLATILE_STATUS) as u32 & u::VOLATILE_CONDITION_TRANSFORM == 0
            && attacker_params.species as i32 == SPECIES_GIRATINA
        {
            move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_POWER_UP_PHYS && move_class as i32 == CLASS_PHYSICAL {
            move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
        }
        if attacker_params.held_item_effect == HOLD_EFFECT_POWER_UP_SPEC && move_class as i32 == CLASS_SPECIAL {
            move_power = scale16(move_power, 100 + attacker_params.held_item_power, 100);
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_THICK_FAT) && (move_type_i == TYPE_FIRE || move_type_i == TYPE_ICE) {
            move_power /= 2;
        }

        if attacker_params.ability as i32 == ABILITY_HUSTLE {
            attack_stat = scale16(attack_stat, 150, 100);
        }
        if attacker_params.ability as i32 == ABILITY_GUTS && attacker_params.status_mask != 0 {
            attack_stat = scale16(attack_stat, 150, 100);
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_MARVEL_SCALE) && defender_params.status_mask != 0 {
            defense_stat = scale16(defense_stat, 150, 100);
        }

        if attacker_params.ability as i32 == ABILITY_PLUS && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_OUR_SIDE, attacker, ABILITY_MINUS) != 0 {
            sp_attack_stat = scale16(sp_attack_stat, 150, 100);
        }
        if attacker_params.ability as i32 == ABILITY_MINUS && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_OUR_SIDE, attacker, ABILITY_PLUS) != 0 {
            sp_attack_stat = scale16(sp_attack_stat, 150, 100);
        }

        if move_type_i == TYPE_ELECTRIC && self.battle_system_any_battlers_with_move_effect(MOVE_EFFECT_MUD_SPORT) {
            move_power /= 2;
        }
        if move_type_i == TYPE_FIRE && self.battle_system_any_battlers_with_move_effect(MOVE_EFFECT_WATER_SPORT) {
            move_power /= 2;
        }

        // `s16 curHP <= u16 maxHP / 3`: both promote to int.
        let pinch = (attacker_params.cur_hp as i32) <= (attacker_params.max_hp as i32 / 3);
        if move_type_i == TYPE_GRASS && attacker_params.ability as i32 == ABILITY_OVERGROW && pinch {
            move_power = scale16(move_power, 150, 100);
        }
        if move_type_i == TYPE_FIRE && attacker_params.ability as i32 == ABILITY_BLAZE && pinch {
            move_power = scale16(move_power, 150, 100);
        }
        if move_type_i == TYPE_WATER && attacker_params.ability as i32 == ABILITY_TORRENT && pinch {
            move_power = scale16(move_power, 150, 100);
        }
        if move_type_i == TYPE_BUG && attacker_params.ability as i32 == ABILITY_SWARM && pinch {
            move_power = scale16(move_power, 150, 100);
        }

        if move_type_i == TYPE_FIRE && self.battler_ignorable_ability(attacker, defender, ABILITY_HEATPROOF) {
            move_power /= 2;
        }
        if move_type_i == TYPE_FIRE && self.battler_ignorable_ability(attacker, defender, ABILITY_DRY_SKIN) {
            move_power = scale16(move_power, 125, 100);
        }

        // `s8 *= 2`: computed in int, stored truncated.
        let clamp_stage = |s: i8| -> i8 {
            let mut s = (s as i32 * 2) as i8;
            if (s as i32) < MIN_STAT_STAGE - DEFAULT_STAT_STAGE {
                s = (MIN_STAT_STAGE - DEFAULT_STAT_STAGE) as i8;
            }
            if (s as i32) > MAX_STAT_STAGE - DEFAULT_STAT_STAGE {
                s = (MAX_STAT_STAGE - DEFAULT_STAT_STAGE) as i8;
            }
            s
        };

        if attacker_params.ability as i32 == ABILITY_SIMPLE {
            attack_stage = clamp_stage(attack_stage);
            sp_attack_stage = clamp_stage(sp_attack_stage);
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_SIMPLE) {
            defense_stage = clamp_stage(defense_stage);
            sp_defense_stage = clamp_stage(sp_defense_stage);
        }

        if self.battler_ignorable_ability(attacker, defender, ABILITY_UNAWARE) {
            attack_stage = 0;
            sp_attack_stage = 0;
        }

        if attacker_params.ability as i32 == ABILITY_UNAWARE {
            defense_stage = 0;
            sp_defense_stage = 0;
        }

        attack_stage = attack_stage.wrapping_add(DEFAULT_STAT_STAGE as i8);
        defense_stage = defense_stage.wrapping_add(DEFAULT_STAT_STAGE as i8);
        sp_attack_stage = sp_attack_stage.wrapping_add(DEFAULT_STAT_STAGE as i8);
        sp_defense_stage = sp_defense_stage.wrapping_add(DEFAULT_STAT_STAGE as i8);

        if attacker_params.ability as i32 == ABILITY_RIVALRY
            && attacker_params.gender == defender_params.gender
            && attacker_params.gender as i32 != GENDER_NONE
            && defender_params.gender as i32 != GENDER_NONE
        {
            move_power = scale16(move_power, 125, 100);
        }
        if attacker_params.ability as i32 == ABILITY_RIVALRY
            && attacker_params.gender != defender_params.gender
            && attacker_params.gender as i32 != GENDER_NONE
            && defender_params.gender as i32 != GENDER_NONE
        {
            move_power = scale16(move_power, 75, 100);
        }

        for &m in S_PUNCHING_MOVES.iter() {
            if m as i32 == move_ && attacker_params.ability as i32 == ABILITY_IRON_FIST {
                move_power = scale16(move_power, 12, 10);
                break;
            }
        }

        if self.l2_no_cloud_nine() {
            if field_conditions & u::FIELD_CONDITION_SUNNY != 0 && attacker_params.ability as i32 == ABILITY_SOLAR_POWER {
                sp_attack_stat = scale16(sp_attack_stat, 15, 10);
            }

            if field_conditions & u::FIELD_CONDITION_SANDSTORM != 0 && (defender_params.type1 as i32 == TYPE_ROCK || defender_params.type2 as i32 == TYPE_ROCK) {
                sp_defense_stat = scale16(sp_defense_stat, 15, 10);
            }

            if field_conditions & u::FIELD_CONDITION_SUNNY != 0 && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_OUR_SIDE, attacker, ABILITY_FLOWER_GIFT) != 0 {
                attack_stat = scale16(attack_stat, 15, 10);
            }

            if field_conditions & u::FIELD_CONDITION_SUNNY != 0
                && self.battler_ability(attacker) as i32 != ABILITY_MOLD_BREAKER
                && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS_OUR_SIDE, defender, ABILITY_FLOWER_GIFT) != 0
            {
                sp_defense_stat = scale16(sp_defense_stat, 15, 10);
            }
        }

        if md.effect as i32 == BATTLE_EFFECT_HALVE_DEFENSE {
            defense_stat /= 2;
        }

        let boost = |stage: i8| -> (i32, i32) {
            if !(0..13).contains(&stage) {
                unsupported_here("BattleSystem_CalcMoveDamage: a stat stage outside sStatStageBoosts");
            }
            let (n, d) = S_STAT_STAGE_BOOSTS[stage as usize];
            (n as i32, d as i32)
        };

        if move_class as i32 == CLASS_PHYSICAL {
            if critical_mul > 1 {
                if attack_stage as i32 > DEFAULT_STAT_STAGE {
                    let (n, d) = boost(attack_stage);
                    damage = (attack_stat as i32).wrapping_mul(n);
                    damage = sdiv(damage, d);
                } else {
                    damage = attack_stat as i32;
                }
            } else {
                let (n, d) = boost(attack_stage);
                damage = (attack_stat as i32).wrapping_mul(n);
                damage = sdiv(damage, d);
            }

            damage = damage.wrapping_mul(move_power as i32);
            damage = damage.wrapping_mul(attacker_level as i32 * 2 / 5 + 2);

            if critical_mul > 1 {
                if (defense_stage as i32) < DEFAULT_STAT_STAGE {
                    let (n, d) = boost(defense_stage);
                    stage_divisor = (defense_stat as i32).wrapping_mul(n);
                    stage_divisor = sdiv(stage_divisor, d);
                } else {
                    stage_divisor = defense_stat as i32;
                }
            } else {
                let (n, d) = boost(defense_stage);
                stage_divisor = (defense_stat as i32).wrapping_mul(n);
                stage_divisor = sdiv(stage_divisor, d);
            }

            damage = sdiv(damage, stage_divisor);
            damage /= 50;

            if attacker_params.status_mask & u::MON_CONDITION_BURN != 0 && attacker_params.ability as i32 != ABILITY_GUTS {
                damage /= 2;
            }

            if side_conditions & u::SIDE_CONDITION_REFLECT != 0 && critical_mul == 1 && md.effect as i32 != BATTLE_EFFECT_REMOVE_SCREENS {
                if battle_type & u::BATTLE_TYPE_DOUBLES != 0 && self.battle_system_count_alive_battlers(true, defender) == 2 {
                    damage = damage.wrapping_mul(2) / 3;
                } else {
                    damage /= 2;
                }
            }
        } else if move_class as i32 == CLASS_SPECIAL {
            if critical_mul > 1 {
                if sp_attack_stage as i32 > DEFAULT_STAT_STAGE {
                    let (n, d) = boost(sp_attack_stage);
                    damage = (sp_attack_stat as i32).wrapping_mul(n);
                    damage = sdiv(damage, d);
                } else {
                    damage = sp_attack_stat as i32;
                }
            } else {
                let (n, d) = boost(sp_attack_stage);
                damage = (sp_attack_stat as i32).wrapping_mul(n);
                damage = sdiv(damage, d);
            }

            damage = damage.wrapping_mul(move_power as i32);
            damage = damage.wrapping_mul(attacker_level as i32 * 2 / 5 + 2);

            if critical_mul > 1 {
                if (sp_defense_stage as i32) < DEFAULT_STAT_STAGE {
                    let (n, d) = boost(sp_defense_stage);
                    stage_divisor = (sp_defense_stat as i32).wrapping_mul(n);
                    stage_divisor = sdiv(stage_divisor, d);
                } else {
                    stage_divisor = sp_defense_stat as i32;
                }
            } else {
                let (n, d) = boost(sp_defense_stage);
                stage_divisor = (sp_defense_stat as i32).wrapping_mul(n);
                stage_divisor = sdiv(stage_divisor, d);
            }

            damage = sdiv(damage, stage_divisor);
            damage /= 50;

            if side_conditions & u::SIDE_CONDITION_LIGHT_SCREEN != 0 && critical_mul == 1 && md.effect as i32 != BATTLE_EFFECT_REMOVE_SCREENS {
                if battle_type & u::BATTLE_TYPE_DOUBLES != 0 && self.battle_system_count_alive_battlers(true, defender) == 2 {
                    damage = damage.wrapping_mul(2) / 3;
                } else {
                    damage /= 2;
                }
            }
        }

        if battle_type & u::BATTLE_TYPE_DOUBLES != 0 && md.range as i32 == RANGE_ADJACENT_OPPONENTS && self.battle_system_count_alive_battlers(true, defender) == 2 {
            damage = damage.wrapping_mul(3) / 4;
        }
        if battle_type & u::BATTLE_TYPE_DOUBLES != 0 && md.range as i32 == RANGE_ALL_ADJACENT && self.battle_system_count_alive_battlers(false, defender) >= 2 {
            damage = damage.wrapping_mul(3) / 4;
        }

        if self.l2_no_cloud_nine() {
            if field_conditions & u::FIELD_CONDITION_RAINING != 0 {
                match move_type_i {
                    TYPE_FIRE => damage /= 2,
                    TYPE_WATER => damage = damage.wrapping_mul(15) / 10,
                    _ => {}
                }
            }

            if field_conditions & u::FIELD_CONDITION_SOLAR_DOWN != 0 && move_ == MOVE_SOLAR_BEAM {
                damage /= 2;
            }

            if field_conditions & u::FIELD_CONDITION_SUNNY != 0 {
                match move_type_i {
                    TYPE_FIRE => damage = damage.wrapping_mul(15) / 10,
                    TYPE_WATER => damage /= 2,
                    _ => {}
                }
            }
        }

        if self.battle_mon_get(attacker, BATTLEMON_FLASH_FIRE) != 0 && move_type_i == TYPE_FIRE {
            damage = damage.wrapping_mul(15) / 10;
        }

        damage.wrapping_add(2)
    }

    /// `BattleSystem_CalcDamageVariance` (battle_lib.c:7081).
    pub fn battle_system_calc_damage_variance(&mut self, mut damage: i32) -> i32 {
        if damage != 0 {
            damage = damage.wrapping_mul(100 - (self.rand_next("BattleSystem_CalcDamageVariance") % 16) as i32);
            damage /= 100;

            // Always deal at least 1 damage
            if damage == 0 {
                damage = 1;
            }
        }

        damage
    }

    /// `BattleSystem_CalcCriticalMulti` (battle_lib.c:7105).
    pub fn battle_system_calc_critical_multi(&mut self, attacker: i32, defender: i32, critical_stage: i32, side_conditions: u32) -> i32 {
        let mut critical_mul = 1;

        let item = self.battler_held_item(attacker);
        let item_effect = self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT);
        let attacker_species = self.ctx.battle_mons[attacker as usize].species;
        let attacker_vol_status = self.ctx.battle_mons[attacker as usize].status_volatile;
        let defender_move_effects = self.ctx.battle_mons[defender as usize].move_effects_mask;
        let attacker_ability = self.ctx.battle_mons[attacker as usize].ability as i32;
        let mut effective_crit_stage: u16 = ((attacker_vol_status & u::VOLATILE_CONDITION_FOCUS_ENERGY != 0) as i32 * 2
            + (item_effect == HOLD_EFFECT_CRITRATE_UP) as i32
            + critical_stage
            + (attacker_ability == ABILITY_SUPER_LUCK) as i32
            + 2 * (item_effect == HOLD_EFFECT_CHANSEY_CRITRATE_UP && attacker_species as i32 == SPECIES_CHANSEY) as i32
            + 2 * (item_effect == HOLD_EFFECT_FARFETCHD_CRITRATE_UP && attacker_species as i32 == SPECIES_FARFETCHD) as i32) as u16;

        if effective_crit_stage > 4 {
            effective_crit_stage = 4;
        }

        if self.rand_next("BattleSystem_CalcCriticalMulti") % S_CRITICAL_STAGE_RATES[effective_crit_stage as usize] as u16 == 0
            && !self.battler_ignorable_ability(attacker, defender, ABILITY_BATTLE_ARMOR)
            && !self.battler_ignorable_ability(attacker, defender, ABILITY_SHELL_ARMOR)
            && side_conditions & u::SIDE_CONDITION_LUCKY_CHANT == 0
            && defender_move_effects & u::MOVE_EFFECT_NO_CRITICAL == 0
        {
            critical_mul = 2;
        }

        if critical_mul == 2 && self.battler_ability(attacker) as i32 == ABILITY_SNIPER {
            critical_mul = 3;
        }

        critical_mul
    }

    /// `Move_CanBeMimicked` (battle_lib.c:7182).
    pub fn move_can_be_mimicked(&mut self, move_: u16) -> bool {
        let mut i = 0;
        while S_CANNOT_METRONOME_MOVES[i] != FORBIDDEN_BY_MIMIC_DELIM {
            if S_CANNOT_METRONOME_MOVES[i] == move_ {
                break;
            }
            i += 1;
        }

        S_CANNOT_METRONOME_MOVES[i] == FORBIDDEN_BY_MIMIC_DELIM
    }

    /// `Move_CanBeMetronomed` (battle_lib.c:7194).
    pub fn move_can_be_metronomed(&mut self, battler: i32, move_: u16) -> bool {
        let mut i = 0;

        if self.move_fails_in_high_gravity(battler, move_ as i32) || self.move_heal_blocked(battler, move_ as i32) {
            return false;
        }

        while S_CANNOT_METRONOME_MOVES[i] != FORBIDDEN_BY_METRONOME_DELIM {
            if S_CANNOT_METRONOME_MOVES[i] == move_ {
                break;
            }
            i += 1;
        }

        S_CANNOT_METRONOME_MOVES[i] == FORBIDDEN_BY_METRONOME_DELIM
    }

    /// `Move_CanBeEncored` (battle_lib.c:7221).
    pub fn move_can_be_encored(&mut self, move_: u16) -> bool {
        let effect = self.l2_move_data(move_ as i32).effect;
        !S_CANNOT_ENCORE_MOVES.iter().any(|&m| self.l2_move_data(m as i32).effect == effect)
    }

    /// `Move_MeFirstCanCopy` (battle_lib.c:7242).
    pub fn move_me_first_can_copy(&mut self, move_: u16) -> bool {
        let effect = self.l2_move_data(move_ as i32).effect;
        !S_CANNOT_ME_FIRST_MOVES.iter().any(|&m| self.l2_move_data(m as i32).effect == effect)
    }

    /// `BattleSystem_GetItemData` (battle_lib.c:7254).
    pub fn battle_system_get_item_data(&mut self, item: u16, param_id: i32) -> i32 {
        crate::rom::item_get(self.engine.item_record(item as i32), param_id)
    }

    /// `BattleSystem_SideToBattler` (battle_lib.c:7262).
    pub fn battle_system_side_to_battler(&mut self, side: i32) -> i32 {
        let max_battlers = self.battle_system_get_max_battlers();

        let mut battler = 0;
        while battler < max_battlers {
            if self.battle_system_get_battler_side(battler) as i32 == side {
                break;
            }
            battler += 1;
        }

        battler
    }

    /// `BattleSystem_SortMonActionOrder` (battle_lib.c:7276).
    pub fn battle_system_sort_mon_action_order(&mut self) {
        let max_battlers = self.battle_system_get_max_battlers();

        for i in 0..max_battlers - 1 {
            for j in i + 1..max_battlers {
                let battler1 = self.ctx.battler_action_order[i as usize] as i32;
                let battler2 = self.ctx.battler_action_order[j as usize] as i32;

                let c1 = self.ctx.battler_actions[battler1 as usize][BATTLE_ACTION_SELECTED_COMMAND as usize];
                let c2 = self.ctx.battler_actions[battler2 as usize][BATTLE_ACTION_SELECTED_COMMAND as usize];
                if c1 == c2 {
                    let ignore_quick_claw = c1 != PLAYER_INPUT_FIGHT as u32;

                    if self.battle_system_compare_battler_speed(battler1, battler2, ignore_quick_claw) != 0 {
                        self.ctx.battler_action_order[i as usize] = battler2 as u8;
                        self.ctx.battler_action_order[j as usize] = battler1 as u8;
                    }
                }
            }
        }
    }

    /// `BattleSystem_ShouldShowStatusEffect` (battle_lib.c:7317).
    pub fn battle_system_should_show_status_effect(&mut self, battler: i32, status: i32) -> bool {
        let m = self.bmon(battler);
        if m.status_volatile & u::VOLATILE_CONDITION_SUBSTITUTE != 0 || m.move_effects_mask & u::MOVE_EFFECT_SEMI_INVULNERABLE != 0 {
            S_EFFECTS_ALWAYS_SHOWN.contains(&status)
        } else {
            true
        }
    }

    /// `BattleSystem_TriggerHeldItemOnPivotMove` (battle_lib.c:7336).
    pub fn battle_system_trigger_held_item_on_pivot_move(&mut self, subscript: &mut i32) -> bool {
        let mut result = false;
        let attacker = self.ctx.attacker;
        let defender = self.ctx.defender;
        let attacker_item_effect = self.battler_held_item_effect(attacker);
        let attacker_item_power = self.battler_held_item_power(attacker, ITEM_POWER_CHECK_ALL);
        let defender_item_effect = self.battler_held_item_effect(defender);
        let defender_item_power = self.battler_held_item_power(defender, ITEM_POWER_CHECK_ALL);
        let attacking_side = self.battle_system_get_battler_side(attacker) as usize;
        let a = attacker as usize;

        if attacker_item_effect == HOLD_EFFECT_HP_RESTORE_ON_DMG
            && self.ctx.battle_status_mask & u::SYSCTL_MOVE_HIT != 0
            && self.ctx.self_turn_flags[a].shell_bell_damage_dealt != 0
            && attacker != defender
            && (self.ctx.battle_mons[a].cur_hp as u32) < self.ctx.battle_mons[a].max_hp
            && self.ctx.battle_mons[a].cur_hp != 0
        {
            let dealt = self.ctx.self_turn_flags[a].shell_bell_damage_dealt;
            self.ctx.hp_calc_temp = self.battle_system_divide(dealt.wrapping_neg(), attacker_item_power);
            self.ctx.msg_battler_temp = attacker;
            *subscript = subscript_restore_a_little_hp;
            result = true;
        }

        if attacker_item_effect == HOLD_EFFECT_HP_DRAIN_ON_ATK
            && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
            && self.ctx.battle_status_mask & u::SYSCTL_MOVE_HIT != 0
            && self.l2_current_move_data().class as i32 != CLASS_STATUS
            && self.ctx.battle_mons[a].cur_hp != 0
        {
            let max_hp = self.ctx.battle_mons[a].max_hp;
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, 10);
            self.ctx.msg_battler_temp = attacker;
            *subscript = subscript_lose_hp_from_item;
            result = true;
        }

        if defender_item_effect == HOLD_EFFECT_RECOIL_PHYSICAL
            && self.ctx.battle_mons[a].cur_hp != 0
            && self.battler_ability(attacker) as i32 != ABILITY_MAGIC_GUARD
            && self.ctx.self_turn_flags[defender as usize].physical_damage_taken != 0
        {
            let max_hp = self.ctx.battle_mons[a].max_hp;
            self.ctx.hp_calc_temp = self.battle_system_divide(max_hp.wrapping_neg() as i32, defender_item_power);
            *subscript = subscript_held_item_recoil_when_hit;
            result = true;
        }

        if defender_item_effect == HOLD_EFFECT_DMG_USER_CONTACT_XFR
            && self.ctx.battle_mons[a].cur_hp != 0
            && self.ctx.battle_mons[a].held_item == ITEM_NONE as u16
            && self.ctx.side_conditions[attacking_side].knocked_off_items_mask() & flag_index(self.ctx.selected_party_slot[a] as i32) == 0
            && self.took_damage(defender)
            && self.l2_current_move_data().flags as u32 & u::MOVE_FLAG_MAKES_CONTACT != 0
        {
            *subscript = subscript_transfer_sticky_barb;
            result = true;
        }

        result
    }

    /// `BattleSystem_DecPPForPressure` (battle_lib.c:7390).
    pub fn battle_system_dec_pp_for_pressure(&mut self, attacker: i32, defender: i32) {
        if defender != BATTLER_NONE && self.battler_ability(defender) as i32 == ABILITY_PRESSURE {
            let slot = self.ctx.move_slot[attacker as usize] as usize;
            if slot >= 4 {
                // ppCur[moveSlot] past the array (ppUps, level, ...).
                self.unsupported("BattleSystem_DecPPForPressure: a move slot past ppCur");
            }
            let pp = &mut self.ctx.battle_mons[attacker as usize].pp_cur[slot];
            if *pp != 0 {
                *pp -= 1;
            }
        }
    }

    /// `BattleSystem_IsRecordingStopped` (battle_lib.c:7399).
    pub fn battle_system_is_recording_stopped(&mut self) -> bool {
        if self.battle_system_get_recording_stopped() != 0 {
            self.ctx.command = BATTLE_CONTROL_SCREEN_WIPE;
            return true;
        }

        false
    }

    /// `BattleContext_Get` (battle_lib.c:7409).
    pub fn battle_context_get(&mut self, param_id: i32, battler: i32) -> i32 {
        let b = battler as usize;
        match param_id {
            BATTLECTX_SIDE_CONDITIONS_MASK => {
                let side = self.battle_system_get_battler_side(battler) as usize;
                self.ctx.side_conditions_mask[side] as i32
            }
            BATTLECTX_SIDE_MIST_TURNS => {
                let side = self.battle_system_get_battler_side(battler) as usize;
                self.ctx.side_conditions[side].mist_turns() as i32
            }
            BATTLECTX_SELECTED_PARTY_SLOT => self.ctx.selected_party_slot[b] as i32,
            BATTLECTX_TOTAL_TURNS => self.ctx.total_turns,
            BATTLECTX_LEVEL_UP_MONS => self.ctx.level_up_mons as i32,
            BATTLECTX_SAFARI_ESCAPE_COUNT => self.ctx.safari_escape_count as i32,
            BATTLECTX_TOTAL_FAINTED_FOR => self.ctx.total_fainted[b],
            BATTLECTX_TOTAL_DAMAGE_FOR => self.ctx.total_damage[b],
            BATTLECTX_ACTION_FOR => self.ctx.battler_actions[b][BATTLE_ACTION_PICK_COMMAND as usize] as i32,
            BATTLECTX_AICTX_DEFENDER => self.ctx.ai_context.defender as i32,
            BATTLECTX_SWITCHING_MASK => self.ctx.battlers_switching_mask as i32,
            BATTLECTX_AICTX_SELECTED_TARGET => self.ctx.ai_context.selected_target[b] as i32,
            BATTLECTX_ACTION_TEMP_FOR => self.ctx.battler_actions[b][BATTLE_ACTION_TEMP_VALUE as usize] as i32,
            BATTLECTX_CONTROL_COMMAND => self.ctx.command,
            BATTLECTX_NEXT_CONTROL_COMMAND => self.ctx.command_next,
            // GF_ASSERT(FALSE)
            _ => 0,
        }
    }

    /// `BattleContext_Set` (battle_lib.c:7465).
    pub fn battle_context_set(&mut self, param_id: i32, battler: i32, val: i32) {
        let b = battler as usize;
        match param_id {
            BATTLECTX_SIDE_CONDITIONS_MASK => {
                let side = self.battle_system_get_battler_side(battler) as usize;
                self.ctx.side_conditions_mask[side] = val as u32;
            }
            BATTLECTX_SIDE_MIST_TURNS => {
                let side = self.battle_system_get_battler_side(battler) as usize;
                self.ctx.side_conditions[side].set_mist_turns(val as u32);
            }
            BATTLECTX_SELECTED_PARTY_SLOT => self.ctx.selected_party_slot[b] = val as u8,
            BATTLECTX_TOTAL_TURNS => self.ctx.total_turns = val,
            BATTLECTX_AICTX_DEFENDER => self.ctx.ai_context.defender = val as u8,
            BATTLECTX_AICTX_SELECTED_TARGET => self.ctx.ai_context.selected_target[b] = val as u8,
            // GF_ASSERT(FALSE)
            _ => {}
        }
    }

    /// `MapSideEffectToSubscript` (battle_lib.c:7511).
    pub(crate) fn map_side_effect_to_subscript(&mut self, type_: i32, effect: u32) -> i32 {
        self.ctx.side_effect_type = type_;
        self.ctx.side_effect_param = (effect & u::MOVE_SIDE_EFFECT_SUBSCRIPT_POINTER) as i32;
        self.ctx.side_effect_flags = (effect & u::MOVE_SIDE_EFFECT_FLAGS) as i32;

        if effect & u::MOVE_SIDE_EFFECT_TO_ATTACKER != 0 {
            self.ctx.side_effect_mon = self.ctx.attacker;
        } else if effect & u::MOVE_SIDE_EFFECT_TO_DEFENDER != 0 {
            self.ctx.side_effect_mon = self.ctx.defender;
        } else if effect & u::MOVE_SIDE_EFFECT_ON_HIT != 0 || effect & u::MOVE_SIDE_EFFECT_CHECK_HP != 0 {
            self.ctx.side_effect_mon = 0;
        }

        let idx = (effect & u::MOVE_SIDE_EFFECT_SUBSCRIPT_POINTER) as usize;
        if idx >= S_SIDE_EFFECT_SUBSCRIPTS.len() {
            // GF_ASSERT, then a read past sSideEffectSubscripts.
            self.unsupported("MapSideEffectToSubscript: a side effect past sSideEffectSubscripts");
        }

        S_SIDE_EFFECT_SUBSCRIPTS[idx]
    }

    /// `ApplyTypeMultiplier` (battle_lib.c:7542).
    pub(crate) fn apply_type_multiplier(&mut self, attacker: i32, mul: i32, mut damage: i32, update: bool, move_status: &mut u32) -> i32 {
        if self.ctx.battle_status_mask & u::SYSCTL_IGNORE_TYPE_CHECKS == 0 && self.ctx.battle_status_mask & u::SYSCTL_IGNORE_IMMUNITIES == 0 && damage != 0 {
            damage = self.battle_system_divide(damage.wrapping_mul(mul), 10);
        }

        match mul {
            TYPE_MULTI_IMMUNE => {
                *move_status |= u::MOVE_STATUS_INEFFECTIVE;
                *move_status &= !u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                *move_status &= !u::MOVE_STATUS_SUPER_EFFECTIVE;
            }

            TYPE_MULTI_NOT_VERY_EFF => {
                if update {
                    if *move_status & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                        *move_status &= !u::MOVE_STATUS_SUPER_EFFECTIVE;
                    } else {
                        *move_status |= u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                    }
                }
            }

            TYPE_MULTI_SUPER_EFF => {
                if update {
                    if *move_status & u::MOVE_STATUS_NOT_VERY_EFFECTIVE != 0 {
                        *move_status &= !u::MOVE_STATUS_NOT_VERY_EFFECTIVE;
                    } else {
                        *move_status |= u::MOVE_STATUS_SUPER_EFFECTIVE;
                    }
                }
            }

            _ => {}
        }

        damage
    }

    /// `MoveIsOnDamagingTurn` (battle_lib.c:7588).
    pub(crate) fn move_is_on_damaging_turn(&mut self, move_: i32) -> bool {
        match self.l2_move_data(move_).effect as i32 {
            BATTLE_EFFECT_BIDE
            | BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT
            | BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT_FLINCH
            | BATTLE_EFFECT_CHARGE_TURN_DEF_UP
            | BATTLE_EFFECT_SKIP_CHARGE_TURN_IN_SUN
            | BATTLE_EFFECT_FLY
            | BATTLE_EFFECT_DIVE
            | BATTLE_EFFECT_DIG
            | BATTLE_EFFECT_BOUNCE
            // BUG: Fire Fang Always Bypasses Wonder Guard (see docs/bugs_and_glitches.md)
            | BATTLE_EFFECT_FLINCH_BURN_HIT => {
                // The C returns the mask bit itself (a BOOL that may be other than 1).
                self.ctx.battle_status_mask & u::SYSCTL_LAST_OF_MULTI_TURN != 0
            }
            _ => true,
        }
    }

    /// `Battler_MonType` (battle_lib.c:7618).
    pub(crate) fn battler_mon_type(&mut self, battler: i32, param_id: i32) -> u8 {
        let b = battler as usize;
        let mut type_: u8 = if param_id == BATTLEMON_TYPE_1 {
            self.ctx.battle_mons[b].type1
        } else if param_id == BATTLEMON_TYPE_2 {
            self.ctx.battle_mons[b].type2
        } else {
            // GF_ASSERT(FALSE), then `type` uninitialised.
            self.unsupported(format!("Battler_MonType with param {param_id}"));
        };

        if self.ctx.battle_mons[b].species == SPECIES_ARCEUS as u16 && self.ctx.battle_mons[b].ability as i32 == ABILITY_MULTITYPE {
            let held_item = self.ctx.battle_mons[b].held_item;
            type_ = judgment_type(self.battle_system_get_item_data(held_item, ITEM_PARAM_HOLD_EFFECT)) as u8;
        }

        type_
    }

    /// `BattleAI_ClearKnownMoves` (battle_lib.c:7711).
    pub(crate) fn battle_ai_clear_known_moves(&mut self, battler: u8) {
        for i in 0..LEARNED_MOVES_MAX as usize {
            self.ctx.ai_context.battler_moves[battler as usize][i] = MOVE_NONE as u16;
        }
    }

    /// `BattleAI_ClearKnownAbility` (battle_lib.c:7724).
    pub(crate) fn battle_ai_clear_known_ability(&mut self, battler: u8) {
        self.ctx.ai_context.battler_abilities[battler as usize] = ABILITY_NONE as u8;
    }

    /// `BattleAI_ClearKnownItem` (battle_lib.c:7735).
    pub(crate) fn battle_ai_clear_known_item(&mut self, battler: u8) {
        self.ctx.ai_context.battler_held_items[battler as usize] = ITEM_NONE as u16;
    }

    /// `ChooseTraceTarget` (battle_lib.c:7750).
    pub(crate) fn choose_trace_target(&mut self, defender1: i32, defender2: i32) -> i32 {
        let mut trace = BATTLER_NONE;
        let d1 = self.ctx.battle_mons[defender1 as usize];
        let d2 = self.ctx.battle_mons[defender2 as usize];
        let (a1, a2) = (d1.ability as i32, d2.ability as i32);

        if a1 != ABILITY_FORECAST
            && a1 != ABILITY_TRACE
            && a1 != ABILITY_MULTITYPE
            && d1.cur_hp != 0
            && d2.cur_hp != 0
            && a2 != ABILITY_FORECAST
            && a2 != ABILITY_TRACE
            && a2 != ABILITY_MULTITYPE
        {
            // Both targets are eligible; choose randomly
            if self.rand_next("ChooseTraceTarget") & 1 != 0 {
                trace = defender2;
            } else {
                trace = defender1;
            }
        } else if a1 != ABILITY_FORECAST && a1 != ABILITY_TRACE && d1.cur_hp != 0 && a1 != ABILITY_MULTITYPE {
            trace = defender1;
        } else if a2 != ABILITY_FORECAST && a2 != ABILITY_TRACE && d2.cur_hp != 0 && a2 != ABILITY_MULTITYPE {
            trace = defender2;
        }

        trace
    }

    /// `MoveCannotTriggerAnticipation` (battle_lib.c:7792).
    pub(crate) fn move_cannot_trigger_anticipation(&mut self, move_: i32) -> bool {
        let effect = self.l2_move_data(move_).effect;
        S_MOVES_CANNOT_TRIGGER_ANTICIPATION.contains(&effect)
    }

    /// `CalcMoveType` (battle_lib.c:7815). `item` is a battler (the C misnames it).
    pub(crate) fn calc_move_type(&mut self, item: i32, move_: i32) -> i32 {
        let mut type_: Option<i32> = None;

        match move_ {
            MOVE_NATURAL_GIFT => {
                type_ = Some(self.battler_natural_gift_type(item));
            }

            MOVE_JUDGMENT => {
                type_ = Some(judgment_type(self.battler_held_item_effect(item)));
            }

            MOVE_HIDDEN_POWER => {
                let m = self.bmon(item);
                let mut t = ((m.hp_iv() & 1) >> 0) | ((m.attack_iv() & 1) << 1) | ((m.defense_iv() & 1) << 2) | ((m.speed_iv() & 1) << 3) | ((m.sp_attack_iv() & 1) << 4) | ((m.sp_defense_iv() & 1) << 5);
                let mut t = (t as i32 * 15 / 63) + 1;

                if t >= TYPE_MYSTERY {
                    t += 1;
                }
                type_ = Some(t);
            }

            MOVE_WEATHER_BALL => {
                if self.l2_no_cloud_nine() && self.ctx.field_conditions_mask & u::FIELD_CONDITION_WEATHER != 0 {
                    let fcm = self.ctx.field_conditions_mask;
                    if fcm & u::FIELD_CONDITION_RAINING != 0 {
                        type_ = Some(TYPE_WATER);
                    }
                    if fcm & u::FIELD_CONDITION_SANDSTORM != 0 {
                        type_ = Some(TYPE_ROCK);
                    }
                    if fcm & u::FIELD_CONDITION_SUNNY != 0 {
                        type_ = Some(TYPE_FIRE);
                    }
                    if fcm & u::FIELD_CONDITION_HAILING != 0 {
                        type_ = Some(TYPE_ICE);
                    }
                }
            }

            _ => {
                type_ = Some(TYPE_NORMAL);
            }
        }

        match type_ {
            Some(t) => t,
            None => self.unsupported("CalcMoveType: Weather Ball without weather returns an uninitialised type"),
        }
    }

    /// `BattleAI_PostKOSwitchIn` (battle_lib.c:7923).
    pub fn battle_ai_post_ko_switch_in(&mut self, battler: i32) -> i32 {
        let mut i: i32;
        let mut picked: u8 = 6;
        // `score` is a u8 declared without a value and kept from stage 1 into stage 2 (stage 2
        // compares it before setting it when a move is skipped). A mon stage 2 looks at was
        // looked at by stage 1, which set `score`, so it is set by then.
        // BUG: Post-KO Switch-In AI Scoring Overflow (see docs/bugs_and_glitches.md)
        let mut score: Option<u8> = None;
        let mut max_score: u8;

        let slot1 = battler as u8;
        let slot2: u8 = if self.battle_system_get_battle_type() & u::BATTLE_TYPE_TAG != 0 || self.battle_system_get_battle_type() & u::BATTLE_TYPE_2vs2 != 0 {
            slot1
        } else {
            self.battle_system_get_partner(battler) as u8
        };

        let defender = self.battle_system_random_opponent(battler) as u8;
        let party_size = self.battle_system_get_party_count(battler);
        let mut battlers_disregarded: u8 = 0;

        let eligible = |b: &Battle, i: i32| -> bool {
            let species = b.party_mon_get(battler, i, MON_DATA_SPECIES_OR_EGG) as u16;
            species as i32 != SPECIES_NONE
                && species as i32 != SPECIES_EGG
                && b.party_mon_get(battler, i, MON_DATA_HP) != 0
        };
        let not_in_battle = |b: &Battle, i: i32| -> bool {
            b.ctx.selected_party_slot[slot1 as usize] as i32 != i
                && b.ctx.selected_party_slot[slot2 as usize] as i32 != i
                && i != b.ctx.ai_switched_party_slot[slot1 as usize] as i32
                && i != b.ctx.ai_switched_party_slot[slot2 as usize] as i32
        };

        // Stage 1: Loop through all the party slots and find the one with the most favorable
        // offensive type-matchup against the chosen defender which also has a super-effective
        // move against that defender. Choose the Pokemon with the highest such score, breaking
        // ties by party-order. If no such Pokemon exists, proceed to Stage 2.
        //
        // Mono-type Pokemon are regarded as being dual-type of the same type.
        while battlers_disregarded != 0x3F {
            max_score = 0;
            picked = 6;

            i = 0;
            while i < party_size {
                if eligible(self, i) && battlers_disregarded as u32 & flag_index(i) == 0 && not_in_battle(self, i) {
                    let defender_type1 = self.battle_mon_get(defender as i32, BATTLEMON_TYPE_1) as u8;
                    let defender_type2 = self.battle_mon_get(defender as i32, BATTLEMON_TYPE_2) as u8;
                    let mon_type1 = self.party_mon_get(battler, i, MON_DATA_TYPE_1) as u8;
                    let mon_type2 = self.party_mon_get(battler, i, MON_DATA_TYPE_2) as u8;

                    let mut s = self.battle_system_type_matchup_multiplier(mon_type1, defender_type1, defender_type2) as u8;
                    s = s.wrapping_add(self.battle_system_type_matchup_multiplier(mon_type2, defender_type1, defender_type2) as u8);
                    score = Some(s);

                    if max_score < s {
                        max_score = s;
                        picked = i as u8;
                    }
                } else {
                    battlers_disregarded |= flag_index(i) as u8;
                }
                i += 1;
            }

            if picked != 6 {
                // Determine if this mon has any super-effective moves against the defender
                let mon = self.party_mon(battler, picked as i32).clone();

                i = 0;
                while i < LEARNED_MOVES_MAX {
                    let move_ = mon.get_value(self.engine, MON_DATA_MOVE1 + i) as u16;
                    let move_type = self.move_calc_variable_type(&mon, move_ as i32);

                    if move_ != 0 {
                        let mut move_status_flags: u32 = 0;
                        let attacker_ability = mon.get_value(self.engine, MON_DATA_ABILITY) as i32;
                        let defender_ability = self.battler_ability(defender as i32) as i32;
                        let defender_item_effect = self.battler_held_item_effect(defender as i32);
                        let t1 = self.battle_mon_get(defender as i32, BATTLEMON_TYPE_1);
                        let t2 = self.battle_mon_get(defender as i32, BATTLEMON_TYPE_2);
                        self.battle_system_calc_effectiveness(move_ as i32, move_type, attacker_ability, defender_ability, defender_item_effect, t1, t2, &mut move_status_flags);

                        if move_status_flags & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                            break;
                        }
                    }
                    i += 1;
                }

                // If this mon has no moves which would be super-effective against the defender,
                // mark it as disregarded and move to the next in priority.
                if i == LEARNED_MOVES_MAX {
                    battlers_disregarded |= flag_index(picked as i32) as u8;
                } else {
                    return picked as i32;
                }
            } else {
                // No valid battlers to further-evaluate, break out
                battlers_disregarded = 0x3F;
            }
        }

        max_score = 0;
        picked = 6;

        // Stage 2: Loop through all the party slots and score them by how much damage would be
        // done by the maximum non-critical roll of each of their moves if it were used by the
        // battler which just fainted. Choose the Pokemon with the highest such score, breaking
        // ties by party-order.
        i = 0;
        while i < party_size {
            if eligible(self, i) && not_in_battle(self, i) {
                let mon = self.party_mon(battler, i).clone();
                for j in 0..LEARNED_MOVES_MAX {
                    let move_ = mon.get_value(self.engine, MON_DATA_MOVE1 + j) as u16;
                    let move_type = self.move_calc_variable_type(&mon, move_ as i32);

                    if move_ != 0 && self.l2_move_data(move_ as i32).power != 1 {
                        let side = self.battle_system_get_battler_side(defender as i32) as usize;
                        let side_conditions = self.ctx.side_conditions_mask[side];
                        let field_conditions = self.ctx.field_conditions_mask;
                        let s = self.battle_system_calc_move_damage(move_ as i32, side_conditions, field_conditions, 0, 0, battler as u8, defender, 1) as u8;

                        let mut move_status_flags: u32 = 0;
                        let mut s = self.battle_system_apply_type_chart(move_ as i32, move_type, battler, defender as i32, s as i32, &mut move_status_flags) as u8;

                        if move_status_flags & u::MOVE_STATUS_IMMUNE != 0 {
                            s = 0;
                        }
                        score = Some(s);
                    }

                    let Some(s) = score else {
                        self.unsupported("BattleAI_PostKOSwitchIn: score read uninitialised");
                    };
                    if max_score < s {
                        max_score = s;
                        picked = i as u8;
                    }
                }
            }
            i += 1;
        }

        picked as i32
    }

    /// `BattleAI_SwitchedSlot` (battle_lib.c:8091).
    pub fn battle_ai_switched_slot(&mut self, battler: i32) -> i32 {
        self.ctx.ai_switched_party_slot[battler as usize] as i32
    }

    /// `Move_CalcVariableType` (battle_lib.c:8097).
    pub fn move_calc_variable_type(&mut self, mon: &Pokemon, move_: i32) -> i32 {
        let mut type_: Option<i32> = None;

        match move_ {
            MOVE_NATURAL_GIFT => {
                let item = mon.get_value(self.engine, MON_DATA_HELD_ITEM) as u16;
                type_ = Some(self.battle_system_get_item_data(item, ITEM_PARAM_NATURAL_GIFT_TYPE));
            }

            MOVE_JUDGMENT => {
                let item = mon.get_value(self.engine, MON_DATA_HELD_ITEM) as u16;
                type_ = Some(judgment_type(self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT)));
            }

            MOVE_HIDDEN_POWER => {
                let iv = |p: i32| mon.get_value(self.engine, p) & 1;
                let t = (iv(MON_DATA_HP_IV) >> 0) | (iv(MON_DATA_ATK_IV) << 1) | (iv(MON_DATA_DEF_IV) << 2) | (iv(MON_DATA_SPEED_IV) << 3) | (iv(MON_DATA_SPATK_IV) << 4) | (iv(MON_DATA_SPDEF_IV) << 5);
                let mut t = (t as i32 * 15 / 63) + 1;

                if t >= TYPE_MYSTERY {
                    t += 1;
                }
                type_ = Some(t);
            }

            MOVE_WEATHER_BALL => {
                if self.l2_no_cloud_nine() {
                    let fcm = self.ctx.field_conditions_mask;
                    if fcm & u::FIELD_CONDITION_WEATHER != 0 {
                        if fcm & u::FIELD_CONDITION_RAINING != 0 {
                            type_ = Some(TYPE_WATER);
                        }
                        if fcm & u::FIELD_CONDITION_SANDSTORM != 0 {
                            type_ = Some(TYPE_ROCK);
                        }
                        if fcm & u::FIELD_CONDITION_SUNNY != 0 {
                            type_ = Some(TYPE_FIRE);
                        }
                        if fcm & u::FIELD_CONDITION_HAILING != 0 {
                            type_ = Some(TYPE_ICE);
                        }
                    }
                }
            }

            _ => {
                type_ = Some(TYPE_NORMAL);
            }
        }

        match type_ {
            Some(t) => t,
            None => self.unsupported("Move_CalcVariableType: Weather Ball without weather returns an uninitialised type"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flavor_affinities_follow_the_natures() {
        // Nature 5a + b raises stat a and lowers stat b (Atk, Def, Speed, SpAtk, SpDef), whose
        // flavors are Spicy, Sour, Sweet, Dry, Bitter.
        let flavor_of_stat = [FLAVOR_SPICY, FLAVOR_SOUR, FLAVOR_SWEET, FLAVOR_DRY, FLAVOR_BITTER];
        for nature in 0..25u32 {
            let (up, down) = ((nature / 5) as usize, (nature % 5) as usize);
            for flavor in 0..5 {
                let want = if up == down {
                    0
                } else if flavor == flavor_of_stat[up] {
                    1
                } else if flavor == flavor_of_stat[down] {
                    -1
                } else {
                    0
                };
                assert_eq!(pokemon_get_flavor_affinity_of(nature + 25 * 7, flavor), want, "nature {nature} flavor {flavor}");
            }
        }
    }

    #[test]
    fn side_effect_subscripts() {
        assert_eq!(S_SIDE_EFFECT_SUBSCRIPTS[MOVE_SUBSCRIPT_PTR_NONE as usize], 0);
        assert_eq!(S_SIDE_EFFECT_SUBSCRIPTS[MOVE_SUBSCRIPT_PTR_PARALYZE as usize], subscript_paralyze);
        assert_eq!(S_SIDE_EFFECT_SUBSCRIPTS[MOVE_SUBSCRIPT_PTR_GIVE_TARGET_OWN_STATUS as usize], subscript_give_target_own_status);
    }

    #[test]
    fn names_and_bars() {
        let a = [1u16, 2, 3, CHAR_EOS, 9, 9, 9, 9];
        let b = [1u16, 2, 3, CHAR_EOS, 7, 7, 7, 7];
        assert_eq!(char_code_compare_num_chars(&a, &b, 7), 0);
        let c = [1u16, 2, 4, CHAR_EOS, 0, 0, 0, 0];
        assert_eq!(char_code_compare_num_chars(&a, &c, 7), 1);
        let full = [5u16; 8];
        assert_eq!(char_code_compare_num_chars(&full, &full, 7), 0);

        assert_eq!(health_bar_color(100, 100, 48), BARCOLOR_MAX);
        assert_eq!(health_bar_color(99, 100, 48), BARCOLOR_GREEN);
        assert_eq!(health_bar_color(50, 100, 48), BARCOLOR_YELLOW);
        assert_eq!(health_bar_color(1, 100, 48), BARCOLOR_RED);
        assert_eq!(health_bar_color(0, 100, 48), BARCOLOR_EMPTY);
    }

    #[test]
    fn berries_and_plates() {
        assert!(item_is_berry(ITEM_CHERI_BERRY as u16));
        assert!(item_is_berry(ITEM_ROWAP_BERRY as u16));
        assert!(!item_is_berry(ITEM_GRISEOUS_ORB as u16));
        for e in [HOLD_EFFECT_ARCEUS_FIRE, HOLD_EFFECT_ARCEUS_STEEL, HOLD_EFFECT_ARCEUS_DARK, HOLD_EFFECT_NONE] {
            assert_eq!(judgment_type(e), pokemon_get_arceus_type_of(e as u16) as i32);
        }
    }
}
