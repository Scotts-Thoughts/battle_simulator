//! Fainting (`HandleEnemyMonFainted`, `FaintEnemyPokemon`, `HandlePlayerMonFainted`), the next
//! enemy coming in (`ReplaceFaintedEnemyMon`, `EnemySendOut`, `LoadEnemyMonData`), and
//! experience, level-ups and move learning (`engine/battle/experience.asm`, in `exp.rs`).
//!
//! Display is skipped (pictures, slides, text, sound, palettes), but what the display routines
//! leave in memory the checks compare is written as the game writes it: the HUD's `wLoadedMon`,
//! the party balls' `wBuffer`, the name buffer `GetMonName` fills.
//!
//! Covered: trainer battles, the player's Pokémon up. The simulator's run ends as soon as either
//! side's last Pokémon or the player's active Pokémon faints (the recorder stops the battle at
//! the next flush), so a battle that goes on past that is handed over. With the Shift battle
//! style, the "will you change Pokémon?" prompt is answered no, as the emulator's driver answers
//! it.

mod exp;

use crate::Battle;
use crate::consts::*;
use crate::core::Flow;
use native_core::{Event, Stop};

syms! {
    /// The symbols these routines use.
    FaintSyms: crystal::Sym, |s| s;
    wLoadedMon, wLoadedMonLevel, wCurPartySpecies = "wCurPartySpecies" | "wcf91", wLoadedMonExp,
    wPartyGainExpFlags, wPartyFoughtCurrentEnemyFlags, wBoostExpByExpAll, wGainBoostedExp, wExpAmountGained,
    wCanEvolveFlags, wEnemyMonBaseStats, wEnemyStatsToDouble, wEnemyMonMinimized, wBattleResult, wMonDataLocation,
    wWhichPokemon, wPartySpecies, wPartyMonNicks, wMoveNum, wLearnMoveMonName, wPlayerMonUnmodifiedLevel,
    wEnemyMonUnmodifiedLevel, wLastSwitchInEnemyMonHP, wTransformedEnemyMonOriginalDVs, wMonHTypes,
    wMonHBaseStats, wMonHCatchRate, wMonHGrowthRate, wPokedexSeen, wEnemyPartySpecies, wNumBagItems,
    wHUDGraphicsTiles, wBaseCoordX, wBaseCoordY, wHUDPokeballGfxOffsetX, wLowHealthAlarmDisabled,
    wLowHealthAlarm, wChosenMenuItem, wTwoOptionMenuID, wPlayerMoney, wAmountMoneyWon,
    wMoveData = "wMoveData" | "wcd6d", wNameBuffer = "wNameBuffer" | "wcd6d",
    wStatusFlags5 = "wStatusFlags5" | "wd730", wStringBuffer, wCheckFor180DegreeTurn,
    wUnusedNamePointer = "wUnusedNamePointer" | "wUnusedCF8D",
    // ROM
    GrowthRateTable, EvosMovesPointerTable, HMMoves, PokedexOrder, MonsterNames, MoveNames,
}

// Party struct offsets (`constants/pokemon_data_constants.asm`).
pub(crate) const MON_SPECIES: u16 = 0;
pub(crate) const MON_HP: u16 = 1;
pub(crate) const MON_STATUS: u16 = 4;
pub(crate) const MON_MOVES: u16 = 8;
pub(crate) const MON_OTID: u16 = 12;
pub(crate) const MON_EXP: u16 = 14;
pub(crate) const MON_HP_EXP: u16 = 17;
pub(crate) const MON_DVS: u16 = 27;
pub(crate) const MON_PP: u16 = 29;
pub(crate) const MON_LEVEL: u16 = 33;
pub(crate) const MON_MAXHP: u16 = 34;
pub(crate) const NUM_STATS: u16 = 5;
pub(crate) const NAME_LENGTH: u16 = 11;
pub(crate) const PARTY_LENGTH: u8 = 6;
/// `wIsInBattle`.
const TRAINER_BATTLE: u8 = 2;
/// Fixed DVs of a trainer's Pokémon.
const ATKDEFDV_TRAINER: u8 = 0x98;
const SPDSPCDV_TRAINER: u8 = 0x88;
/// `wMonHeader` size from `wMonHBaseStats` on the struct (`wEnemyMonBaseStats`: five stats,
/// the catch rate and the base experience).
const NUM_STAT_MODS: u16 = 6;
/// The text terminator.
const TEXT_END: u8 = 0x50;
/// `wStatusFlags5` bit: text prints without a delay per letter.
const BIT_NO_TEXT_DELAY: u8 = 6;

impl Battle<'_> {
    // --- small helpers ------------------------------------------------------------------------

    /// Attribute `off` of the player's party mon `n`.
    pub(crate) fn party_mon(&self, n: u8, off: u16) -> u16 {
        self.e.ram.wPartyMon1 + n as u16 * PARTYMON_STRUCT_LENGTH + off
    }

    /// Attribute `off` of the enemy's party mon `n`.
    pub(crate) fn enemy_party_mon(&self, n: u8, off: u16) -> u16 {
        self.e.ram.wEnemyMon1 + n as u16 * PARTYMON_STRUCT_LENGTH + off
    }

    /// `FlagAction` with `FLAG_SET` / `FLAG_RESET` on bit `c` of the bit field at `hl`.
    pub(crate) fn flag_set(&mut self, hl: u16, c: u8, on: bool) {
        let at = hl + (c >> 3) as u16;
        if on { self.set(at, c & 7) } else { self.res(at, c & 7) }
    }

    /// `FlagAction` with `FLAG_TEST`: true when the bit is set.
    pub(crate) fn flag_test(&self, hl: u16, c: u8) -> bool {
        self.bit(hl + (c >> 3) as u16, c & 7)
    }

    /// `AnyPartyAlive`: the HP bytes of every party mon or'ed together (the game's `d`; 0 when
    /// every one has fainted).
    pub(crate) fn any_party_alive(&self) -> u8 {
        let n = self.r(self.e.ram.wPartyCount);
        let mut a = 0u8;
        // The loop runs at least once (`dec e / jr nz`): a count of 0 would go round 256 times.
        for i in 0..(if n == 0 { 256 } else { n as u16 }) {
            let hp = self.e.ram.wPartyMon1 + i * PARTYMON_STRUCT_LENGTH + MON_HP;
            a |= self.r(hp) | self.r(hp + 1);
        }
        a
    }

    /// `AnyEnemyPokemonAliveCheck`: true (nz) when some enemy Pokémon has HP in its party
    /// struct.
    fn any_enemy_pokemon_alive(&self) -> bool {
        let n = self.r(self.e.ram.wEnemyPartyCount);
        let mut a = 0u8;
        for i in 0..(if n == 0 { 256 } else { n as u16 }) {
            let hp = self.e.ram.wEnemyMon1 + i * PARTYMON_STRUCT_LENGTH + MON_HP;
            a |= self.r(hp) | self.r(hp + 1);
        }
        a != 0
    }

    // --- an enemy fainting --------------------------------------------------------------------

    /// `HandleEnemyMonFainted`.
    pub(crate) fn handle_enemy_mon_fainted(&mut self) -> Flow {
        // The simulator's verdict comes from the events so far: with the trainer's last Pokémon
        // down (or the player's), the recorder ends the run here, as the emulator's driver ends
        // it on the frame the HP reads 0.
        self.flush();
        if self.halted() {
            return Flow::End;
        }
        let r = &self.e.ram;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("an enemy fainted in a link battle");
            return Flow::End;
        }
        if self.r16(r.wBattleMonHP) == 0 {
            self.unsupported("both Pokémon fainted and the controller went on");
            return Flow::End;
        }
        self.w(r.wInHandlePlayerMonFainted, 0);
        self.faint_enemy_pokemon();
        if self.halted() {
            return Flow::End;
        }
        if self.any_party_alive() == 0 {
            // HandlePlayerBlackOut.
            self.unsupported("the player blacked out");
            return Flow::End;
        }
        let r = &self.e.ram;
        // The player's Pokémon is up (checked above): DrawPlayerHUDAndHPBar.
        self.draw_player_hud();
        if self.r(r.wIsInBattle) == 1 {
            // A wild battle ends here.
            self.stop = Some(Stop::Ended);
            return Flow::End;
        }
        if !self.any_enemy_pokemon_alive() {
            self.trainer_battle_victory();
            return Flow::End;
        }
        // (.skipReplacingBattleMon: the player's Pokémon is up.)
        self.w(r.wActionResultOrTookBattleTurn, 1);
        self.replace_fainted_enemy_mon();
        if self.halted() {
            return Flow::End;
        }
        self.w(self.e.ram.wActionResultOrTookBattleTurn, 0);
        Flow::NextTurn
    }

    /// `FaintEnemyPokemon` (the player's Pokémon up): the enemy's party HP, the battle flags it
    /// clears, and experience (with the EXP. ALL's second share).
    fn faint_enemy_pokemon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        self.read_player_mon_cur_hp_and_status();
        if self.r(r.wIsInBattle) != 1 {
            let at = self.enemy_party_mon(self.r(r.wEnemyMonPartyPos), MON_HP);
            self.w16(at, 0);
        }
        // .wild
        self.res(r.wPlayerBattleStatus1, ATTACKING_MULTIPLE_TIMES);
        // Only the high byte of the player's Bide damage (the decomp's bug note).
        self.w(r.wPlayerBideAccumulatedDamage, 0);
        // wEnemyStatsToDouble, wEnemyStatsToHalve, wEnemyBattleStatus1-3.
        self.fill(f.wEnemyStatsToDouble.addr, 5, 0);
        self.w(r.wEnemyDisabledMove, 0);
        self.w(r.wEnemyDisabledMoveNumber, 0);
        self.w(f.wEnemyMonMinimized.addr, 0);
        self.w(r.wPlayerUsedMove, 0);
        self.w(r.wPlayerUsedMove + 1, 0);
        // SlideDownFaintedMonPic and ClearScreenArea: the screen. The trainer battle's sound
        // (wFrequencyModifier, wTempoModifier) or the wild battle's EndLowHealthAlarm and music.
        if self.r(r.wIsInBattle) == 1 {
            self.end_low_health_alarm();
        }
        // .sfxplayed: the player's Pokémon has HP (the caller checked).
        if self.any_party_alive() == 0 {
            return;
        }
        // EnemyMonFaintedText, PrintEmptyString, SaveScreenTilesToBuffer1.
        self.w(f.wBattleResult.addr, 0);
        let Some(exp_all_id) = self.e.data.items.iter().position(|n| n.replace(['.', ' '], "") == "EXPALL") else {
            self.unsupported("no EXP.ALL in the ROM's item names");
            return;
        };
        let exp_all = self.is_item_in_bag(exp_all_id as u8);
        let base = f.wEnemyMonBaseStats.addr;
        if exp_all {
            // Halve the base stats, the catch rate and the base experience.
            for i in 0..NUM_STATS + 2 {
                let v = self.r(base + i) >> 1;
                self.w(base + i, v);
            }
        }
        self.w(f.wBoostExpByExpAll.addr, 0);
        self.gain_experience();
        if self.halted() || !exp_all {
            return;
        }
        let f = &self.e.faint_syms;
        self.w(f.wBoostExpByExpAll.addr, 1);
        // A bit for every party member (`scf / rl b`, party count times).
        let n = self.r(self.e.ram.wPartyCount);
        let mut b = 0u8;
        for _ in 0..(if n == 0 { 256 } else { n as u16 }) {
            b = (b << 1) | 1;
        }
        self.w(f.wPartyGainExpFlags.addr, b);
        self.gain_experience();
    }

    /// `EndLowHealthAlarm`.
    fn end_low_health_alarm(&mut self) {
        let f = &self.e.faint_syms;
        self.w(f.wLowHealthAlarm.addr, 0);
        // (wChannelSoundIDs + CHAN5: sound.)
        self.w(f.wLowHealthAlarmDisabled.addr, 1);
    }

    /// `IsItemInBag` (`GetQuantityOfItemInBag`): true (nz) when the bag has `item` with a
    /// quantity other than 0.
    pub(crate) fn is_item_in_bag(&self, item: u8) -> bool {
        let mut hl = self.e.faint_syms.wNumBagItems.addr;
        loop {
            hl += 1;
            let a = self.r(hl);
            hl += 1;
            if a == 0xff {
                return false;
            }
            if a == item {
                return self.r(hl) != 0;
            }
            if hl >= 0xDFFE {
                return false;
            }
        }
    }

    /// `TrainerBattleVictory` (when the controller lets the battle go past the last enemy): the
    /// prize money; the music and text are display. The battle ends.
    fn trainer_battle_victory(&mut self) {
        self.end_low_health_alarm();
        // (wStatusFlags7's BIT_NO_MAP_MUSIC after the last rival battle: the map's music.)
        if self.r(self.e.ram.wLinkState) != LINK_STATE_BATTLING {
            let f = &self.e.faint_syms;
            // AddBCDPredef: wPlayerMoney += wAmountMoneyWon, three BCD bytes, carry dropped.
            let (money, won) = (f.wPlayerMoney.addr, f.wAmountMoneyWon.addr);
            let mut carry = 0u8;
            for i in (0..3u16).rev() {
                let (a, b) = (self.r(money + i), self.r(won + i));
                let (v, c) = bcd_add(a, b, carry);
                self.w(money + i, v);
                carry = c;
            }
            if carry != 0 {
                // .overflow: 999999.
                self.fill(money, 3, 0x99);
            }
        }
        self.emit(Event::Changed);
        self.flush();
        if self.stop.is_none() {
            self.stop = Some(Stop::Ended);
        }
    }

    /// `ReplaceFaintedEnemyMon` (not linked).
    fn replace_fainted_enemy_mon(&mut self) {
        // GetBattleHealthBarColor (wEnemyHPBarColor) and the party balls.
        self.draw_enemy_pokeballs();
        self.enemy_send_out();
        if self.halted() {
            return;
        }
        let r = &self.e.ram;
        self.w(r.wEnemyMoveNum, 0);
        self.w(r.wActionResultOrTookBattleTurn, 0);
        self.w(r.wAILayer2Encouragement, 0);
    }

    /// `DrawEnemyPokeballs`: the tiles (`wHUDGraphicsTiles`), the balls (`wBuffer`, one per
    /// party slot) and the coordinates the OAM writer leaves.
    fn draw_enemy_pokeballs(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        // PlaceEnemyHUDTiles: EnemyBattleHUDGraphicsTiles.
        for (i, v) in [0x73u8, 0x74, 0x78].into_iter().enumerate() {
            self.w(f.wHUDGraphicsTiles.addr + i as u16, v);
        }
        // SetupPokeballs on the enemy party.
        let buf = r.wBuffer;
        self.fill(buf, PARTY_LENGTH as u16, 0x34);
        let n = self.r(r.wEnemyPartyCount);
        for i in 0..(if n == 0 { 256 } else { n as u16 }) {
            let mon = r.wEnemyMon1 + i * PARTYMON_STRUCT_LENGTH;
            let hp = self.r16(mon + MON_HP);
            let b = if hp == 0 {
                0x33
            } else if self.r(mon + MON_STATUS) != 0 {
                0x32
            } else {
                0x31
            };
            self.w(buf.wrapping_add(i), b);
        }
        // wBaseCoordX/Y, then WritePokeballOAMData steps X by the offset six times.
        self.w(f.wBaseCoordX.addr, 0x48u8.wrapping_sub(8 * PARTY_LENGTH));
        self.w(f.wBaseCoordY.addr, 0x20);
        self.w(f.wHUDPokeballGfxOffsetX.addr, (-8i8) as u8);
    }

    /// `EnemySendOut`: only the Pokémon out now has the gain-experience and fought flags.
    pub(crate) fn enemy_send_out(&mut self) {
        let f = &self.e.faint_syms;
        let n = self.r(self.e.ram.wPlayerMonNumber);
        self.w(f.wPartyGainExpFlags.addr, 0);
        self.flag_set(f.wPartyGainExpFlags.addr, n, true);
        self.w(f.wPartyFoughtCurrentEnemyFlags.addr, 0);
        self.flag_set(f.wPartyFoughtCurrentEnemyFlags.addr, n, true);
        self.enemy_send_out_first_mon();
    }

    /// `EnemySendOutFirstMon` (not linked): the trainer's first Pokémon with HP left after the
    /// one that was out comes in.
    fn enemy_send_out_first_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        self.fill(f.wEnemyStatsToDouble.addr, 5, 0);
        self.w(r.wEnemyDisabledMove, 0);
        self.w(r.wEnemyDisabledMoveNumber, 0);
        self.w(f.wEnemyMonMinimized.addr, 0);
        self.w(r.wPlayerUsedMove, 0);
        self.w(r.wPlayerUsedMove + 1, 0);
        self.w(r.wAICount, 0xff);
        self.res(r.wPlayerBattleStatus1, USING_TRAPPING_MOVE);
        // SlideTrainerPicOffScreen, PrintEmptyString, SaveScreenTilesToBuffer1: the screen.
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("an enemy sent out in a link battle");
            return;
        }
        // .next: the first slot after -1 that is not the one out and has HP.
        let out = self.r(r.wEnemyMonPartyPos);
        let mut b = 0u8;
        loop {
            if b != out && self.r16(self.enemy_party_mon(b, MON_HP)) != 0 {
                break;
            }
            b = b.wrapping_add(1);
            if b == 0 {
                self.unsupported("EnemySendOut found no enemy with HP");
                return;
            }
        }
        self.w(f.wWhichPokemon.addr, b);
        // .next3
        let lv = self.r(self.enemy_party_mon(b, MON_LEVEL));
        self.w(r.wCurEnemyLevel, lv);
        let sp = self.r(f.wEnemyPartySpecies.addr + b as u16);
        self.w(r.wEnemyMonSpecies2, sp);
        self.w(f.wCurPartySpecies.addr, sp);
        self.load_enemy_mon_data();
        if self.halted() {
            return;
        }
        let f = &self.e.faint_syms;
        let hp = self.r16(r.wEnemyMonHP);
        self.w16(f.wLastSwitchInEnemyMonHP.addr, hp);
        self.w(r.wCurrentMenuItem, 1);
        let shift_prompt = self.r(r.wFirstMonsNotOutYet) != 1
            && self.r(r.wPartyCount) != 1
            && !self.bit(r.wOptions, BIT_BATTLE_SHIFT);
        if shift_prompt {
            self.shift_prompt_answered_no();
        }
        // .next4: ClearSprites, ClearScreenArea, the palette, TrainerSentOutText.
        let sp = self.r(r.wEnemyMonSpecies2);
        self.w(f.wCurPartySpecies.addr, sp);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        // LoadMonFrontSprite, AnimateSendingOutMon, PlayCry: display and sound.
        self.draw_enemy_hud();
        let slot = self.r(r.wEnemyMonPartyPos);
        self.emit(Event::FoeSentOut { slot });
        // wCurrentMenuItem is 1 (no switch): `ret nz`.
    }

    /// `TrainerAboutToUseText` and the yes/no box (Shift style), answered no (B) as the
    /// emulator's driver answers it: `DisplayTwoOptionMenu`'s choice bytes. The box also saves
    /// the screen tiles under it to `wBuffer`, which the engine has no screen to copy.
    fn shift_prompt_answered_no(&mut self) {
        let r = &self.e.ram;
        self.two_option_menu_done(1);
        self.w(r.wCurrentMenuItem, 1);
    }

    /// What `DisplayTwoOptionMenu` leaves outside the screen and the menu bytes: the menu id
    /// cleared, the choice (0 yes, 1 no), and `BIT_NO_TEXT_DELAY` cleared (the menu sets it
    /// while drawing, then resets it, whatever it was before).
    pub(crate) fn two_option_menu_done(&mut self, choice: u8) {
        let f = &self.e.faint_syms;
        self.w(f.wTwoOptionMenuID.addr, 0);
        self.w(f.wChosenMenuItem.addr, choice);
        self.res(f.wStatusFlags5.addr, BIT_NO_TEXT_DELAY);
        // HandleMenuInput, on the key press.
        self.w(f.wCheckFor180DegreeTurn.addr, 0);
    }

    /// `LoadEnemyMonData` (not linked): the battle struct of the Pokémon `wEnemyMonSpecies2`,
    /// party slot `wWhichPokemon`, level `wCurEnemyLevel`.
    pub(crate) fn load_enemy_mon_data(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("LoadEnemyMonFromParty (a link battle)");
            return;
        }
        let sp = self.r(r.wEnemyMonSpecies2);
        self.w(r.wEnemyMonSpecies, sp);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        if self.halted() {
            return;
        }
        let trainer = self.r(r.wIsInBattle) == TRAINER_BATTLE;
        let (a, b) = if self.bit(r.wEnemyBattleStatus3, TRANSFORMED) {
            let o = f.wTransformedEnemyMonOriginalDVs.addr;
            (self.r(o), self.r(o + 1))
        } else if trainer {
            (ATKDEFDV_TRAINER, SPDSPCDV_TRAINER)
        } else {
            let b = self.battle_random("LoadEnemyMonData");
            let a = self.battle_random("LoadEnemyMonData");
            (a, b)
        };
        self.w(r.wEnemyMonDVs, a);
        self.w(r.wEnemyMonDVs + 1, b);
        let lv = self.r(r.wCurEnemyLevel);
        self.w(r.wEnemyMonLevel, lv);
        // CalcStats into wEnemyMonMaxHP, without stat experience, the DVs at wEnemyMonHP + 11.
        self.calc_stats(r.wEnemyMonLevel + 1, false, r.wEnemyMonHP);
        let which = self.r(f.wWhichPokemon.addr);
        if trainer {
            // .copyHPAndStatusFromPartyData
            let at = self.enemy_party_mon(which, MON_HP);
            self.copy(at, r.wEnemyMonHP, 2);
            self.w(r.wEnemyMonPartyPos, which);
            let st = self.r(at + 3);
            self.w(r.wEnemyMonStatus, st);
        } else if !self.bit(r.wEnemyBattleStatus3, TRANSFORMED) {
            let max = self.r16(r.wEnemyMonMaxHP);
            self.w16(r.wEnemyMonHP, max);
            self.w(r.wEnemyMonStatus, 0);
        }
        // .copyTypes: the types and the catch rate.
        self.copy(f.wMonHTypes.addr, r.wEnemyMonType, 3);
        if trainer {
            let at = self.enemy_party_mon(which, MON_MOVES);
            self.copy(at, r.wEnemyMonMoves, NUM_MOVES);
        } else {
            self.unsupported("a wild Pokémon's moves (WriteMonMoves)");
            return;
        }
        // .loadMovePPs: LoadMovePPs.
        for i in 0..NUM_MOVES {
            let mv = self.r(r.wEnemyMonMoves + i);
            let pp = if mv == 0 {
                0
            } else {
                self.load_move(mv, f.wMoveData.addr);
                self.r(f.wMoveData.addr + 5)
            };
            self.w(r.wEnemyMonPP + i, pp);
        }
        // The base stats, catch rate and base experience.
        let base = f.wEnemyMonBaseStats.addr;
        self.copy(f.wMonHBaseStats.addr, base, NUM_STATS);
        self.copy(f.wMonHCatchRate.addr, base + NUM_STATS, 1);
        self.copy(f.wMonHCatchRate.addr + 1, base + NUM_STATS + 1, 1);
        // GetMonName into wNameBuffer, then wEnemyMonNick.
        self.w(r.wNamedObjectIndex, sp);
        self.get_mon_name(sp);
        // IndexToPokedex (wPokedexNum is the same byte), then the Pokédex's seen flag.
        let dex = self.e.rom_at(f.PokedexOrder, sp.wrapping_sub(1) as u16);
        self.w(r.wNamedObjectIndex, dex);
        self.flag_set(f.wPokedexSeen.addr, dex.wrapping_sub(1), true);
        self.copy(r.wEnemyMonLevel, f.wEnemyMonUnmodifiedLevel.addr, 1 + NUM_STATS * 2);
        self.fill(r.wEnemyMonStatMods, NUM_STAT_MODS, 7);
    }

    /// `GetMonName`: species `sp`'s name into `wNameBuffer` (ten bytes and the terminator).
    fn get_mon_name(&mut self, sp: u8) {
        let f = &self.e.faint_syms;
        let off = (sp.wrapping_sub(1) as u16).wrapping_mul(NAME_LENGTH - 1);
        self.copy_from_rom(f.MonsterNames, off, f.wNameBuffer.addr, NAME_LENGTH - 1);
        self.w(f.wNameBuffer.addr + NAME_LENGTH - 1, TEXT_END);
    }

    // --- the player's Pokémon fainting ----------------------------------------------------------

    /// `HandlePlayerMonFainted`: the run is lost once the player's Pokémon faints (the simulator
    /// stops there, as the emulator's driver does; both fainting together is the driver's
    /// verdict too).
    pub(crate) fn handle_player_mon_fainted(&mut self) -> Flow {
        self.flush();
        if !self.halted() {
            self.unsupported("the player's Pokémon fainted and the controller went on");
        }
        Flow::End
    }
}

/// One byte of `AddBCD`: `a + b + carry` in BCD (`adc` then `daa`), and the carry out.
fn bcd_add(a: u8, b: u8, carry: u8) -> (u8, u8) {
    let sum = a as u16 + b as u16 + carry as u16;
    let half = (a & 0xf) + (b & 0xf) + carry > 0xf;
    let raw = sum as u8;
    let mut c = sum > 0xff;
    let mut v = raw;
    if c || raw > 0x99 {
        v = v.wrapping_add(0x60);
        c = true;
    }
    if half || (raw & 0xf) > 9 {
        v = v.wrapping_add(0x06);
    }
    (v, c as u8)
}
