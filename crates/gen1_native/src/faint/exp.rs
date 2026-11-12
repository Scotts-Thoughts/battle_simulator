//! `engine/battle/experience.asm` (`GainExperience`), the stat and experience formulas it uses
//! (`CalcStats`/`CalcStat`, `CalcExperience`, `CalcLevelFromExperience`), `LoadMonData`, and
//! learning a move at a new level (`LearnMoveFromLevelUp`, `LearnMove`).
//!
//! The math routines' HRAM scratch (`hMultiplicand`, `hExperience`, ...) is not compared; the
//! results are computed directly, with the routines' byte widths and wrap-arounds.

use super::*;

/// `MAX_LEVEL`.
const MAX_LEVEL: u8 = 100;
/// `NAME_BUFFER_LENGTH`: what `GetName` copies.
const NAME_BUFFER_LENGTH: u16 = 20;

impl Battle<'_> {
    /// `GainExperience`: experience and stat experience to every party Pokémon with HP whose
    /// gain-experience flag is set, and the level-ups that come of it.
    pub(crate) fn gain_experience(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            return;
        }
        self.divide_exp_data_by_num_mons_gaining_exp();
        let n = self.r(r.wPartyCount);
        let mut i = 0u8;
        loop {
            self.w(self.e.faint_syms.wWhichPokemon.addr, i);
            self.gain_experience_mon(i);
            if self.halted() {
                return;
            }
            // .nextMon
            i = i.wrapping_add(1);
            if i == n {
                break;
            }
        }
        // .done: only the Pokémon out keeps its flags.
        let f = &self.e.faint_syms;
        let out = self.r(self.e.ram.wPlayerMonNumber);
        self.w(f.wPartyGainExpFlags.addr, 0);
        self.flag_set(f.wPartyGainExpFlags.addr, out, true);
        self.w(f.wPartyFoughtCurrentEnemyFlags.addr, 0);
        self.flag_set(f.wPartyFoughtCurrentEnemyFlags.addr, out, true);
    }

    /// `DivideExpDataByNumMonsGainingExp`: the base stats, catch rate and base experience
    /// divided by the number of Pokémon gaining experience (when more than one).
    fn divide_exp_data_by_num_mons_gaining_exp(&mut self) {
        let f = &self.e.faint_syms;
        let n = self.r(f.wPartyGainExpFlags.addr).count_ones() as u8;
        if n < 2 {
            return;
        }
        // wTempByteValue (the same byte as wNamedObjectIndex).
        self.w(self.e.ram.wNamedObjectIndex, n);
        let base = f.wEnemyMonBaseStats.addr;
        for i in 0..NUM_STATS + 2 {
            let v = self.r(base + i) / n;
            self.w(base + i, v);
        }
    }

    /// One pass of `GainExperience.partyMonLoop` for party mon `i`.
    fn gain_experience_mon(&mut self, i: u8) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        if self.r16(self.party_mon(i, MON_HP)) == 0 {
            return;
        }
        if !self.flag_test(f.wPartyGainExpFlags.addr, i) {
            return;
        }
        // Stat experience: each base stat added, the high byte carried into, $FFFF on overflow.
        let base = f.wEnemyMonBaseStats.addr;
        for s in 0..NUM_STATS {
            let at = self.party_mon(i, MON_HP_EXP + s * 2);
            let b = self.r(base + s);
            let (lo, carry) = self.r(at + 1).overflowing_add(b);
            self.w(at + 1, lo);
            if carry {
                let hi = self.r(at).wrapping_add(1);
                if hi == 0 {
                    self.w(at, 0xff);
                    self.w(at + 1, 0xff);
                } else {
                    self.w(at, hi);
                }
            }
        }
        // .statExpDone: base experience * level / 7 (the low two bytes of the quotient count).
        let base_exp = self.r(base + NUM_STATS + 1) as u32;
        let level = self.r(r.wEnemyMonLevel) as u32;
        let mut q = ((base_exp * level) / 7) as u16;
        let otid = self.party_mon(i, MON_OTID);
        let traded = self.r16(otid) != self.r16(r.wPlayerID);
        if traded {
            q = boost_exp(q);
        }
        self.w(f.wGainBoostedExp.addr, traded as u8);
        if self.r(r.wIsInBattle) != 1 {
            q = boost_exp(q);
        }
        // Add it to the experience (three bytes; the top byte just increments).
        let exp = self.party_mon(i, MON_EXP);
        self.w16(f.wExpAmountGained.addr, q);
        let low = self.r16(exp + 1) as u32 + q as u32;
        self.w16(exp + 1, low as u16);
        if low > 0xffff {
            let t = self.r(exp).wrapping_add(1);
            self.w(exp, t);
        }
        // The cap: the experience at MAX_LEVEL.
        let sp = self.r(f.wPartySpecies.addr + i as u16);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        if self.halted() {
            return;
        }
        let max = self.calc_experience(MAX_LEVEL);
        if read24(self, exp) >= max {
            write24(self, exp, max);
        }
        // .next2: GetPartyMonName and GainedText (wNameBuffer), then LoadMonData.
        self.get_party_mon_name(i);
        self.w(f.wMonDataLocation.addr, 0);
        self.load_mon_data();
        let d = self.calc_level_from_experience();
        if self.halted() {
            return;
        }
        let lv_at = self.party_mon(i, MON_LEVEL);
        if self.r(lv_at) == d {
            return;
        }
        self.level_up(i, d);
    }

    /// `GainExperience` from a level change on: party mon `i` reaches level `d`.
    fn level_up(&mut self, i: u8, d: u8) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        let saved_level = self.r(r.wCurEnemyLevel);
        self.w(r.wCurEnemyLevel, d);
        let lv_at = self.party_mon(i, MON_LEVEL);
        self.w(lv_at, d);
        let sp = self.r(self.party_mon(i, MON_SPECIES));
        self.w(r.wCurSpecies, sp);
        // wPokedexNum (the same byte as wNamedObjectIndex).
        self.w(r.wNamedObjectIndex, sp);
        self.get_mon_header();
        if self.halted() {
            return;
        }
        let max_at = self.party_mon(i, MON_MAXHP);
        let old_max = self.r16(max_at);
        self.calc_stats(max_at, true, self.party_mon(i, MON_HP_EXP - 1));
        let gained = self.r16(max_at).wrapping_sub(old_max);
        let hp_at = self.party_mon(i, MON_HP);
        let hp = self.r16(hp_at).wrapping_add(gained);
        self.w16(hp_at, hp);
        if self.r(r.wPlayerMonNumber) == i {
            // The Pokémon in battle: HP, level and stats into the battle struct.
            self.w16(r.wBattleMonHP, hp);
            self.copy(lv_at, r.wBattleMonLevel, 1 + NUM_STATS * 2);
            if !self.bit(r.wPlayerBattleStatus3, TRANSFORMED) {
                self.copy(lv_at, f.wPlayerMonUnmodifiedLevel.addr, 1 + NUM_STATS * 2);
            }
            // .recalcStatChanges
            self.w(r.wCalculateWhoseStats, 0);
            self.calculate_modified_stats();
            self.apply_burn_and_paralysis_penalties_to_player();
            self.apply_badge_stat_boosts();
            if self.halted() {
                return;
            }
            self.draw_player_hud();
            // PrintEmptyString, SaveScreenTilesToBuffer1.
        }
        // .printGrewLevelText: GrewLevelText; LoadMonData; PrintStatsBox (the screen).
        // (Yellow's ModifyPikachuHappiness writes wPikachu*, which the checks skip.)
        let f = &self.e.faint_syms;
        self.w(f.wMonDataLocation.addr, 0);
        self.load_mon_data();
        self.emit(Event::LevelUp { level: d });
        let f = &self.e.faint_syms;
        self.w(f.wMonDataLocation.addr, 0);
        let sp = self.r(r.wCurSpecies);
        self.w(r.wNamedObjectIndex, sp);
        self.learn_move_from_level_up();
        if self.halted() {
            return;
        }
        let f = &self.e.faint_syms;
        self.flag_set(f.wCanEvolveFlags.addr, i, true);
        self.w(r.wCurEnemyLevel, saved_level);
    }

    /// `GetPartyMonName`: party mon `i`'s nickname into `wNameBuffer`.
    fn get_party_mon_name(&mut self, i: u8) {
        let f = &self.e.faint_syms;
        let from = f.wPartyMonNicks.addr + i as u16 * NAME_LENGTH;
        self.copy(from, f.wNameBuffer.addr, NAME_LENGTH);
    }

    /// `LoadMonData` for the player's party (`wMonDataLocation` 0): `wCurPartySpecies`,
    /// `wCurSpecies`, the base data, and party mon `wWhichPokemon` into `wLoadedMon`.
    pub(crate) fn load_mon_data(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        if self.r(f.wMonDataLocation.addr) != 0 {
            self.unsupported("LoadMonData outside the player's party");
            return;
        }
        let i = self.r(f.wWhichPokemon.addr);
        let sp = self.r(f.wPartySpecies.addr + i as u16);
        self.w(f.wCurPartySpecies.addr, sp);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        let from = self.party_mon(i, 0);
        self.copy(from, f.wLoadedMon.addr, PARTYMON_STRUCT_LENGTH);
    }

    /// `CalcStats`: the five stats of the Pokémon whose base data is in `wMonHeader`, at level
    /// `wCurEnemyLevel`, into `de` (big-endian words). `hl` is the stat experience's base (each
    /// stat's at `hl + 2c - 1`), the DVs at `hl + 11`; `stat_exp` is the routine's `b`.
    pub(crate) fn calc_stats(&mut self, de: u16, stat_exp: bool, hl: u16) {
        for c in 1..=NUM_STATS {
            let v = self.calc_stat(c as u8, stat_exp, hl);
            self.w16(de + (c - 1) * 2, v);
        }
    }

    /// `CalcStat` for stat `c` (1 HP, 2 attack, 3 defense, 4 speed, 5 special).
    fn calc_stat(&self, c: u8, stat_exp: bool, hl: u16) -> u16 {
        let r = &self.e.ram;
        let base = self.r(r.wMonHeader + c as u16) as u16;
        // ceil(sqrt(stat exp)), from 1 up, at most 255.
        let mut b: u16 = 0;
        if stat_exp {
            let exp = self.r16(hl + 2 * c as u16 - 1);
            loop {
                b += 1;
                if b == 0xff {
                    break;
                }
                // The comparison takes the product's low two bytes.
                if (b * b) & 0xffff >= exp {
                    break;
                }
            }
        }
        let dvs = hl + (MON_DVS - (MON_HP_EXP - 1));
        let (d0, d1) = (self.r(dvs), self.r(dvs + 1));
        let iv = match c {
            2 => d0 >> 4,
            3 => d0 & 0xf,
            4 => d1 >> 4,
            5 => d1 & 0xf,
            _ => ((d0 >> 4) & 1) << 3 | (d0 & 1) << 2 | ((d1 >> 4) & 1) << 1 | (d1 & 1),
        } as u16;
        let level = self.r(r.wCurEnemyLevel) as u32;
        let de = ((base + iv) * 2 + (b >> 2)) as u32;
        let mut v = ((de * level) / 100) as u16;
        if c == 1 {
            v = v.wrapping_add(level as u16 + 10);
        } else {
            v = v.wrapping_add(5);
        }
        v.min(MAX_STAT_VALUE)
    }

    /// `CalcExperience`: the experience needed for level `d` at the growth rate in
    /// `wMonHGrowthRate` (three bytes, wrapping as the routine's sums do).
    pub(crate) fn calc_experience(&self, d: u8) -> u32 {
        let f = &self.e.faint_syms;
        let rate = self.r(f.wMonHGrowthRate.addr) as u16;
        let t = f.GrowthRateTable;
        let at = |k: u16| self.e.rom_at(t, rate.wrapping_mul(4).wrapping_add(k)) as u32;
        let (b0, b1, b2, b3) = (at(0), at(1), at(2), at(3));
        let d = d as u32;
        let sq = d * d;
        // The cubic term: d^3 (its low three bytes) times the numerator, over the denominator.
        let cube = ((sq * d) & 0xff_ffff) * (b0 >> 4);
        let den = b0 & 0xf;
        let cubic = if den == 0 { 0 } else { (cube / den) & 0xff_ffff };
        let square = (sq * (b1 & 0x7f)) & 0xff_ffff;
        let mut e = ((d * b2) & 0xff_ffff).wrapping_sub(b3) & 0xff_ffff;
        e = if b1 & 0x80 != 0 { e.wrapping_sub(square) } else { e.wrapping_add(square) } & 0xff_ffff;
        (e + cubic) & 0xff_ffff
    }

    /// `CalcLevelFromExperience`: the level `wLoadedMon`'s experience reaches (`d`).
    fn calc_level_from_experience(&mut self) -> u8 {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        let sp = self.r(f.wLoadedMon.addr);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        let exp = read24(self, f.wLoadedMonExp.addr);
        let mut d = 1u8;
        loop {
            d = d.wrapping_add(1);
            if d == 0 {
                self.unsupported("CalcLevelFromExperience found no level");
                return 1;
            }
            if self.calc_experience(d) > exp {
                return d - 1;
            }
        }
    }

    /// `LearnMoveFromLevelUp` for party mon `wWhichPokemon`, species `wPokedexNum`, at level
    /// `wCurEnemyLevel`: the first move of its learnset at that level, unless it knows it.
    fn learn_move_from_level_up(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        let sp = self.r(r.wNamedObjectIndex);
        self.w(f.wCurPartySpecies.addr, sp);
        // EvosMovesPointerTable (Yellow's GetMonLearnset reads the same), past the evolutions.
        let t = f.EvosMovesPointerTable;
        let mut hl = self.e.rom_word(t.bank, t.addr.wrapping_add((sp.wrapping_sub(1) as u16) * 2));
        while self.e.rom_byte(t.bank, hl) != 0 {
            hl = hl.wrapping_add(1);
        }
        hl = hl.wrapping_add(1);
        let level = self.r(r.wCurEnemyLevel);
        loop {
            let lv = self.e.rom_byte(t.bank, hl);
            if lv == 0 {
                break;
            }
            let mv = self.e.rom_byte(t.bank, hl.wrapping_add(1));
            hl = hl.wrapping_add(2);
            if lv != level {
                continue;
            }
            let which = self.r(f.wWhichPokemon.addr);
            let moves = self.party_mon(which, MON_MOVES);
            if (0..NUM_MOVES).any(|k| self.r(moves + k) == mv) {
                break;
            }
            self.w(f.wMoveNum.addr, mv);
            self.w(r.wNamedObjectIndex, mv);
            self.get_move_name(mv);
            // CopyToStringBuffer: the name up to and with its terminator.
            let (from, to) = (f.wNameBuffer.addr, f.wStringBuffer.addr);
            for k in 0..0x100u16 {
                let c = self.r(from + k);
                self.w(to + k, c);
                if c == TEXT_END {
                    break;
                }
            }
            self.learn_move();
            // (Yellow: the starter Pikachu's mood after Thunderbolt or Thunder, wPikachu*.)
            break;
        }
        // .done
        let f = &self.e.faint_syms;
        let sp = self.r(f.wCurPartySpecies.addr);
        self.w(r.wNamedObjectIndex, sp);
    }

    /// `LearnMove`: party mon `wWhichPokemon` learns `wMoveNum`, in an empty slot or, with every
    /// slot full, in place of the move the controller picks (or not at all). Returns `b`: 1
    /// learned, 0 not.
    fn learn_move(&mut self) -> u8 {
        let r = &self.e.ram;
        let f = &self.e.faint_syms;
        let which = self.r(f.wWhichPokemon.addr);
        self.get_party_mon_name(which);
        self.copy(f.wNameBuffer.addr, f.wLearnMoveMonName.addr, NAME_LENGTH);
        // DontAbandonLearning
        let moves = self.party_mon(which, MON_MOVES);
        let new_move = self.r(f.wMoveNum.addr);
        let slot = match (0..NUM_MOVES).find(|&k| self.r(moves + k) == 0) {
            Some(k) => k,
            None => {
                // TryingToLearn: "delete an older move?", the list, or "abandon learning?".
                // The first question is answered yes only to learn (the emulator's driver).
                let pick = self.ask_learn(new_move);
                if self.halted() {
                    return 0;
                }
                if pick.is_some() {
                    // FormatMovesString: GetName for each move (wNamedObjectIndex and
                    // wNameBuffer are left by the last).
                    for k in 0..NUM_MOVES {
                        let m = self.r(moves + k);
                        if m == 0 {
                            break;
                        }
                        self.w(r.wNamedObjectIndex, m);
                        self.get_move_name(m);
                    }
                }
                let old = pick.filter(|&s| (s as u16) < NUM_MOVES).map(|s| self.r(moves + s as u16));
                let hm = old.is_some_and(|m| self.is_move_hm(m));
                // The yes/no boxes leave their choice (the last one answered yes) and save the
                // screen under them to wBuffer, which the engine has no screen to copy.
                self.two_option_menu_done(0);
                match (pick, old) {
                    (Some(s), Some(old)) if !hm => {
                        // FormatMovesString leaves the last move's name; then the one forgotten.
                        self.w(r.wNamedObjectIndex, old);
                        self.get_move_name(old);
                        s as u16
                    }
                    _ => {
                        // AbandonLearning answered yes (an HM is refused until the driver gives
                        // up on it): DidNotLearnText.
                        return 0;
                    }
                }
            }
        };
        // .next
        self.w(moves + slot, new_move);
        self.load_move(new_move, r.wBuffer);
        let pp = self.r(r.wBuffer + 5);
        self.w(moves + (MON_PP - MON_MOVES) + slot, pp);
        if self.r(r.wIsInBattle) != 0 && self.r(r.wPlayerMonNumber) == which {
            // The battle struct takes the party's moves and PP (transformed or not).
            self.copy(moves, r.wBattleMonMoves, NUM_MOVES);
            self.copy(moves + (MON_PP - MON_MOVES), r.wBattleMonPP, NUM_MOVES);
        }
        // PrintLearnedMove.
        self.emit(Event::Changed);
        1
    }

    /// `GetMoveName` (`GetName` on the move names): the name and the bytes after it,
    /// `NAME_BUFFER_LENGTH` in all, into `wNameBuffer`; the pointer past them in
    /// `wUnusedNamePointer`.
    fn get_move_name(&mut self, mv: u8) {
        let f = &self.e.faint_syms;
        let t = f.MoveNames;
        let mut hl = t.addr;
        // The mv-th name: count terminators (move ids are below HM01).
        for _ in 1..mv {
            while self.e.rom_byte(t.bank, hl) != TEXT_END {
                hl = hl.wrapping_add(1);
            }
            hl = hl.wrapping_add(1);
        }
        let buf = f.wNameBuffer.addr;
        for k in 0..NAME_BUFFER_LENGTH {
            let c = self.e.rom_byte(t.bank, hl.wrapping_add(k));
            self.w(buf + k, c);
        }
        let end = buf + NAME_BUFFER_LENGTH;
        self.w(f.wUnusedNamePointer.addr, end as u8);
        self.w(f.wUnusedNamePointer.addr + 1, (end >> 8) as u8);
    }

    /// `IsMoveHM`.
    fn is_move_hm(&self, mv: u8) -> bool {
        let t = self.e.faint_syms.HMMoves;
        (0..16u16).map(|k| self.e.rom_at(t, k)).take_while(|&b| b != 0xff).any(|b| b == mv)
    }
}

/// `BoostExp`: experience times 1.5 (two bytes, the carry out dropped).
fn boost_exp(q: u16) -> u16 {
    q.wrapping_add(q >> 1)
}

fn read24(b: &Battle, at: u16) -> u32 {
    (b.r(at) as u32) << 16 | (b.r(at + 1) as u32) << 8 | b.r(at + 2) as u32
}

fn write24(b: &mut Battle, at: u16, v: u32) {
    b.w(at, (v >> 16) as u8);
    b.w(at + 1, (v >> 8) as u8);
    b.w(at + 2, v as u8);
}
