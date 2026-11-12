//! Damage, critical hits, accuracy and applying an attack (`core.asm`), and the helpers the move
//! effects share: Mirror Move, Metronome, Rage, the stat routines.

use crate::consts::*;
use crate::{Battle, Event};

/// The registers `GetDamageVarsFor*Attack` hands `CalculateDamage`: attack (`b`), defense (`c`),
/// power (`d`) and level (`e`).
#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct Regs {
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
}

impl Battle<'_> {
    // --- events ---------------------------------------------------------------------------------

    /// HP of one side changed from `old`: tell the controller, naming the attack the way the
    /// emulator's driver does (the move of the side whose turn it is, when `wDamage` is the HP
    /// lost).
    pub(crate) fn note_hp(&mut self, on_player: bool, old: u16) {
        let r = &self.e.ram;
        let now = self.r16(if on_player { r.wBattleMonHP } else { r.wEnemyMonHP });
        if now < old {
            let dmg = old - now;
            let by_me = self.player_turn();
            let wd = self.r16(r.wDamage);
            let is_attack = by_me != on_player && wd > 0 && dmg == wd.min(old);
            let mv = if by_me { self.r(r.wPlayerMoveNum) } else { self.r(r.wEnemyMoveNum) };
            let crit = self.r(r.wCriticalHitOrOHKO) == 1;
            self.emit(Event::Damage {
                on_player,
                amount: dmg,
                hp_after: now,
                by_move: if is_attack { mv as u16 } else { 0 },
                crit: is_attack && crit,
            });
        } else if now > old {
            self.emit(Event::Heal { on_player, hp_after: now });
        }
    }

    /// Status, stat stages or flags changed (what a `lose when` rule may look at).
    pub(crate) fn note_status_change(&mut self) {
        self.emit(Event::Changed);
    }

    // --- move data --------------------------------------------------------------------------------

    /// `GetCurrentMove`: the selected move's data into the move struct of the side whose turn it
    /// is.
    pub(crate) fn get_current_move(&mut self) {
        let r = &self.e.ram;
        let (to, sel) = if self.player_turn() { (r.wPlayerMoveNum, r.wPlayerSelectedMove) } else { (r.wEnemyMoveNum, r.wEnemySelectedMove) };
        let mv = self.r(sel);
        self.load_move(mv, to);
    }

    /// The `Moves` entry of `mv` into the move struct at `to` (`AddNTimes` + `FarCopyData`).
    pub(crate) fn load_move(&mut self, mv: u8, to: u16) {
        let off = (mv.wrapping_sub(1) as u16).wrapping_mul(MOVE_LENGTH);
        self.copy_from_rom(self.e.romsym.Moves, off, to, MOVE_LENGTH);
    }

    /// `SwapPlayerAndEnemyLevels`.
    pub(crate) fn swap_player_and_enemy_levels(&mut self) {
        let r = &self.e.ram;
        let (a, b) = (self.r(r.wBattleMonLevel), self.r(r.wEnemyMonLevel));
        self.w(r.wBattleMonLevel, b);
        self.w(r.wEnemyMonLevel, a);
    }

    // --- damage -----------------------------------------------------------------------------------

    /// `GetDamageVarsForPlayerAttack`.
    pub(crate) fn get_damage_vars_for_player_attack(&mut self) -> Regs {
        let r = &self.e.ram;
        self.w16(r.wDamage, 0);
        let d = self.r(r.wPlayerMovePower);
        if d == 0 {
            return Regs::default();
        }
        let crit = self.r(r.wCriticalHitOrOHKO) != 0;
        let n = self.r(r.wPlayerMonNumber) as u16;
        let (mut def, atk_at);
        if self.r(r.wPlayerMoveType) < SPECIAL {
            def = self.r16(r.wEnemyMonDefense);
            if self.bit(r.wEnemyBattleStatus3, HAS_REFLECT_UP) {
                def = def.wrapping_shl(1);
            }
            atk_at = r.wBattleMonAttack;
            if crit {
                def = self.get_enemy_mon_stat(3);
                let a = r.wPartyMon1Attack + n * PARTYMON_STRUCT_LENGTH;
                return self.scale_stats(self.r16(a), def, d, true);
            }
        } else {
            def = self.r16(r.wEnemyMonSpecial);
            if self.bit(r.wEnemyBattleStatus3, HAS_LIGHT_SCREEN_UP) {
                def = def.wrapping_shl(1);
            }
            atk_at = r.wBattleMonSpecial;
            if crit {
                def = self.get_enemy_mon_stat(5);
                let a = r.wPartyMon1Special + n * PARTYMON_STRUCT_LENGTH;
                return self.scale_stats(self.r16(a), def, d, true);
            }
        }
        let atk = self.r16(atk_at);
        self.scale_stats(atk, def, d, false)
    }

    /// `GetDamageVarsForEnemyAttack`.
    pub(crate) fn get_damage_vars_for_enemy_attack(&mut self) -> Regs {
        let r = &self.e.ram;
        self.w16(r.wDamage, 0);
        let d = self.r(r.wEnemyMovePower);
        if d == 0 {
            return Regs::default();
        }
        let crit = self.r(r.wCriticalHitOrOHKO) != 0;
        let n = self.r(r.wPlayerMonNumber) as u16;
        let mut def;
        if self.r(r.wEnemyMoveType) < SPECIAL {
            def = self.r16(r.wBattleMonDefense);
            if self.bit(r.wPlayerBattleStatus3, HAS_REFLECT_UP) {
                def = def.wrapping_shl(1);
            }
            if crit {
                let d_at = r.wPartyMon1Defense + n * PARTYMON_STRUCT_LENGTH;
                let def = self.r16(d_at);
                let atk = self.get_enemy_mon_stat(2);
                return self.scale_stats(atk, def, d, false).with_enemy_level(self, true);
            }
            let atk = self.r16(r.wEnemyMonAttack);
            self.scale_stats(atk, def, d, false).with_enemy_level(self, false)
        } else {
            def = self.r16(r.wBattleMonSpecial);
            if self.bit(r.wPlayerBattleStatus3, HAS_LIGHT_SCREEN_UP) {
                def = def.wrapping_shl(1);
            }
            if crit {
                let d_at = r.wPartyMon1Special + n * PARTYMON_STRUCT_LENGTH;
                let def = self.r16(d_at);
                let atk = self.get_enemy_mon_stat(5);
                return self.scale_stats(atk, def, d, false).with_enemy_level(self, true);
            }
            let atk = self.r16(r.wEnemyMonSpecial);
            self.scale_stats(atk, def, d, false).with_enemy_level(self, false)
        }
    }

    /// `.scaleStats` and `.next`: both stats over 255 are divided by 4 (an attack of 0 becomes
    /// 1), and the level (the player's; doubled on a critical hit).
    fn scale_stats(&self, atk: u16, def: u16, power: u8, crit: bool) -> Regs {
        let (mut a, mut c) = (atk, def);
        if (a >> 8) as u8 | (c >> 8) as u8 != 0 {
            c >>= 2;
            a >>= 2;
            if a == 0 {
                a = 1;
            }
        }
        let crit = crit || self.r(self.e.ram.wCriticalHitOrOHKO) != 0;
        let mut e = self.r(self.e.ram.wBattleMonLevel);
        if crit {
            e = e.wrapping_shl(1);
        }
        Regs { b: a as u8, c: c as u8, d: power, e }
    }

    /// `GetEnemyMonStat`: stat `c` (`STAT_*`) of the enemy mon as its level and DVs make it, with
    /// no stat experience (what critical hits use).
    fn get_enemy_mon_stat(&mut self, c: u8) -> u16 {
        let r = &self.e.ram;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("a link battle");
            return 1;
        }
        let lv = self.r(r.wEnemyMonLevel);
        self.w(r.wCurEnemyLevel, lv);
        let sp = self.r(r.wEnemyMonSpecies);
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        let dvs = [self.r(r.wEnemyMonDVs), self.r(r.wEnemyMonDVs + 1)];
        self.w(r.wLoadedMonSpeedExp, dvs[0]);
        self.w(r.wLoadedMonSpeedExp + 1, dvs[1]);
        let base = self.r(r.wMonHeader + c as u16) as u16;
        let iv = match c {
            2 => dvs[0] >> 4,
            3 => dvs[0] & 0xf,
            4 => dvs[1] >> 4,
            _ => dvs[1] & 0xf,
        } as u16;
        let v = (base + iv) * 2 * lv as u16 / 100 + 5;
        let v = v.min(MAX_STAT_VALUE);
        // The result is left in hMultiplicand + 1 and + 2 (= hProduct + 2 and + 3).
        let p = self.product() & 0xffff_0000 | v as u32;
        self.set_product(p);
        v
    }

    /// `CalculateDamage`: false (`z`) when the move does no damage this way.
    pub(crate) fn calculate_damage(&mut self, regs: Regs) -> bool {
        let r = &self.e.ram;
        let effect = if self.player_turn() { self.r(r.wPlayerMoveEffect) } else { self.r(r.wEnemyMoveEffect) };
        let Regs { b, mut c, d, e } = regs;
        if effect == EXPLODE_EFFECT {
            c >>= 1;
            if c == 0 {
                c = 1;
            }
        }
        if effect != TWO_TO_FIVE_ATTACKS_EFFECT && effect != EFFECT_1E {
            if effect == OHKO_EFFECT {
                self.jump_move_effect();
                return self.r(r.wMoveMissed).wrapping_sub(1) != 0;
            }
            if d == 0 {
                return false;
            }
        }
        if c == 0 {
            self.unsupported("a division by zero (the game hangs)");
            return false;
        }
        // ((2 * level / 5 + 2) * power * attack / defense) / 50, a byte-by-byte division chain.
        let lv2 = e as u32 * 2;
        let mut v = lv2 / 5 + 2;
        // `inc [hl]` twice on hQuotient + 3 only: the low byte wraps without a carry.
        v = (v - 2) & 0xffff_ff00 | ((v - 2) as u8).wrapping_add(2) as u32;
        v = (v & 0xff_ffff) * d as u32;
        v = (v & 0xff_ffff) * b as u32;
        v /= c as u32;
        v /= 50;
        self.set_product(v);
        // Add the damage already in wDamage, cap at 997, then add 2.
        let cap = (MAX_NEUTRAL_DAMAGE - MIN_NEUTRAL_DAMAGE) as u32;
        let q = v.to_be_bytes();
        let old = self.r16(r.wDamage) as u32;
        let (q3, carry) = q[3].overflowing_add(self.r(r.wDamage));
        let mut capped = false;
        let mut q2 = q[2];
        if carry {
            q2 = q2.wrapping_add(1);
            if q2 == 0 {
                capped = true;
            }
        }
        let mut dmg: u32 = 0;
        if !capped {
            if q[0] != 0 || q[1] != 0 {
                capped = true;
            } else {
                let qv = (q2 as u32) << 8 | q3 as u32;
                if qv > cap {
                    capped = true;
                } else {
                    // wDamage (as it is) + the quotient's low word.
                    let sum = (old & 0xff00 | self.r(r.wDamage + 1) as u32) + qv;
                    let _ = old;
                    if sum > 0xffff || sum > cap {
                        capped = true;
                    } else {
                        dmg = sum;
                    }
                }
            }
        }
        if capped {
            dmg = cap;
        }
        self.w16(r.wDamage, (dmg + MIN_NEUTRAL_DAMAGE as u32) as u16);
        true
    }

    /// `CriticalHitTest`.
    pub(crate) fn critical_hit_test(&mut self) {
        let r = &self.e.ram;
        self.w(r.wCriticalHitOrOHKO, 0);
        let sp = if self.player_turn() { self.r(r.wBattleMonSpecies) } else { self.r(r.wEnemyMonSpecies) };
        self.w(r.wCurSpecies, sp);
        self.get_mon_header();
        let mut b = self.r(r.wMonHBaseSpeed) >> 1;
        let (power_at, s2) = if self.player_turn() { (r.wPlayerMovePower, r.wPlayerBattleStatus2) } else { (r.wEnemyMovePower, r.wEnemyBattleStatus2) };
        if self.r(power_at) == 0 {
            return;
        }
        // The move id is two bytes before the power (num, effect, power).
        let mv = self.r(power_at - 2);
        if self.bit(s2, GETTING_PUMPED) {
            b >>= 1;
        } else {
            b = if b & 0x80 != 0 { 0xff } else { b << 1 };
        }
        let high = {
            let at = self.e.romsym.HighCriticalMoves;
            let mut i = 0u16;
            loop {
                let m = self.e.rom_at(at, i);
                if m == mv {
                    break true;
                }
                if m == 0xff {
                    break false;
                }
                i += 1;
            }
        };
        if high {
            b = if b & 0x80 != 0 { 0xff } else { b << 1 };
            b = if b & 0x80 != 0 { 0xff } else { b << 1 };
        } else {
            b >>= 1;
        }
        let a = self.battle_random("CriticalHitTest.SkipHighCritical").rotate_left(3);
        if a < b {
            self.w(r.wCriticalHitOrOHKO, 1);
        }
    }

    /// `HandleCounterMove`: true (`z`) when Counter was used and the normal damage calculation is
    /// skipped (it hit for twice the last damage, or missed).
    pub(crate) fn handle_counter_move(&mut self) -> bool {
        let r = &self.e.ram;
        let (other_sel, other_power, mine) = if self.player_turn() {
            (r.wEnemySelectedMove, r.wEnemyMovePower, self.r(r.wPlayerSelectedMove))
        } else {
            (r.wPlayerSelectedMove, r.wPlayerMovePower, self.r(r.wEnemySelectedMove))
        };
        let counter = self.e.ids.COUNTER;
        if mine != counter {
            return false;
        }
        self.w(r.wMoveMissed, 1);
        if self.r(other_sel) == counter {
            return true;
        }
        if self.r(other_power) == 0 {
            return true;
        }
        let t = self.r(other_power + 1);
        if t != NORMAL && t != FIGHTING {
            return true;
        }
        let dmg = self.r16(r.wDamage);
        if dmg == 0 {
            return true;
        }
        let d = (dmg as u32 * 2).min(0xffff) as u16;
        self.w16(r.wDamage, d);
        self.w(r.wMoveMissed, 0);
        self.move_hit_test();
        true
    }

    /// `AdjustDamageForMoveType`: STAB, then every matching row of the type chart in order.
    pub(crate) fn adjust_damage_for_move_type(&mut self) {
        let r = &self.e.ram;
        let (atk_t, def_t, mt) = if self.player_turn() {
            (r.wBattleMonType, r.wEnemyMonType, self.r(r.wPlayerMoveType))
        } else {
            (r.wEnemyMonType, r.wBattleMonType, self.r(r.wEnemyMoveType))
        };
        let (b, c) = (self.r(atk_t), self.r(atk_t + 1));
        let (d, e) = (self.r(def_t), self.r(def_t + 1));
        self.w(r.wMoveType, mt);
        if mt == b || mt == c {
            let dmg = self.r16(r.wDamage);
            self.w16(r.wDamage, dmg.wrapping_add(dmg >> 1));
            self.set(r.wDamageMultipliers, BIT_STAB_DAMAGE);
        }
        let te = self.e.romsym.TypeEffects;
        let mut i = 0u16;
        loop {
            let at = self.e.rom_at(te, i);
            if at == 0xff {
                break;
            }
            let df = self.e.rom_at(te, i + 1);
            if at == mt && (df == d || df == e) {
                let mult = self.e.rom_at(te, i + 2);
                let stab = self.r(r.wDamageMultipliers) & (1 << BIT_STAB_DAMAGE);
                self.w(r.wDamageMultipliers, mult.wrapping_add(stab));
                let dmg = self.r16(r.wDamage) as u32;
                let v = dmg * mult as u32 / 10;
                self.set_product(v);
                let lo = v as u16;
                self.w16(r.wDamage, lo);
                if lo == 0 {
                    self.w(r.wMoveMissed, 1);
                }
            }
            i += 3;
        }
    }

    /// `AIGetTypeEffectiveness`: the matchup of the enemy's move against the player's first
    /// matching type, into `wTypeEffectiveness` (Yellow: when there is one, Lorelei's Dewgong
    /// ignores it 40% of the time).
    pub(crate) fn ai_get_type_effectiveness(&mut self) {
        let r = &self.e.ram;
        let d = self.r(r.wEnemyMoveType);
        let (b, c) = (self.r(r.wBattleMonType), self.r(r.wBattleMonType + 1));
        self.w(r.wTypeEffectiveness, 0x10);
        let te = self.e.romsym.TypeEffects;
        let mut i = 0u16;
        loop {
            let at = self.e.rom_at(te, i);
            if at == 0xff {
                return;
            }
            let df = self.e.rom_at(te, i + 1);
            if at == d && (df == b || df == c) {
                // .done: Yellow's Lorelei's Dewgong ignores the matchup 40% of the time.
                if self.e.variant.dewgong_roll
                    && self.r(r.wTrainerClass) == self.e.ids.LORELEI
                    && self.r(r.wEnemyMonSpecies) == self.e.ids.DEWGONG
                    && self.battle_random("AIGetTypeEffectiveness.done") < 0x66
                {
                    return;
                }
                let v = self.e.rom_at(te, i + 2);
                self.w(r.wTypeEffectiveness, v);
                return;
            }
            i += 3;
        }
    }

    /// `MoveHitTest`.
    pub(crate) fn move_hit_test(&mut self) {
        let r = &self.e.ram;
        let player = self.player_turn();
        let (s1, effect, status) = if player {
            (r.wEnemyBattleStatus1, self.r(r.wPlayerMoveEffect), r.wEnemyMonStatus)
        } else {
            (r.wPlayerBattleStatus1, self.r(r.wEnemyMoveEffect), r.wBattleMonStatus)
        };
        if effect == DREAM_EATER_EFFECT && self.r(status) & SLP_MASK == 0 {
            return self.move_missed();
        }
        if effect == SWIFT_EFFECT {
            return;
        }
        // CheckTargetSubstitute leaves a = 0 or 1, so the drain checks after it never match.
        if self.bit(s1, INVULNERABLE) {
            return self.move_missed();
        }
        let mist_side = if player { r.wEnemyBattleStatus2 } else { r.wPlayerBattleStatus2 };
        let in_mist_range = (ATTACK_DOWN1_EFFECT..=HAZE_EFFECT).contains(&effect) || (ATTACK_DOWN2_EFFECT..=REFLECT_EFFECT).contains(&effect);
        if in_mist_range && self.bit(mist_side, PROTECTED_BY_MIST) {
            return self.move_missed();
        }
        let xacc = if player { r.wPlayerBattleStatus2 } else { r.wEnemyBattleStatus2 };
        if self.bit(xacc, USING_X_ACCURACY) {
            return;
        }
        self.calc_hit_chance();
        let b = if player { self.r(r.wPlayerMoveAccuracy) } else { self.r(r.wEnemyMoveAccuracy) };
        let a = self.battle_random("MoveHitTest.doAccuracyCheck");
        if a >= b {
            self.move_missed();
        }
    }

    /// `MoveHitTest.moveMissed`.
    pub(crate) fn move_missed(&mut self) {
        let r = &self.e.ram;
        self.w16(r.wDamage, 0);
        self.w(r.wMoveMissed, 1);
        let s1 = if self.player_turn() { r.wPlayerBattleStatus1 } else { r.wEnemyBattleStatus1 };
        self.res(s1, USING_TRAPPING_MOVE);
    }

    /// `CalcHitChance`: the move's accuracy scaled by the user's accuracy and the target's
    /// evasion stages.
    fn calc_hit_chance(&mut self) {
        let r = &self.e.ram;
        let (acc_at, b, c) = if self.player_turn() {
            (r.wPlayerMoveAccuracy, self.r(r.wPlayerMonAccuracyMod), self.r(r.wEnemyMonEvasionMod))
        } else {
            (r.wEnemyMoveAccuracy, self.r(r.wEnemyMonAccuracyMod), self.r(r.wPlayerMonEvasionMod))
        };
        let c = 0x0eu8.wrapping_sub(c);
        let mut v = self.r(acc_at) as u32;
        let ratios = self.e.romsym.StatModifierRatios;
        for stage in [b, c] {
            let i = (stage.wrapping_sub(1) as u16).wrapping_mul(2) & 0xff;
            let (num, den) = (self.e.rom_at(ratios, i), self.e.rom_at(ratios, i + 1));
            v = (v & 0xff_ffff) * num as u32;
            if den == 0 {
                self.unsupported("a division by zero (the game hangs)");
                return;
            }
            v /= den as u32;
            if v & 0xffff == 0 {
                v = v & 0xffff_0000 | 1;
            }
        }
        self.set_product(v);
        let q = v.to_be_bytes();
        let acc = if q[2] != 0 { 0xff } else { q[3] };
        self.w(acc_at, acc);
    }

    /// `RandomizeDamage`: damage of 2 or more times a roll of 217-255, over 255.
    pub(crate) fn randomize_damage(&mut self) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wDamage);
        if dmg < 2 {
            return;
        }
        let roll = loop {
            let a = self.battle_random("RandomizeDamage.loop").rotate_right(1);
            if a >= percent(85) + 1 {
                break a;
            }
        };
        let v = dmg as u32 * roll as u32 / 255;
        self.set_product(v);
        self.w16(r.wDamage, v as u16);
    }

    // --- applying an attack ---------------------------------------------------------------------

    /// `ApplyAttackToEnemyPokemon`.
    pub(crate) fn apply_attack_to_enemy_pokemon(&mut self) {
        let r = &self.e.ram;
        let effect = self.r(r.wPlayerMoveEffect);
        if effect == OHKO_EFFECT {
            return self.apply_damage_to_enemy_pokemon();
        }
        if effect == SUPER_FANG_EFFECT {
            let half = (self.r16(r.wEnemyMonHP) >> 1).max(1);
            // The high byte is halved first; the low byte takes its carry.
            self.w16(r.wDamage, half);
            return self.apply_damage_to_enemy_pokemon();
        }
        if effect == SPECIAL_DAMAGE_EFFECT {
            let level = self.r(r.wBattleMonLevel);
            let b = self.special_damage(self.r(r.wPlayerMoveNum), level, true);
            if self.halted() {
                return;
            }
            self.w16(r.wDamage, b as u16);
            return self.apply_damage_to_enemy_pokemon();
        }
        if self.r(r.wPlayerMovePower) == 0 {
            return self.draw_huds();
        }
        self.apply_damage_to_enemy_pokemon()
    }

    /// `ApplyAttackToPlayerPokemon`.
    pub(crate) fn apply_attack_to_player_pokemon(&mut self) {
        let r = &self.e.ram;
        let effect = self.r(r.wEnemyMoveEffect);
        if effect == OHKO_EFFECT {
            return self.apply_damage_to_player_pokemon();
        }
        if effect == SUPER_FANG_EFFECT {
            let half = (self.r16(r.wBattleMonHP) >> 1).max(1);
            self.w16(r.wDamage, half);
            return self.apply_damage_to_player_pokemon();
        }
        if effect == SPECIAL_DAMAGE_EFFECT {
            let level = self.r(r.wEnemyMonLevel);
            let b = self.special_damage(self.r(r.wEnemyMoveNum), level, false);
            if self.halted() {
                return;
            }
            self.w16(r.wDamage, b as u16);
            return self.apply_damage_to_player_pokemon();
        }
        if self.r(r.wEnemyMovePower) == 0 {
            return self.draw_huds();
        }
        self.apply_damage_to_player_pokemon()
    }

    /// Seismic Toss, Night Shade, Sonic Boom, Dragon Rage and Psywave (the player's Psywave
    /// rolls 1 to 1.5 × level - 1, the enemy's 0 to that).
    fn special_damage(&mut self, mv: u8, level: u8, player: bool) -> u8 {
        let ids = &self.e.ids;
        if mv == ids.SEISMIC_TOSS || mv == ids.NIGHT_SHADE {
            return level;
        }
        if mv == ids.SONICBOOM {
            return SONICBOOM_DAMAGE;
        }
        if mv == ids.DRAGON_RAGE {
            return DRAGON_RAGE_DAMAGE;
        }
        let b = level.wrapping_add(level >> 1);
        if b == 0 || (player && b == 1) {
            // The game loops forever.
            self.unsupported("Psywave with no possible damage (the game hangs)");
            return 0;
        }
        loop {
            if player {
                let a = self.battle_random("ApplyAttackToEnemyPokemon.loop");
                if a != 0 && a < b {
                    return a;
                }
            } else {
                let a = self.battle_random("ApplyAttackToPlayerPokemon.loop");
                if a < b {
                    return a;
                }
            }
        }
    }

    /// `ApplyDamageToEnemyPokemon`.
    pub(crate) fn apply_damage_to_enemy_pokemon(&mut self) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wDamage);
        if dmg == 0 {
            return self.draw_huds();
        }
        if self.bit(r.wEnemyBattleStatus2, HAS_SUBSTITUTE_UP) {
            return self.attack_substitute();
        }
        let old = self.r16(r.wEnemyMonHP);
        self.w16(r.wHPBarOldHP, old.swap_bytes());
        if dmg > old {
            self.w16(r.wDamage, old);
            self.w16(r.wEnemyMonHP, 0);
        } else {
            self.w16(r.wEnemyMonHP, old - dmg);
        }
        let max = self.r16(r.wEnemyMonMaxHP);
        self.w16(r.wHPBarMaxHP, max.swap_bytes());
        let new = self.r16(r.wEnemyMonHP);
        self.w16(r.wHPBarNewHP, new.swap_bytes());
        self.w(r.wHPBarType, 0);
        self.note_hp(false, old);
        self.draw_huds();
    }

    /// `ApplyDamageToPlayerPokemon`.
    pub(crate) fn apply_damage_to_player_pokemon(&mut self) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wDamage);
        if dmg == 0 {
            return self.draw_huds();
        }
        if self.bit(r.wPlayerBattleStatus2, HAS_SUBSTITUTE_UP) {
            return self.attack_substitute();
        }
        let old = self.r16(r.wBattleMonHP);
        self.w16(r.wHPBarOldHP, old.swap_bytes());
        if dmg > old {
            self.w16(r.wDamage, old);
            self.w16(r.wBattleMonHP, 0);
            self.w16(r.wHPBarNewHP, 0);
        } else {
            self.w16(r.wBattleMonHP, old - dmg);
            self.w16(r.wHPBarNewHP, (old - dmg).swap_bytes());
        }
        let max = self.r16(r.wBattleMonMaxHP);
        self.w16(r.wHPBarMaxHP, max.swap_bytes());
        self.w(r.wHPBarType, 1);
        self.note_hp(true, old);
        self.draw_huds();
    }

    /// `AttackSubstitute`: the damage goes to the substitute of the side whose turn it is not.
    pub(crate) fn attack_substitute(&mut self) {
        let r = &self.e.ram;
        let (sub_hp, s2) = if self.player_turn() { (r.wEnemySubstituteHP, r.wEnemyBattleStatus2) } else { (r.wPlayerSubstituteHP, r.wPlayerBattleStatus2) };
        let dmg = self.r16(r.wDamage);
        if dmg >> 8 == 0 {
            let hp = self.r(sub_hp);
            let (left, borrow) = hp.overflowing_sub(dmg as u8);
            self.w(sub_hp, left);
            if !borrow {
                return;
            }
        }
        self.res(s2, HAS_SUBSTITUTE_UP);
        self.note_status_change();
        // HideSubstituteShowMonAnim with the turn flipped (the target's picture).
        self.flip_turn();
        self.hide_substitute_show_mon_anim();
        self.flip_turn();
        let effect_at = if self.player_turn() { r.wPlayerMoveEffect } else { r.wEnemyMoveEffect };
        self.w(effect_at, 0);
        self.draw_huds();
    }

    /// What `HideSubstituteShowMonAnim` leaves outside the screen: unless the mon is minimized,
    /// `AnimationFlashMonPic` redraws it through `ChangeMonPic`, which loads its base data
    /// (`GetMonHeader`) and, for the player, `LoadMonBackPic` sets `wCurPartySpecies`.
    pub(crate) fn hide_substitute_show_mon_anim(&mut self) {
        let r = &self.e.ram;
        let f = &self.e.effects_syms;
        let minimized = if self.player_turn() { f.wPlayerMonMinimized.addr } else { f.wEnemyMonMinimized.addr };
        if self.r(minimized) != 0 {
            return;
        }
        let (player_sp, enemy_sp) = (self.r(r.wBattleMonSpecies), self.r(r.wEnemyMonSpecies));
        self.w(f.wChangeMonPicPlayerTurnSpecies.addr, player_sp);
        self.w(f.wChangeMonPicEnemyTurnSpecies.addr, enemy_sp);
        let cur_party = self.e.faint_syms.wCurPartySpecies.addr;
        if self.player_turn() {
            self.w(r.wCurSpecies, player_sp);
            self.get_mon_header();
            // LoadMonBackPic, with wBattleMonSpecies2 set to the drawn species for the call.
            self.w(cur_party, player_sp);
        } else {
            self.w(cur_party, enemy_sp);
            self.w(r.wCurSpecies, enemy_sp);
            self.w(f.wSpriteFlipped.addr, 0);
            self.get_mon_header();
        }
    }

    /// `PrintMoveFailureText`: a missed Jump Kick or Hi Jump Kick crashes for 1 HP (wDamage is
    /// 0 by then, so damage / 8 rounds up to 1).
    pub(crate) fn print_move_failure_text(&mut self) {
        let r = &self.e.ram;
        let effect = if self.player_turn() { self.r(r.wPlayerMoveEffect) } else { self.r(r.wEnemyMoveEffect) };
        self.w(r.wCriticalHitOrOHKO, 0);
        if effect != JUMP_KICK_EFFECT {
            return;
        }
        let d = self.r16(r.wDamage) >> 3;
        self.w16(r.wDamage, if d == 0 { 1 } else { d });
        if self.player_turn() { self.apply_damage_to_player_pokemon() } else { self.apply_damage_to_enemy_pokemon() }
    }

    /// `PrintCriticalOHKOText`: the flag is cleared once its text is shown.
    pub(crate) fn print_critical_ohko_text(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wCriticalHitOrOHKO) != 0 {
            self.w(r.wCriticalHitOrOHKO, 0);
        }
    }

    /// `HandleBuildingRage`: the target, if raging, raises its Attack (its move is set to 0 and
    /// its effect to ATTACK_UP1 for the call, then to Rage with no effect).
    pub(crate) fn handle_building_rage(&mut self) {
        let r = &self.e.ram;
        let (s2, mods, num) = if self.player_turn() {
            (r.wEnemyBattleStatus2, r.wEnemyMonStatMods, r.wEnemyMoveNum)
        } else {
            (r.wPlayerBattleStatus2, r.wPlayerMonStatMods, r.wPlayerMoveNum)
        };
        if !self.bit(s2, USING_RAGE) {
            return;
        }
        if self.r(mods) == MAX_STAT_LEVEL {
            return;
        }
        self.flip_turn();
        self.w(num, 0);
        self.w(num + 1, ATTACK_UP1_EFFECT);
        self.stat_modifier_up_effect();
        self.w(num + 1, 0);
        self.w(num, self.e.ids.RAGE);
        self.flip_turn();
    }

    /// `MirrorMoveCopyMove`: false (`z`) when it fails.
    pub(crate) fn mirror_move_copy_move(&mut self) -> bool {
        let r = &self.e.ram;
        let (a, sel, to) = if self.player_turn() {
            (self.r(r.wEnemyUsedMove), r.wPlayerSelectedMove, r.wPlayerMoveNum)
        } else {
            (self.r(r.wPlayerUsedMove), r.wEnemySelectedMove, r.wEnemyMoveNum)
        };
        self.w(sel, a);
        if a == self.e.ids.MIRROR_MOVE || a == 0 {
            return false;
        }
        self.reload_move_data(a, to);
        true
    }

    /// `ReloadMoveData`.
    fn reload_move_data(&mut self, mv: u8, to: u16) {
        let r = &self.e.ram;
        self.w(r.wNamedObjectIndex, mv);
        self.load_move(mv, to);
        self.increment_move_pp();
    }

    /// `MetronomePickMove`: any move but 0, Metronome, Struggle and beyond.
    pub(crate) fn metronome_pick_move(&mut self) {
        let r = &self.e.ram;
        let (to, sel) = if self.player_turn() { (r.wPlayerMoveNum, r.wPlayerSelectedMove) } else { (r.wEnemyMoveNum, r.wEnemySelectedMove) };
        let (struggle, metronome) = (self.e.ids.STRUGGLE, self.e.ids.METRONOME);
        let mv = loop {
            let a = self.battle_random("MetronomePickMove.pickMoveLoop");
            if a != 0 && a < struggle && a != metronome {
                break a;
            }
        };
        self.w(sel, mv);
        self.reload_move_data(mv, to);
    }

    /// `IncrementMovePP`: Mirror Move and Metronome give back the PP of the move that called
    /// them.
    fn increment_move_pp(&mut self) {
        let r = &self.e.ram;
        let (pp, party_pp, idx, pos) = if self.player_turn() {
            (r.wBattleMonPP, r.wPartyMon1PP, self.r(r.wPlayerMoveListIndex), self.r(r.wPlayerMonNumber))
        } else {
            (r.wEnemyMonPP, r.wEnemyMon1PP, self.r(r.wEnemyMoveListIndex), self.r(r.wEnemyMonPartyPos))
        };
        let a = pp + idx as u16;
        let v = self.r(a).wrapping_add(1);
        self.w(a, v);
        let a = party_pp + idx as u16 + pos as u16 * PARTYMON_STRUCT_LENGTH;
        let v = self.r(a).wrapping_add(1);
        self.w(a, v);
    }
}

/// Fix the level in `e` for the enemy's attack: `GetDamageVarsForEnemyAttack` reads
/// `wEnemyMonLevel` (the caller swaps the levels around it).
trait EnemyLevel {
    fn with_enemy_level(self, b: &Battle, crit: bool) -> Regs;
}

impl EnemyLevel for Regs {
    fn with_enemy_level(mut self, b: &Battle, crit: bool) -> Regs {
        let lv = b.r(b.e.ram.wEnemyMonLevel);
        let crit = crit || b.r(b.e.ram.wCriticalHitOrOHKO) != 0;
        self.e = if crit { lv.wrapping_shl(1) } else { lv };
        self
    }
}
