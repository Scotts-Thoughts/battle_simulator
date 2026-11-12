//! Constants from the pokered decomp (`constants/*.asm`). Move effect ids and status bits are the
//! same in every build here (stp Yellow uses the unused slot $4E); move and species ids are read
//! from the ROM by name instead (see `Ids`).
#![allow(dead_code)]

// Move effects (`constants/move_effect_constants.asm`).
pub const NO_ADDITIONAL_EFFECT: u8 = 0x00;
pub const EFFECT_01: u8 = 0x01;
pub const POISON_SIDE_EFFECT1: u8 = 0x02;
pub const DRAIN_HP_EFFECT: u8 = 0x03;
pub const BURN_SIDE_EFFECT1: u8 = 0x04;
pub const FREEZE_SIDE_EFFECT1: u8 = 0x05;
pub const PARALYZE_SIDE_EFFECT1: u8 = 0x06;
pub const EXPLODE_EFFECT: u8 = 0x07;
pub const DREAM_EATER_EFFECT: u8 = 0x08;
pub const MIRROR_MOVE_EFFECT: u8 = 0x09;
pub const ATTACK_UP1_EFFECT: u8 = 0x0a;
pub const DEFENSE_UP1_EFFECT: u8 = 0x0b;
pub const SPEED_UP1_EFFECT: u8 = 0x0c;
pub const SPECIAL_UP1_EFFECT: u8 = 0x0d;
pub const ACCURACY_UP1_EFFECT: u8 = 0x0e;
pub const EVASION_UP1_EFFECT: u8 = 0x0f;
pub const PAY_DAY_EFFECT: u8 = 0x10;
pub const SWIFT_EFFECT: u8 = 0x11;
pub const ATTACK_DOWN1_EFFECT: u8 = 0x12;
pub const DEFENSE_DOWN1_EFFECT: u8 = 0x13;
pub const SPEED_DOWN1_EFFECT: u8 = 0x14;
pub const SPECIAL_DOWN1_EFFECT: u8 = 0x15;
pub const ACCURACY_DOWN1_EFFECT: u8 = 0x16;
pub const EVASION_DOWN1_EFFECT: u8 = 0x17;
pub const CONVERSION_EFFECT: u8 = 0x18;
pub const HAZE_EFFECT: u8 = 0x19;
pub const BIDE_EFFECT: u8 = 0x1a;
pub const THRASH_PETAL_DANCE_EFFECT: u8 = 0x1b;
pub const SWITCH_AND_TELEPORT_EFFECT: u8 = 0x1c;
pub const TWO_TO_FIVE_ATTACKS_EFFECT: u8 = 0x1d;
pub const EFFECT_1E: u8 = 0x1e;
pub const FLINCH_SIDE_EFFECT1: u8 = 0x1f;
pub const SLEEP_EFFECT: u8 = 0x20;
pub const POISON_SIDE_EFFECT2: u8 = 0x21;
pub const BURN_SIDE_EFFECT2: u8 = 0x22;
pub const FREEZE_SIDE_EFFECT2: u8 = 0x23;
pub const PARALYZE_SIDE_EFFECT2: u8 = 0x24;
pub const FLINCH_SIDE_EFFECT2: u8 = 0x25;
pub const OHKO_EFFECT: u8 = 0x26;
pub const CHARGE_EFFECT: u8 = 0x27;
pub const SUPER_FANG_EFFECT: u8 = 0x28;
pub const SPECIAL_DAMAGE_EFFECT: u8 = 0x29;
pub const TRAPPING_EFFECT: u8 = 0x2a;
pub const FLY_EFFECT: u8 = 0x2b;
pub const ATTACK_TWICE_EFFECT: u8 = 0x2c;
pub const JUMP_KICK_EFFECT: u8 = 0x2d;
pub const MIST_EFFECT: u8 = 0x2e;
pub const FOCUS_ENERGY_EFFECT: u8 = 0x2f;
pub const RECOIL_EFFECT: u8 = 0x30;
pub const CONFUSION_EFFECT: u8 = 0x31;
pub const ATTACK_UP2_EFFECT: u8 = 0x32;
pub const DEFENSE_UP2_EFFECT: u8 = 0x33;
pub const SPEED_UP2_EFFECT: u8 = 0x34;
pub const SPECIAL_UP2_EFFECT: u8 = 0x35;
pub const ACCURACY_UP2_EFFECT: u8 = 0x36;
pub const EVASION_UP2_EFFECT: u8 = 0x37;
pub const HEAL_EFFECT: u8 = 0x38;
pub const TRANSFORM_EFFECT: u8 = 0x39;
pub const ATTACK_DOWN2_EFFECT: u8 = 0x3a;
pub const DEFENSE_DOWN2_EFFECT: u8 = 0x3b;
pub const SPEED_DOWN2_EFFECT: u8 = 0x3c;
pub const SPECIAL_DOWN2_EFFECT: u8 = 0x3d;
pub const ACCURACY_DOWN2_EFFECT: u8 = 0x3e;
pub const EVASION_DOWN2_EFFECT: u8 = 0x3f;
pub const LIGHT_SCREEN_EFFECT: u8 = 0x40;
pub const REFLECT_EFFECT: u8 = 0x41;
pub const POISON_EFFECT: u8 = 0x42;
pub const PARALYZE_EFFECT: u8 = 0x43;
pub const ATTACK_DOWN_SIDE_EFFECT: u8 = 0x44;
pub const DEFENSE_DOWN_SIDE_EFFECT: u8 = 0x45;
pub const SPEED_DOWN_SIDE_EFFECT: u8 = 0x46;
pub const SPECIAL_DOWN_SIDE_EFFECT: u8 = 0x47;
pub const CONFUSION_SIDE_EFFECT: u8 = 0x4c;
pub const TWINEEDLE_EFFECT: u8 = 0x4d;
pub const SUBSTITUTE_EFFECT: u8 = 0x4f;
pub const HYPER_BEAM_EFFECT: u8 = 0x50;
pub const RAGE_EFFECT: u8 = 0x51;
pub const MIMIC_EFFECT: u8 = 0x52;
pub const METRONOME_EFFECT: u8 = 0x53;
pub const LEECH_SEED_EFFECT: u8 = 0x54;
pub const SPLASH_EFFECT: u8 = 0x55;
pub const DISABLE_EFFECT: u8 = 0x56;
/// stp Yellow: Special down two stages, as a side effect (Lumina Crash).
pub const ALWAYS_SP_DOWN2_EFFECT: u8 = 0x4e;

// Status (`wBattleMonStatus`).
pub const SLP_MASK: u8 = 0b111;
pub const PSN: u8 = 3;
pub const BRN: u8 = 4;
pub const FRZ: u8 = 5;
pub const PAR: u8 = 6;

// wPlayerBattleStatus1.
pub const STORING_ENERGY: u8 = 0;
pub const THRASHING_ABOUT: u8 = 1;
pub const ATTACKING_MULTIPLE_TIMES: u8 = 2;
pub const FLINCHED: u8 = 3;
pub const CHARGING_UP: u8 = 4;
pub const USING_TRAPPING_MOVE: u8 = 5;
pub const INVULNERABLE: u8 = 6;
pub const CONFUSED: u8 = 7;
// wPlayerBattleStatus2.
pub const USING_X_ACCURACY: u8 = 0;
pub const PROTECTED_BY_MIST: u8 = 1;
pub const GETTING_PUMPED: u8 = 2;
pub const HAS_SUBSTITUTE_UP: u8 = 4;
pub const NEEDS_TO_RECHARGE: u8 = 5;
pub const USING_RAGE: u8 = 6;
pub const SEEDED: u8 = 7;
// wPlayerBattleStatus3.
pub const BADLY_POISONED: u8 = 0;
pub const HAS_LIGHT_SCREEN_UP: u8 = 1;
pub const HAS_REFLECT_UP: u8 = 2;
pub const TRANSFORMED: u8 = 3;

pub const NUM_MOVES: u16 = 4;
pub const MOVE_LENGTH: u16 = 6;
pub const BASE_DATA_SIZE: u16 = 28;
pub const PARTYMON_STRUCT_LENGTH: u16 = 44;
pub const MON_NAME_LENGTH: u16 = 11;
pub const PP_MASK: u8 = 0b0011_1111;
pub const MAX_STAT_VALUE: u16 = 999;
pub const MAX_STAT_LEVEL: u8 = 13;
pub const BASE_STAT_LEVEL: u8 = 7;
/// Types from here up are special.
pub const SPECIAL: u8 = 0x14;
pub const NORMAL: u8 = 0x00;
pub const FIGHTING: u8 = 0x01;
pub const EFFECTIVE: u8 = 10;
pub const BIT_STAB_DAMAGE: u8 = 7;
pub const EFFECTIVENESS_MASK: u8 = 0x7f;
pub const MIN_NEUTRAL_DAMAGE: u16 = 2;
pub const MAX_NEUTRAL_DAMAGE: u16 = 999;
pub const SONICBOOM_DAMAGE: u8 = 20;
pub const DRAGON_RAGE_DAMAGE: u8 = 40;
pub const LINK_STATE_BATTLING: u8 = 4;
pub const USING_INTERNAL_CLOCK: u8 = 2;
/// `wPlayerSelectedMove` when the mon cannot move.
pub const CANNOT_MOVE: u8 = 0xff;
/// `wOptions` bit 6: the "set" battle style (no offer to switch after a knockout).
pub const BIT_BATTLE_SHIFT: u8 = 6;
/// `wOptions` bit 7: battle animations off.
pub const BIT_BATTLE_ANIMATION: u8 = 7;

/// `n percent` in the game's source: `n * $ff / 100`.
pub const fn percent(n: u16) -> u8 {
    (n * 255 / 100) as u8
}
