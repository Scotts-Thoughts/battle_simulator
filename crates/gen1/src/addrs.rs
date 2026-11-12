//! Every RAM and ROM location the simulator touches, looked up by name in the `.sym` file once at
//! startup (never hard-coded), so a rebuilt patch works by pointing at its new `.sym`.

use crystal::symbols::{Sym, Symbols};
use anyhow::Result;

macro_rules! addrs {
    ($($field:ident = $name:literal $(| $alt:literal)*),* $(,)?) => {
        #[derive(Clone, Debug)]
        #[allow(non_snake_case)]
        pub struct Addrs {
            $(pub $field: Sym,)*
            /// End (exclusive) of the `Random_` routine.
            pub Random_end: Sym,
            /// The stp builds' battle turn counter (one of their game statistics); the
            /// cartridges have none.
            pub wStatsBattleTurns: Option<Sym>,
            /// Where the stp builds count a turn (after both sides have chosen): counted on the
            /// host where the game keeps no counter.
            pub TurnCounted: Sym,
        }

        impl Addrs {
            /// The symbols looked up by name (each with the names other builds give it).
            pub const NAMES: &[&[&str]] = &[$(&[$name $(, $alt)*]),*];

            pub fn resolve(syms: &Symbols) -> Result<Addrs> {
                let random = syms.require("Random_")?;
                Ok(Addrs {
                    $($field: syms.require($name)$(.or_else(|_| syms.require($alt)))*?,)*
                    Random_end: syms.next_after(random).unwrap_or(random.offset(0x13)),
                    wStatsBattleTurns: syms.get("wStatsBattleTurns"),
                    TurnCounted: syms.require("MainInBattleLoop.noLinkBattle")?,
                })
            }
        }
    };
}

addrs! {
    // Code
    Random_ = "Random_",
    MainInBattleLoop = "MainInBattleLoop",
    RandomizeDamage = "RandomizeDamage",
    CriticalHitTest = "CriticalHitTest",
    ExecuteEnemyMove = "ExecuteEnemyMove",

    // HRAM
    hRandomAdd = "hRandomAdd",
    hRandomSub = "hRandomSub",
    hLoadedROMBank = "hLoadedROMBank",
    hWhoseTurn = "hWhoseTurn",

    // Options, menus, screen
    wOptions = "wOptions",
    // pret: wStatusFlags5.
    wd730 = "wd730" | "wStatusFlags5",
    wTileMap = "wTileMap",
    wCurrentMenuItem = "wCurrentMenuItem",
    wTopMenuItemX = "wTopMenuItemX",
    wTopMenuItemY = "wTopMenuItemY",

    // Battle meta
    wIsInBattle = "wIsInBattle",
    wBattleType = "wBattleType",
    wLinkState = "wLinkState",
    wCurOpponent = "wCurOpponent",
    wTrainerClass = "wTrainerClass",
    wTrainerNo = "wTrainerNo",
    wTrainerName = "wTrainerName",
    wEnemyMonPartyPos = "wEnemyMonPartyPos",
    wPlayerMonNumber = "wPlayerMonNumber",
    wDamage = "wDamage",
    wCriticalHitOrOHKO = "wCriticalHitOrOHKO",
    wMoveMissed = "wMoveMissed",
    wPlayerSelectedMove = "wPlayerSelectedMove",
    wEnemySelectedMove = "wEnemySelectedMove",
    wPlayerMoveNum = "wPlayerMoveNum",
    wEnemyMoveNum = "wEnemyMoveNum",
    wPlayerUsedMove = "wPlayerUsedMove",
    wEnemyUsedMove = "wEnemyUsedMove",

    // Battle structs
    wBattleMon = "wBattleMon",
    wEnemyMon = "wEnemyMon",
    wBattleMonNick = "wBattleMonNick",
    wEnemyMonNick = "wEnemyMonNick",
    wPlayerMonStatMods = "wPlayerMonStatMods",
    wEnemyMonStatMods = "wEnemyMonStatMods",
    wPlayerBattleStatus1 = "wPlayerBattleStatus1",
    wEnemyBattleStatus1 = "wEnemyBattleStatus1",
    wPlayerConfusedCounter = "wPlayerConfusedCounter",
    wEnemyConfusedCounter = "wEnemyConfusedCounter",
    wPlayerToxicCounter = "wPlayerToxicCounter",
    wEnemyToxicCounter = "wEnemyToxicCounter",
    wPlayerDisabledMove = "wPlayerDisabledMove",
    wEnemyDisabledMove = "wEnemyDisabledMove",
    wPlayerSubstituteHP = "wPlayerSubstituteHP",
    wEnemySubstituteHP = "wEnemySubstituteHP",

    // Parties
    wPartyCount = "wPartyCount",
    wPartySpecies = "wPartySpecies",
    wPartyMon1 = "wPartyMon1",
    wPartyMonOT = "wPartyMonOT",
    wPartyMonNicks = "wPartyMonNicks",
    wEnemyPartyCount = "wEnemyPartyCount",
    wEnemyPartySpecies = "wEnemyPartySpecies",
    wEnemyMon1 = "wEnemyMon1",
    wObtainedBadges = "wObtainedBadges",
    wPlayerName = "wPlayerName",
    wPlayerID = "wPlayerID",

    // Overworld
    wCurMap = "wCurMap",
    wSpritePlayerStateData1PictureID = "wSpritePlayerStateData1PictureID",
}

impl Addrs {
    /// HRAM offset of the game's current-ROM-bank variable (for bank-checked breakpoints).
    pub fn rom_bank_hram(&self) -> usize {
        (self.hLoadedROMBank.addr - 0xFF80) as usize
    }
}
