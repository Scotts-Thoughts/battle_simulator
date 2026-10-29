//! `engine/battle/ai/switch.asm`: whether the trainer should switch, and to which mon.
//!
//! `CheckAbleToSwitch` leaves its answer in `wEnemySwitchMonParam`: the high nybble is how
//! strongly to switch (`$10`-`$30`, 0 = not), the low one the party slot to switch to. The
//! helpers pass party masks in registers (bit 5 = the first mon, bit 0 = the sixth), which are
//! parameters and return values here, and leave other answers in `wEnemyAISwitchScore`.
//!
//! The type checks call `CheckTypeMatchup` with a move's type loaded into `a`, which it ignores:
//! it uses the enemy's current move type (`BATTLE_VARS_MOVE_TYPE` on the enemy's turn), so every
//! "move" here is checked as that type. The port keeps that, as it must.

use crate::Battle;
use crate::consts::*;

/// `1 << (PARTY_LENGTH - 1)`: the first party slot's bit in the masks.
const FIRST_MON: u8 = 1 << (PARTY_LENGTH - 1);

impl Battle<'_> {
    fn ai_switch_score(&self) -> u8 {
        self.r(self.e.ai_items.wEnemyAISwitchScore.addr)
    }

    fn set_ai_switch_score(&mut self, v: u8) {
        let a = self.e.ai_items.wEnemyAISwitchScore.addr;
        self.w(a, v);
    }

    fn type_matchup(&self) -> u8 {
        self.r(self.e.ram.wTypeMatchup)
    }

    /// `CheckPlayerMoveTypeMatchups`: score (`wEnemyAISwitchScore`, from
    /// `BASE_AI_SWITCH_SCORE`) how the player's moves seen so far and the enemy's own moves do
    /// against the enemy out and the player; lower means switch.
    pub(crate) fn check_player_move_type_matchups(&mut self) {
        let r = &self.e.ram;
        self.set_ai_switch_score(BASE_AI_SWITCH_SCORE);
        let used = r.wPlayerUsedMoves;
        if self.r(used) == 0 {
            // .unknown_moves: the player's types (each is checked as the enemy's move type).
            let b = self.r(r.wBattleMonType1);
            self.check_type_matchup(r.wEnemyMonType1);
            if self.type_matchup() >= EFFECTIVE + 1 {
                self.cpmtm_decrease_score();
            }
            if self.r(r.wBattleMonType2) != b {
                self.check_type_matchup(r.wEnemyMonType1);
                if self.type_matchup() >= EFFECTIVE + 1 {
                    self.cpmtm_decrease_score();
                }
            }
        } else {
            // e: 0 = nothing seen does damage, 1 = not very effective, 2 = neutral.
            let mut e = 0u8;
            let mut super_effective = false;
            for i in 0..NUM_MOVES as u16 {
                let mv = self.r(used + i);
                if mv == 0 {
                    break;
                }
                if self.move_attr(mv, MOVE_POWER) == 0 {
                    continue;
                }
                self.check_type_matchup(r.wEnemyMonType1);
                let m = self.type_matchup();
                if m >= EFFECTIVE + 1 {
                    self.cpmtm_decrease_score();
                    super_effective = true;
                    break;
                }
                if m == 0 {
                    continue;
                }
                if m >= EFFECTIVE {
                    e = 2;
                } else if e < 1 {
                    e = 1;
                }
            }
            if !super_effective && e != 2 {
                // .exit
                self.cpmtm_increase_score();
                if e == 0 {
                    self.cpmtm_increase_score();
                }
            }
        }
        // .done
        self.cpmtm_check_enemy_move_matchups();
    }

    /// `CheckPlayerMoveTypeMatchups.CheckEnemyMoveMatchups`: the enemy's damaging moves against
    /// the player (`wTypeMatchup` is kept).
    fn cpmtm_check_enemy_move_matchups(&mut self) {
        let r = &self.e.ram;
        let saved = self.type_matchup();
        let mut c = 0u8;
        for i in 0..NUM_MOVES as u16 {
            let mv = self.r(r.wEnemyMonMoves + i);
            if mv == 0 {
                break;
            }
            if self.move_attr(mv, MOVE_POWER) == 0 {
                continue;
            }
            self.check_type_matchup(r.wBattleMonType1);
            let m = self.type_matchup();
            if m == 0 {
                continue;
            }
            c = c.wrapping_add(1);
            if m < EFFECTIVE {
                continue;
            }
            c = c.wrapping_add(5);
            if m == EFFECTIVE {
                continue;
            }
            c = 100;
        }
        // .exit2
        self.w(r.wTypeMatchup, saved);
        if c == 0 {
            // .doubledown
            self.cpmtm_decrease_score();
            self.cpmtm_decrease_score();
        } else if c < 5 {
            self.cpmtm_decrease_score();
        } else if c >= 100 {
            self.cpmtm_increase_score();
        }
    }

    /// `CheckPlayerMoveTypeMatchups.DecreaseScore`.
    fn cpmtm_decrease_score(&mut self) {
        let v = self.ai_switch_score().wrapping_sub(1);
        self.set_ai_switch_score(v);
    }

    /// `CheckPlayerMoveTypeMatchups.IncreaseScore`.
    fn cpmtm_increase_score(&mut self) {
        let v = self.ai_switch_score().wrapping_add(1);
        self.set_ai_switch_score(v);
    }

    /// `CheckAbleToSwitch`: whether to switch, and to which mon, into `wEnemySwitchMonParam`.
    pub(crate) fn check_able_to_switch(&mut self) {
        let r = &self.e.ram;
        let param = self.e.ai_items.wEnemySwitchMonParam.addr;
        self.w(param, 0);
        if self.find_alive_enemy_mons().is_none() {
            return;
        }

        if self.bit(r.wEnemySubStatus1, SUBSTATUS_PERISH) && self.r(r.wEnemyPerishCount) == 1 {
            // Perish count 1: switch at the maximum chance.
            let c = self.find_alive_enemy_mons().unwrap_or(0);
            let c = self.find_enemy_mons_with_at_least_quarter_max_hp(c);
            let c = self.find_enemy_mons_that_resist_player(c);
            let e = self.find_alive_enemy_mons_with_a_super_effective_move(c);
            if e == 2 {
                let v = self.ai_switch_score().wrapping_add(0x30);
                self.w(param, v);
                return;
            }
            // .not_2: the first mon alive.
            let c = self.find_alive_enemy_mons().unwrap_or(0);
            let v = first_mon_index(c).wrapping_add(0x30);
            self.w(param, v);
            return;
        }

        // .no_perish
        self.check_player_move_type_matchups();
        if self.ai_switch_score() >= 11 {
            return;
        }

        if self.r(r.wLastPlayerCounterMove) != 0 {
            self.find_enemy_mons_immune_to_last_counter_move();
            if self.halted() {
                return;
            }
            let c = self.ai_switch_score();
            if c != 0 {
                let e = self.find_enemy_mons_with_a_super_effective_move(c);
                let b = self.ai_switch_score();
                if b == 0xff {
                    return;
                }
                if e == 2 {
                    // .not_2_again
                    self.check_player_move_type_matchups();
                    let c = if self.ai_switch_score() >= 10 { 0x10 } else { 0x20 };
                    self.w(param, b.wrapping_add(c));
                    return;
                }
                self.check_player_move_type_matchups();
                if self.ai_switch_score() >= 10 {
                    return;
                }
                self.w(param, b.wrapping_add(0x10));
                return;
            }
        }

        // .no_last_counter_move
        self.check_player_move_type_matchups();
        if self.ai_switch_score() >= 10 {
            return;
        }
        let c = self.find_alive_enemy_mons().unwrap_or(0);
        let c = self.find_enemy_mons_with_at_least_quarter_max_hp(c);
        let c = self.find_enemy_mons_that_resist_player(c);
        if self.halted() {
            return;
        }
        let e = self.find_alive_enemy_mons_with_a_super_effective_move(c);
        if e != 2 {
            return;
        }
        let v = self.ai_switch_score().wrapping_add(0x10);
        self.w(param, v);
    }

    /// `FindAliveEnemyMons`: the mask (c) of the party's mons with HP other than the one out;
    /// `None` (carry) when there are none, or the party has fewer than 2.
    pub(crate) fn find_alive_enemy_mons(&self) -> Option<u8> {
        let r = &self.e.ram;
        let count = self.r(r.wOTPartyCount);
        if count < 2 {
            return None;
        }
        let cur = self.r(r.wCurOTMon);
        let mut b = FIRST_MON;
        let mut c = 0u8;
        for e in 0..count {
            let hp = r.wOTPartyMon1HP.wrapping_add(e as u16 * PARTYMON_STRUCT_LENGTH as u16);
            if cur != e && self.r16(hp) != 0 {
                c |= b;
            }
            b >>= 1;
        }
        if c == 0 { None } else { Some(c) }
    }

    /// `FindEnemyMonsImmuneToLastCounterMove`: the mask, in `wEnemyAISwitchScore`, of the
    /// party's other mons with HP whose types are immune (checked as the enemy's move type) to
    /// the player's last move, if it was a damaging one.
    pub(crate) fn find_enemy_mons_immune_to_last_counter_move(&mut self) {
        let r = &self.e.ram;
        let count = self.r(r.wOTPartyCount);
        self.set_ai_switch_score(0);
        // (`dec b; ret z` after each mon: a count of 0 would go round 256 times.)
        let n = if count == 0 { 256 } else { count as u16 };
        let mut c = FIRST_MON;
        for d in 0..n {
            let mon = r.wOTPartyMon1.wrapping_add(d * PARTYMON_STRUCT_LENGTH as u16);
            let skip = self.r(r.wCurOTMon) as u16 == d || self.r16(mon + MON_HP as u16) == 0;
            if !skip {
                let species = self.r(mon);
                self.w(r.wCurSpecies, species);
                self.get_base_data();
                if self.halted() {
                    return;
                }
                let last = self.r(r.wLastPlayerCounterMove);
                if self.move_attr(last, MOVE_POWER) != 0 {
                    self.check_type_matchup(self.e.ai_items.wBaseType.addr);
                    if self.type_matchup() == 0 {
                        let v = self.ai_switch_score() | c;
                        self.set_ai_switch_score(v);
                    }
                }
            }
            c >>= 1;
        }
    }

    /// `FindAliveEnemyMonsWithASuperEffectiveMove`: the party's mons with HP (the one out
    /// included) in mask `c`, then `FindEnemyMonsWithASuperEffectiveMove`. Returns its e.
    pub(crate) fn find_alive_enemy_mons_with_a_super_effective_move(&mut self, c: u8) -> u8 {
        let r = &self.e.ram;
        // (`dec e; jr nz` over wOTPartyCount: a count of 0 would go round 256 times; the mask
        // has 8 bits, so only the first 6 mons can be in it.)
        let count = match self.r(r.wOTPartyCount) {
            0 => 256,
            n => n as u16,
        };
        let mut b = FIRST_MON;
        let mut alive = 0u8;
        for i in 0..count {
            let hp = r.wOTPartyMon1HP.wrapping_add(i * PARTYMON_STRUCT_LENGTH as u16);
            if self.r16(hp) != 0 {
                alive |= b;
            }
            b >>= 1;
        }
        self.find_enemy_mons_with_a_super_effective_move(alive & c)
    }

    /// `FindEnemyMonsWithASuperEffectiveMove`: of the mons in mask `c`, the first (by party
    /// order) with a super-effective damaging move, else the first with a neutral one, into
    /// `wEnemyAISwitchScore` as a party index (`$ff`: none). Returns e: 2 when a
    /// super-effective move was found.
    ///
    /// (e is not reset between mons, so after one mon with a neutral move every later mon in
    /// the mask counts as having one too, as in the game.)
    pub(crate) fn find_enemy_mons_with_a_super_effective_move(&mut self, c: u8) -> u8 {
        let r = &self.e.ram;
        self.set_ai_switch_score(0xff);
        let mut b = FIRST_MON;
        let mut d = 0u8;
        let mut e = 0u8;
        let mut mon = 0u16;
        loop {
            if b & c != 0 {
                let moves = r.wOTPartyMon1Moves + mon * PARTYMON_STRUCT_LENGTH as u16;
                for i in 0..NUM_MOVES as u16 {
                    let mv = self.r(moves + i);
                    if mv == 0 {
                        break;
                    }
                    if self.move_attr(mv, MOVE_POWER) == 0 {
                        continue;
                    }
                    self.check_type_matchup(r.wBattleMonType1);
                    let m = self.type_matchup();
                    if m < 10 {
                        continue;
                    }
                    e = 1;
                    if m < EFFECTIVE + 1 {
                        continue;
                    }
                    e = 2;
                    break;
                }
                if e == 2 {
                    // .done2 with this mon's bit.
                    self.set_ai_switch_score(first_mon_index(b));
                    return e;
                }
                if e == 1 {
                    d |= b;
                }
            }
            // .next
            mon += 1;
            let carry = b & 1 != 0;
            b >>= 1;
            if carry {
                break;
            }
        }
        if d == 0 {
            return e;
        }
        // .done2 with the mask of mons with a neutral move.
        self.set_ai_switch_score(first_mon_index(d));
        e
    }

    /// `FindEnemyMonsThatResistPlayer`: the mons in mask `c` whose types resist (checked as the
    /// enemy's move type) the player's last damaging move, or the player's types if there is
    /// none.
    pub(crate) fn find_enemy_mons_that_resist_player(&mut self, c: u8) -> u8 {
        let r = &self.e.ram;
        let base_type = self.e.ai_items.wBaseType.addr;
        let mut b = FIRST_MON;
        let mut found = 0u8;
        let mut p = r.wOTPartySpecies;
        loop {
            let species = self.r(p);
            p = p.wrapping_add(1);
            if species == 0xff {
                break;
            }
            self.w(r.wCurSpecies, species);
            self.get_base_data();
            if self.halted() {
                return 0;
            }
            let last = self.r(r.wLastPlayerCounterMove);
            let damaging = last != 0 && self.move_attr(last, MOVE_POWER) != 0;
            let mut choose = true;
            if !damaging {
                // .skip_move: the player's first type, then (.check_type) its second.
                self.check_type_matchup(base_type);
                if self.type_matchup() >= 10 + 1 {
                    choose = false;
                }
            }
            if choose {
                // .check_type
                self.check_type_matchup(base_type);
                if self.type_matchup() >= EFFECTIVE + 1 {
                    choose = false;
                }
            }
            if choose {
                found |= b;
            }
            b >>= 1;
        }
        found & c
    }

    /// `FindEnemyMonsWithAtLeastQuarterMaxHP`: the mons in mask `c` that pass the game's quarter
    /// HP check. (It "multiplies" the HP by 4 with `srl c; rl b` twice, which moves the low
    /// byte's low bits into the high byte instead; the port does the same.)
    pub(crate) fn find_enemy_mons_with_at_least_quarter_max_hp(&mut self, c: u8) -> u8 {
        let r = &self.e.ram;
        let mut b = FIRST_MON;
        let mut found = 0u8;
        let mut de = r.wOTPartySpecies;
        let mut hl = r.wOTPartyMon1HP;
        loop {
            let species = self.r(de);
            de = de.wrapping_add(1);
            if species == 0xff {
                break;
            }
            let (mut hb, mut hc) = (self.r(hl), self.r(hl + 1));
            for _ in 0..2 {
                let carry = hc & 1;
                hc >>= 1;
                hb = (hb << 1) | carry;
            }
            let max = self.r16(hl + 2);
            if max < u16::from_be_bytes([hb, hc]) {
                found |= b;
            }
            b >>= 1;
            hl = hl.wrapping_add(PARTYMON_STRUCT_LENGTH as u16);
        }
        found & c
    }
}

/// The `sla b; sla b; ld c, $ff; .loop inc c; sla b; jr nc, .loop` idiom: the party index of the
/// first (highest) bit of a mask.
fn first_mon_index(mask: u8) -> u8 {
    let mut b = mask << 2;
    let mut c = 0xffu8;
    loop {
        c = c.wrapping_add(1);
        let carry = b & 0x80 != 0;
        b <<= 1;
        if carry {
            return c;
        }
        if c > 8 {
            // A mask of 0 (the game would loop forever; no caller passes one).
            return c;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::first_mon_index;

    #[test]
    fn first_mon_index_is_the_highest_party_bit() {
        assert_eq!(first_mon_index(0b10_0000), 0);
        assert_eq!(first_mon_index(0b01_0110), 1);
        assert_eq!(first_mon_index(0b00_0001), 5);
        // Bits 6 and 7 are shifted out first.
        assert_eq!(first_mon_index(0b1100_0100), 3);
    }
}
