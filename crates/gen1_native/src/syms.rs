//! The addresses the engine uses, looked up by name in the build's `.sym` file once, when the
//! [`Engine`](crate::Engine) is made. RAM symbols are plain addresses (Generation 1 has one WRAM
//! bank); ROM symbols keep their bank.
//!
//! A field is the symbol's own name, or `field = "Name" | "OtherName"` where builds differ (pret
//! renamed some labels after the stp builds forked).

macro_rules! syms {
    ($(#[$meta:meta])* $name:ident: $ty:ty, $conv:expr; $($field:ident $(= $label:literal $(| $alt:literal)*)?),* $(,)?) => {
        $(#[$meta])*
        #[allow(non_snake_case)]
        #[derive(Clone, Debug)]
        pub struct $name {
            $(pub $field: $ty,)*
        }

        impl $name {
            #[allow(unused_variables)]
            pub fn resolve(s: &crystal::Symbols) -> anyhow::Result<$name> {
                let conv: fn(crystal::Sym) -> $ty = $conv;
                Ok($name { $($field: conv(syms!(@get s, $field $(, $label $(, $alt)*)?)?),)* })
            }
        }
    };
    (@get $s:ident, $field:ident, $label:literal $(, $alt:literal)*) => {
        $s.require($label)$(.or_else(|_| $s.require($alt)))*
    };
    (@get $s:ident, $field:ident) => { $s.require(stringify!($field)) };
}

syms! {
    /// Work RAM and high RAM.
    Ram: u16, |s| s.addr;
    // HRAM
    hWhoseTurn, hRandomAdd, hRandomSub, hMultiplicand, hMultiplier, hProduct, hDividend, hDivisor,
    hQuotient, hRemainder, hSerialConnectionStatus, hLoadedROMBank,

    // Battle meta
    wIsInBattle, wLinkState, wBattleType, wTrainerClass, wCurOpponent, wTrainerNo, wObtainedBadges, wPlayerID,
    wOptions, wAICount, wAILayer2Encouragement, wFirstMonsNotOutYet, wActionResultOrTookBattleTurn,
    wEscapedFromBattle, wInHandlePlayerMonFainted, wCurMap,

    // The turn
    wPlayerSelectedMove, wEnemySelectedMove, wPlayerMoveListIndex, wEnemyMoveListIndex,
    wPlayerUsedMove, wEnemyUsedMove, wDamage, wCriticalHitOrOHKO, wMoveMissed, wMoveDidntMiss,
    wMonIsDisobedient, wDamageMultipliers, wPlayerNumAttacksLeft, wEnemyNumAttacksLeft,
    wPlayerNumHits, wEnemyNumHits, wMoveMenuType, wAnimationID, wAnimationType, wMenuItemToSwap,
    wCurrentMenuItem, wMaxMenuItem, wTypeEffectiveness, wMoveType, wBuffer,
    wCalculateWhoseStats, wTotalPayDayMoney,
    wNamedObjectIndex = "wNamedObjectIndex" | "wd11e",
    wCurSpecies = "wCurSpecies" | "wd0b5",
    wCurEnemyLevel = "wCurEnemyLevel" | "wCurEnemyLVL",

    // Move structs
    wPlayerMoveNum, wPlayerMoveEffect, wPlayerMovePower, wPlayerMoveType, wPlayerMoveAccuracy, wPlayerMoveMaxPP,
    wEnemyMoveNum, wEnemyMoveEffect, wEnemyMovePower, wEnemyMoveType, wEnemyMoveAccuracy, wEnemyMoveMaxPP,

    // Battle structs
    wBattleMon, wBattleMonSpecies, wBattleMonHP, wBattleMonStatus, wBattleMonType, wBattleMonMoves,
    wBattleMonDVs, wBattleMonLevel, wBattleMonMaxHP, wBattleMonAttack, wBattleMonDefense, wBattleMonSpeed,
    wBattleMonSpecial, wBattleMonPP,
    wEnemyMon, wEnemyMonSpecies, wEnemyMonHP, wEnemyMonStatus, wEnemyMonType, wEnemyMonMoves,
    wEnemyMonDVs, wEnemyMonLevel, wEnemyMonMaxHP, wEnemyMonAttack, wEnemyMonDefense, wEnemyMonSpeed,
    wEnemyMonSpecial, wEnemyMonPP, wEnemyMonSpecies2,
    wPlayerBattleStatus1, wPlayerBattleStatus2, wPlayerBattleStatus3,
    wEnemyBattleStatus1, wEnemyBattleStatus2, wEnemyBattleStatus3,
    wPlayerConfusedCounter, wEnemyConfusedCounter, wPlayerToxicCounter, wEnemyToxicCounter,
    wPlayerDisabledMove, wEnemyDisabledMove, wPlayerDisabledMoveNumber, wEnemyDisabledMoveNumber,
    wPlayerBideAccumulatedDamage, wEnemyBideAccumulatedDamage,
    wPlayerMonStatMods, wEnemyMonStatMods, wPlayerMonAccuracyMod, wEnemyMonAccuracyMod,
    wPlayerMonEvasionMod, wEnemyMonEvasionMod, wPlayerMonUnmodifiedAttack, wEnemyMonUnmodifiedAttack,
    wPlayerSubstituteHP, wEnemySubstituteHP,
    wHPBarOldHP, wHPBarNewHP, wHPBarMaxHP, wHPBarType,

    // Parties
    wPlayerMonNumber, wEnemyMonPartyPos, wPartyCount, wPartyMon1, wPartyMon1Attack, wPartyMon1Defense,
    wPartyMon1Special, wPartyMon1PP, wPartyMon1OTID, wEnemyPartyCount, wEnemyMon1, wEnemyMon1PP,

    // Pokémon data
    wMonHeader, wMonHIndex, wMonHBaseSpeed, wLoadedMonSpeedExp,
}

syms! {
    /// ROM: data tables and the routines `native-check` names.
    RomSyms: crystal::Sym, |s| s;
    Moves, MoveEffectPointerTable, TypeEffects, HighCriticalMoves, StatModifierRatios, BaseStats,
    ResidualEffects1, SetDamageEffects, ResidualEffects2, AlwaysHappenSideEffects, SpecialEffects,
    SpecialEffectsCont, DecrementPP, AIGetTypeEffectiveness, MainInBattleLoop, Random, BattleRandom,
}
