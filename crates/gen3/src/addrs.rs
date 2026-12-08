//! Every RAM and ROM location the simulator touches, looked up by name in the symbol list once at
//! startup, so a rebuilt patch works by pointing at its new list. Struct field offsets come from the
//! decomps' headers (`include/battle.h`, `include/global.h`, `include/main.h`), identical in Emerald
//! and FireRed for everything used here.

use crate::mon::Codec;
use crate::syms::Syms;
use anyhow::Result;

/// `struct Main`: `state` and the byte holding `inBattle` (bit 1).
pub const MAIN_CALLBACK1: u32 = 0x000;
pub const MAIN_CALLBACK2: u32 = 0x004;
pub const MAIN_SAVED_CALLBACK: u32 = 0x008;
pub const MAIN_STATE: u32 = 0x438;
pub const MAIN_FLAGS: u32 = 0x439;
pub const MAIN_IN_BATTLE: u8 = 1 << 1;

/// `struct WishFutureKnock::weatherDuration`: turns left of Rain Dance-style weather.
pub const WFK_WEATHER_DURATION: u32 = 0x28;

/// `struct SaveBlock2`: the options word (text speed in bits 0-2, battle style bit 9, battle scene
/// off bit 10) and the player's name.
pub const SB2_PLAYER_NAME: u32 = 0x00;
pub const SB2_TRAINER_ID: u32 = 0x0A;
pub const SB2_OPTIONS: u32 = 0x14;
pub const OPTIONS_TEXT_SPEED_FAST: u16 = 2;
pub const OPTIONS_BATTLE_STYLE_SET: u16 = 1 << 9;
pub const OPTIONS_BATTLE_SCENE_OFF: u16 = 1 << 10;
/// `struct SaveBlock2::specialSaveWarpFlags` and its `CONTINUE_GAME_WARP` bit, and
/// `struct SaveBlock1::continueGameWarp` (the same in both games).
pub const SB2_SPECIAL_SAVE_WARP_FLAGS: u32 = 0x09;
pub const CONTINUE_GAME_WARP: u8 = 1 << 0;
pub const SB1_CONTINUE_GAME_WARP: u32 = 0x0C;

/// `struct BattlePokemon`.
pub const BATTLE_MON_SIZE: u32 = 0x58;
/// `struct DisableStruct` / `struct ProtectStruct`.
pub const DISABLE_STRUCT_SIZE: u32 = 0x1C;
pub const PROTECT_STRUCT_SIZE: u32 = 0x10;
/// `struct BattleResults::battleTurnCounter`.
pub const RESULTS_TURN_COUNTER: u32 = 0x13;
/// `struct BattleScripting`: `dmgMultiplier`, `learnMoveState`.
pub const SCRIPTING_DMG_MULTIPLIER: u32 = 0x0E;
/// `struct BattleStruct::dynamicMoveType` and `choicedMove[]` (the same in both games; the latter
/// is the `adds r0, #200` in `CheckMoveLimitations`).
pub const STRUCT_DYNAMIC_MOVE_TYPE: u32 = 0x13;
pub const STRUCT_CHOICED_MOVE: u32 = 0xC8;
/// `gBattleCommunication[CURSOR_POSITION]`.
pub const COMM_CURSOR_POSITION: u32 = 1;

/// `BATTLE_TYPE_*` flags shared by both games.
pub const BATTLE_TYPE_DOUBLE: u32 = 1 << 0;
pub const BATTLE_TYPE_LINK: u32 = 1 << 1;
pub const BATTLE_TYPE_TRAINER: u32 = 1 << 3;
pub const BATTLE_TYPE_SAFARI: u32 = 1 << 7;

/// `MOVE_RESULT_*`: the attack did nothing (missed, did not affect, failed).
pub const MOVE_RESULT_NO_EFFECT: u8 = (1 << 0) | (1 << 3) | (1 << 5);
/// `HITMARKER_NO_ANIMATIONS`: the battle scene option, copied into `gHitMarker` at battle start.
pub const HITMARKER_NO_ANIMATIONS: u32 = 1 << 7;
/// `struct BattleScripting::battleStyle`, copied from the options at battle start.
pub const SCRIPTING_BATTLE_STYLE: u32 = 0x1D;

/// `B_OUTCOME_*`.
pub const B_OUTCOME_WON: u8 = 1;
pub const B_OUTCOME_LOST: u8 = 2;
pub const B_OUTCOME_DREW: u8 = 3;

macro_rules! addrs {
    ($($field:ident = $name:literal $(| $alt:literal)*),* $(,)?) => {
        #[derive(Clone, Debug)]
        #[allow(non_snake_case)]
        pub struct Addrs {
            $(pub $field: u32,)*
            /// Static functions, by the file that defines them.
            pub HandleTurnActionSelectionState: u32,
            pub HandleInputChooseAction: u32,
            pub HandleInputChooseMove: u32,
            /// Battle script commands hooked by the calibration.
            pub Cmd_adjustnormaldamage: u32,
            pub Cmd_adjustsetdamage: u32,
            pub Cmd_attackanimation: u32,
            /// Battle script command numbers (`gBattleScriptingCommandsTable` indices).
            pub cmd_typecalc: u8,
            pub cmd_adjustnormaldamage: u8,
            pub cmd_adjustnormaldamage2: u8,
            pub cmd_yesnoboxlearnmove: u8,
            pub cmd_yesnoboxstoplearningmove: u8,
            /// `FLAG_BADGE01_GET`, the first of the eight badge flags.
            pub flag_badge01: u16,
            /// Offset of `flags` in `struct SaveBlock1`.
            pub sb1_flags: u32,
            /// How the build stores Pokémon data.
            pub mon_codec: Codec,
            /// The second opponent of a two-trainer battle (Emerald only).
            pub gTrainerBattleOpponent_B: Option<u32>,
        }

        impl Addrs {
            /// The symbols looked up by name (each with the names other builds give it).
            pub const NAMES: &[&[&str]] = &[$(&[$name $(, $alt)*]),*];

            pub fn resolve(syms: &Syms, rom: &[u8], emerald: bool) -> Result<Addrs> {
                let table = syms.require("gBattleScriptingCommandsTable")?;
                let cmd = |name: &str| -> Result<u8> {
                    let f = syms.require_in(name, "battle_script_commands.o")?.addr;
                    let off = table.rom_offset();
                    (0..table.size as usize / 4)
                        .find(|&i| u32::from_le_bytes(rom[off + i * 4..off + i * 4 + 4].try_into().unwrap()) == f)
                        .map(|i| i as u8)
                        .ok_or_else(|| anyhow::anyhow!("{name} is not in gBattleScriptingCommandsTable"))
                };
                Ok(Addrs {
                    $($field: syms.require($name)$(.or_else(|_| syms.require($alt)))*?.addr,)*
                    HandleTurnActionSelectionState: syms.require_in("HandleTurnActionSelectionState", "battle_main.o")?.addr,
                    HandleInputChooseAction: syms.require_in("HandleInputChooseAction", "battle_controller_player.o")?.addr,
                    HandleInputChooseMove: syms.require_in("HandleInputChooseMove", "battle_controller_player.o")?.addr,
                    Cmd_adjustnormaldamage: syms.require_in("Cmd_adjustnormaldamage", "battle_script_commands.o")?.addr,
                    Cmd_adjustsetdamage: syms.require_in("Cmd_adjustsetdamage", "battle_script_commands.o")?.addr,
                    Cmd_attackanimation: syms.require_in("Cmd_attackanimation", "battle_script_commands.o")?.addr,
                    cmd_typecalc: cmd("Cmd_typecalc")?,
                    cmd_adjustnormaldamage: cmd("Cmd_adjustnormaldamage")?,
                    cmd_adjustnormaldamage2: cmd("Cmd_adjustnormaldamage2")?,
                    cmd_yesnoboxlearnmove: cmd("Cmd_yesnoboxlearnmove")?,
                    cmd_yesnoboxstoplearningmove: cmd("Cmd_yesnoboxstoplearningmove")?,
                    // Emerald: SYSTEM_FLAGS (0x860) + 7; FireRed: SYS_FLAGS (0x800) + 0x20.
                    flag_badge01: if emerald { 0x867 } else { 0x820 },
                    sb1_flags: if emerald { 0x1270 } else { 0x0EE0 },
                    mon_codec: Codec::detect(syms),
                    gTrainerBattleOpponent_B: syms.get("gTrainerBattleOpponent_B").map(|s| s.addr),
                })
            }
        }
    };
}

addrs! {
    // Code
    Random = "Random",
    CB2_InitBattle = "CB2_InitBattle",
    CB2_Overworld = "CB2_Overworld",
    BattleMainCB2 = "BattleMainCB2",
    CB2_ReturnToFieldContinueScriptPlayMapMusic = "CB2_ReturnToFieldContinueScriptPlayMapMusic",

    // System
    gMain = "gMain",
    gRngValue = "gRngValue",
    gSaveBlock1Ptr = "gSaveBlock1Ptr",
    gSaveBlock2Ptr = "gSaveBlock2Ptr",

    // Battle meta
    gBattleTypeFlags = "gBattleTypeFlags",
    gBattleMainFunc = "gBattleMainFunc",
    gBattlerControllerFuncs = "gBattlerControllerFuncs",
    gBattleOutcome = "gBattleOutcome",
    gBattleResults = "gBattleResults",
    gBattleCommunication = "gBattleCommunication",
    gBattlescriptCurrInstr = "gBattlescriptCurrInstr",
    gMoveResultFlags = "gMoveResultFlags",
    gHitMarker = "gHitMarker",
    gRandomTurnNumber = "gRandomTurnNumber",
    gActionSelectionCursor = "gActionSelectionCursor",
    gMoveSelectionCursor = "gMoveSelectionCursor",
    gTrainerBattleOpponent_A = "gTrainerBattleOpponent_A",
    // pret: gBattleEnvironment.
    gBattleTerrain = "gBattleTerrain" | "gBattleEnvironment",
    gBattlersCount = "gBattlersCount",

    // The attack in progress
    gBattlerAttacker = "gBattlerAttacker",
    gBattlerTarget = "gBattlerTarget",
    gCurrentMove = "gCurrentMove",
    gBattleMoveDamage = "gBattleMoveDamage",
    gCritMultiplier = "gCritMultiplier",
    gDynamicBasePower = "gDynamicBasePower",
    gBattleScripting = "gBattleScripting",
    gBattleStruct = "gBattleStruct",
    gBattleResources = "gBattleResources",

    // Battlers
    gBattleMons = "gBattleMons",
    gBattlerPartyIndexes = "gBattlerPartyIndexes",
    gChosenMoveByBattler = "gChosenMoveByBattler",
    gLastMoves = "gLastMoves",
    gLockedMoves = "gLockedMoves",
    gSideStatuses = "gSideStatuses",
    gStatuses3 = "gStatuses3",
    gDisableStructs = "gDisableStructs",
    gProtectStructs = "gProtectStructs",
    gBattleWeather = "gBattleWeather",
    gWishFutureKnock = "gWishFutureKnock",

    // Parties
    gPlayerParty = "gPlayerParty",
    gEnemyParty = "gEnemyParty",
    gPlayerPartyCount = "gPlayerPartyCount",
    gEnemyPartyCount = "gEnemyPartyCount",
}
