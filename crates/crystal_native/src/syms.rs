//! The addresses the engine uses, looked up by name in the build's `.sym` file once, when the
//! [`Engine`](crate::Engine) is made. RAM symbols are plain addresses (the image maps WRAM bank 1
//! at `D000`); ROM symbols keep their bank.
//!
//! A field is the symbol's own name, or `field = "Name.local"` for a local label.

macro_rules! syms {
    ($(#[$meta:meta])* $name:ident: $ty:ty, $conv:expr; $($field:ident $(= $label:literal)?),* $(,)?) => {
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
                Ok($name { $($field: conv(s.require(syms!(@name $field $($label)?))?),)* })
            }
        }
    };
    (@name $field:ident $label:literal) => { $label };
    (@name $field:ident) => { stringify!($field) };
}

syms! {
    /// Work RAM and high RAM.
    Ram: u16, |s| s.addr;
    // HRAM
    hRandomAdd, hRandomSub, hBattleTurn, hROMBank, hSerialConnectionStatus,
    hMultiplicand, hMultiplier, hProduct, hDividend, hDivisor, hQuotient, hRemainder, hMathBuffer,

    // Battle meta
    wBattleMode, wBattleType, wBattleResult, wBattleEnded, wLinkMode, wOtherTrainerClass, wOtherTrainerID,
    wTrainerClass, wBattleTurnCounter, wBattleHasJustStarted, wBattlePlayerAction, wBattleAction,
    wPlayerIsSwitching, wEnemyIsSwitching, wPlayerJustGotFrozen, wEnemyJustGotFrozen, wForcedSwitch,
    wCurOTMon, wCurBattleMon, wCurPartyMon, wCurPartySpecies, wTempBattleMonSpecies, wTempEnemyMonSpecies,
    wLastPlayerMon, wEnemySwitchMonIndex, wEnemyTurnsTaken, wPlayerTurnsTaken, wOptions,
    wBattleParticipantsNotFainted, wBattleParticipantsIncludingFainted, wPredefHL, wEnemyTrainerItem1,
    wEnemyTrainerItem2, wEnemyTrainerBaseReward, wEnemyTrainerAIFlags, wEnemyItemState,
    wEnemyAIMoveScores, wEnemySubStatus5,

    // Moves and the turn
    wCurDamage, wCriticalHit, wTypeModifier, wAttackMissed, wEffectFailed, wBattleAnimParam,
    wAlreadyDisobeyed, wAlreadyFailed, wSomeoneIsRampaging, wTurnEnded, wNumHits, wFXAnimID,
    wCurPlayerMove, wCurEnemyMove, wLastPlayerMove, wLastEnemyMove, wLastPlayerCounterMove,
    wLastEnemyCounterMove, wPlayerMoveStruct, wEnemyMoveStruct, wPlayerMoveStructEffect,
    wEnemyMoveStructEffect, wPlayerMoveStructPower, wEnemyMoveStructPower, wPlayerMoveStructType,
    wEnemyMoveStructType, wPlayerMoveStructAccuracy, wEnemyMoveStructAccuracy,
    wPlayerMoveStructAnimation, wEnemyMoveStructAnimation, wPlayerMoveStructEffectChance,
    wEnemyMoveStructEffectChance, wPlayerMoveStructPP, wEnemyMoveStructPP,
    wCurMoveNum, wCurEnemyMoveNum, wDisabledMove, wEnemyDisabledMove,
    wBattleScriptBuffer, wBattleScriptBufferAddress, wNamedObjectIndex, wPutativeTMHMMove,


    // Battle structs
    wBattleMon, wBattleMonSpecies, wBattleMonItem, wBattleMonMoves, wBattleMonDVs, wBattleMonPP,
    wBattleMonHappiness, wBattleMonLevel, wBattleMonStatus, wBattleMonHP, wBattleMonMaxHP,
    wBattleMonAttack, wBattleMonSpeed, wBattleMonType1, wBattleMonType2,
    wEnemyMon, wEnemyMonSpecies, wEnemyMonItem, wEnemyMonMoves, wEnemyMonDVs, wEnemyMonPP,
    wEnemyMonHappiness, wEnemyMonLevel, wEnemyMonStatus, wEnemyMonHP, wEnemyMonMaxHP,
    wEnemyMonAttack, wEnemyMonSpeed, wEnemyMonType1, wEnemyMonType2,
    wPlayerSubStatus1, wPlayerSubStatus2, wPlayerSubStatus3, wPlayerSubStatus4, wPlayerSubStatus5,
    wEnemySubStatus1, wEnemySubStatus2, wEnemySubStatus3, wEnemySubStatus4,
    wPlayerStatLevels, wEnemyStatLevels, wPlayerAtkLevel, wEnemyAtkLevel,
    wPlayerConfuseCount, wEnemyConfuseCount, wPlayerToxicCount, wEnemyToxicCount,
    wPlayerDisableCount, wEnemyDisableCount, wPlayerEncoreCount, wEnemyEncoreCount,
    wPlayerPerishCount, wEnemyPerishCount, wPlayerFuryCutterCount, wEnemyFuryCutterCount,
    wPlayerProtectCount, wEnemyProtectCount, wPlayerRolloutCount, wEnemyRolloutCount,
    wPlayerWrapCount, wEnemyWrapCount, wPlayerCharging, wEnemyCharging,
    wPlayerScreens, wEnemyScreens, wPlayerSafeguardCount, wPlayerLightScreenCount, wPlayerReflectCount,
    wEnemySafeguardCount, wEnemyLightScreenCount, wEnemyReflectCount,
    wBattleWeather, wWeatherCount, wPlayerAttack, wEnemyAttack, wPlayerStats, wEnemyStats,
    wPlayerDamageTaken, wEnemyDamageTaken, wPlayerSubstituteHP, wEnemySubstituteHP,
    wPlayerFutureSightCount, wEnemyFutureSightCount, wPlayerFutureSightDamage, wEnemyFutureSightDamage,
    wPlayerMinimized, wEnemyMinimized,

    // Parties
    wPartyCount, wPartySpecies, wPartyMons, wPartyMon1, wPartyMon1Species, wPartyMon1Level,
    wPartyMon1HP, wPartyMon1Item, wPartyMon1Moves, wPartyMon1PP, wPartyMon1Status,
    wOTPartyCount, wOTPartySpecies, wOTPartyMons, wOTPartyMon1, wOTPartyMon1Species, wOTPartyMon1Level,
    wOTPartyMon1HP, wOTPartyMon1Item, wOTPartyMon1Moves, wOTPartyMon1PP,
    wJohtoBadges, wKantoBadges,

    // Damage
    wEnemyMonDefense, wBattleMonDefense, wEnemyMonSpclDef, wBattleMonSpclDef, wBattleMonSpclAtk,
    wEnemyMonSpclAtk, wEnemyDefense, wPlayerDefense, wEnemySpDef, wPlayerSpDef, wPlayerSpAtk, wEnemySpAtk,
    wPlayerSAtkLevel, wEnemySDefLevel, wPlayerDefLevel, wEnemyDefLevel, wEnemySAtkLevel, wPlayerSDefLevel,
    wPlayerAccLevel, wEnemyEvaLevel, wEnemyAccLevel, wPlayerEvaLevel, wTypeMatchup, wCurType,
    wHPBuffer1, wHPBuffer2, wHPBuffer3, wWhichHPBar, wCurSpecies, wPlayerUsedMoves, wPlayerID,
    wInBattleTowerBattle, wPlayerRageCounter, wEnemyRageCounter, wEnemyGoesFirst,
    wNumFleeAttempts, wMoveSelectionMenuType, wUnusedPlayerLockedMove, wSwappingMove,
}

syms! {
    /// ROM: code (for `native-check`'s names) and data tables.
    RomSyms: crystal::Sym, |s| s;
    MoveEffectsPointers, MoveEffects, BattleCommandPointers, Moves, BaseData, ItemAttributes,
    TypeMatchups, CriticalHitChances, CriticalHitMoves, StatLevelMultipliers, StatLevelMultipliers_Applied,
    TypeBoostItems, AccuracyLevelMultipliers, FlailReversalPower, WeatherTypeModifiers, WeatherMoveModifiers,
    BadgeTypeBoosts, MoveEffectPriorities,
    BattleTurn, BattleCommand_CheckTurn, Random, DoMove,
}
