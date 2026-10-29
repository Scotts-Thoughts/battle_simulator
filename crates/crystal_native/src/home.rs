//! Home-bank helpers (`home/*.asm`): memory access, battle variables, party attributes, the
//! math routines.

use crate::Battle;
use crate::consts::*;

/// A battle variable (`BATTLE_VARS_*`): which side's copy `GetBattleVarAddr` picks depends on
/// `hBattleTurn`.
pub type BattleVar = u8;

impl Battle<'_> {
    // --- memory -----------------------------------------------------------------------------

    #[inline]
    pub(crate) fn r(&self, a: u16) -> u8 {
        self.m[a as usize]
    }

    #[inline]
    pub(crate) fn w(&mut self, a: u16, v: u8) {
        self.m[a as usize] = v;
    }

    /// Big-endian word (HP, stats, damage).
    #[inline]
    pub(crate) fn r16(&self, a: u16) -> u16 {
        u16::from_be_bytes([self.r(a), self.r(a.wrapping_add(1))])
    }

    #[inline]
    pub(crate) fn w16(&mut self, a: u16, v: u16) {
        let [hi, lo] = v.to_be_bytes();
        self.w(a, hi);
        self.w(a.wrapping_add(1), lo);
    }

    #[inline]
    pub(crate) fn bit(&self, a: u16, n: u8) -> bool {
        self.r(a) & (1 << n) != 0
    }

    #[inline]
    pub(crate) fn set(&mut self, a: u16, n: u8) {
        self.m[a as usize] |= 1 << n;
    }

    #[inline]
    pub(crate) fn res(&mut self, a: u16, n: u8) {
        self.m[a as usize] &= !(1 << n);
    }

    pub(crate) fn copy(&mut self, from: u16, to: u16, len: u16) {
        for i in 0..len {
            let v = self.r(from.wrapping_add(i));
            self.w(to.wrapping_add(i), v);
        }
    }

    pub(crate) fn fill(&mut self, at: u16, len: u16, v: u8) {
        for i in 0..len {
            self.w(at.wrapping_add(i), v);
        }
    }

    #[inline]
    pub(crate) fn rom(&self, bank: u8, addr: u16) -> u8 {
        self.e.rom_byte(bank, addr)
    }

    // --- turn -------------------------------------------------------------------------------

    /// `hBattleTurn`: 0 on the player's turn, 1 on the enemy's.
    #[inline]
    pub(crate) fn turn(&self) -> u8 {
        self.r(self.e.ram.hBattleTurn)
    }

    #[inline]
    pub(crate) fn player_turn(&self) -> bool {
        self.turn() == 0
    }

    pub(crate) fn set_player_turn(&mut self) {
        let a = self.e.ram.hBattleTurn;
        self.w(a, 0);
    }

    pub(crate) fn set_enemy_turn(&mut self) {
        let a = self.e.ram.hBattleTurn;
        self.w(a, 1);
    }

    /// `SwitchTurnCore`.
    pub(crate) fn switch_turn(&mut self) {
        let a = self.e.ram.hBattleTurn;
        let t = self.r(a) ^ 1;
        self.w(a, t);
    }

    /// Pick the player's or the enemy's address by whose turn it is.
    #[inline]
    pub(crate) fn user(&self, player: u16, enemy: u16) -> u16 {
        if self.player_turn() { player } else { enemy }
    }

    /// The other side's.
    #[inline]
    pub(crate) fn opp(&self, player: u16, enemy: u16) -> u16 {
        if self.player_turn() { enemy } else { player }
    }

    // --- battle variables (`home/battle_vars.asm`) --------------------------------------------

    /// `GetBattleVarAddr`: the address of battle variable `v` for the side whose turn it is.
    pub(crate) fn var_addr(&self, v: BattleVar) -> u16 {
        let r = &self.e.ram;
        // (player's, enemy's) location; the *_OPP variables swap them.
        let (p, e) = match v {
            BATTLE_VARS_SUBSTATUS1 => (r.wPlayerSubStatus1, r.wEnemySubStatus1),
            BATTLE_VARS_SUBSTATUS2 => (r.wPlayerSubStatus2, r.wEnemySubStatus2),
            BATTLE_VARS_SUBSTATUS3 => (r.wPlayerSubStatus3, r.wEnemySubStatus3),
            BATTLE_VARS_SUBSTATUS4 => (r.wPlayerSubStatus4, r.wEnemySubStatus4),
            BATTLE_VARS_SUBSTATUS5 => (r.wPlayerSubStatus5, r.wEnemySubStatus5),
            BATTLE_VARS_SUBSTATUS1_OPP => (r.wEnemySubStatus1, r.wPlayerSubStatus1),
            BATTLE_VARS_SUBSTATUS2_OPP => (r.wEnemySubStatus2, r.wPlayerSubStatus2),
            BATTLE_VARS_SUBSTATUS3_OPP => (r.wEnemySubStatus3, r.wPlayerSubStatus3),
            BATTLE_VARS_SUBSTATUS4_OPP => (r.wEnemySubStatus4, r.wPlayerSubStatus4),
            BATTLE_VARS_SUBSTATUS5_OPP => (r.wEnemySubStatus5, r.wPlayerSubStatus5),
            BATTLE_VARS_STATUS => (r.wBattleMonStatus, r.wEnemyMonStatus),
            BATTLE_VARS_STATUS_OPP => (r.wEnemyMonStatus, r.wBattleMonStatus),
            BATTLE_VARS_MOVE_ANIM => (r.wPlayerMoveStructAnimation, r.wEnemyMoveStructAnimation),
            BATTLE_VARS_MOVE_EFFECT => (r.wPlayerMoveStructEffect, r.wEnemyMoveStructEffect),
            BATTLE_VARS_MOVE_POWER => (r.wPlayerMoveStructPower, r.wEnemyMoveStructPower),
            BATTLE_VARS_MOVE_TYPE => (r.wPlayerMoveStructType, r.wEnemyMoveStructType),
            BATTLE_VARS_MOVE => (r.wCurPlayerMove, r.wCurEnemyMove),
            BATTLE_VARS_LAST_COUNTER_MOVE => (r.wLastPlayerCounterMove, r.wLastEnemyCounterMove),
            BATTLE_VARS_LAST_COUNTER_MOVE_OPP => (r.wLastEnemyCounterMove, r.wLastPlayerCounterMove),
            BATTLE_VARS_LAST_MOVE => (r.wLastPlayerMove, r.wLastEnemyMove),
            BATTLE_VARS_LAST_MOVE_OPP => (r.wLastEnemyMove, r.wLastPlayerMove),
            _ => panic!("battle variable {v} out of range"),
        };
        self.user(p, e)
    }

    /// `GetBattleVar`.
    #[inline]
    pub(crate) fn var(&self, v: BattleVar) -> u8 {
        self.r(self.var_addr(v))
    }

    #[inline]
    pub(crate) fn set_var(&mut self, v: BattleVar, value: u8) {
        let a = self.var_addr(v);
        self.w(a, value);
    }

    // --- parties (`home/battle.asm`) ----------------------------------------------------------

    /// `BattlePartyAttr`: attribute `off` (a `MON_*` offset) of the player's mon out.
    pub(crate) fn battle_party_attr(&self, off: u8) -> u16 {
        self.e.ram.wPartyMons + off as u16 + self.r(self.e.ram.wCurBattleMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
    }

    /// `OTPartyAttr`: attribute `off` of the enemy mon out.
    pub(crate) fn ot_party_attr(&self, off: u8) -> u16 {
        self.e.ram.wOTPartyMon1Species + off as u16 + self.r(self.e.ram.wCurOTMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
    }

    /// `UserPartyAttr`.
    pub(crate) fn user_party_attr(&self, off: u8) -> u16 {
        if self.player_turn() { self.battle_party_attr(off) } else { self.ot_party_attr(off) }
    }

    /// `OpponentPartyAttr`.
    pub(crate) fn opponent_party_attr(&self, off: u8) -> u16 {
        if self.player_turn() { self.ot_party_attr(off) } else { self.battle_party_attr(off) }
    }

    /// `UpdateBattleMonInParty`: level, status and HP back into the party struct.
    pub(crate) fn update_battle_mon_in_party(&mut self) {
        let slot = self.r(self.e.ram.wCurBattleMon);
        self.update_battle_mon(slot);
    }

    /// `UpdateBattleMon`: the battle mon's level, status and HP into party slot `a`.
    pub(crate) fn update_battle_mon(&mut self, a: u8) {
        let r = &self.e.ram;
        let to = r.wPartyMon1Level + a as u16 * PARTYMON_STRUCT_LENGTH as u16;
        self.copy(r.wBattleMonLevel, to, r.wBattleMonMaxHP - r.wBattleMonLevel);
    }

    /// `UpdateEnemyMonInParty` (trainer battles only).
    pub(crate) fn update_enemy_mon_in_party(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wBattleMode) == 1 {
            return;
        }
        let to = r.wOTPartyMon1Level + self.r(r.wCurOTMon) as u16 * PARTYMON_STRUCT_LENGTH as u16;
        self.copy(r.wEnemyMonLevel, to, r.wEnemyMonMaxHP - r.wEnemyMonLevel);
    }

    /// `UpdateUserInParty`.
    pub(crate) fn update_user_in_party(&mut self) {
        if self.player_turn() { self.update_battle_mon_in_party() } else { self.update_enemy_mon_in_party() }
    }

    /// `UpdateOpponentInParty`.
    pub(crate) fn update_opponent_in_party(&mut self) {
        if self.player_turn() { self.update_enemy_mon_in_party() } else { self.update_battle_mon_in_party() }
    }

    /// `HasPlayerFainted` / `HasEnemyFainted`: true when the HP is zero.
    pub(crate) fn player_fainted(&self) -> bool {
        self.r16(self.e.ram.wBattleMonHP) == 0
    }

    pub(crate) fn enemy_fainted(&self) -> bool {
        self.r16(self.e.ram.wEnemyMonHP) == 0
    }

    /// `HasUserFainted`.
    pub(crate) fn user_fainted(&self) -> bool {
        if self.player_turn() { self.player_fainted() } else { self.enemy_fainted() }
    }

    // --- math (`home/math.asm`, `engine/math/math.asm`) ---------------------------------------

    /// `Multiply`: `hMultiplicand` (3 bytes) times `hMultiplier` into `hProduct` (4 bytes), with
    /// the scratch bytes left as the game leaves them.
    pub(crate) fn multiply(&mut self) {
        let r = &self.e.ram;
        let (mc, ml, mb) = (r.hMultiplicand, r.hMultiplier, r.hMathBuffer);
        let prod = r.hProduct;
        self.w(mc - 1, 0);
        for i in 1..5 {
            self.w(mb + i, 0);
        }
        let mut b = 8u8;
        loop {
            let m = self.r(ml);
            self.w(ml, m >> 1);
            if m & 1 != 0 {
                // hMathBuffer[1..5] += hMultiplicand[-1..3] (big endian, with carry).
                let mut carry = 0u16;
                for (buf, src) in [(4u16, 2u16), (3, 1), (2, 0)] {
                    let s = self.r(mb + buf) as u16 + self.r(mc + src) as u16 + carry;
                    self.w(mb + buf, s as u8);
                    carry = s >> 8;
                }
                let s = self.r(mb + 1) as u16 + self.r(mc - 1) as u16 + carry;
                self.w(mb + 1, s as u8);
            }
            b -= 1;
            if b == 0 {
                break;
            }
            // hMultiplicand <<= 1 (4 bytes, from hMultiplicand - 1).
            let mut carry = 0u8;
            for i in [2u16, 1, 0] {
                let v = self.r(mc + i);
                self.w(mc + i, (v << 1) | carry);
                carry = v >> 7;
            }
            let v = self.r(mc - 1);
            self.w(mc - 1, (v << 1) | carry);
        }
        for i in 0..4u16 {
            let v = self.r(mb + 1 + i);
            self.w(prod + i, v);
        }
    }

    /// `Divide`: `hDividend` (`b` bytes, big endian) by `hDivisor` into `hQuotient` (4 bytes) and
    /// `hRemainder`, step for step as the game does it (it leaves the dividend and the scratch
    /// bytes changed).
    pub(crate) fn divide(&mut self, mut b: u8) {
        let r = &self.e.ram;
        let (dd, dv, mb, q, rem) = (r.hDividend, r.hDivisor, r.hMathBuffer, r.hQuotient, r.hRemainder);
        for i in 0..5 {
            self.w(mb + i, 0);
        }
        let mut e = 9u8;
        loop {
            // .loop: subtract (hDivisor:hMathBuffer[0]) from hDividend[0..2] while it fits.
            let lo = self.r(dd + 1) as i16 - self.r(mb) as i16;
            let borrow = (lo < 0) as i16;
            let hi = self.r(dd) as i16 - self.r(dv) as i16 - borrow;
            if hi >= 0 {
                self.w(dd, hi as u8);
                self.w(dd + 1, lo as u8);
                let c = self.r(mb + 4).wrapping_add(1);
                self.w(mb + 4, c);
                continue;
            }
            // .next
            if b == 1 {
                break;
            }
            // hMathBuffer[1..5] <<= 1
            let mut carry = 0u8;
            for i in [4u16, 3, 2, 1] {
                let v = self.r(mb + i);
                self.w(mb + i, (v << 1) | carry);
                carry = v >> 7;
            }
            e -= 1;
            if e == 0 {
                e = 8;
                let v = self.r(mb);
                self.w(dv, v);
                self.w(mb, 0);
                for i in 0..3u16 {
                    let v = self.r(dd + i + 1);
                    self.w(dd + i, v);
                }
            }
            // .next2
            if e == 1 {
                b -= 1;
            }
            // (hDivisor:hMathBuffer[0]) >>= 1
            let d = self.r(dv);
            self.w(dv, d >> 1);
            let m0 = self.r(mb);
            self.w(mb, (m0 >> 1) | ((d & 1) << 7));
        }
        let rm = self.r(dd + 1);
        self.w(rem, rm);
        for (to, from) in [(3u16, 4u16), (2, 3), (1, 2), (0, 1)] {
            let v = self.r(mb + from);
            self.w(q + to, v);
        }
    }

    /// `hProduct` / `hQuotient` as a 32-bit value (they share bytes).
    pub(crate) fn product(&self) -> u32 {
        let p = self.e.ram.hProduct;
        u32::from_be_bytes([self.r(p), self.r(p + 1), self.r(p + 2), self.r(p + 3)])
    }
}

/// `n percent` in the game's source: `n * $ff / 100`.
pub const fn percent(n: u16) -> u8 {
    (n * 255 / 100) as u8
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn percent_matches_rgbds() {
        assert_eq!(percent(50) + 1, 128);
        assert_eq!(percent(10) + 1, 26);
        assert_eq!(percent(30), 76);
    }
}
