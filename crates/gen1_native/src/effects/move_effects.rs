//! `engine/battle/move_effects/*.asm`: the effects that live outside the battle bank (each is a
//! `jpfar` from a stub in `effects.asm` of the same name without the underscore).

use super::effects::{ELECTRIC, GRASS, GROUND};
use crate::Battle;
use crate::consts::*;

impl Battle<'_> {
    /// Write a big-endian HP into the HP bar's little-endian copy at `at` (`wHPBarOldHP`, ...).
    fn hp_bar(&mut self, at: u16, v: u16) {
        self.w16(at, v.swap_bytes());
    }

    /// `wHPBarType`: 1 for the player's bar (on the player's turn), 0 for the enemy's.
    fn hp_bar_type_for_user(&mut self) {
        let r = &self.e.ram;
        let t = if self.player_turn() { 1 } else { 0 };
        self.w(r.wHPBarType, t);
    }

    /// `DrainHPEffect_` (Absorb, Mega Drain, Leech Life, Dream Eater): the user gains half the
    /// damage, at least 1.
    pub(crate) fn drain_hp_effect(&mut self) {
        let r = &self.e.ram;
        let mut dmg = self.r16(r.wDamage) >> 1;
        if dmg == 0 {
            dmg = 1;
        }
        self.w16(r.wDamage, dmg);
        let (hp_at, max_at) = if self.player_turn() { (r.wBattleMonHP, r.wBattleMonMaxHP) } else { (r.wEnemyMonHP, r.wEnemyMonMaxHP) };
        let old = self.r16(hp_at);
        let max = self.r16(max_at);
        self.hp_bar(r.wHPBarOldHP, old);
        self.hp_bar(r.wHPBarMaxHP, max);
        let (sum, carry) = old.overflowing_add(dmg);
        self.w16(hp_at, sum);
        self.hp_bar(r.wHPBarNewHP, sum);
        if carry || sum > max {
            self.w16(hp_at, max);
            self.hp_bar(r.wHPBarNewHP, max);
        }
        self.hp_bar_type_for_user();
        self.note_hp(self.player_turn(), old);
        self.draw_player_hud();
        self.draw_enemy_hud();
        self.read_player_mon_cur_hp_and_status();
    }

    /// `OneHitKOEffect_`: hits (65535 damage) when the user is at least as fast as the target.
    pub(crate) fn one_hit_ko_effect(&mut self) {
        let r = &self.e.ram;
        self.w16(r.wDamage, 0);
        self.w(r.wCriticalHitOrOHKO, 0xff);
        let (mine, theirs) = if self.player_turn() {
            (self.r16(r.wBattleMonSpeed), self.r16(r.wEnemyMonSpeed))
        } else {
            (self.r16(r.wEnemyMonSpeed), self.r16(r.wBattleMonSpeed))
        };
        if mine < theirs {
            self.w(r.wMoveMissed, 1);
            return;
        }
        self.w16(r.wDamage, 0xffff);
        self.w(r.wCriticalHitOrOHKO, 2);
    }

    /// `MistEffect_`.
    pub(crate) fn mist_effect(&mut self) {
        let r = &self.e.ram;
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        if self.bit(s2, PROTECTED_BY_MIST) {
            return;
        }
        self.set(s2, PROTECTED_BY_MIST);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `FocusEnergyEffect_`.
    pub(crate) fn focus_energy_effect(&mut self) {
        let r = &self.e.ram;
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        if self.bit(s2, GETTING_PUMPED) {
            return;
        }
        self.set(s2, GETTING_PUMPED);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `RecoilEffect_`: a quarter of the damage dealt (Struggle: half), at least 1.
    pub(crate) fn recoil_effect(&mut self) {
        let r = &self.e.ram;
        let (mv, max_at, hp_at) = if self.player_turn() {
            (self.r(r.wPlayerMoveNum), r.wBattleMonMaxHP, r.wBattleMonHP)
        } else {
            (self.r(r.wEnemyMoveNum), r.wEnemyMonMaxHP, r.wEnemyMonHP)
        };
        let mut bc = self.r16(r.wDamage) >> 1;
        if mv != self.e.ids.STRUGGLE {
            bc >>= 1;
        }
        if bc == 0 {
            bc = 1;
        }
        let max = self.r16(max_at);
        self.hp_bar(r.wHPBarMaxHP, max);
        let old = self.r16(hp_at);
        self.hp_bar(r.wHPBarOldHP, old);
        let (new, borrow) = old.overflowing_sub(bc);
        self.w16(hp_at, new);
        self.hp_bar(r.wHPBarNewHP, new);
        if borrow {
            self.w16(hp_at, 0);
            self.w16(r.wHPBarNewHP, 0);
        }
        self.hp_bar_type_for_user();
        self.note_hp(self.player_turn(), old);
    }

    /// `ParalyzeEffect_` (Thunder Wave, Stun Spore, Glare).
    pub(crate) fn paralyze_effect(&mut self) {
        let r = &self.e.ram;
        let (hl, move_type) = if self.player_turn() { (r.wEnemyMonStatus, self.r(r.wPlayerMoveType)) } else { (r.wBattleMonStatus, self.r(r.wEnemyMoveType)) };
        if self.r(hl) != 0 {
            return; // .didntAffect
        }
        if move_type == ELECTRIC && (self.r(hl + 1) == GROUND || self.r(hl + 2) == GROUND) {
            return; // .doesntAffect
        }
        self.move_hit_test();
        if self.r(r.wMoveMissed) != 0 {
            return;
        }
        self.set(hl, PAR);
        self.quarter_speed_due_to_paralysis();
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `SubstituteEffect_`: a quarter of the max HP (its low byte, assuming max HP below 1024)
    /// goes into the substitute. A user left with exactly 0 HP still gets one.
    pub(crate) fn substitute_effect(&mut self) {
        let r = &self.e.ram;
        let (max_at, sub_hp, s2, hp_at) = if self.player_turn() {
            (r.wBattleMonMaxHP, r.wPlayerSubstituteHP, r.wPlayerBattleStatus2, r.wBattleMonHP)
        } else {
            (r.wEnemyMonMaxHP, r.wEnemySubstituteHP, r.wEnemyBattleStatus2, r.wEnemyMonHP)
        };
        if self.bit(s2, HAS_SUBSTITUTE_UP) {
            return; // HasSubstituteText
        }
        let b = (self.r16(max_at) >> 2) as u8;
        self.w(sub_hp, b);
        let old = self.r16(hp_at);
        let (lo, borrow) = (old as u8).overflowing_sub(b);
        let (hi, borrow2) = ((old >> 8) as u8).overflowing_sub(borrow as u8);
        if borrow2 {
            return; // TooWeakSubstituteText
        }
        self.w16(hp_at, (hi as u16) << 8 | lo as u16);
        self.set(s2, HAS_SUBSTITUTE_UP);
        // PlayCurrentMoveAnimation, or AnimationSubstitute with animations off.
        if self.r(r.wOptions) & (1 << BIT_BATTLE_ANIMATION) == 0 {
            self.play_current_move_animation();
        }
        self.note_hp(self.player_turn(), old);
        self.note_status_change();
        self.draw_huds();
    }

    /// `LeechSeedEffect_`.
    pub(crate) fn leech_seed_effect(&mut self) {
        let r = &self.e.ram;
        self.move_hit_test();
        if self.r(r.wMoveMissed) != 0 {
            return;
        }
        let (s2, types) = if self.player_turn() { (r.wEnemyBattleStatus2, r.wEnemyMonType) } else { (r.wPlayerBattleStatus2, r.wBattleMonType) };
        if self.r(types) == GRASS || self.r(types + 1) == GRASS || self.bit(s2, SEEDED) {
            return;
        }
        self.set(s2, SEEDED);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `PayDayEffect_`: twice the user's level, in BCD, onto `wTotalPayDayMoney`.
    pub(crate) fn pay_day_effect(&mut self) {
        let r = &self.e.ram;
        let pay = self.e.effects_syms.wPayDayMoney.addr;
        let level = self.r(self.user(r.wBattleMonLevel, r.wEnemyMonLevel));
        let a = level.wrapping_add(level);
        self.w(pay, 0);
        let (q1, r1) = (a / 100, a % 100);
        self.w(pay + 1, q1);
        let (q2, r2) = (r1 / 10, r1 % 10);
        self.w(pay + 2, (q2 << 4).wrapping_add(r2));
        self.set_product(q2 as u32);
        self.w(r.hRemainder, r2);
        // AddBCDPredef: wTotalPayDayMoney += wPayDayMoney (3 bytes, from the last).
        self.add_bcd(r.wTotalPayDayMoney + 2, pay + 2, 3);
    }

    /// `AddBCD`: the `c`-byte BCD number ending at `hl` onto the one ending at `de`; on overflow
    /// the result is 99..99.
    fn add_bcd(&mut self, de: u16, hl: u16, c: u16) {
        let mut carry = false;
        for i in 0..c {
            let (x, y) = (self.r(de - i), self.r(hl - i));
            let (v, c1) = x.overflowing_add(y);
            let (v, c2) = v.overflowing_add(carry as u8);
            let half = (x & 0xf) + (y & 0xf) + carry as u8 > 0xf;
            carry = c1 || c2;
            // daa after an addition.
            let mut a = v;
            if carry || v > 0x99 {
                a = a.wrapping_add(0x60);
                carry = true;
            }
            if half || v & 0xf > 9 {
                a = a.wrapping_add(6);
            }
            self.w(de - i, a);
        }
        if carry {
            for i in 0..c {
                self.w(de + 1 - c + i, 0x99);
            }
        }
    }

    /// `ConversionEffect_`: the user takes the target's types.
    pub(crate) fn conversion_effect(&mut self) {
        let r = &self.e.ram;
        let (from, to, invulnerable) = if self.player_turn() {
            (r.wEnemyMonType, r.wBattleMonType, self.bit(r.wEnemyBattleStatus1, INVULNERABLE))
        } else {
            (r.wBattleMonType, r.wEnemyMonType, self.bit(r.wPlayerBattleStatus1, INVULNERABLE))
        };
        if invulnerable {
            return;
        }
        self.copy(from, to, 2);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `HazeEffect_`: every stage back to normal and the stats to their unmodified values on both
    /// sides; the target's status is cured (a sleeping or frozen target loses its move this turn).
    pub(crate) fn haze_effect(&mut self) {
        let r = &self.e.ram;
        self.fill(r.wPlayerMonStatMods, 8, BASE_STAT_LEVEL);
        self.fill(r.wEnemyMonStatMods, 8, BASE_STAT_LEVEL);
        self.copy(r.wPlayerMonUnmodifiedAttack, r.wBattleMonAttack, 8);
        self.copy(r.wEnemyMonUnmodifiedAttack, r.wEnemyMonAttack, 8);
        let (hl, de) = if self.player_turn() { (r.wEnemyMonStatus, r.wEnemySelectedMove) } else { (r.wBattleMonStatus, r.wEnemySelectedMove - 1) };
        let st = self.r(hl);
        self.w(hl, 0);
        if st & (1 << FRZ | SLP_MASK) != 0 {
            self.w(de, 0xff);
        }
        self.w(r.wPlayerDisabledMove, 0);
        self.w(r.wEnemyDisabledMove, 0);
        self.w(r.wPlayerDisabledMoveNumber, 0);
        self.w(r.wPlayerDisabledMoveNumber + 1, 0);
        for s1 in [r.wPlayerBattleStatus1, r.wEnemyBattleStatus1] {
            // CureVolatileStatuses: battle status 1, 2 and 3 are consecutive.
            self.res(s1, CONFUSED);
            let s2 = self.r(s1 + 1) & !(1 << USING_X_ACCURACY | 1 << PROTECTED_BY_MIST | 1 << GETTING_PUMPED | 1 << SEEDED);
            self.w(s1 + 1, s2);
            let s3 = self.r(s1 + 2) & (0b1111_0000 | 1 << TRANSFORMED);
            self.w(s1 + 2, s3);
        }
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `HealEffect_` (Recover, Softboiled, Rest). The full-HP check compares the low bytes only
    /// (with the high bytes' borrow), so it fails when the HP is 255 or 511 below the maximum.
    pub(crate) fn heal_effect(&mut self) {
        let r = &self.e.ram;
        let (hp_at, max_at, mv) = if self.player_turn() {
            (r.wBattleMonHP, r.wBattleMonMaxHP, self.r(r.wPlayerMoveNum))
        } else {
            (r.wEnemyMonHP, r.wEnemyMonMaxHP, self.r(r.wEnemyMoveNum))
        };
        let (hp, max) = (self.r16(hp_at), self.r16(max_at));
        let borrow = ((hp >> 8) as u8) < ((max >> 8) as u8);
        if (hp as u8).wrapping_sub(max as u8).wrapping_sub(borrow as u8) == 0 {
            return; // .failed
        }
        let rest = mv == self.e.ids.REST;
        if rest {
            let st = self.user(r.wBattleMonStatus, r.wEnemyMonStatus);
            self.w(st, 2);
            self.note_status_change();
        }
        self.hp_bar(r.wHPBarMaxHP, max);
        let heal = if rest { max } else { max >> 1 };
        self.hp_bar(r.wHPBarOldHP, hp);
        let new = hp.wrapping_add(heal);
        self.w16(hp_at, new);
        self.hp_bar(r.wHPBarNewHP, new);
        if new >= max {
            self.w16(hp_at, max);
            self.hp_bar(r.wHPBarNewHP, max);
        }
        self.play_current_move_animation();
        self.hp_bar_type_for_user();
        self.note_hp(self.player_turn(), hp);
        self.draw_huds();
    }

    /// `TransformEffect_`. Its invulnerability check reads the wrong byte (the user's status on
    /// the player's turn, `hWhoseTurn` on the enemy's), and it sets `wPlayerMoveListIndex` to 0
    /// on the player's turn.
    pub(crate) fn transform_effect(&mut self) {
        let r = &self.e.ram;
        let player = self.player_turn();
        let (src, dst, s3) = if player {
            (r.wEnemyMonSpecies, r.wBattleMonSpecies, r.wPlayerBattleStatus3)
        } else {
            (r.wBattleMonSpecies, r.wEnemyMonSpecies, r.wEnemyBattleStatus3)
        };
        let a = if player {
            self.w(r.wPlayerMoveListIndex, 0);
            self.r(r.wPlayerBattleStatus1)
        } else {
            1
        };
        if a & (1 << INVULNERABLE) != 0 {
            return; // .failed
        }
        // The animation (with animations on or off) redraws the user as the target.
        self.animation_transform_mon();
        if self.halted() {
            return;
        }
        self.set(s3, TRANSFORMED);
        let species = self.r(src);
        self.w(dst, species);
        // Types, catch rate and moves.
        self.copy(src + 5, dst + 5, 7);
        if !player {
            let dvs = self.e.effects_syms.wTransformedEnemyMonOriginalDVs.addr;
            self.copy(dst + 12, dvs, 2);
        }
        // DVs, then (past the level and max HP) the four stats.
        self.copy(src + 12, dst + 12, 2);
        self.copy(src + 17, dst + 17, 8);
        // PP: 5 for each move.
        let yellow = self.e.variant.yellow;
        let mut blank = false;
        for i in 0..NUM_MOVES {
            let mv = self.r(src + 8 + i);
            if mv == 0 && !yellow {
                blank = true;
            }
            let pp = if blank || mv == 0 { 0 } else { 5 };
            self.w(dst + 25 + i, pp);
        }
        self.w(r.wNamedObjectIndex, species);
        let (stats_from, stats_to, mods_from, mods_to) = if player {
            (r.wEnemyMonUnmodifiedAttack, r.wPlayerMonUnmodifiedAttack, r.wEnemyMonStatMods, r.wPlayerMonStatMods)
        } else {
            (r.wPlayerMonUnmodifiedAttack, r.wEnemyMonUnmodifiedAttack, r.wPlayerMonStatMods, r.wEnemyMonStatMods)
        };
        self.copy(stats_from, stats_to, 8);
        self.copy(mods_from, mods_to, 8);
        self.note_status_change();
    }

    /// What `AnimationTransformMon` and `ChangeMonPic` leave in memory: the species they drew and
    /// that species' base data (`GetMonHeader`).
    fn animation_transform_mon(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.effects_syms;
        let (enemy_sp, player_sp) = (self.r(r.wEnemyMonSpecies), self.r(r.wBattleMonSpecies));
        self.w(f.wChangeMonPicPlayerTurnSpecies.addr, enemy_sp);
        self.w(f.wChangeMonPicEnemyTurnSpecies.addr, player_sp);
        let cur_party = self.e.faint_syms.wCurPartySpecies.addr;
        if self.player_turn() {
            self.w(r.wCurSpecies, enemy_sp);
            self.get_mon_header();
            // LoadMonBackPic, with wBattleMonSpecies2 set to the new species for the call.
            self.w(cur_party, enemy_sp);
        } else {
            self.w(cur_party, player_sp);
            self.w(r.wCurSpecies, player_sp);
            self.w(f.wSpriteFlipped.addr, 0);
            self.get_mon_header();
        }
    }

    /// `ReflectLightScreenEffect_`.
    pub(crate) fn reflect_light_screen_effect(&mut self) {
        let r = &self.e.ram;
        let s3 = self.user(r.wPlayerBattleStatus3, r.wEnemyBattleStatus3);
        let bit = if self.user_move_effect() == LIGHT_SCREEN_EFFECT { HAS_LIGHT_SCREEN_UP } else { HAS_REFLECT_UP };
        if self.bit(s3, bit) {
            return;
        }
        self.set(s3, bit);
        self.play_current_move_animation();
        self.note_status_change();
    }
}
