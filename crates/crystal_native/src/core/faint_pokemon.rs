//! What the faint routines call outside `core.asm`: base data (`GetBaseData`), the stat and
//! experience formulas (`CalcMonStats`, `CalcExpAtLevel`, `CalcLevel`), level-up moves
//! (`LearnLevelMoves`, `LearnMove`), happiness (`LevelUpHappinessMod`, `ChangeHappiness`), the
//! temp mon, names, the trainer's DVs, the Unown letter and shininess, and the predef and flag
//! helpers (`Predef`, `SmallFarFlagAction`).

use super::{CHECK_FLAG, SET_FLAG};
use crate::Battle;
use crate::consts::*;

/// `MAP_LOCATION` and `MAP_LENGTH` (`constants/map_data_constants.asm`): the landmark's offset in
/// a map's header, and the header's size.
const MAP_LOCATION: u16 = 5;
const MAP_LENGTH: u16 = 9;

/// `NUM_SQUARE_ROOTS` (`engine/math/get_square_root.asm`).
const NUM_SQUARE_ROOTS: u16 = 255;

/// `CheckShininess`'s DVs (`engine/gfx/color.asm`).
const SHINY_ATK_MASK: u8 = 0b0010;
const SHINY_DEF_DV: u8 = 10;
const SHINY_SPD_DV: u8 = 10;
const SHINY_SPC_DV: u8 = 10;

/// The terminator of names and strings.
const TERMINATOR: u8 = 0x50;
/// "?" in the game's charmap.
const QUESTION_MARK: u8 = 0xe6;

impl Battle<'_> {
    // --- predefs and flags (`home/predef.asm`, `engine/smallflag.asm`) ---------------------------

    /// `Predef` up to the call: `wPredefID` and `wPredefAddress` for the routine whose
    /// `PredefPointers` entry is `entry` (`<Name>Predef`).
    pub(super) fn predef_call(&mut self, entry: crystal::Sym) {
        let f = &self.e.faint;
        let id = ((entry.addr - f.PredefPointers.addr) / 3) as u8;
        let addr = self.e.rom_word(entry.bank, entry.addr);
        self.w(f.wPredefID.addr, id);
        let p = f.wPredefAddress.addr;
        self.w(p, (addr >> 8) as u8);
        self.w(p + 1, addr as u8);
    }

    /// `Predef.Return`: `wPredefHL` keeps the `hl` the routine returned with.
    pub(super) fn predef_return(&mut self, hl: u16) {
        let p = self.e.ram.wPredefHL;
        self.w(p, (hl >> 8) as u8);
        self.w(p + 1, hl as u8);
    }

    /// `predef SmallFarFlagAction`: action `b` (reset, set, check) on bit `c` of the flag array
    /// at `hl`. Returns `c` (for a check: nonzero when the flag is set).
    pub(super) fn small_far_flag_action(&mut self, hl: u16, b: u8, c: u8) -> u8 {
        self.predef_call(self.e.faint.SmallFarFlagActionPredef);
        let at = hl + (c >> 3) as u16;
        let mask = 1u8 << (c & 7);
        let a = match b {
            SET_FLAG => {
                let v = self.r(at) | mask;
                self.w(at, v);
                v
            }
            CHECK_FLAG => self.r(at) & mask,
            _ => {
                let v = !mask & self.r(at);
                self.w(at, v);
                v
            }
        };
        self.predef_return(hl);
        a
    }

    /// `GetGender`: the gender of the `wMonType` Pokémon (`wCurPartyMon` of a party, the temp mon,
    /// or the enemy's battle struct) from its Attack and Speed DVs against its species' gender
    /// ratio: (carry = genderless, a = 1 male / 0 female).
    pub(crate) fn get_gender(&mut self) -> (bool, u8) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let party = |base: u16| base + MON_DVS as u16 + self.r(r.wCurPartyMon) as u16 * PARTYMON_STRUCT_LENGTH as u16;
        let dvs = match self.r(f.wMonType.addr) {
            PARTYMON => party(r.wPartyMon1),
            OTPARTYMON => party(r.wOTPartyMon1),
            BOXMON => {
                self.unsupported("GetGender of a box Pokémon");
                return (true, 0);
            }
            TEMPMON => f.wTempMonDVs.addr,
            _ => r.wEnemyMonDVs,
        };
        let b = (self.r(dvs) & 0xf0) | (self.r(dvs + 1) >> 4);
        let t = self.e.romsym.BaseData;
        let species = self.r(r.wCurPartySpecies);
        let ratio = self.rom(t.bank, t.addr + species.wrapping_sub(1) as u16 * BASE_DATA_SIZE as u16 + BASE_GENDER as u16);
        if ratio == GENDER_UNKNOWN as u8 {
            return (true, 0);
        }
        if ratio == 0 {
            return (false, 1);
        }
        if ratio == GENDER_F100 {
            return (false, 0);
        }
        // cp b / jr c, .Male: male when the ratio is below the DVs.
        (false, (ratio < b) as u8)
    }

    // --- base data and the temp mon -------------------------------------------------------------

    /// `GetBaseData`: species `wCurSpecies`'s base data into `wCurBaseData`.
    pub(crate) fn get_base_data(&mut self) {
        let f = &self.e.faint;
        let species = self.r(self.e.ram.wCurSpecies);
        if species == EGG {
            return self.unsupported("GetBaseData for an Egg");
        }
        let t = self.e.romsym.BaseData;
        let src = t.addr + species.wrapping_sub(1) as u16 * BASE_DATA_SIZE as u16;
        for i in 0..BASE_DATA_SIZE as u16 {
            let v = self.rom(t.bank, src + i);
            self.w(f.wCurBaseData.addr + i, v);
        }
        self.w(f.wBaseDexNo.addr, species);
    }

    /// `predef CopyMonToTempMon`: party mon `wCurPartyMon` of the party `wMonType` says
    /// (`GetMonSpecies` into `wCurPartySpecies`, its base data) into `wTempMon`.
    pub(crate) fn copy_mon_to_temp_mon(&mut self) {
        self.predef_call(self.e.faint.CopyMonToTempMonPredef);
        let r = &self.e.ram;
        let f = &self.e.faint;
        let e = self.r(r.wCurPartyMon);
        let (species_list, mons) = match self.r(f.wMonType.addr) {
            PARTYMON => (r.wPartySpecies, r.wPartyMon1Species),
            OTPARTYMON => (r.wOTPartySpecies, r.wOTPartyMon1Species),
            _ => return self.unsupported("CopyMonToTempMon of a box or temp mon"),
        };
        let species = self.r(species_list + e as u16);
        self.w(r.wCurPartySpecies, species);
        self.w(r.wCurSpecies, species);
        self.get_base_data();
        let src = mons + e as u16 * PARTYMON_STRUCT_LENGTH as u16;
        self.copy(src, f.wTempMon.addr, PARTYMON_STRUCT_LENGTH as u16);
        self.predef_return(src + PARTYMON_STRUCT_LENGTH as u16);
    }

    // --- stats ----------------------------------------------------------------------------------

    /// `predef CalcMonStats`: the six stats (max HP first) of the mon whose stat experience is at
    /// `hl + 1` (DVs at `hl + MON_DVS - MON_STAT_EXP + 1`) at `wCurPartyLevel`, from the base
    /// data, into `de`. `stat_exp` (`b`): count the stat experience.
    pub(crate) fn calc_mon_stats(&mut self, de: u16, stat_exp: bool, hl: u16) {
        self.predef_call(self.e.faint.CalcMonStatsPredef);
        for c in STAT_HP..=STAT_SDEF {
            let v = self.calc_mon_stat_c(c, stat_exp, hl);
            self.w16(de + 2 * (c - STAT_HP) as u16, v);
        }
        self.predef_return(hl);
    }

    /// `CalcMonStatC`: stat `c` (1 HP .. 6 Sp. Def).
    fn calc_mon_stat_c(&self, c: u8, stat_exp: bool, hl: u16) -> u16 {
        let f = &self.e.faint;
        let base = self.r(f.wBaseStats.addr + (c - 1) as u16);
        // Special Defense uses the Special stat experience (the one before it).
        let exp_hl = if c == STAT_SDEF { hl - 2 } else { hl };
        let mut b = 0u16;
        if stat_exp {
            let at = exp_hl + 2 * c as u16;
            let de = (self.r(at - 1) as u16) << 8 | self.r(at) as u16;
            b = get_square_root(de);
        }
        let dvs = hl + (MON_DVS - MON_HP_EXP + 1) as u16;
        let (d0, d1) = (self.r(dvs), self.r(dvs + 1));
        let dv = match c {
            STAT_ATK => d0 >> 4,
            STAT_DEF => d0 & 0xf,
            STAT_SPD => d1 >> 4,
            STAT_SATK | STAT_SDEF => d1 & 0xf,
            // HP: the low bits of the other four.
            _ => ((d0 >> 4) & 1) << 3 | (d0 & 1) << 2 | ((d1 >> 4) & 1) << 1 | (d1 & 1),
        };
        let v = (base as u16 + dv as u16) * 2 + (b >> 2);
        let level = self.r(f.wCurPartyLevel.addr) as u32;
        let q = (v as u32 * level / 100) as u16;
        let stat = if c == STAT_HP { q.wrapping_add(level as u16).wrapping_add(STAT_MIN_HP as u16) } else { q.wrapping_add(STAT_MIN_NORMAL as u16) };
        if stat >= MAX_STAT_VALUE + 1 { MAX_STAT_VALUE } else { stat }
    }

    // --- experience (`engine/pokemon/experience.asm`) -------------------------------------------

    /// `CalcExpAtLevel`: the experience of level `n` for growth rate `wBaseGrowthRate`, with the
    /// game's 24-bit arithmetic (the Medium Slow level 1 underflow included).
    pub(crate) fn calc_exp_at_level(&self, n: u8) -> u32 {
        let f = &self.e.faint;
        let rate = self.r(f.wBaseGrowthRate.addr);
        let n32 = n as u32;
        // The stp builds' extra growth rates (the cartridge has none, and reads `GrowthRates`
        // past its end for them, as below).
        if let Some((erratic, fluctuating)) = self.e.variant.exp_tables
            && (rate == GROWTH_ERRATIC || rate == GROWTH_FLUCTUATING)
        {
            let t = if rate == GROWTH_ERRATIC { erratic } else { fluctuating };
            let at = t.addr + (n.wrapping_sub(1)) as u16 * 3;
            return (self.rom(t.bank, at) as u32) << 16 | (self.rom(t.bank, at + 1) as u32) << 8 | self.rom(t.bank, at + 2) as u32;
        }
        let t = f.GrowthRates;
        let at = t.addr + 4 * rate as u16;
        let (ab, c, d, e) = (self.rom(t.bank, at), self.rom(t.bank, at + 1), self.rom(t.bank, at + 2), self.rom(t.bank, at + 3));
        const M24: u32 = 0xff_ffff;
        let sq = n32 * n32;
        // (a / b) * n^3, from hQuotient + 1.
        let cube = (sq & M24) * n32;
        let cubic = (((cube & M24) * (ab >> 4) as u32) / (ab & 0xf) as u32) & M24;
        // c * n^2, from hProduct + 1.
        let quadratic = (sq * (c & 0x7f) as u32) & M24;
        // d * n - e
        let linear = ((n32 * d as u32) & M24).wrapping_sub(e as u32) & M24;
        let v = if c & 0x80 != 0 { linear.wrapping_sub(quadratic) } else { linear + quadratic } & M24;
        (v + cubic) & M24
    }

    /// `CalcLevel`: the level `wTempMon`'s experience makes (its species' base data loaded).
    pub(crate) fn calc_level(&mut self) -> u8 {
        let f = &self.e.faint;
        let species = self.r(f.wTempMonSpecies.addr);
        self.w(self.e.ram.wCurSpecies, species);
        self.get_base_data();
        let at = self.e.faint.wTempMonExp.addr;
        let exp = (self.r(at) as u32) << 16 | (self.r(at + 1) as u32) << 8 | self.r(at + 2) as u32;
        let mut d = 1u8;
        loop {
            d += 1;
            if d == MAX_LEVEL + 1 {
                break;
            }
            if exp < self.calc_exp_at_level(d) {
                break;
            }
        }
        d - 1
    }

    // --- names ----------------------------------------------------------------------------------

    /// `GetPokemonName`: species `wNamedObjectIndex`'s name into `wStringBuffer1` (ten characters
    /// and a terminator).
    pub(crate) fn get_pokemon_name(&mut self) {
        let f = &self.e.faint;
        let i = self.r(self.e.ram.wNamedObjectIndex).wrapping_sub(1) as u16;
        let t = f.PokemonNames;
        let src = t.addr + i * (MON_NAME_LENGTH - 1) as u16;
        let buf = f.wStringBuffer1.addr;
        for k in 0..(MON_NAME_LENGTH - 1) as u16 {
            let v = self.rom(t.bank, src + k);
            self.w(buf + k, v);
        }
        self.w(buf + (MON_NAME_LENGTH - 1) as u16, TERMINATOR);
    }

    /// `GetNickname`: name `a` of the list at `hl` (`MON_NAME_LENGTH` each) into
    /// `wStringBuffer1`, with `CorrectNickErrors`.
    pub(crate) fn get_nickname(&mut self, hl: u16, a: u8) {
        let buf = self.e.faint.wStringBuffer1.addr;
        self.copy(hl + a as u16 * MON_NAME_LENGTH as u16, buf, MON_NAME_LENGTH as u16);
        self.correct_nick_errors(buf);
    }

    /// `CorrectNickErrors`: text command characters in the name at `de` become "?"; a name with
    /// no terminator becomes "?".
    fn correct_nick_errors(&mut self, de: u16) {
        let t = self.e.faint.NickTextCommands;
        for i in 0..MON_NAME_LENGTH as u16 {
            let at = de + i;
            if self.r(at) == TERMINATOR {
                return;
            }
            let mut p = t.addr;
            loop {
                let lo = self.rom(t.bank, p);
                if lo == 0xff {
                    break;
                }
                let hi = self.rom(t.bank, p + 1);
                p += 2;
                let ch = self.r(at);
                if ch < lo {
                    continue;
                }
                if ch >= hi {
                    continue;
                }
                self.w(at, QUESTION_MARK);
            }
        }
        self.w(de, QUESTION_MARK);
        self.w(de + 1, TERMINATOR);
    }

    /// What `GetMoveName` (`GetName` with `MOVE_NAME`) leaves besides the name itself.
    fn get_move_name_state(&mut self) {
        let mv = self.r(self.e.ram.wNamedObjectIndex);
        self.w(self.e.ram.wCurSpecies, mv);
        self.names_pointer_state(MOVE_NAME);
    }

    /// What `GetName` leaves for a name list other than Pokémon's (`kind`, a `*_NAME`):
    /// `wNamedObjectType` and the end of the copy in `wUnusedNamesPointer`.
    fn names_pointer_state(&mut self, kind: u8) {
        let f = &self.e.faint;
        self.w(f.wNamedObjectType.addr, kind);
        let end = f.wStringBuffer1.addr + ITEM_NAME_LENGTH as u16;
        self.w(f.wUnusedNamesPointer.addr, end as u8);
        self.w(f.wUnusedNamesPointer.addr + 1, (end >> 8) as u8);
    }

    // --- trainers, Unown, shininess ---------------------------------------------------------------

    /// `GetTrainerDVs`: the DVs of trainer class `wOtherTrainerClass` (`b`, `c`).
    pub(crate) fn get_trainer_dvs(&self) -> (u8, u8) {
        let t = self.e.faint.TrainerClassDVs;
        let at = t.addr + 2 * self.r(self.e.ram.wOtherTrainerClass).wrapping_sub(1) as u16;
        (self.rom(t.bank, at), self.rom(t.bank, at + 1))
    }

    /// `predef GetUnownLetter`: `wUnownLetter` (1-26) from the DVs at `hl`.
    pub(crate) fn get_unown_letter(&mut self, hl: u16) {
        self.predef_call(self.e.faint.GetUnownLetterPredef);
        let (d0, d1) = (self.r(hl), self.r(hl + 1));
        let bits = (d0 & 0b0110_0000) << 1 | (d0 & 0b0000_0110) << 3 | (d1 & 0b0110_0000) >> 3 | (d1 & 0b0000_0110) >> 1;
        let letter = bits / (0xff / NUM_UNOWN + 1) + 1;
        self.w(self.e.faint.wUnownLetter.addr, letter);
        self.predef_return(hl + 1);
    }

    /// `CheckShininess`: true (carry) when the DVs at `bc` are shiny.
    pub(crate) fn check_shininess(&self, bc: u16) -> bool {
        let (d0, d1) = (self.r(bc), self.r(bc + 1));
        d0 & (SHINY_ATK_MASK << 4) != 0 && d0 & 0xf == SHINY_DEF_DV && d1 & 0xf0 == SHINY_SPD_DV << 4 && d1 & 0xf == SHINY_SPC_DV
    }

    // --- level-up moves (`engine/pokemon/evolve.asm`, `learn.asm`) --------------------------------

    /// `predef LearnLevelMoves`: party mon `wCurPartyMon` (species `wTempSpecies`) learns the
    /// moves of level `wCurPartyLevel` it does not know.
    pub(crate) fn learn_level_moves(&mut self) {
        self.predef_call(self.e.faint.LearnLevelMovesPredef);
        let r = &self.e.ram;
        let f = &self.e.faint;
        let species = self.r(f.wTempSpecies.addr);
        self.w(r.wCurPartySpecies, species);
        let t = f.EvosAttacksPointers;
        let mut hl = self.e.rom_word(t.bank, t.addr + 2 * species.wrapping_sub(1) as u16);
        // .skip_evos
        loop {
            let a = self.rom(t.bank, hl);
            hl += 1;
            if a == 0 {
                break;
            }
        }
        // .find_move
        loop {
            let level = self.rom(t.bank, hl);
            hl += 1;
            if level == 0 {
                break;
            }
            let mv = self.rom(t.bank, hl);
            hl += 1;
            if self.r(self.e.faint.wCurPartyLevel.addr) != level {
                continue;
            }
            let moves = self.party_param(MON_MOVES);
            if (0..NUM_MOVES as u16).any(|i| self.r(moves + i) == mv) {
                continue;
            }
            // .learn
            self.w(self.e.ram.wPutativeTMHMMove, mv);
            self.w(self.e.ram.wNamedObjectIndex, mv);
            self.get_move_name_state();
            // (CopyName1: the name into wStringBuffer2.)
            self.learn_move();
            if self.halted() {
                return;
            }
        }
        // .done
        let species = self.r(self.e.ram.wCurPartySpecies);
        self.w(self.e.faint.wTempSpecies.addr, species);
        self.predef_return(hl);
    }

    /// `predef LearnMove`: party mon `wCurPartyMon` learns `wPutativeTMHMMove`, in an empty slot
    /// or, with every slot full, in place of the move the controller picks (or not at all).
    /// Returns `b`: 1 learned, 0 not.
    pub(crate) fn learn_move(&mut self) -> u8 {
        self.predef_call(self.e.faint.LearnMovePredef);
        let f = &self.e.faint;
        let cur = self.r(self.e.ram.wCurPartyMon);
        self.get_nickname(f.wPartyMonNicknames.addr, cur);
        self.copy(f.wStringBuffer1.addr, f.wMonOrItemNameBuffer.addr, MON_NAME_LENGTH as u16);
        let r = &self.e.ram;
        let moves = self.party_param(MON_MOVES);
        let new_move = self.r(r.wPutativeTMHMMove);
        let slot = match (0..NUM_MOVES as u16).find(|&i| self.r(moves + i) == 0) {
            Some(i) => i,
            None => {
                // ForgetMove: "delete a move?", the list of moves, or "stop learning?".
                let Some(slot) = self.forget_move(moves, new_move) else {
                    // .cancel: "stop learning?" yes. DidNotLearnMoveText.
                    // (The predef returns with hl from the text.)
                    return 0;
                };
                let old = self.r(moves + slot as u16);
                self.w(r.wNamedObjectIndex, old);
                if self.r(r.wBattleMode) != 0 && self.r(r.wDisabledMove) == old {
                    self.w(r.wDisabledMove, 0);
                    self.w(r.wPlayerDisableCount, 0);
                }
                self.get_move_name_state();
                // "1, 2 and... Poof!"
                slot as u16
            }
        };
        // .learn
        self.w(moves + slot, new_move);
        let pp = self.move_attr(new_move, MOVE_PP);
        let pp_at = moves + (MON_PP - MON_MOVES) as u16 + slot;
        self.w(pp_at, pp);
        if self.r(r.wBattleMode) != 0
            && self.r(r.wCurBattleMon) == cur
            && !self.bit(r.wPlayerSubStatus5, SUBSTATUS_TRANSFORMED)
        {
            self.copy(moves, r.wBattleMonMoves, NUM_MOVES as u16);
            self.copy(moves + (MON_PP - MON_MOVES) as u16, r.wBattleMonPP, NUM_MOVES as u16);
        }
        // .learned: LearnedMoveText.
        self.emit(crate::Event::Changed);
        1
    }

    /// `ForgetMove`, answered by the controller: the slot of `moves` to forget for `new_move`,
    /// or `None` to give up on it. The menu leaves `wNumMoves` (the last row listed).
    fn forget_move(&mut self, moves: u16, new_move: u8) -> Option<u8> {
        let slot = self.ask_learn(new_move)?;
        if slot as u16 >= NUM_MOVES as u16 {
            self.unsupported("a move slot out of range to forget");
            return None;
        }
        // ListMoves (all four slots are full): each move's name (GetName), the last row
        // in wNumMoves.
        let last = self.r(moves + NUM_MOVES as u16 - 1);
        self.w(self.e.ram.wCurSpecies, last);
        self.names_pointer_state(MOVE_NAME);
        self.w(self.e.faint.wNumMoves.addr, NUM_MOVES - 1);
        let old = self.r(moves + slot as u16);
        if self.in_rom_array(self.e.faint.HMMoves, 1, old) {
            // MoveCantForgetHMText, and the menu again.
            self.unsupported("forgetting an HM move");
            return None;
        }
        Some(slot)
    }

    // --- happiness (`engine/pokemon/level_up_happiness.asm`, `engine/events/happiness_egg.asm`) --

    /// `LevelUpHappinessMod`: more happiness for a level gained where it was caught.
    pub(crate) fn level_up_happiness_mod(&mut self) {
        let f = &self.e.faint;
        let caught = self.r(self.party_loc(f.wPartyMon1CaughtLocation.addr, 0, self.r(self.e.ram.wCurPartyMon))) & CAUGHT_LOCATION_MASK;
        let here = self.get_world_map_location(self.r(f.wMapGroup.addr), self.r(f.wMapNumber.addr));
        let c = if here == caught { HAPPINESS_GAINLEVELATHOME } else { HAPPINESS_GAINLEVEL };
        self.change_happiness(c);
    }

    /// `GetWorldMapLocation`: the landmark of map (`b` group, `c` number).
    fn get_world_map_location(&self, b: u8, c: u8) -> u8 {
        let t = self.e.faint.MapGroupPointers;
        let group = self.e.rom_word(t.bank, t.addr + 2 * b.wrapping_sub(1) as u16);
        let map = group + c.wrapping_sub(1) as u16 * MAP_LENGTH;
        self.rom(t.bank, map + MAP_LOCATION)
    }

    /// `ChangeHappiness`: happiness action `c` on party mon `wCurPartyMon` (the battle mon's copy
    /// follows when `wPartyMenuCursor` matches, as the game checks).
    pub(crate) fn change_happiness(&mut self, c: u8) {
        let r = &self.e.ram;
        let f = &self.e.faint;
        let cur = self.r(r.wCurPartyMon);
        if self.r(r.wPartySpecies + cur as u16) == EGG {
            return;
        }
        let de = self.party_loc(f.wPartyMon1Happiness.addr, 0, cur);
        let h = self.r(de);
        let e = if h < HAPPINESS_THRESHOLD_1 { 0 } else if h < HAPPINESS_THRESHOLD_2 { 1 } else { 2 };
        let t = f.HappinessChanges;
        let change = self.rom(t.bank, t.addr + 3 * c.wrapping_sub(1) as u16 + e);
        let v = if change < 0x64 {
            h.checked_add(change).unwrap_or(0xff)
        } else {
            let (v, carry) = h.overflowing_add(change);
            if carry { v } else { 0 }
        };
        self.w(de, v);
        if self.r(r.wBattleMode) == 0 {
            return;
        }
        if self.r(f.wPartyMenuCursor.addr) != cur {
            return;
        }
        self.w(r.wBattleMonHappiness, v);
    }
}

/// `GetSquareRoot`: the smallest `b` (1-254) with `b * b >= de`, else 255.
fn get_square_root(de: u16) -> u16 {
    let mut b = 0u16;
    loop {
        b += 1;
        if b == NUM_SQUARE_ROOTS {
            return b;
        }
        if b * b >= de {
            return b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::get_square_root;

    #[test]
    fn square_root_is_the_table_lookup() {
        assert_eq!(get_square_root(0), 1);
        assert_eq!(get_square_root(1), 1);
        assert_eq!(get_square_root(2), 2);
        assert_eq!(get_square_root(65535), 255);
        assert_eq!(get_square_root(254 * 254), 254);
        assert_eq!(get_square_root(254 * 254 + 1), 255);
    }
}
