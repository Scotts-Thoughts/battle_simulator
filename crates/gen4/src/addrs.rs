//! Every RAM location the simulator touches, looked up by name in the symbol list once at startup,
//! and the struct offsets it reads through (from the decomps' headers, checked against the built
//! code; identical in Platinum and HeartGold/SoulSilver unless noted).

use crate::mon::Codec;
use crate::rom::Version;
use crate::syms::Syms;
use anyhow::Result;

/// `ApplicationManager` (`OverlayManager` in HeartGold): the running child application, its
/// overlay, its state and its data.
pub const APP_CHILD: u32 = 0x04;
pub const APP_OVERLAY_ID: u32 = 0x0C;
pub const APP_STATE: u32 = 0x14;
pub const APP_ARGS: u32 = 0x18;
pub const APP_DATA: u32 = 0x1C;

/// `BattleSystem`.
/// `String *msgBuffer`: the battle message being printed.
pub const BS_MSG_BUFFER: u32 = 0x18;
pub const BS_BATTLE_TYPE: u32 = 0x2C;
pub const BS_CTX: u32 = 0x30;
pub const BS_BATTLERS: u32 = 0x34;
pub const BS_MAX_BATTLERS: u32 = 0x44;
pub const BS_PARTIES: u32 = 0x68;
pub const BS_TRAINER_IDS: u32 = 0xA0;
pub const BS_TRAINERS: u32 = 0xAC;
pub const TRAINER_SIZE: u32 = 0x34;
pub const BS_SUBSCREEN: u32 = 0x19C;
/// The `Options` the battle reads (a copy it took at the start).
pub const BS_OPTIONS: u32 = 0x1B4;
pub const BS_RENDER_MODE: u32 = 0x23FD;
pub const BS_RESULT_MASK: u32 = 0x2420;
pub const BS_OVERLAY_FLAGS: u32 = 0x2445;
/// The battle's own LCG state (`seedRandNext`; HeartGold `rand`).
pub const BS_RNG: u32 = 0x2448;

/// `BattleContext`.
pub const CTX_COMMAND_STATE: u32 = 0x000;
pub const CTX_COMMAND: u32 = 0x008;
pub const CTX_ATTACKER: u32 = 0x064;
pub const CTX_DEFENDER: u32 = 0x06C;
pub const CTX_TOTAL_TURNS: u32 = 0x150;
pub const CTX_FIELD_CONDITIONS_MASK: u32 = 0x180;
/// `FieldConditions`, which starts with `weatherTurns`.
pub const CTX_FIELD_CONDITIONS: u32 = 0x184;
pub const CTX_SIDE_CONDITIONS_MASK: u32 = 0x1BC;
pub const CTX_SIDE_CONDITIONS: u32 = 0x1C4;
/// `TurnFlags[4]` (0x40 each): bit 2 protecting, bit 6 roosting.
pub const CTX_TURN_FLAGS: u32 = 0x1D4;
pub const TURN_FLAGS_SIZE: u32 = 0x40;
pub const CTX_DAMAGE: u32 = 0x2144;
pub const CTX_HIT_DAMAGE: u32 = 0x2148;
pub const CTX_CRITICAL_MUL: u32 = 0x2150;
pub const CTX_MOVE_POWER: u32 = 0x2154;
pub const CTX_POWER_MUL: u32 = 0x2158;
pub const CTX_HP_CALC_TEMP: u32 = 0x215C;
pub const CTX_MOVE_TYPE: u32 = 0x2160;
pub const CTX_MOVE_STATUS_FLAGS: u32 = 0x216C;
/// The party slot each battler came from.
pub const CTX_SELECTED_PARTY_SLOT: u32 = 0x219C;
pub const CTX_BATTLER_ACTIONS: u32 = 0x21A8;
/// Each battler's speed as the turn order saw it (stages, items, abilities, paralysis).
pub const CTX_MON_SPEED_VALUES: u32 = 0x21F0;
pub const CTX_BATTLE_MONS: u32 = 0x2D40;
pub const BATTLE_MON_SIZE: u32 = 0xC0;
pub const CTX_MOVE_CUR: u32 = 0x3044;
/// `moveLockedInto[4]` (u32 each): the move a battler is locked into (two-turn moves, rampages,
/// Uproar, Rollout, ...), while `VOLATILE_CONDITION_MOVE_LOCKED` holds.
pub const CTX_MOVE_LOCKED_INTO: u32 = 0x304C;
pub const CTX_MOVE_PREV_BY_BATTLER: u32 = 0x307C;
pub const CTX_MOVE_SELECTED: u32 = 0x30B4;
pub const CTX_MOVE_SLOT: u32 = 0x30BC;
/// Quick Claw's rolls for the coming turn, one per battler.
pub const CTX_SPEED_RAND: u32 = 0x310C;
pub const CTX_BATTLE_END_FLAG: u32 = 0x311F;
pub const CTX_PARTY_ORDER: u32 = 0x312C;

/// `FieldBattleDTO` (Platinum) / `BattleSetup` (HeartGold/SoulSilver): the same start.
pub const SETUP_BATTLE_TYPE: u32 = 0x00;
pub const SETUP_PARTIES: u32 = 0x04;
pub const SETUP_TRAINER_IDS: u32 = 0x18;

/// `Party`: capacity, count, six Pokémon.
pub const PARTY_COUNT: u32 = 0x04;
pub const PARTY_MONS: u32 = 0x08;

/// `BATTLE_TYPE_*`.
pub const BATTLE_TYPE_TRAINER: u32 = 1 << 0;
pub const BATTLE_TYPE_DOUBLES: u32 = 1 << 1;
pub const BATTLE_TYPE_LINK: u32 = 1 << 2;
pub const BATTLE_TYPE_2VS2: u32 = 1 << 3;
pub const BATTLE_TYPE_TAG: u32 = 1 << 4;
pub const BATTLE_TYPE_SAFARI: u32 = 1 << 5;
pub const BATTLE_TYPE_AI: u32 = 1 << 6;
pub const BATTLE_TYPE_FRONTIER: u32 = 1 << 7;
pub const BATTLE_TYPE_ROAMER: u32 = 1 << 8;
pub const BATTLE_TYPE_PAL_PARK: u32 = 1 << 9;
pub const BATTLE_TYPE_CATCH_TUTORIAL: u32 = 1 << 10;

/// `BATTLE_RESULT_*` in `resultMask`.
pub const RESULT_WIN: u8 = 1;
pub const RESULT_LOSE: u8 = 2;
pub const RESULT_DRAW: u8 = 3;

/// `BATTLE_CONTROL_*` (the controller's command): command selection begins, then waits for input.
pub const CONTROL_INIT_COMMAND_SELECTION: u32 = 4;
pub const CONTROL_COMMAND_SELECTION_INPUT: u32 = 5;

#[derive(Clone, Debug)]
pub struct Addrs {
    pub version: Version,
    /// `sFieldSystem` (Platinum) / `sFieldSysPtr` (HeartGold/SoulSilver).
    pub field_system: u32,
    /// The loaded-overlay table: `Unk_021BF370` / `sOverlayRegions`, 24 entries of {id, active}.
    pub overlay_table: u32,
    pub save_data_ptr: u32,
    pub system: u32,
    /// `gPatchVersion` of the stp builds.
    pub patch_version: Option<u32>,
    /// The battle engine's overlay.
    pub battle_overlay: u32,
    /// The battle LCG (`BattleSystem_RandNext` / `BattleSystem_Random`).
    pub rand_next: u32,
    pub mon_codec: Codec,
}

impl Addrs {
    pub fn resolve(syms: &Syms, version: Version) -> Result<Addrs> {
        let hg = version.hgss();
        Ok(Addrs {
            version,
            field_system: syms.require(if hg { "sFieldSysPtr" } else { "sFieldSystem" })?.addr,
            overlay_table: syms.require(if hg { "sOverlayRegions" } else { "Unk_021BF370" })?.addr,
            save_data_ptr: syms.require("sSaveDataPtr")?.addr,
            system: syms.require("gSystem")?.addr,
            patch_version: syms.get("gPatchVersion").map(|s| s.addr),
            battle_overlay: version.battle_overlay(),
            rand_next: syms.require(if hg { "BattleSystem_Random" } else { "BattleSystem_RandNext" })?.addr,
            mon_codec: Codec::detect(syms),
        })
    }
}
