//! Every RAM and ROM location the simulator touches, looked up by name in the `.sym` file once at
//! startup (never hard-coded), so a rebuilt patch works by pointing at its new `.sym`.

use crate::symbols::{Sym, Symbols};
use anyhow::Result;

macro_rules! addrs {
    ($($field:ident = $name:literal $(| $alt:literal)*),* $(,)?) => {
        #[derive(Clone, Debug)]
        #[allow(non_snake_case)]
        pub struct Addrs {
            $(pub $field: Sym,)*
            /// End (exclusive) of the `Random` routine.
            pub Random_end: Sym,
            /// The stp builds' turn counter (16-bit big-endian, +1 at every `BattleTurn`). The
            /// cartridge has none: the host counts `BattleTurn` instead.
            pub wBattleTurnCounter: Option<Sym>,
        }

        impl Addrs {
            /// The symbols looked up by name (each with the names other builds give it).
            pub const NAMES: &[&[&str]] = &[$(&[$name $(, $alt)*]),*];

            pub fn resolve(syms: &Symbols) -> Result<Addrs> {
                let random = syms.require("Random")?;
                Ok(Addrs {
                    $($field: syms.require($name)$(.or_else(|_| syms.require($alt)))*?,)*
                    Random_end: syms.next_after(random).unwrap_or(random.offset(0x13)),
                    wBattleTurnCounter: syms.get("wBattleTurnCounter"),
                })
            }
        }
    };
}

addrs! {
    // Code
    Random = "Random",
    BattleTurn = "BattleTurn",
    BattleMenu = "BattleMenu",
    MoveSelectionScreen = "MoveSelectionScreen",

    // HRAM
    hRandomAdd = "hRandomAdd",
    hRandomSub = "hRandomSub",
    hROMBank = "hROMBank",
    hBattleTurn = "hBattleTurn",

    // Options, menus, screen
    wOptions = "wOptions",
    wTilemap = "wTilemap",
    wMenuCursorY = "wMenuCursorY",
    wMenuCursorX = "wMenuCursorX",
    wBattleMenuCursorPosition = "wBattleMenuCursorPosition",
    wCurMoveNum = "wCurMoveNum",
    wMoveSelectionMenuType = "wMoveSelectionMenuType",
    wTextboxFlags = "wTextboxFlags",
    wJoypadDisable = "wJoypadDisable",

    // Battle meta
    wBattleMode = "wBattleMode",
    wBattleType = "wBattleType",
    wBattleResult = "wBattleResult",
    wBattleEnded = "wBattleEnded",
    wLinkMode = "wLinkMode",
    wOtherTrainerClass = "wOtherTrainerClass",
    wOtherTrainerID = "wOtherTrainerID",
    wTrainerClass = "wTrainerClass",
    wOTPlayerName = "wOTPlayerName",
    wCurOTMon = "wCurOTMon",
    wCurBattleMon = "wCurBattleMon",
    wCurDamage = "wCurDamage",
    wCriticalHit = "wCriticalHit",
    wTypeModifier = "wTypeModifier",
    wAttackMissed = "wAttackMissed",
    wCurPlayerMove = "wCurPlayerMove",
    wCurEnemyMove = "wCurEnemyMove",
    wLastPlayerMove = "wLastPlayerMove",
    wLastEnemyMove = "wLastEnemyMove",
    wPlayerTurnsTaken = "wPlayerTurnsTaken",
    wEnemyTurnsTaken = "wEnemyTurnsTaken",
    wPlayerMoveStruct = "wPlayerMoveStruct",
    wEnemyMoveStruct = "wEnemyMoveStruct",

    // Battle structs
    wBattleMon = "wBattleMon",
    wEnemyMon = "wEnemyMon",
    wBattleMonNickname = "wBattleMonNickname",
    wEnemyMonNickname = "wEnemyMonNickname",
    wPlayerStatLevels = "wPlayerStatLevels",
    wEnemyStatLevels = "wEnemyStatLevels",
    wPlayerSubStatus1 = "wPlayerSubStatus1",
    wEnemySubStatus1 = "wEnemySubStatus1",
    wPlayerConfuseCount = "wPlayerConfuseCount",
    wEnemyConfuseCount = "wEnemyConfuseCount",
    wPlayerToxicCount = "wPlayerToxicCount",
    wEnemyToxicCount = "wEnemyToxicCount",
    wPlayerDisableCount = "wPlayerDisableCount",
    wEnemyDisableCount = "wEnemyDisableCount",
    wPlayerEncoreCount = "wPlayerEncoreCount",
    wPlayerWrapCount = "wPlayerWrapCount",
    wEnemyWrapCount = "wEnemyWrapCount",
    wPlayerScreens = "wPlayerScreens",
    wEnemyScreens = "wEnemyScreens",
    wPlayerSafeguardCount = "wPlayerSafeguardCount",
    wPlayerLightScreenCount = "wPlayerLightScreenCount",
    wPlayerReflectCount = "wPlayerReflectCount",
    wEnemySafeguardCount = "wEnemySafeguardCount",
    wEnemyLightScreenCount = "wEnemyLightScreenCount",
    wEnemyReflectCount = "wEnemyReflectCount",
    wBattleWeather = "wBattleWeather",
    wWeatherCount = "wWeatherCount",
    wPlayerAttack = "wPlayerAttack",
    wEnemyAttack = "wEnemyAttack",
    wTempEnemyMonSpecies = "wTempEnemyMonSpecies",

    // Parties
    wPartyCount = "wPartyCount",
    wPartySpecies = "wPartySpecies",
    wPartyMon1 = "wPartyMon1",
    wPartyMonOTs = "wPartyMonOTs",
    wPartyMonNicknames = "wPartyMonNicknames",
    wOTPartyCount = "wOTPartyCount",
    wOTPartySpecies = "wOTPartySpecies",
    wOTPartyMon1 = "wOTPartyMon1",
    wPlayerName = "wPlayerName",
    wJohtoBadges = "wJohtoBadges",
    wKantoBadges = "wKantoBadges",

    // Overworld
    wMapGroup = "wMapGroup",
    wMapNumber = "wMapNumber",
    wMapReentryScriptQueueFlag = "wMapReentryScriptQueueFlag",
    wMapReentryScriptBank = "wMapReentryScriptBank",
    wMapReentryScriptAddress = "wMapReentryScriptAddress",
    wLinkBattleRNs = "wLinkBattleRNs",
    wScriptMode = "wScriptMode",
}
