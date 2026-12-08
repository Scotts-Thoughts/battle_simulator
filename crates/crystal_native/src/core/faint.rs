//! `core.asm`: an enemy Pokémon fainting (`HandleEnemyMonFaint` and what it calls): experience
//! and level-ups (`GiveExperiencePoints`), the trainer's next Pokémon coming in (`EnemySwitch`,
//! `LoadEnemyMon`), winning (`WinTrainerBattle`), and the stat routines that go with a switch
//! (badge boosts, status effects on stats, stat level multipliers).
//!
//! The routines under `engine/pokemon/` these use (base data, stat and experience formulas,
//! learning moves, happiness, the predef and flag helpers) are in `faint_pokemon.rs`.
//!
//! Display is skipped (pictures, the HUD, slides, HP and experience bars, text, sound), but the
//! state the display routines leave in WRAM is not: the HUD routines leave `wCurPartySpecies`,
//! the base data, `wMonType` and the level they printed (`wTextDecimalByte`, which shares its
//! byte with `wTempSpecies`, `wTypeMatchup` and others); the party ball HUD leaves
//! `wBattleHUDTiles`. Those are written as the game writes them (`*_state` routines).
//!
//! Covered: trainer battles, single-player, with the Set battle style. A wild, link, mobile or
//! Battle Tower battle, both Pokémon fainting together, the player's side fainting and the Shift
//! style's "will you switch?" stop the battle as unsupported.

#[path = "faint_pokemon.rs"]
mod pokemon;

use crate::consts::*;
use crate::{Battle, Event};

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.faint`. RAM symbols are used
    /// through their `.addr`.
    FaintSyms: crystal::Sym, |s| s;
    // RAM: the battle
    wWhichMonFaintedFirst, wBattleLowHealthAlarm, wLowHealthAlarm, wEnemyMonBaseStats, wEnemyMonEnd,
    wBackupEnemyMonBaseStats, wGivingExperienceToExpShareHolders, wEnemyMonBaseExp, wEnemyMonCatchRate,
    wTempByteValue, wExperienceGained, wApplyStatLevelMultipliersToEnemy, wEnemyHPAtTimeOfPlayerSwitch,
    wEnemyEffectivenessVsPlayerMons, wPlayerEffectivenessVsEnemyMons, wEnemyMonStats, wEnemyBackupDVs,
    wBattleMonNickname, wEnemyMonNickname, wEnemySwitchMonIndex, wBattleHUDTiles, wPlaceBallsX,
    wPlaceBallsDirection, wTextDecimalByte, wBattleReward, wAmuletCoin, wEnemyMonHappiness,
    // RAM: parties, Pokémon data, names
    wMonType, wTempPP, wCurPartyLevel, wTempLevel, wTempSpecies, wEvolvableFlags, wCurBaseData, wBaseDexNo,
    wBaseStats, wBaseType1, wBaseType2, wBaseCatchRate, wBaseExp, wBaseGrowthRate, wPartyMonNicknames,
    wOTPartyMonNicknames, wStringBuffer1, wMonOrItemNameBuffer, wNamedObjectType, wUnusedNamesPointer,
    wPredefID, wPredefAddress, wPartyMon1CaughtLocation, wPartyMon1Happiness, wPartyMon1Exp,
    wPartyMon1DVs, wOTPartyMon1DVs, wOTPartyMon1Level, wOTPartyMon1Status, wTempMon, wTempMonSpecies,
    wTempMonExp, wTempMonLevel, wTempMonDVs, wUnownLetter, wPartyMenuCursor, wNumMoves,
    // RAM: the player
    wMapGroup, wMapNumber, wFirstUnownSeen, wUnlockedUnowns, wPokedexSeen, wMomSavingMoney, wMoney,
    wMomsMoney,
    // ROM
    PredefPointers, SmallFarFlagActionPredef, CalcMonStatsPredef, LearnLevelMovesPredef, LearnMovePredef,
    CopyMonToTempMonPredef, GetUnownLetterPredef, GrowthRates,
    EvosAttacksPointers, HappinessChanges, MapGroupPointers, PokemonNames, TrainerClassDVs,
    NickTextCommands = "CorrectNickErrors.textcommands", HMMoves = "IsHMMove.HMMoves",
    UnlockedUnownLetterSets, wTrainerHUDTiles, EnemyHUDBorderTiles = "DrawEnemyHUDBorder.tiles",
    PlayerHUDBorderTiles = "DrawPlayerHUDBorder.tiles",
}

/// `SmallFarFlagAction`'s actions (`b`).
const RESET_FLAG: u8 = 0;
const SET_FLAG: u8 = 1;
const CHECK_FLAG: u8 = 2;

/// `wBattleMode`.
const WILD_BATTLE: u8 = 1;

/// `MAX_MONEY` as the three big-endian bytes the game compares with.
const MAX_MONEY_BYTES: [u8; 3] = [(MAX_MONEY >> 16) as u8, (MAX_MONEY >> 8) as u8, MAX_MONEY as u8];

impl Battle<'_> {
    /// The address of attribute `off` of party mon `n` in the party at `base` (`GetPartyLocation`
    /// on `base + off`, `AddNTimes` by `PARTYMON_STRUCT_LENGTH`).
    fn party_loc(&self, base: u16, off: u8, n: u8) -> u16 {
        base + off as u16 + n as u16 * PARTYMON_STRUCT_LENGTH as u16
    }

    /// `GetPartyParamLocation`: attribute `off` of the player's party mon `wCurPartyMon`.
    fn party_param(&self, off: u8) -> u16 {
        self.party_loc(self.e.ram.wPartyMon1, off, self.r(self.e.ram.wCurPartyMon))
    }

    // --- an enemy fainting --------------------------------------------------------------------

    /// `HandleEnemyMonFaint`.
    pub(crate) fn handle_enemy_mon_faint(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 || self.bit(r.wInBattleTowerBattle, 0) || self.r(r.wBattleMode) == WILD_BATTLE {
            return self.unsupported("an enemy fainting outside a trainer battle (wild, link, Battle Tower)");
        }
        // FaintEnemyPokemon: sound, the animation and the text (and the stp's statistics).
        if self.player_fainted() {
            // FaintYourPokemon: a solo run ends when its Pokémon faints.
            self.flush();
            return self.unsupported("both Pokémon fainted");
        }
        self.w(self.e.faint.wWhichMonFaintedFirst.addr, 0);
        self.update_battle_state_and_experience_after_enemy_faint();
        if self.halted() {
            return;
        }
        if self.check_player_party_for_fit_mon() == 0 {
            return self.unsupported("LostBattle");
        }
        // The player's Pokémon is still up (checked above): UpdatePlayerHUD.
        self.update_player_hud_state();
        // (A delay; the battle mode is a trainer's.)
        if self.check_enemy_trainer_defeated() {
            return self.win_trainer_battle();
        }
        // .player_mon_not_fainted
        let r = &self.e.ram;
        self.w(r.wBattlePlayerAction, BATTLEPLAYERACTION_USEITEM);
        let forfeit = self.handle_enemy_switch();
        if self.halted() {
            return;
        }
        if forfeit {
            return self.unsupported("WildFled_EnemyFled_LinkBattleCanceled");
        }
        self.w(self.e.ram.wBattlePlayerAction, 0);
    }

    /// `UpdateBattleStateAndExperienceAfterEnemyFaint` (trainer battles; the player's Pokémon is
    /// up).
    fn update_battle_state_and_experience_after_enemy_faint(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.update_battle_mon_in_party();
        // A trainer battle: the fainted mon's HP in the party is 0.
        let hp = self.party_loc(r.wOTPartyMon1, MON_HP, self.r(r.wCurOTMon));
        self.w16(hp, 0);
        // .wild
        self.res(r.wPlayerSubStatus3, SUBSTATUS_IN_LOOP);
        self.w16(r.wEnemyDamageTaken, 0);
        self.new_enemy_mon_status();
        self.break_attraction();
        // .trainer (the player's Pokémon did not faint)
        if self.check_player_party_for_fit_mon() == 0 {
            return;
        }
        // (EmptyBattleTextbox, LoadTilemapToTempTilemap.)
        let res = self.r(r.wBattleResult) & BATTLERESULT_BITMASK;
        self.w(r.wBattleResult, res); // WIN
        let base = f.wEnemyMonBaseStats.addr;
        let len = f.wEnemyMonEnd.addr - base;
        if self.is_any_mon_holding_exp_share().1 != 0 {
            for i in 0..len {
                let v = self.r(base + i) >> 1;
                self.w(base + i, v);
            }
        }
        // .skip_exp
        self.copy(base, f.wBackupEnemyMonBaseStats.addr, len);
        self.w(f.wGivingExperienceToExpShareHolders.addr, 0);
        self.give_experience_points();
        if self.halted() {
            return;
        }
        let (holders, count) = self.is_any_mon_holding_exp_share();
        if count == 0 {
            return;
        }
        let saved = self.r(r.wBattleParticipantsNotFainted);
        self.w(r.wBattleParticipantsNotFainted, holders);
        self.copy(f.wBackupEnemyMonBaseStats.addr, base, len);
        self.w(f.wGivingExperienceToExpShareHolders.addr, 1);
        self.give_experience_points();
        self.w(self.e.ram.wBattleParticipantsNotFainted, saved);
    }

    /// `IsAnyMonHoldingExpShare`: the party mons (bit per slot) that are up and hold an Exp.
    /// Share, and how many (the routine's `d` and `e`; z when none).
    fn is_any_mon_holding_exp_share(&self) -> (u8, u8) {
        let r = &self.e.ram;
        let mut d = 0u8;
        let mut c = 1u8;
        for i in 0..self.r(r.wPartyCount) {
            let up = self.r16(self.party_loc(r.wPartyMon1, MON_HP, i)) != 0;
            if up && self.r(self.party_loc(r.wPartyMon1, MON_ITEM, i)) == EXP_SHARE {
                d |= c;
            }
            c = c.wrapping_shl(1);
        }
        // .loop2 counts the low PARTY_LENGTH bits.
        let e = (0..PARTY_LENGTH).filter(|&b| d & (1 << b) != 0).count() as u8;
        (d, e)
    }

    /// `CheckEnemyTrainerDefeated`: true (z) when every Pokémon of the trainer's has 0 HP.
    fn check_enemy_trainer_defeated(&self) -> bool {
        let r = &self.e.ram;
        let mut a = 0u8;
        for i in 0..self.r(r.wOTPartyCount) {
            let hp = self.party_loc(r.wOTPartyMon1, MON_HP, i);
            a |= self.r(hp) | self.r(hp + 1);
        }
        a == 0
    }

    /// `HandleEnemySwitch` (not linked, the player's Pokémon up): the trainer's next Pokémon.
    /// True (z) when the battle was forfeited (link battles only).
    fn handle_enemy_switch(&mut self) -> bool {
        // UpdateHPPal on wEnemyHPPal and WaitBGMap: display.
        self.enemy_switch_trainer_hud_state();
        if self.player_fainted() {
            self.unsupported("HandleEnemySwitch with the player's Pokémon fainted");
            return false;
        }
        !self.enemy_party_mon_entrance(0)
    }

    /// `EnemyPartyMonEntrance`: `a` 0 lets the player be asked to switch (`EnemySwitch`), else
    /// `EnemySwitch_SetMode`. Returns nz (true).
    pub(crate) fn enemy_party_mon_entrance(&mut self, a: u8) -> bool {
        let r = &self.e.ram;
        self.w(self.e.faint.wEnemySwitchMonIndex.addr, 0);
        self.new_enemy_mon_status();
        self.reset_enemy_stat_levels();
        self.break_attraction();
        if a == 0 {
            self.enemy_switch();
        } else {
            self.enemy_switch_set_mode();
        }
        if self.halted() {
            return true;
        }
        self.reset_battle_participants();
        self.set_enemy_turn();
        self.spikes_damage();
        if self.halted() {
            return true;
        }
        self.w(r.wEnemyMoveStruct + MOVE_ANIM as u16, 0);
        self.w(r.wBattlePlayerAction, 0);
        true
    }

    /// `WinTrainerBattle`: the battle is won. The money is paid (with the Amulet Coin and Mom's
    /// savings); the music, the slide and the texts are display.
    fn win_trainer_battle(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        // StopDangerSound
        self.w(f.wLowHealthAlarm.addr, 0);
        self.w(f.wBattleLowHealthAlarm.addr, 1);
        self.w(r.wBattleEnded, 1);
        // (PlayVictoryMusic, Battle_GetTrainerName and the text; mobile, link and Battle Tower
        // battles were turned away at the start.)
        // BattleWinSlideInEnemyTrainerFrontpic
        self.w(r.wTempEnemyMonSpecies, 0);
        let class = self.r(r.wOtherTrainerClass);
        self.w(r.wTrainerClass, class);
        if self.r(r.wBattleType) == BATTLETYPE_CANLOSE {
            // predef HealParty, after a battle the player may lose.
            return self.unsupported("HealParty after a BATTLETYPE_CANLOSE battle");
        }
        // (PrintWinLossText; the Pokémaniac count is the stp's statistics.)
        // .give_money
        if self.r(f.wAmuletCoin.addr) != 0 {
            self.double_reward();
        }
        // Mom's shares of four (none once her account is full): the saving setting itself, 1
        // (some) or 2 (half), and 3 (all) made 4 (the `inc a` the source calls TRUE).
        let mut b = 0u8;
        if self.money_below_max(f.wMomsMoney.addr) {
            b = self.r(f.wMomSavingMoney.addr) & MOM_SAVING_MONEY_MASK;
            if b == (1 << MOM_SAVING_SOME_MONEY_F) | (1 << MOM_SAVING_HALF_MONEY_F) {
                b += 1;
            }
        }
        // .okay: four shares of the reward, b of them to Mom.
        let mut c = 4u8;
        while b != 0 {
            self.add_battle_money_to_account(f.wMomsMoney.addr);
            c = c.wrapping_sub(1);
            b -= 1;
        }
        while c != 0 {
            self.add_battle_money_to_account(f.wMoney.addr);
            c -= 1;
        }
        self.double_reward();
        self.double_reward();
        // (The "got ¥" or "sent to Mom" text.)
        self.emit(Event::Changed);
    }

    /// `WinTrainerBattle.DoubleReward`: `wBattleReward` (3 bytes) doubled, `FFFFFF` on overflow.
    fn double_reward(&mut self) {
        let at = self.e.faint.wBattleReward.addr;
        let v = (self.r(at) as u32) << 16 | (self.r(at + 1) as u32) << 8 | self.r(at + 2) as u32;
        let d = v << 1;
        let d = if d > 0xff_ffff { 0xff_ffff } else { d };
        self.w(at, (d >> 16) as u8);
        self.w(at + 1, (d >> 8) as u8);
        self.w(at + 2, d as u8);
    }

    /// `WinTrainerBattle.CheckMaxedOutMomMoney` (and the check ending `AddBattleMoneyToAccount`):
    /// true (carry) when the 3-byte amount at `at` is below `MAX_MONEY`.
    fn money_below_max(&self, at: u16) -> bool {
        [self.r(at), self.r(at + 1), self.r(at + 2)] < MAX_MONEY_BYTES
    }

    /// `AddBattleMoneyToAccount`: add `wBattleReward` to the account at `account` (3 bytes, big
    /// endian), capped at `MAX_MONEY`. (The stp's money statistics are skipped.)
    fn add_battle_money_to_account(&mut self, account: u16) {
        let reward = self.e.faint.wBattleReward.addr;
        let mut carry = 0u16;
        for i in (0..3u16).rev() {
            let s = self.r(account + i) as u16 + self.r(reward + i) as u16 + carry;
            self.w(account + i, s as u8);
            carry = s >> 8;
        }
        if self.money_below_max(account) {
            return;
        }
        for (i, v) in MAX_MONEY_BYTES.into_iter().enumerate() {
            self.w(account + i as u16, v);
        }
    }

    // --- the trainer's next Pokémon -----------------------------------------------------------

    /// `ForceEnemySwitch`: the trainer's Pokémon `wEnemySwitchMonIndex` (1-based) comes in.
    pub(crate) fn force_enemy_switch(&mut self) {
        self.reset_enemy_battle_vars();
        let b = self.r(self.e.faint.wEnemySwitchMonIndex.addr).wrapping_sub(1);
        self.load_enemy_mon_to_switch_to(b);
        if self.halted() {
            return;
        }
        // ClearEnemyMonBox: display.
        self.new_enemy_mon_status();
        self.reset_enemy_stat_levels();
        self.show_set_enemy_mon_and_send_out_animation();
        self.break_attraction();
        self.reset_battle_participants();
    }

    /// `EnemySwitch`: with the Shift style the player would be asked whether to switch too.
    pub(crate) fn enemy_switch(&mut self) {
        if !self.check_whether_to_ask_switch() {
            return self.enemy_switch_set_mode();
        }
        // Shift Mode: ResetEnemyBattleVars, the next Pokémon, then OfferSwitch.
        self.unsupported("the Shift battle style (OfferSwitch)");
    }

    /// `EnemySwitch_SetMode`.
    pub(crate) fn enemy_switch_set_mode(&mut self) {
        self.reset_enemy_battle_vars();
        let b = match self.check_whether_switchmon_is_predetermined() {
            Some(b) => b,
            None => self.find_mon_in_ot_party_to_switch_into_battle(),
        };
        if self.halted() {
            return;
        }
        self.load_enemy_mon_to_switch_to(b);
        if self.halted() {
            return;
        }
        self.w(self.e.ram.wEnemyIsSwitching, 1);
        // ClearEnemyMonBox, ShowBattleTextEnemySentOut: display.
        self.show_set_enemy_mon_and_send_out_animation();
    }

    /// `CheckWhetherSwitchmonIsPredetermined`: the party slot to send out if it is decided
    /// already (carry), `None` when the AI picks.
    fn check_whether_switchmon_is_predetermined(&mut self) -> Option<u8> {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 {
            self.unsupported("CheckWhetherSwitchmonIsPredetermined in a link battle");
            return Some(0);
        }
        let i = self.r(self.e.faint.wEnemySwitchMonIndex.addr);
        if i != 0 {
            return Some(i - 1);
        }
        if self.r(r.wBattleHasJustStarted) != 0 {
            return Some(0);
        }
        None
    }

    /// `ResetEnemyBattleVars` (the slide and the empty text box are display; the menu header
    /// only touches the menu and window stack).
    fn reset_enemy_battle_vars(&mut self) {
        let r = &self.e.ram;
        for a in [r.wLastPlayerCounterMove, r.wLastEnemyCounterMove, r.wLastEnemyMove, r.wCurEnemyMove] {
            self.w(a, 0);
        }
        self.w(r.wEnemyItemState, 0xff);
        self.w(r.wPlayerWrapCount, 0);
    }

    /// `ResetBattleParticipants`.
    pub(crate) fn reset_battle_participants(&mut self) {
        let r = &self.e.ram;
        self.w(r.wBattleParticipantsNotFainted, 0);
        self.w(r.wBattleParticipantsIncludingFainted, 0);
        self.add_battle_participant();
    }

    /// `AddBattleParticipant`: the player's Pokémon out is a participant.
    pub(crate) fn add_battle_participant(&mut self) {
        let r = &self.e.ram;
        let c = self.r(r.wCurBattleMon);
        self.small_far_flag_action(r.wBattleParticipantsNotFainted, SET_FLAG, c);
        self.small_far_flag_action(r.wBattleParticipantsIncludingFainted, SET_FLAG, c);
    }

    /// `FindMonInOTPartyToSwitchIntoBattle`: the AI's pick of the trainer's next Pokémon.
    fn find_mon_in_ot_party_to_switch_into_battle(&mut self) -> u8 {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let (enemy, player) = (f.wEnemyEffectivenessVsPlayerMons.addr, f.wPlayerEffectivenessVsEnemyMons.addr);
        let mut b = 0xffu8;
        self.w(enemy, 1);
        self.w(player, 1);
        loop {
            let v = self.r(enemy) << 1;
            self.w(enemy, v);
            let v = self.r(player) << 1;
            self.w(player, v);
            b = b.wrapping_add(1);
            if self.r(r.wOTPartyCount) == b {
                return self.score_mon_type_matchups();
            }
            let fainted = self.r16(self.party_loc(r.wOTPartyMon1, MON_HP, b)) == 0;
            if self.r(r.wCurOTMon) == b || fainted {
                // .discourage
                self.set(player, 0);
                continue;
            }
            self.look_up_the_effectiveness_of_every_move(b);
            self.is_the_player_mon_types_effective_against_ot_mon(b);
        }
    }

    /// `LookUpTheEffectivenessOfEveryMove`: bit 0 of `wEnemyEffectivenessVsPlayerMons` when one of
    /// OT mon `b`'s moves is super effective against the player's Pokémon (each move is copied
    /// to `wEnemyMoveStruct` to check it).
    fn look_up_the_effectiveness_of_every_move(&mut self, b: u8) {
        let r = &self.e.ram;
        let moves = self.party_loc(r.wOTPartyMon1, MON_MOVES, b);
        for i in 0..NUM_MOVES as u16 {
            let mv = self.r(moves + i);
            if mv == 0 {
                return;
            }
            self.get_move_data(mv - 1, r.wEnemyMoveStruct);
            self.set_enemy_turn();
            self.battle_check_type_matchup();
            if self.r(r.wTypeMatchup) >= EFFECTIVE + 1 {
                let at = self.e.faint.wEnemyEffectivenessVsPlayerMons.addr;
                return self.set(at, 0);
            }
        }
    }

    /// `IsThePlayerMonTypesEffectiveAgainstOTMon`: are the player's Pokémon's types super
    /// effective against OT mon `b`'s (its base data types go in `wEnemyMonType1/2` to check)?
    fn is_the_player_mon_types_effective_against_ot_mon(&mut self, b: u8) {
        let r = &self.e.ram;
        let species = self.r(r.wOTPartyCount + b as u16 + 1);
        let t = self.e.romsym.BaseData;
        let at = t.addr + (species.wrapping_sub(1)) as u16 * BASE_DATA_SIZE as u16 + BASE_TYPES as u16;
        for i in 0..(BASE_CATCH_RATE - BASE_TYPES) as u16 {
            let v = self.rom(t.bank, at + i);
            self.w(r.wEnemyMonType1 + i, v);
        }
        let mut effective = false;
        for ty in [r.wBattleMonType1, r.wBattleMonType2] {
            let v = self.r(ty);
            self.w(r.wPlayerMoveStructType, v);
            self.set_player_turn();
            self.battle_check_type_matchup();
            if self.r(r.wTypeMatchup) >= EFFECTIVE + 1 {
                effective = true;
                break;
            }
        }
        if !effective {
            return;
        }
        // .super_effective
        let f = &self.e.faint;
        if self.bit(f.wEnemyEffectivenessVsPlayerMons.addr, 0) {
            self.res(f.wEnemyEffectivenessVsPlayerMons.addr, 0);
        } else {
            self.set(f.wPlayerEffectivenessVsEnemyMons.addr, 0);
        }
    }

    /// `ScoreMonTypeMatchups`: the pick from the two effectiveness bit sets, or a random Pokémon
    /// that is up and not out when every one is discouraged.
    fn score_mon_type_matchups(&mut self) -> u8 {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let (enemy, player) = (f.wEnemyEffectivenessVsPlayerMons.addr, f.wPlayerEffectivenessVsEnemyMons.addr);
        // .loop1: shift both until the marker bit falls out of wPlayerEffectivenessVsEnemyMons.
        loop {
            let v = self.r(enemy) << 1;
            self.w(enemy, v);
            let p = self.r(player);
            self.w(player, p << 1);
            if p & 0x80 != 0 {
                break;
            }
        }
        let mut b = self.r(r.wOTPartyCount);
        let mut c = self.r(player);
        // .loop2: is any Pokémon not discouraged?
        let all_discouraged = loop {
            let carry = c & 0x80 != 0;
            c <<= 1;
            if !carry {
                break false;
            }
            b = b.wrapping_sub(1);
            if b == 0 {
                break true;
            }
        };
        if !all_discouraged {
            // .okay
            let a = self.r(enemy);
            if a != 0 {
                // .loop3: the first Pokémon with a super effective move.
                let mut c = a;
                let mut b = 0xffu8;
                loop {
                    b = b.wrapping_add(1);
                    let carry = c & 0x80 != 0;
                    c <<= 1;
                    if carry {
                        return b;
                    }
                }
            }
            // .okay2 / .loop4: the first Pokémon not discouraged.
            let mut c = self.r(player);
            let mut b = 0xffu8;
            loop {
                b = b.wrapping_add(1);
                let carry = c & 0x80 != 0;
                c <<= 1;
                if !carry {
                    return b;
                }
            }
        }
        // .loop5
        loop {
            let count = self.r(r.wOTPartyCount);
            let a = self.battle_random("ScoreMonTypeMatchups.loop5") & 7;
            if a >= count {
                continue;
            }
            if self.r(r.wCurOTMon) == a {
                continue;
            }
            if self.r16(self.party_loc(r.wOTPartyMon1, MON_HP, a)) == 0 {
                continue;
            }
            return a;
        }
    }

    /// `LoadEnemyMonToSwitchTo`: OT party mon `b` into `wEnemyMon`.
    fn load_enemy_mon_to_switch_to(&mut self, b: u8) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.w(r.wCurPartyMon, b);
        let level = self.r(self.party_loc(f.wOTPartyMon1Level.addr, 0, b));
        self.w(f.wCurPartyLevel.addr, level);
        let species = self.r(r.wOTPartyCount + b as u16 + 1);
        self.w(r.wTempEnemyMonSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.load_enemy_mon();
        if self.halted() {
            return;
        }
        let f = &self.e.faint;
        if self.r(self.e.ram.wCurPartySpecies) == UNOWN && self.r(f.wFirstUnownSeen.addr) == 0 {
            self.get_unown_letter(self.e.ram.wEnemyMonDVs);
            let l = self.r(f.wUnownLetter.addr);
            self.w(f.wFirstUnownSeen.addr, l);
        }
        let hp = self.r16(self.e.ram.wEnemyMonHP);
        self.w16(f.wEnemyHPAtTimeOfPlayerSwitch.addr, hp);
        let slot = self.r(self.e.ram.wCurOTMon);
        self.emit(Event::FoeSentOut { slot });
    }

    /// `CheckWhetherToAskSwitch`: true (carry) when the player would be offered a switch (the
    /// Shift style, the battle under way, and another Pokémon of the player's up).
    fn check_whether_to_ask_switch(&mut self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wBattleHasJustStarted) == 1 || self.r(r.wPartyCount) == 1 || self.r(r.wLinkMode) != 0 {
            return false;
        }
        if self.bit(r.wOptions, BATTLE_SHIFT) {
            return false;
        }
        let saved = self.r(r.wCurPartyMon);
        let cur = self.r(r.wCurBattleMon);
        self.w(r.wCurPartyMon, cur);
        let others_fainted = self.check_cur_party_mon_fainted();
        self.w(r.wCurPartyMon, saved);
        !others_fainted
    }

    /// `CheckCurPartyMonFainted` (`engine/pokemon/bills_pc_top.asm`): true (carry) when every
    /// party mon but `wCurPartyMon` has 0 HP.
    fn check_cur_party_mon_fainted(&self) -> bool {
        let r = &self.e.ram;
        let cur = self.r(r.wCurPartyMon);
        for b in 0..self.r(r.wPartyCount) {
            if b != cur && self.r16(self.party_loc(r.wPartyMon1, MON_HP, b)) != 0 {
                return false;
            }
        }
        true
    }

    /// `ShowSetEnemyMonAndSendOutAnimation`: the picture, the animation, the cry and the HUD,
    /// for the state they leave.
    fn show_set_enemy_mon_and_send_out_animation(&mut self) {
        let r = &self.e.ram;
        let species = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wCurPartySpecies, species);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        self.w(self.e.faint.wMonType.addr, OTPARTYMON);
        self.copy_mon_to_temp_mon();
        self.get_enemy_mon_frontpic_state();
        let r = &self.e.ram;
        self.w(r.wNumHits, 0);
        self.w(r.wBattleAnimParam, 0);
        self.set_enemy_turn();
        // The send-out animation (and its shiny version: wBattleAnimParam 1), the cry.
        if self.battle_check_enemy_shininess() {
            self.w(r.wBattleAnimParam, 1);
        }
        self.update_enemy_hud_state();
        self.emit(Event::Changed);
    }

    /// `NewEnemyMonStatus`.
    pub(crate) fn new_enemy_mon_status(&mut self) {
        let r = &self.e.ram;
        for a in [r.wLastPlayerCounterMove, r.wLastEnemyCounterMove, r.wLastEnemyMove] {
            self.w(a, 0);
        }
        self.fill(r.wEnemySubStatus1, 5, 0);
        for a in [
            r.wEnemyDisableCount,
            r.wEnemyFuryCutterCount,
            r.wEnemyProtectCount,
            r.wEnemyRageCounter,
            r.wEnemyDisabledMove,
            r.wEnemyMinimized,
            r.wPlayerWrapCount,
            r.wEnemyWrapCount,
            r.wEnemyTurnsTaken,
        ] {
            self.w(a, 0);
        }
        self.res(r.wPlayerSubStatus5, SUBSTATUS_CANT_RUN);
    }

    /// `ResetEnemyStatLevels`.
    pub(crate) fn reset_enemy_stat_levels(&mut self) {
        let r = &self.e.ram;
        self.fill(r.wEnemyStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
    }

    /// `CheckPlayerPartyForFitMon`: the OR of every party mon's HP bytes (`d`; 0 when none is
    /// up).
    pub(crate) fn check_player_party_for_fit_mon(&self) -> u8 {
        let r = &self.e.ram;
        let mut a = 0u8;
        for i in 0..self.r(r.wPartyCount) {
            let hp = self.party_loc(r.wPartyMon1, MON_HP, i);
            a |= self.r(hp) | self.r(hp + 1);
        }
        a
    }

    /// `CheckIfCurPartyMonIsFitToFight`: true (nz) when `wCurPartyMon` has HP (otherwise the
    /// game says it cannot battle).
    pub(crate) fn check_if_cur_party_mon_is_fit_to_fight(&self) -> bool {
        let r = &self.e.ram;
        self.r16(self.party_loc(r.wPartyMon1, MON_HP, self.r(r.wCurPartyMon))) != 0
    }

    // --- the player's next Pokémon -------------------------------------------------------------

    /// `SwitchPlayerMon`: party mon `wCurPartyMon` comes in for the player's Pokémon (Roar and
    /// Whirlwind; the player never switches by choice here).
    pub(crate) fn switch_player_mon(&mut self) {
        let r = &self.e.ram;
        let (last, next) = (self.r(r.wCurBattleMon), self.r(r.wCurPartyMon));
        self.w(r.wLastPlayerMon, last);
        self.w(r.wCurBattleMon, next);
        self.add_battle_participant();
        self.init_battle_mon();
        self.reset_player_stat_levels();
        self.new_battle_mon_status();
        self.break_attraction();
        self.send_out_player_mon();
    }

    /// `SendOutPlayerMon`: the picture, the animation, the cry and the HUD, for the state they
    /// leave (it is the player's turn after).
    fn send_out_player_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.get_unown_letter(r.wBattleMonDVs);
        for a in [
            r.wCurMoveNum,
            r.wTypeModifier,
            r.wPlayerMoveStruct + MOVE_ANIM as u16,
            r.wLastPlayerCounterMove,
            r.wLastEnemyCounterMove,
            r.wLastPlayerMove,
        ] {
            self.w(a, 0);
        }
        // CheckAmuletCoin
        let item = self.r(r.wBattleMonItem);
        if self.item_held_effect(item).0 == HELD_AMULET_COIN {
            self.w(f.wAmuletCoin.addr, 1);
        }
        self.w(r.wEnemyWrapCount, 0);
        self.set_player_turn();
        self.w(r.wNumHits, 0);
        // The send-out animation, and its shiny version with wBattleAnimParam 1.
        let shiny = self.check_shininess(self.get_party_mon_dvs());
        self.w(r.wBattleAnimParam, shiny as u8);
        self.update_player_hud_state();
        self.emit(Event::Changed);
    }

    // --- battle mon structs --------------------------------------------------------------------

    /// `InitBattleMon`: party mon `wCurPartyMon` into `wBattleMon`.
    pub(crate) fn init_battle_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let src = self.party_param(MON_SPECIES);
        self.init_mon_struct(src, r.wBattleMon);
        let species = self.r(r.wBattleMonSpecies);
        self.w(r.wTempBattleMonSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        let (t1, t2) = (self.r(f.wBaseType1.addr), self.r(f.wBaseType2.addr));
        self.w(r.wBattleMonType1, t1);
        self.w(r.wBattleMonType2, t2);
        let nick = f.wPartyMonNicknames.addr + self.r(r.wCurBattleMon) as u16 * MON_NAME_LENGTH as u16;
        self.copy(nick, f.wBattleMonNickname.addr, MON_NAME_LENGTH as u16);
        self.copy(r.wBattleMonAttack, r.wPlayerStats, (PARTYMON_STRUCT_LENGTH - MON_ATK) as u16);
        self.apply_status_effect_on_player_stats();
        self.badge_stat_boosts();
    }

    /// The copy `InitBattleMon` and `InitEnemyMon` start with: a party struct at `src` into the
    /// battle struct at `dst` (species to the ID, the DVs to Pokérus, the level to the end).
    fn init_mon_struct(&mut self, src: u16, dst: u16) {
        // The battle struct: species, item, moves (MON_ID bytes), DVs, PP, happiness (as in the
        // party struct, to MON_POKERUS), then the level and the rest.
        self.copy(src, dst, MON_ID as u16);
        let dvs = dst + MON_ID as u16;
        self.copy(src + MON_DVS as u16, dvs, (MON_POKERUS - MON_DVS) as u16);
        let level = dvs + (MON_POKERUS - MON_DVS) as u16;
        self.copy(src + MON_LEVEL as u16, level, (PARTYMON_STRUCT_LENGTH - MON_LEVEL) as u16);
    }

    /// `BattleCheckEnemyShininess`: true (carry) when the enemy's DVs (`GetEnemyMonDVs`) are
    /// shiny.
    fn battle_check_enemy_shininess(&self) -> bool {
        let dvs = self.get_enemy_mon_dvs();
        self.check_shininess(dvs)
    }

    /// `GetPartyMonDVs`: where the player's Pokémon's own DVs are (the party's when it is
    /// transformed).
    pub(crate) fn get_party_mon_dvs(&self) -> u16 {
        let r = &self.e.ram;
        if !self.bit(r.wPlayerSubStatus5, SUBSTATUS_TRANSFORMED) {
            return r.wBattleMonDVs;
        }
        self.party_loc(self.e.faint.wPartyMon1DVs.addr, 0, self.r(r.wCurBattleMon))
    }

    /// `GetEnemyMonDVs`.
    pub(crate) fn get_enemy_mon_dvs(&self) -> u16 {
        let r = &self.e.ram;
        if !self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED) {
            return r.wEnemyMonDVs;
        }
        if self.r(r.wBattleMode) == WILD_BATTLE {
            return self.e.faint.wEnemyBackupDVs.addr;
        }
        self.party_loc(self.e.faint.wOTPartyMon1DVs.addr, 0, self.r(r.wCurOTMon))
    }

    /// `ResetPlayerStatLevels`.
    pub(crate) fn reset_player_stat_levels(&mut self) {
        let r = &self.e.ram;
        self.fill(r.wPlayerStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
    }

    /// `InitEnemyMon`: OT party mon `wCurPartyMon` into `wEnemyMon` (link battles and the Battle
    /// Tower).
    pub(crate) fn init_enemy_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let cur = self.r(r.wCurPartyMon);
        let src = self.party_loc(r.wOTPartyMon1Species, 0, cur);
        self.init_mon_struct(src, r.wEnemyMon);
        let species = self.r(r.wEnemyMonSpecies);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        let nick = f.wOTPartyMonNicknames.addr + cur as u16 * MON_NAME_LENGTH as u16;
        self.copy(nick, f.wEnemyMonNickname.addr, MON_NAME_LENGTH as u16);
        self.copy(r.wEnemyMonAttack, r.wEnemyStats, (PARTYMON_STRUCT_LENGTH - MON_ATK) as u16);
        self.apply_status_effect_on_enemy_stats();
        let f = &self.e.faint;
        self.copy(f.wBaseType1.addr, r.wEnemyMonType1, 2);
        self.copy(f.wBaseStats.addr, f.wEnemyMonBaseStats.addr, (NUM_STATS - 1) as u16);
        self.w(r.wCurOTMon, cur);
    }

    /// `NewBattleMonStatus`.
    pub(crate) fn new_battle_mon_status(&mut self) {
        let r = &self.e.ram;
        for a in [r.wLastPlayerCounterMove, r.wLastEnemyCounterMove, r.wLastPlayerMove] {
            self.w(a, 0);
        }
        self.fill(r.wPlayerSubStatus1, 5, 0);
        self.fill(r.wPlayerUsedMoves, NUM_MOVES as u16, 0);
        for a in [
            r.wPlayerDisableCount,
            r.wPlayerFuryCutterCount,
            r.wPlayerProtectCount,
            r.wPlayerRageCounter,
            r.wDisabledMove,
            r.wPlayerMinimized,
            r.wEnemyWrapCount,
            r.wPlayerWrapCount,
            r.wPlayerTurnsTaken,
        ] {
            self.w(a, 0);
        }
        self.res(r.wEnemySubStatus5, SUBSTATUS_CANT_RUN);
    }

    /// `BreakAttraction`.
    pub(crate) fn break_attraction(&mut self) {
        let r = &self.e.ram;
        self.res(r.wPlayerSubStatus1, SUBSTATUS_IN_LOVE);
        self.res(r.wEnemySubStatus1, SUBSTATUS_IN_LOVE);
    }

    /// `LoadEnemyMon`: `wEnemyMon` for `wTempEnemyMonSpecies` (OT party mon `wCurPartyMon`, at
    /// `wCurPartyLevel`) in a trainer battle.
    pub(crate) fn load_enemy_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.fill(r.wEnemyMon, f.wEnemyMonEnd.addr - r.wEnemyMon, 0);
        if self.r(r.wLinkMode) != 0 || self.bit(r.wInBattleTowerBattle, 0) {
            return self.init_enemy_mon();
        }
        let species = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wEnemyMonSpecies, species);
        self.w(r.wCurSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.get_base_data();
        let mode = self.r(r.wBattleMode);
        if mode == WILD_BATTLE {
            return self.unsupported("LoadEnemyMon in a wild battle");
        }
        let cur = self.r(r.wCurPartyMon);
        let item = self.r(self.party_loc(r.wOTPartyMon1Item, 0, cur));
        self.w(r.wEnemyMonItem, item);
        // DVs: a transformed enemy's backup (ForceEnemySwitch loads the next Pokémon before
        // NewEnemyMonStatus clears the flag), else the trainer class's.
        if mode != 0 && self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED) {
            self.copy(f.wEnemyBackupDVs.addr, r.wEnemyMonDVs, 2);
        } else {
            let (b, c) = self.get_trainer_dvs();
            self.w(r.wEnemyMonDVs, b);
            self.w(r.wEnemyMonDVs + 1, c);
        }
        // .Happiness
        self.w(f.wEnemyMonHappiness.addr, BASE_HAPPINESS);
        let level = self.r(f.wCurPartyLevel.addr);
        self.w(r.wEnemyMonLevel, level);
        let hl = r.wEnemyMonDVs - (MON_DVS - MON_STAT_EXP + 1) as u16;
        self.calc_mon_stats(r.wEnemyMonMaxHP, false, hl);
        if mode != TRAINER_BATTLE {
            return self.unsupported("LoadEnemyMon outside a trainer battle");
        }
        // .OpponentParty
        let hp = self.r16(self.party_loc(r.wOTPartyMon1HP, 0, cur));
        self.w16(r.wEnemyMonHP, hp);
        self.w(r.wCurOTMon, cur);
        let status = self.r(self.party_loc(f.wOTPartyMon1Status.addr, 0, cur));
        self.w(r.wEnemyMonStatus, status);
        // .Moves
        self.copy(f.wBaseType1.addr, r.wEnemyMonType1, 2);
        self.copy(self.party_loc(r.wOTPartyMon1Moves, 0, cur), r.wEnemyMonMoves, NUM_MOVES as u16);
        // .TrainerPP
        self.copy(self.party_loc(r.wOTPartyMon1PP, 0, cur), r.wEnemyMonPP, NUM_MOVES as u16);
        // .Finish: five base stats (the base Sp. Atk does for both specials), catch rate and
        // base experience.
        let f = &self.e.faint;
        let de = f.wEnemyMonBaseStats.addr;
        self.copy(f.wBaseStats.addr, de, (NUM_STATS - 1) as u16);
        let de = de + (NUM_STATS - 1) as u16;
        let v = self.r(f.wBaseCatchRate.addr);
        self.w(de, v);
        let v = self.r(f.wBaseExp.addr);
        self.w(de + 1, v);
        let species = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wNamedObjectIndex, species);
        self.get_pokemon_name();
        // (Caught? Not in a trainer battle.) The species name is its nickname.
        let f = &self.e.faint;
        self.copy(f.wStringBuffer1.addr, f.wEnemyMonNickname.addr, MON_NAME_LENGTH as u16);
        let seen = f.wPokedexSeen.addr;
        self.small_far_flag_action(seen, SET_FLAG, species.wrapping_sub(1));
        let f = &self.e.faint;
        self.copy(f.wEnemyMonStats.addr, r.wEnemyStats, NUM_EXP_STATS as u16 * 2);
        // (BUG: paralysis and burn are not applied to a Pokémon switched in.)
    }

    /// `CheckUnownLetter`: true (carry) when `wUnownLetter` is not in an unlocked set.
    pub(crate) fn check_unown_letter(&self) -> bool {
        let f = &self.e.faint;
        let mut c = self.r(f.wUnlockedUnowns.addr);
        let t = f.UnlockedUnownLetterSets;
        let letter = self.r(f.wUnownLetter.addr);
        for e in 0..NUM_UNLOCKED_UNOWN_SETS as u16 {
            let unlocked = c & 1 != 0;
            c >>= 1;
            if !unlocked {
                continue;
            }
            let set = crystal::Sym { bank: t.bank, addr: self.e.rom_word(t.bank, t.addr + 2 * e) };
            if self.in_rom_array(set, 1, letter) {
                return false;
            }
        }
        true
    }

    // --- stats ---------------------------------------------------------------------------------

    /// `ApplyStatusEffectOnPlayerStats` (leaves `hBattleTurn` 1).
    pub(crate) fn apply_status_effect_on_player_stats(&mut self) {
        self.apply_status_effect_on_stats(1);
    }

    /// `ApplyStatusEffectOnEnemyStats` (leaves `hBattleTurn` 0).
    pub(crate) fn apply_status_effect_on_enemy_stats(&mut self) {
        self.apply_status_effect_on_stats(0);
    }

    /// `ApplyStatusEffectOnStats`: `a` (in `hBattleTurn`) nonzero for the player's Pokémon.
    fn apply_status_effect_on_stats(&mut self, a: u8) {
        let t = self.e.ram.hBattleTurn;
        self.w(t, a);
        self.apply_prz_effect_on_speed();
        self.apply_brn_effect_on_attack();
    }

    /// `ApplyPrzEffectOnSpeed`: a paralyzed Pokémon's Speed / 4 (at least 1); `hBattleTurn`
    /// nonzero for the player's.
    pub(crate) fn apply_prz_effect_on_speed(&mut self) {
        let r = &self.e.ram;
        let (status, speed) =
            if self.r(r.hBattleTurn) != 0 { (r.wBattleMonStatus, r.wBattleMonSpeed) } else { (r.wEnemyMonStatus, r.wEnemyMonSpeed) };
        if self.r(status) & (1 << PAR) == 0 {
            return;
        }
        let v = self.r16(speed) >> 2;
        self.w16(speed, if v == 0 { 1 } else { v });
    }

    /// `ApplyBrnEffectOnAttack`: a burned Pokémon's Attack / 2 (at least 1).
    pub(crate) fn apply_brn_effect_on_attack(&mut self) {
        let r = &self.e.ram;
        let (status, attack) =
            if self.r(r.hBattleTurn) != 0 { (r.wBattleMonStatus, r.wBattleMonAttack) } else { (r.wEnemyMonStatus, r.wEnemyMonAttack) };
        if self.r(status) & (1 << BRN) == 0 {
            return;
        }
        let v = self.r16(attack) >> 1;
        self.w16(attack, if v == 0 { 1 } else { v });
    }

    /// `ApplyStatLevelMultiplierOnAllStats`: the stat levels on the five battle stats of the
    /// side `wApplyStatLevelMultipliersToEnemy` says.
    pub(crate) fn apply_stat_level_multiplier_on_all_stats(&mut self) {
        for c in 0..NUM_BATTLE_STATS {
            self.apply_stat_level_multiplier(c);
        }
    }

    /// `ApplyStatLevelMultiplier`: battle stat `c` = unmodified stat * the level's multiplier,
    /// capped at 999, at least 1.
    fn apply_stat_level_multiplier(&mut self, c: u8) {
        let r = &self.e.ram;
        let (stat, raw, levels) = if self.r(self.e.faint.wApplyStatLevelMultipliersToEnemy.addr) == 0 {
            (r.wBattleMonAttack, r.wPlayerStats, r.wPlayerAtkLevel)
        } else {
            (r.wEnemyMonAttack, r.wEnemyStats, r.wEnemyAtkLevel)
        };
        let level = self.r(levels + c as u16);
        let hl = stat + 2 * c as u16;
        let de = raw + 2 * c as u16;
        let t = self.e.romsym.StatLevelMultipliers_Applied;
        let m = t.addr + 2 * level.wrapping_sub(1) as u16;
        let (num, den) = (self.rom(t.bank, m), self.rom(t.bank, m + 1));
        self.w(r.hMultiplicand, 0);
        let v = self.r16(de);
        self.w16(r.hMultiplicand + 1, v);
        self.w(r.hMultiplier, num);
        self.multiply();
        self.w(r.hDivisor, den);
        self.divide(4);
        let q = self.r16(r.hQuotient + 2);
        let v = if q >= MAX_STAT_VALUE { MAX_STAT_VALUE } else { q };
        self.w16(hl, if v == 0 { 1 } else { v });
    }

    /// `BadgeStatBoosts`: the player's Pokémon's stats up by an eighth for the Johto badges
    /// (Zephyr: Attack, Mineral: Defense, Plain: Speed, Glacier: both specials, with the
    /// game's bug that may skip Special Defense).
    pub(crate) fn badge_stat_boosts(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 || self.r(r.wInBattleTowerBattle) != 0 {
            return;
        }
        let d = self.r(r.wJohtoBadges);
        // Swap PlainBadge (3) and MineralBadge (5).
        let b = (d & (1 << PLAINBADGE)) << 2;
        let c = (d & (1 << MINERALBADGE)).rotate_right(2);
        let keep = (1 << ZEPHYRBADGE) | (1 << HIVEBADGE) | (1 << FOGBADGE) | (1 << STORMBADGE) | (1 << GLACIERBADGE) | (1 << RISINGBADGE);
        let mut b = (d & keep) | b | c;
        let mut hl = r.wBattleMonAttack;
        let mut a = 0u8;
        for _ in 0..4 {
            // .CheckBadge
            a = b;
            let carry = b & 1 != 0;
            b >>= 1;
            if carry {
                a = self.boost_stat(hl);
            }
            hl += 2;
            b >>= 1;
        }
        // `srl a`: Special Defense goes with the Special Attack bit just checked, unless
        // BoostStat changed `a` (the bug).
        if a & 1 != 0 {
            self.boost_stat(hl);
        }
    }

    /// `BoostStat`: the stat at `hl` up by an eighth, capped at 999. Returns the `a` it leaves
    /// (`BadgeStatBoosts` reads it after).
    fn boost_stat(&mut self, hl: u16) -> u8 {
        let v = self.r16(hl);
        let v = v.wrapping_add(v >> 3);
        self.w16(hl, v);
        let (lo, hi) = (v as u8, (v >> 8) as u8);
        // sub LOW(999); sbc HIGH(999)
        let borrow = (lo < (MAX_STAT_VALUE & 0xff) as u8) as u8;
        let a = hi.wrapping_sub((MAX_STAT_VALUE >> 8) as u8).wrapping_sub(borrow);
        if (hi as u16) < (MAX_STAT_VALUE >> 8) + borrow as u16 {
            return a;
        }
        self.w16(hl, MAX_STAT_VALUE);
        (MAX_STAT_VALUE & 0xff) as u8
    }

    // --- experience ---------------------------------------------------------------------------

    /// `GiveExperiencePoints`: experience and stat experience for each participant, and their
    /// level-ups (stats, the HP gained, moves learned, happiness).
    fn give_experience_points(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 || self.bit(r.wInBattleTowerBattle, 0) {
            return;
        }
        self.evenly_divide_exp_among_participants();
        self.w(r.wCurPartyMon, 0);
        loop {
            self.give_experience_to_cur_party_mon();
            if self.halted() {
                return;
            }
            // .next_mon
            let r = &self.e.ram;
            let next = self.r(r.wCurPartyMon) + 1;
            if next == self.r(r.wPartyCount) {
                break;
            }
            self.w(r.wCurPartyMon, next);
        }
        self.reset_battle_participants();
    }

    /// `GiveExperiencePoints.loop` for party mon `wCurPartyMon`.
    fn give_experience_to_cur_party_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let cur = self.r(r.wCurPartyMon);
        let mon = self.party_loc(r.wPartyMon1, 0, cur);
        if self.r16(mon + MON_HP as u16) == 0 {
            return;
        }
        if self.small_far_flag_action(r.wBattleParticipantsNotFainted, CHECK_FLAG, cur) == 0 {
            return;
        }
        // Stat experience: each base stat, twice with Pokérus.
        let pokerus = self.r(self.party_param(MON_POKERUS)) != 0;
        let mut de = mon + MON_STAT_EXP as u16 + 1;
        for i in 0..NUM_EXP_STATS as u16 {
            let add = self.r(f.wEnemyMonBaseStats.addr + i);
            let times = if pokerus { 2 } else { 1 };
            for _ in 0..times {
                let (lo, carry) = self.r(de).overflowing_add(add);
                self.w(de, lo);
                if carry {
                    let hi = self.r(de - 1).wrapping_add(1);
                    if hi == 0 {
                        // .stat_exp_maxed_out
                        self.w16(de - 1, 0xffff);
                        break;
                    }
                    self.w(de - 1, hi);
                }
            }
            de += 2;
        }
        // Base experience * the enemy's level / 7.
        self.w(r.hMultiplicand, 0);
        self.w(r.hMultiplicand + 1, 0);
        let v = self.r(f.wEnemyMonBaseExp.addr);
        self.w(r.hMultiplicand + 2, v);
        let v = self.r(r.wEnemyMonLevel);
        self.w(r.hMultiplier, v);
        self.multiply();
        self.w(r.hDivisor, 7);
        self.divide(4);
        // Traded: 1.5x.
        let id = self.r16(mon + MON_ID as u16);
        if self.r16(r.wPlayerID) != id {
            self.boost_exp();
        }
        // A trainer battle: 1.5x. A Lucky Egg: 1.5x.
        if self.r(r.wBattleMode) != WILD_BATTLE {
            self.boost_exp();
        }
        if self.r(mon + MON_ITEM as u16) == LUCKY_EGG {
            self.boost_exp();
        }
        let exp = self.r16(r.hQuotient + 2);
        // The text: the nickname in wStringBuffer1 (the amount is kept across it).
        self.get_nickname(f.wPartyMonNicknames.addr, cur);
        self.animate_exp_bar_state(exp);
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.w16(r.hQuotient + 2, exp);
        // The experience, capped at FFFFFF.
        let at = mon + MON_EXP as u16;
        let total = self.read24(at) + exp as u32;
        self.write24(at, if total > 0xff_ffff { 0xff_ffff } else { total });
        let species = self.r(r.wPartySpecies + cur as u16);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        let max = self.calc_exp_at_level(MAX_LEVEL);
        if self.read24(at) >= max {
            self.write24(at, max);
        }
        // .not_max_exp: has it grown a level?
        self.w(f.wMonType.addr, PARTYMON);
        self.copy_mon_to_temp_mon();
        let d = self.calc_level();
        let level_at = mon + MON_LEVEL as u16;
        let old = self.r(level_at);
        if old >= MAX_LEVEL || old == d {
            self.emit(Event::Changed);
            return;
        }
        self.level_up(mon, old, d);
    }

    /// `GiveExperiencePoints`, from "<NICKNAME> grew to level ##!": party mon `mon`
    /// (`wCurPartyMon`) goes from level `old` to `d`.
    fn level_up(&mut self, mon: u16, old: u8, d: u8) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.w(f.wTempLevel.addr, old);
        let saved_level = self.r(f.wCurPartyLevel.addr);
        self.w(f.wCurPartyLevel.addr, d);
        self.w(mon + MON_LEVEL as u16, d);
        let species = self.r(mon + MON_SPECIES as u16);
        self.w(r.wCurSpecies, species);
        self.w(f.wTempSpecies.addr, species);
        self.get_base_data();
        let old_max = self.r16(mon + MON_MAXHP as u16);
        self.calc_mon_stats(mon + MON_MAXHP as u16, true, mon + MON_STAT_EXP as u16 - 1);
        // The HP goes up by what the max HP did.
        let gained = self.r16(mon + MON_MAXHP as u16).wrapping_sub(old_max);
        let hp = self.r16(mon + MON_HP as u16).wrapping_add(gained);
        self.w16(mon + MON_HP as u16, hp);
        let r = &self.e.ram;
        let cur = self.r(r.wCurPartyMon);
        let active = self.r(r.wCurBattleMon) == cur;
        if active {
            self.w16(r.wBattleMonHP, hp);
            self.copy(mon + MON_MAXHP as u16, r.wBattleMonMaxHP, (PARTYMON_STRUCT_LENGTH - MON_MAXHP) as u16);
            let level = self.r(mon + MON_LEVEL as u16);
            self.w(r.wBattleMonLevel, level);
            if !self.bit(r.wPlayerSubStatus5, SUBSTATUS_TRANSFORMED) {
                self.copy(mon + MON_ATK as u16, r.wPlayerStats, (PARTYMON_STRUCT_LENGTH - MON_ATK) as u16);
            }
            // .transformed
            self.w(self.e.faint.wApplyStatLevelMultipliersToEnemy.addr, 0);
            self.apply_stat_level_multiplier_on_all_stats();
            self.apply_status_effect_on_player_stats();
            self.badge_stat_boosts();
            self.update_player_hud_state();
            self.emit(Event::LevelUp { level: d });
            self.emit(Event::Heal { on_player: true, hp_after: hp });
        }
        // .skip_active_mon_update
        self.level_up_happiness_mod();
        // (The text and the stats box.)
        let f = &self.e.faint;
        self.w(f.wMonType.addr, PARTYMON);
        self.copy_mon_to_temp_mon();
        let f = &self.e.faint;
        self.w(f.wMonType.addr, PARTYMON);
        let cur_species = self.r(self.e.ram.wCurSpecies);
        self.w(f.wTempSpecies.addr, cur_species);
        let c = self.r(f.wCurPartyLevel.addr);
        let mut b = self.r(f.wTempLevel.addr);
        // .level_loop: the moves of every level gained.
        loop {
            b = b.wrapping_add(1);
            self.w(self.e.faint.wCurPartyLevel.addr, b);
            self.learn_level_moves();
            if self.halted() {
                return;
            }
            if b == c {
                break;
            }
        }
        let f = &self.e.faint;
        self.w(f.wCurPartyLevel.addr, c);
        let cur = self.r(self.e.ram.wCurPartyMon);
        self.small_far_flag_action(f.wEvolvableFlags.addr, SET_FLAG, cur);
        self.w(self.e.faint.wCurPartyLevel.addr, saved_level);
        self.emit(Event::Changed);
    }

    /// `GiveExperiencePoints.EvenlyDivideExpAmongParticipants`: with two or more participants
    /// the enemy's base stats and experience are divided among them.
    fn evenly_divide_exp_among_participants(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let b = self.r(r.wBattleParticipantsNotFainted);
        let n = (0..PARTY_LENGTH).filter(|&i| b & (1 << i) != 0).count() as u8;
        if n < 2 {
            return;
        }
        self.w(f.wTempByteValue.addr, n);
        let base = f.wEnemyMonBaseStats.addr;
        for i in 0..f.wEnemyMonEnd.addr - base {
            self.w(r.hDividend, 0);
            let v = self.r(base + i);
            self.w(r.hDividend + 1, v);
            let n = self.r(self.e.faint.wTempByteValue.addr);
            self.w(r.hDivisor, n);
            self.divide(2);
            let q = self.r(r.hQuotient + 3);
            self.w(base + i, q);
        }
    }

    /// `BoostExp`: the experience in `hProduct + 2` (2 bytes) times 1.5.
    fn boost_exp(&mut self) {
        let p = self.e.ram.hProduct + 2;
        let v = self.r16(p);
        self.w16(p, v.wrapping_add(v >> 1));
    }

    /// `AnimateExpBar`, for the state it leaves: for the Pokémon out, the experience gained,
    /// and the level (`wCurPartyLevel`, `wBattleMonLevel`) stepped up to the new one with the
    /// HUD redrawn at each.
    fn animate_exp_bar_state(&mut self, exp: u16) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        if self.r(r.wCurPartyMon) != self.r(r.wCurBattleMon) || self.r(r.wBattleMonLevel) >= MAX_LEVEL {
            return;
        }
        let g = f.wExperienceGained.addr;
        self.w(g + 2, exp as u8);
        self.w(g + 1, (exp >> 8) as u8);
        self.w(g, 0);
        self.w(f.wMonType.addr, PARTYMON);
        self.copy_mon_to_temp_mon();
        let f = &self.e.faint;
        let e = self.r(f.wTempMonLevel.addr);
        let at = f.wTempMonExp.addr;
        let total = self.read24(at) + exp as u32;
        self.write24(at, if total > 0xff_ffff { 0xff_ffff } else { total });
        let max = self.calc_exp_at_level(MAX_LEVEL);
        if self.read24(at) >= max {
            self.write24(at, max);
        }
        let d = self.calc_level().max(e);
        // .LoopLevels
        let mut e = e;
        while e < MAX_LEVEL && e != d {
            let l = e + 1;
            let f = &self.e.faint;
            self.w(f.wTempMonLevel.addr, l);
            self.w(f.wCurPartyLevel.addr, l);
            self.w(self.e.ram.wBattleMonLevel, l);
            self.print_player_hud_state();
            let f = &self.e.faint;
            self.copy(f.wBattleMonNickname.addr, f.wStringBuffer1.addr, MON_NAME_LENGTH as u16);
            e += 1;
        }
        // .FinishExpBar: the bar; hProduct gets the experience back (the caller sets it).
    }

    fn read24(&self, at: u16) -> u32 {
        (self.r(at) as u32) << 16 | (self.r(at + 1) as u32) << 8 | self.r(at + 2) as u32
    }

    fn write24(&mut self, at: u16, v: u32) {
        self.w(at, (v >> 16) as u8);
        self.w(at + 1, (v >> 8) as u8);
        self.w(at + 2, v as u8);
    }

    // --- what the display routines leave -------------------------------------------------------

    /// `UpdateBattleHuds` (and `RefreshBattleHuds`): what both HUDs leave in memory.
    pub(crate) fn update_battle_huds_state(&mut self) {
        self.update_player_hud_state();
        self.update_enemy_hud_state();
    }

    /// `UpdatePlayerHUD` (`DrawPlayerHUD`): `PrintPlayerHUD`, then `wMonType` PARTYMON for the HP
    /// and experience bars.
    fn update_player_hud_state(&mut self) {
        self.draw_player_hud_border_state();
        self.print_player_hud_state();
        self.w(self.e.faint.wMonType.addr, PARTYMON);
        // DrawPlayerHP, FillInExpBar, UpdatePlayerHPPal: display. CheckDanger: the low HP alarm
        // sound.
    }

    /// `PrintPlayerHUD`: the species and base data of the player's Pokémon, `wMonType` TEMPMON
    /// for its gender, and its level printed through `wTextDecimalByte` when it has no status.
    fn print_player_hud_state(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let cur = self.r(r.wCurBattleMon);
        self.copy(self.party_loc(f.wPartyMon1DVs.addr, 0, cur), f.wTempMonDVs.addr, 2);
        let species = self.r(self.party_loc(r.wPartyMon1Species, 0, cur));
        self.w(r.wCurPartySpecies, species);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        let f = &self.e.faint;
        self.w(f.wMonType.addr, TEMPMON);
        if !self.non_faint_status(self.e.ram.wBattleMonStatus) {
            let level = self.r(self.e.ram.wBattleMonLevel);
            self.w(f.wTempMonLevel.addr, level);
            self.w(f.wTextDecimalByte.addr, level);
        }
    }

    /// `UpdateEnemyHUD` (`DrawEnemyHUD`): the species and base data of the enemy's Pokémon,
    /// `wMonType` TEMPMON, and its level through `wTextDecimalByte` when it has no status.
    fn update_enemy_hud_state(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        self.draw_enemy_hud_border_state();
        let species = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wCurSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.get_base_data();
        let dvs = if self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED) { f.wEnemyBackupDVs.addr } else { r.wEnemyMonDVs };
        self.copy(dvs, f.wTempMonDVs.addr, 2);
        self.w(f.wMonType.addr, TEMPMON);
        if !self.non_faint_status(r.wEnemyMonStatus) {
            let level = self.r(r.wEnemyMonLevel);
            self.w(f.wTempMonLevel.addr, level);
            self.w(f.wTextDecimalByte.addr, level);
        }
        // The HP bar: display.
    }

    /// `DrawEnemyHUDBorder` / `DrawPlayerHUDBorder`: the border's tiles in `wTrainerHUDTiles`.
    fn draw_enemy_hud_border_state(&mut self) {
        let f = &self.e.faint;
        self.copy_rom(f.EnemyHUDBorderTiles, f.wTrainerHUDTiles.addr, 4);
    }

    fn draw_player_hud_border_state(&mut self) {
        let f = &self.e.faint;
        self.copy_rom(f.PlayerHUDBorderTiles, f.wTrainerHUDTiles.addr, 4);
    }

    /// `n` bytes of the ROM at `from` into memory at `to`.
    fn copy_rom(&mut self, from: crystal::Sym, to: u16, n: u16) {
        for i in 0..n {
            let v = self.rom(from.bank, from.addr + i);
            self.w(to + i, v);
        }
    }

    /// `PlaceNonFaintStatus`'s answer: true (nz) when the status byte at `de` shows a status.
    fn non_faint_status(&self, de: u16) -> bool {
        let s = self.r(de);
        s & (1 << PSN | 1 << BRN | 1 << FRZ | 1 << PAR) != 0 || s & SLP_MASK != 0
    }

    /// `EnemySwitch_TrainerHud` (`ShowOTTrainerMonsRemaining`): the party balls, for
    /// `wBattleHUDTiles` and the placement.
    fn enemy_switch_trainer_hud_state(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let tiles = f.wBattleHUDTiles.addr;
        self.fill(tiles, PARTY_LENGTH as u16, 0x34); // empty slot
        let count = self.r(r.wOTPartyCount);
        let mut a = count;
        let mut i = 0u16;
        // .loop2 (the count is never 0 here).
        while a != 0 {
            let at = self.party_loc(r.wOTPartyMon1HP, 0, i as u8);
            let tile = if self.r16(at) == 0 {
                0x33 // fainted
            } else if self.r(at - (MON_HP - MON_STATUS) as u16) != 0 {
                0x32 // status
            } else {
                0x31 // up
            };
            self.w(tiles + i, tile);
            i += 1;
            a -= 1;
        }
        // DrawEnemyHUDBorder; LoadTrainerHudOAM moves wPlaceBallsX along for each ball.
        self.draw_enemy_hud_border_state();
        let x = f.wPlaceBallsX.addr;
        self.w(x, 9 * 8 - PARTY_LENGTH * 8);
        self.w(x + 1, 4 * 8);
        self.w(f.wPlaceBallsDirection.addr, (-8i8) as u8);
    }

    /// `GetEnemyMonFrontpic` with no substitute or Minimize (`DropEnemySub`): the base data and
    /// Unown letter of the enemy's species, `wCurPartySpecies` kept.
    fn get_enemy_mon_frontpic_state(&mut self) {
        let r = &self.e.ram;
        if self.bit(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE) || self.r(r.wEnemyMinimized) != 0 {
            // A battle animation command draws it (hBattleTurn kept).
            return;
        }
        let saved = self.r(r.wCurPartySpecies);
        let species = self.r(r.wEnemyMonSpecies);
        self.w(r.wCurSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.get_base_data();
        self.get_unown_letter(self.e.ram.wEnemyMonDVs);
        // predef GetAnimatedFrontpic: display.
        self.w(self.e.ram.wCurPartySpecies, saved);
    }
}

// --- stubs of routines owned by other modules (removed at merge) ---
impl Battle<'_> {
}


#[cfg(test)]
mod tests {
    //! Against the ROM the stp builds use (skipped when it is not on this PC). The routines are
    //! checked call for call against the emulator by playing faints both ways; these pin down
    //! the formulas.
    use crate::consts::*;
    use crate::{Battle, Engine};

    const ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";

    fn engine() -> Option<Engine> {
        let rom = std::fs::read(ROM).ok()?;
        let sym = concat!(env!("CARGO_MANIFEST_DIR"), "/../../syms/crystal-v2.2.1.sym");
        let syms = crystal::Symbols::load(std::path::Path::new(sym)).expect("the v2.2.1 symbols");
        Some(Engine::new(&rom, &syms).expect("the engine"))
    }

    fn battle(e: &Engine) -> Battle<'_> {
        Battle::new(e, &[0; 0x2000], &[0; 0x7f], 0)
    }

    #[test]
    fn experience_curves() {
        let Some(e) = engine() else { return };
        let mut b = battle(&e);
        let rate = e.faint.wBaseGrowthRate.addr;
        let mut at = |r: u8, n: u8| {
            b.w(rate, r);
            b.calc_exp_at_level(n)
        };
        assert_eq!(at(GROWTH_MEDIUM_FAST, 100), 1_000_000);
        assert_eq!(at(GROWTH_MEDIUM_FAST, 2), 8);
        assert_eq!(at(GROWTH_FAST, 100), 800_000);
        assert_eq!(at(GROWTH_SLOW, 100), 1_250_000);
        assert_eq!(at(GROWTH_MEDIUM_SLOW, 100), 1_059_860);
        assert_eq!(at(GROWTH_MEDIUM_SLOW, 2), 9);
        // 6/5 - 15 + 100 - 140 = -54, in 24 bits.
        assert_eq!(at(GROWTH_MEDIUM_SLOW, 1), 0x100_0000 - 54);
        assert_eq!(at(GROWTH_ERRATIC, 100), 600_000);
        assert_eq!(at(GROWTH_FLUCTUATING, 100), 1_640_000);
        // Every rate grows level by level from 2 to 100.
        for r in GROWTH_MEDIUM_FAST..=GROWTH_ERRATIC {
            for n in 3..=MAX_LEVEL {
                assert!(at(r, n) > at(r, n - 1), "rate {r} level {n}");
            }
        }
    }

    #[test]
    fn stats_from_base_dvs_and_stat_exp() {
        let Some(e) = engine() else { return };
        let mut b = battle(&e);
        let r = &e.ram;
        b.w(r.wCurSpecies, MEWTWO);
        b.get_base_data();
        b.w(e.faint.wCurPartyLevel.addr, 100);
        let mon = r.wPartyMon1;
        b.w16(mon + MON_DVS as u16, 0xffff);
        let hl = mon + MON_STAT_EXP as u16 - 1;
        b.calc_mon_stats(mon + MON_MAXHP as u16, false, hl);
        let stats: Vec<u16> = (0..6).map(|i| b.r16(mon + MON_MAXHP as u16 + 2 * i)).collect();
        assert_eq!(stats, [352, 255, 215, 295, 343, 215]);
        // Full stat experience: the square root table stops at 255, so 63 more each.
        b.fill(mon + MON_STAT_EXP as u16, 10, 0xff);
        b.calc_mon_stats(mon + MON_MAXHP as u16, true, hl);
        let stats: Vec<u16> = (0..6).map(|i| b.r16(mon + MON_MAXHP as u16 + 2 * i)).collect();
        assert_eq!(stats, [415, 318, 278, 358, 406, 278]);
    }

    #[test]
    fn glacier_badge_special_defense_bug() {
        let Some(e) = engine() else { return };
        let mut b = battle(&e);
        let r = &e.ram;
        b.w(r.wJohtoBadges, 1 << GLACIERBADGE);
        let spatk = r.wBattleMonAttack + 6;
        let spdef = r.wBattleMonAttack + 8;
        // 100 -> 112: BoostStat leaves a = 0 - 3 - 1 (even), so Special Defense stays.
        b.w16(spatk, 100);
        b.w16(spdef, 100);
        b.badge_stat_boosts();
        assert_eq!((b.r16(spatk), b.r16(spdef)), (112, 100));
        // 300 -> 337: a = 1 - 3 - 1 (odd), so it goes up too.
        b.w16(spatk, 300);
        b.badge_stat_boosts();
        assert_eq!((b.r16(spatk), b.r16(spdef)), (337, 112));
        // Capped at 999: a = LOW(999), odd.
        b.w16(spatk, 990);
        b.w16(spdef, 100);
        b.badge_stat_boosts();
        assert_eq!((b.r16(spatk), b.r16(spdef)), (999, 112));
    }

    #[test]
    fn prize_money_and_moms_share() {
        let Some(e) = engine() else { return };
        let f = &e.faint;
        let money = |b: &Battle, at: u16| b.read24(at);
        let win = |saving: u8, mom: u32, wallet: u32, amulet: bool| {
            let mut b = battle(&e);
            b.write24(f.wBattleReward.addr, 256);
            b.write24(f.wMomsMoney.addr, mom);
            b.write24(f.wMoney.addr, wallet);
            b.w(f.wMomSavingMoney.addr, saving);
            b.w(f.wAmuletCoin.addr, amulet as u8);
            b.win_trainer_battle();
            assert_eq!(b.r(e.ram.wBattleEnded), 1);
            (money(&b, f.wMomsMoney.addr), money(&b, f.wMoney.addr), money(&b, f.wBattleReward.addr))
        };
        const ACTIVE: u8 = 0x80;
        assert_eq!(win(0, 0, 0, false), (0, 1024, 1024));
        assert_eq!(win(ACTIVE | 1, 0, 0, false), (256, 768, 1024));
        assert_eq!(win(ACTIVE | 2, 0, 0, false), (512, 512, 1024));
        assert_eq!(win(ACTIVE | 3, 0, 0, false), (1024, 0, 1024));
        // Mom's account full: everything to the wallet; the wallet stops at 999999.
        assert_eq!(win(ACTIVE | 3, 999_999, 999_000, false), (999_999, 999_999, 1024));
        // The Amulet Coin doubles the reward first.
        assert_eq!(win(0, 0, 0, true), (0, 2048, 2048));
    }

    #[test]
    fn unown_letters() {
        let Some(e) = engine() else { return };
        let mut b = battle(&e);
        let dvs = e.ram.wEnemyMonDVs;
        for (d0, d1, letter) in [(0x00, 0x00, 1), (0xff, 0xff, 26), (0x66, 0x66, 26), (0x20, 0x00, 7)] {
            b.w(dvs, d0);
            b.w(dvs + 1, d1);
            b.get_unown_letter(dvs);
            assert_eq!(b.r(e.faint.wUnownLetter.addr), letter, "DVs {d0:02x}{d1:02x}");
        }
    }
}
