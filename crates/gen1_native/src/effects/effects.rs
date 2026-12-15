//! `engine/battle/effects.asm`: the effect routines in the battle bank, and the small helpers they
//! share (`CheckTargetSubstitute`, `ClearHyperBeam`, the animation calls).
//!
//! Text, sound, delays and the animations do nothing here (as in the core, the animation id and
//! type are not kept); what the battle reads later is (`wChargeMoveNum`, the "minimized" flag).

use crate::Battle;
use crate::consts::*;

// Type ids (`constants/type_constants.asm`; the stp builds add types without renumbering these).
pub(crate) const POISON: u8 = 0x03;
pub(crate) const GROUND: u8 = 0x04;
pub(crate) const FIRE: u8 = 0x14;
pub(crate) const GRASS: u8 = 0x16;
pub(crate) const ELECTRIC: u8 = 0x17;

impl Battle<'_> {
    // --- helpers ------------------------------------------------------------------------------

    /// `CheckTargetSubstitute`: true when the target (the side whose turn it is not) has a
    /// substitute up (the game's `nz`).
    pub(crate) fn check_target_substitute(&self) -> bool {
        let r = &self.e.ram;
        self.bit(self.opp(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2), HAS_SUBSTITUTE_UP)
    }

    /// `ClearHyperBeam`: the target no longer needs to recharge.
    pub(crate) fn clear_hyper_beam(&mut self) {
        let r = &self.e.ram;
        let s2 = self.opp(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        self.res(s2, NEEDS_TO_RECHARGE);
    }

    /// The move number of the side whose turn it is.
    fn user_move_num(&self) -> u8 {
        let r = &self.e.ram;
        self.r(self.user(r.wPlayerMoveNum, r.wEnemyMoveNum))
    }

    /// The move effect of the side whose turn it is.
    pub(crate) fn user_move_effect(&self) -> u8 {
        let r = &self.e.ram;
        self.r(self.user(r.wPlayerMoveEffect, r.wEnemyMoveEffect))
    }

    /// `PlayCurrentMoveAnimation`, `PlayCurrentMoveAnimation2`, `PlayBattleAnimation(2)`: they
    /// only set the animation id and type (`wAnimationID`, `wAnimationType`, display bytes the
    /// core does not keep either) and draw.
    pub(crate) fn play_current_move_animation(&mut self) {}

    pub(crate) fn play_current_move_animation2(&mut self) {}

    fn play_battle_animation2(&mut self, _id: u8) {}

    fn play_battle_animation(&mut self, _id: u8) {}

    /// Yellow's `wUnknownSerialFlag_d499`, read where the game reads it (0 when the build has no
    /// such byte; only the Yellow engine reads it).
    fn stadium_flag(&mut self) -> u8 {
        match self.e.variant.stadium_flag {
            Some(a) => self.r(a),
            None => {
                self.unsupported("a Yellow build without wUnknownSerialFlag_d499");
                0
            }
        }
    }

    // --- the effects --------------------------------------------------------------------------

    /// `SleepEffect`.
    pub(crate) fn sleep_effect(&mut self) {
        let r = &self.e.ram;
        let de = self.opp(r.wBattleMonStatus, r.wEnemyMonStatus);
        let bc = self.opp(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        let recharging = self.bit(bc, NEEDS_TO_RECHARGE);
        self.res(bc, NEEDS_TO_RECHARGE);
        if !recharging {
            let st = self.r(de);
            if st & SLP_MASK != 0 {
                return; // AlreadyAsleepText
            }
            if st != 0 {
                return; // PrintDidntAffectText
            }
            self.move_hit_test();
            if self.r(r.wMoveMissed) != 0 {
                return;
            }
        }
        // .setSleepCounter
        let b = loop {
            let a = self.battle_random("SleepEffect.setSleepCounter") & SLP_MASK;
            if self.halted() {
                return;
            }
            if a == 0 {
                continue;
            }
            if self.e.variant.yellow && self.stadium_flag() != 0 {
                // Stadium: 1-3 turns.
                if a & 3 == 0 {
                    continue;
                }
                break a & 3;
            }
            break a;
        };
        self.w(de, b);
        self.play_current_move_animation2();
        self.note_status_change();
    }

    /// `PoisonEffect` (Poison Gas, Poison Powder, Toxic, and the poison side effects).
    pub(crate) fn poison_effect(&mut self) {
        let r = &self.e.ram;
        let hl = self.opp(r.wBattleMonStatus, r.wEnemyMonStatus);
        let effect = self.user_move_effect();
        if self.check_target_substitute() {
            return; // .noEffect
        }
        if self.r(hl) != 0 || self.r(hl + 1) == POISON || self.r(hl + 2) == POISON {
            return; // .noEffect
        }
        let chance = match effect {
            POISON_SIDE_EFFECT1 => Some(percent(20) + 1),
            POISON_SIDE_EFFECT2 => Some(percent(40) + 1),
            _ => None,
        };
        match chance {
            Some(b) => {
                if self.battle_random("PoisonEffect.sideEffectTest") >= b {
                    return;
                }
            }
            None => {
                self.move_hit_test();
                if self.r(r.wMoveMissed) != 0 {
                    return; // .didntAffect
                }
            }
        }
        // .inflictPoison
        self.set(hl, PSN);
        let (s3, toxic) = self.opp_pair(r.wPlayerBattleStatus3, r.wPlayerToxicCounter, r.wEnemyBattleStatus3, r.wEnemyToxicCounter);
        if self.user_move_num() == self.e.ids.TOXIC {
            self.set(s3, BADLY_POISONED);
            self.w(toxic, 0);
        }
        if effect == POISON_EFFECT {
            self.play_current_move_animation2();
        } else {
            // ENEMY_HUD_SHAKE_ANIM or SHAKE_SCREEN_ANIM (the id is only drawn).
            self.play_battle_animation2(0);
        }
        self.note_status_change();
    }

    /// The two addresses of the target's side (the player's pair on the enemy's turn).
    fn opp_pair(&self, p1: u16, p2: u16, e1: u16, e2: u16) -> (u16, u16) {
        if self.player_turn() { (e1, e2) } else { (p1, p2) }
    }

    /// `ExplodeEffect`: the user faints (HP and status 0, no longer seeded).
    pub(crate) fn explode_effect(&mut self) {
        let r = &self.e.ram;
        let hp = self.user(r.wBattleMonHP, r.wEnemyMonHP);
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        let old = self.r16(hp);
        self.w16(hp, 0);
        self.w(hp + 3, 0);
        self.res(s2, SEEDED);
        self.note_hp(self.player_turn(), old);
        self.note_status_change();
    }

    /// `FreezeBurnParalyzeEffect`: the 10% and 30% burn, freeze and paralysis side effects.
    pub(crate) fn freeze_burn_paralyze_effect(&mut self) {
        let r = &self.e.ram;
        if self.check_target_substitute() {
            return;
        }
        let player = self.player_turn();
        let (status_at, types_at, move_type, effect) = if player {
            (r.wEnemyMonStatus, r.wEnemyMonType, self.r(r.wPlayerMoveType), self.r(r.wPlayerMoveEffect))
        } else {
            (r.wBattleMonStatus, r.wBattleMonType, self.r(r.wEnemyMoveType), self.r(r.wEnemyMoveEffect))
        };
        let status = self.r(status_at);
        if status != 0 {
            return self.check_defrost(status);
        }
        if self.r(types_at) == move_type || self.r(types_at + 1) == move_type {
            return;
        }
        let (kind, b) = if self.e.variant.yellow && effect == FREEZE_SIDE_EFFECT2 {
            // Yellow: Stadium's 10% freeze, else 30%.
            let flag = self.stadium_flag();
            (FREEZE_SIDE_EFFECT1, if flag == 0 { percent(30) + 1 } else { percent(10) + 1 })
        } else if effect < PARALYZE_SIDE_EFFECT1 + 1 {
            (effect, percent(10) + 1)
        } else {
            (effect.wrapping_sub(PARALYZE_SIDE_EFFECT2 - PARALYZE_SIDE_EFFECT1), percent(30) + 1)
        };
        let from = if player { "FreezeBurnParalyzeEffect.regular_effectiveness" } else { "FreezeBurnParalyzeEffect.regular_effectiveness2" };
        if self.battle_random(from) >= b {
            return;
        }
        if kind == BURN_SIDE_EFFECT1 {
            self.w(status_at, 1 << BRN);
            self.halve_attack_due_to_burn();
        } else if kind == FREEZE_SIDE_EFFECT1 {
            // Only the player's freeze clears the target's recharge.
            if player {
                self.clear_hyper_beam();
            }
            self.w(status_at, 1 << FRZ);
        } else {
            self.w(status_at, 1 << PAR);
            self.quarter_speed_due_to_paralysis();
        }
        self.note_status_change();
    }

    /// `CheckDefrost`: a Fire move thaws a frozen target (the party copy too).
    fn check_defrost(&mut self, status: u8) {
        if status & (1 << FRZ) == 0 {
            return;
        }
        let r = &self.e.ram;
        let f = &self.e.effects_syms;
        if self.player_turn() {
            if self.r(r.wPlayerMoveType) != FIRE {
                return;
            }
            self.w(r.wEnemyMonStatus, 0);
            let pos = self.r(r.wEnemyMonPartyPos) as u16;
            self.w(f.wEnemyMon1Status.addr + pos * PARTYMON_STRUCT_LENGTH, 0);
        } else {
            if self.r(r.wEnemyMoveType) != FIRE {
                return;
            }
            self.w(r.wBattleMonStatus, 0);
            let pos = self.r(r.wPlayerMonNumber) as u16;
            self.w(f.wPartyMon1Status.addr + pos * PARTYMON_STRUCT_LENGTH, 0);
        }
        self.note_status_change();
    }

    /// `StatModifierUpEffect` (Rage calls it from the core).
    pub(crate) fn stat_modifier_up_effect(&mut self) {
        let r = &self.e.ram;
        let mods = self.user(r.wPlayerMonStatMods, r.wEnemyMonStatMods);
        let effect = self.user_move_effect();
        let mut c = effect.wrapping_sub(ATTACK_UP1_EFFECT);
        if c >= EVASION_UP1_EFFECT + 3 - ATTACK_UP1_EFFECT {
            c = c.wrapping_sub(ATTACK_UP2_EFFECT - ATTACK_UP1_EFFECT);
        }
        let at = mods.wrapping_add(c as u16);
        let mut b = self.r(at).wrapping_add(1);
        if b > MAX_STAT_LEVEL {
            return; // PrintNothingHappenedText
        }
        if effect >= ATTACK_UP1_EFFECT + 8 {
            b = b.wrapping_add(1);
            if b > MAX_STAT_LEVEL {
                b = MAX_STAT_LEVEL;
            }
        }
        self.w(at, b);
        if c < 4 {
            let (stat, unmod) = if self.player_turn() {
                (r.wBattleMonAttack, r.wPlayerMonUnmodifiedAttack)
            } else {
                (r.wEnemyMonAttack, r.wEnemyMonUnmodifiedAttack)
            };
            let stat = stat + 2 * c as u16;
            let unmod = unmod + 2 * c as u16;
            if self.r16(stat) == MAX_STAT_VALUE {
                // RestoreOriginalStatModifier
                let v = self.r(at).wrapping_sub(1);
                self.w(at, v);
                return;
            }
            let mut v = self.scale_by_stage(unmod, b);
            if self.halted() {
                return;
            }
            if v >= MAX_STAT_VALUE as u32 {
                v = MAX_STAT_VALUE as u32;
                let p = self.product() & 0xffff_0000 | v;
                self.set_product(p);
            }
            self.w16(stat, v as u16);
        }
        // UpdateStatDone
        let (minimized, num) = if self.player_turn() {
            (self.e.effects_syms.wPlayerMonMinimized.addr, r.wPlayerMoveNum)
        } else {
            (self.e.effects_syms.wEnemyMonMinimized.addr, r.wEnemyMoveNum)
        };
        self.play_current_move_animation();
        if self.r(num) == self.e.ids.MINIMIZE {
            self.w(minimized, 1);
        }
        if self.player_turn() {
            self.apply_badge_stat_boosts();
        }
        self.quarter_speed_due_to_paralysis();
        self.halve_attack_due_to_burn();
        self.note_status_change();
    }

    /// The unmodified stat at `unmod` times the ratio of stage `b` (`StatModifierRatios`), as
    /// `Multiply` and `Divide` leave it in `hProduct`; the quotient is returned.
    pub(crate) fn scale_by_stage(&mut self, unmod: u16, b: u8) -> u32 {
        let ratios = self.e.romsym.StatModifierRatios;
        let i = (b.wrapping_sub(1) as u16 * 2) & 0xff;
        let (num, den) = (self.e.rom_at(ratios, i), self.e.rom_at(ratios, i + 1));
        let x = self.r16(unmod) as u32 * num as u32;
        if den == 0 {
            self.unsupported("a division by zero (the game hangs)");
            return 1;
        }
        let q = x / den as u32;
        self.set_product(q);
        self.w(self.e.ram.hRemainder, (x % den as u32) as u8);
        q
    }

    /// `StatModifierDownEffect` (and stp Yellow's `ALWAYS_SP_DOWN2_EFFECT`, which only reaches
    /// this routine in a build that points it here).
    pub(crate) fn stat_modifier_down_effect(&mut self) {
        let r = &self.e.ram;
        let player = self.player_turn();
        let (mods, s1) = if player { (r.wEnemyMonStatMods, r.wEnemyBattleStatus1) } else { (r.wPlayerMonStatMods, r.wPlayerBattleStatus1) };
        let effect = self.user_move_effect();
        if !player && self.r(r.wLinkState) != LINK_STATE_BATTLING && self.battle_random("StatModifierDownEffect") < percent(25) + 1 {
            return; // MoveMissed
        }
        if self.halted() {
            return;
        }
        // .statModifierDownEffect
        if self.check_target_substitute() {
            return; // MoveMissed
        }
        let c = if effect == ALWAYS_SP_DOWN2_EFFECT {
            3
        } else if effect >= ATTACK_DOWN_SIDE_EFFECT {
            if self.battle_random("StatModifierDownEffect.statModifierDownEffect") >= percent(33) + 1 {
                return; // CantLowerAnymore
            }
            effect - ATTACK_DOWN_SIDE_EFFECT
        } else {
            self.move_hit_test();
            if self.r(r.wMoveMissed) != 0 || self.bit(s1, INVULNERABLE) {
                return; // MoveMissed
            }
            let a = effect.wrapping_sub(ATTACK_DOWN1_EFFECT);
            if a < EVASION_DOWN1_EFFECT + 3 - ATTACK_DOWN1_EFFECT { a } else { a.wrapping_sub(ATTACK_DOWN2_EFFECT - ATTACK_DOWN1_EFFECT) }
        };
        if self.halted() {
            return;
        }
        // .decrementStatMod
        let at = mods.wrapping_add(c as u16);
        let mut b = self.r(at).wrapping_sub(1);
        if b == 0 {
            return; // CantLowerAnymore
        }
        if effect == ALWAYS_SP_DOWN2_EFFECT || (effect >= ATTACK_DOWN2_EFFECT - 0x16 && effect < ATTACK_DOWN_SIDE_EFFECT) {
            b -= 1;
            if b == 0 {
                b = 1;
            }
        }
        self.w(at, b);
        if c < 4 {
            let (stat, unmod) = if player { (r.wEnemyMonAttack, r.wEnemyMonUnmodifiedAttack) } else { (r.wBattleMonAttack, r.wPlayerMonUnmodifiedAttack) };
            let stat = stat + 2 * c as u16;
            let unmod = unmod + 2 * c as u16;
            if self.r16(stat) == 1 {
                // CantLowerAnymore_Pop
                let v = self.r(at).wrapping_add(1);
                self.w(at, v);
                return;
            }
            let mut v = self.scale_by_stage(unmod, b);
            if self.halted() {
                return;
            }
            if v & 0xffff == 0 {
                v = 1;
                let p = self.product() & 0xffff_0000 | 1;
                self.set_product(p);
            }
            self.w16(stat, v as u16);
        }
        // UpdateLoweredStatDone
        if effect < ATTACK_DOWN_SIDE_EFFECT {
            self.play_current_move_animation2();
        }
        if !self.player_turn() {
            self.apply_badge_stat_boosts();
        }
        self.quarter_speed_due_to_paralysis();
        self.halve_attack_due_to_burn();
        self.note_status_change();
    }

    /// `BideEffect`.
    pub(crate) fn bide_effect(&mut self) {
        let r = &self.e.ram;
        let (s1, acc, left) = if self.player_turn() {
            (r.wPlayerBattleStatus1, r.wPlayerBideAccumulatedDamage, r.wPlayerNumAttacksLeft)
        } else {
            (r.wEnemyBattleStatus1, r.wEnemyBideAccumulatedDamage, r.wEnemyNumAttacksLeft)
        };
        self.set(s1, STORING_ENERGY);
        self.w16(acc, 0);
        self.w(r.wPlayerMoveEffect, 0);
        self.w(r.wEnemyMoveEffect, 0);
        let n = (self.battle_random("BideEffect") & 1) + 2;
        self.w(left, n);
        // XSTATITEM_ANIM + hWhoseTurn.
        self.play_battle_animation2(0);
        self.note_status_change();
    }

    /// `ThrashPetalDanceEffect`.
    pub(crate) fn thrash_petal_dance_effect(&mut self) {
        let r = &self.e.ram;
        let (s1, left) = if self.player_turn() { (r.wPlayerBattleStatus1, r.wPlayerNumAttacksLeft) } else { (r.wEnemyBattleStatus1, r.wEnemyNumAttacksLeft) };
        self.set(s1, THRASHING_ABOUT);
        let n = (self.battle_random("ThrashPetalDanceEffect") & 1) + 2;
        self.w(left, n);
        self.play_battle_animation2(0);
        self.note_status_change();
    }

    /// `SwitchAndTeleportEffect` (Teleport, Roar, Whirlwind): they end a wild battle (handed
    /// over) and fail in a trainer battle.
    pub(crate) fn switch_and_teleport_effect(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wIsInBattle) == 1 {
            self.unsupported("Teleport, Roar or Whirlwind in a wild battle");
        }
        // .notWildBattle1 / .notWildBattle2: "is unaffected" or "but it failed".
    }

    /// `TwoToFiveAttacksEffect` (and Double Kick's, Twineedle's and the 2-5 hit moves').
    pub(crate) fn two_to_five_attacks_effect(&mut self) {
        let r = &self.e.ram;
        let (s1, left, hits, eff) = if self.player_turn() {
            (r.wPlayerBattleStatus1, r.wPlayerNumAttacksLeft, r.wPlayerNumHits, r.wPlayerMoveEffect)
        } else {
            (r.wEnemyBattleStatus1, r.wEnemyNumAttacksLeft, r.wEnemyNumHits, r.wEnemyMoveEffect)
        };
        if self.bit(s1, ATTACKING_MULTIPLE_TIMES) {
            return;
        }
        self.set(s1, ATTACKING_MULTIPLE_TIMES);
        let effect = self.r(eff);
        let n = if effect == TWINEEDLE_EFFECT {
            // Twineedle becomes a poison side effect; `a` is POISON_SIDE_EFFECT1 (2) hits.
            self.w(eff, POISON_SIDE_EFFECT1);
            POISON_SIDE_EFFECT1
        } else if effect == ATTACK_TWICE_EFFECT {
            2
        } else {
            let mut a = self.battle_random("TwoToFiveAttacksEffect.setNumberOfHits") & 3;
            if a >= 2 {
                a = self.battle_random("TwoToFiveAttacksEffect.setNumberOfHits") & 3;
            }
            a + 2
        };
        self.w(left, n);
        self.w(hits, n);
    }

    /// `FlinchSideEffect`.
    pub(crate) fn flinch_side_effect(&mut self) {
        let r = &self.e.ram;
        if self.check_target_substitute() {
            return;
        }
        let s1 = self.opp(r.wPlayerBattleStatus1, r.wEnemyBattleStatus1);
        if self.e.variant.yellow && self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.clear_hyper_beam();
        }
        let b = if self.user_move_effect() == FLINCH_SIDE_EFFECT1 { percent(10) + 1 } else { percent(30) + 1 };
        if self.battle_random("FlinchSideEffect.gotEffectChance") >= b {
            return;
        }
        self.set(s1, FLINCHED);
        self.clear_hyper_beam();
        self.note_status_change();
    }

    /// `ChargeEffect` (Razor Wind, Solar Beam, Skull Bash, Sky Attack; Fly and Dig also make the
    /// user invulnerable).
    pub(crate) fn charge_effect(&mut self) {
        let r = &self.e.ram;
        let s1 = self.user(r.wPlayerBattleStatus1, r.wEnemyBattleStatus1);
        self.set(s1, CHARGING_UP);
        if self.user_move_effect() == FLY_EFFECT {
            self.set(s1, INVULNERABLE);
        }
        let mv = self.user_move_num();
        if mv == self.e.ids.DIG {
            self.set(s1, INVULNERABLE);
        }
        self.play_battle_animation(0);
        self.w(self.e.effects_syms.wChargeMoveNum.addr, mv);
        self.note_status_change();
    }

    /// `TrappingEffect` (Wrap, Bind, Fire Spin, Clamp): it runs before the hit test, so the
    /// target stops needing to recharge even when the move misses.
    pub(crate) fn trapping_effect(&mut self) {
        let r = &self.e.ram;
        let (s1, left) = if self.player_turn() { (r.wPlayerBattleStatus1, r.wPlayerNumAttacksLeft) } else { (r.wEnemyBattleStatus1, r.wEnemyNumAttacksLeft) };
        if self.bit(s1, USING_TRAPPING_MOVE) {
            return;
        }
        self.clear_hyper_beam();
        self.set(s1, USING_TRAPPING_MOVE);
        let mut a = self.battle_random("TrappingEffect.trappingEffect") & 3;
        if a >= 2 {
            a = self.battle_random("TrappingEffect.trappingEffect") & 3;
        }
        self.w(left, a + 1);
        self.note_status_change();
    }

    /// `ConfusionSideEffect`: 10%.
    pub(crate) fn confusion_side_effect(&mut self) {
        if self.battle_random("ConfusionSideEffect") >= percent(10) {
            return;
        }
        self.confusion_side_effect_success();
    }

    /// `ConfusionEffect`.
    pub(crate) fn confusion_effect(&mut self) {
        if self.check_target_substitute() {
            return; // ConfusionEffectFailed
        }
        self.move_hit_test();
        if self.r(self.e.ram.wMoveMissed) != 0 {
            return;
        }
        self.confusion_side_effect_success();
    }

    /// `ConfusionSideEffectSuccess`: confused for 2-5 turns.
    fn confusion_side_effect_success(&mut self) {
        let r = &self.e.ram;
        let (s1, counter) = if self.player_turn() { (r.wEnemyBattleStatus1, r.wEnemyConfusedCounter) } else { (r.wPlayerBattleStatus1, r.wPlayerConfusedCounter) };
        if self.bit(s1, CONFUSED) {
            return;
        }
        self.set(s1, CONFUSED);
        let n = (self.battle_random("ConfusionSideEffectSuccess.confuseTarget") & 3) + 2;
        self.w(counter, n);
        if self.user_move_effect() != CONFUSION_SIDE_EFFECT {
            self.play_current_move_animation2();
        }
        self.note_status_change();
    }

    /// `HyperBeamEffect`.
    pub(crate) fn hyper_beam_effect(&mut self) {
        let r = &self.e.ram;
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        self.set(s2, NEEDS_TO_RECHARGE);
    }

    /// `RageEffect`.
    pub(crate) fn rage_effect(&mut self) {
        let r = &self.e.ram;
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        self.set(s2, USING_RAGE);
        self.note_status_change();
    }

    /// `MimicEffect`: the enemy copies one of the player's moves at random; the player's Mimic
    /// opens a menu of the enemy's moves, where the controller picks.
    pub(crate) fn mimic_effect(&mut self) {
        let r = &self.e.ram;
        self.move_hit_test();
        if self.r(r.wMoveMissed) != 0 {
            return; // .mimicMissed
        }
        let (from, invulnerable) = if !self.player_turn() {
            (r.wBattleMonMoves, self.bit(r.wPlayerBattleStatus1, INVULNERABLE))
        } else if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            (r.wEnemyMonMoves, self.bit(r.wEnemyBattleStatus1, INVULNERABLE))
        } else {
            // .letPlayerChooseMove
            if self.bit(r.wEnemyBattleStatus1, INVULNERABLE) {
                return;
            }
            self.player_mimic_menu();
            return;
        };
        if invulnerable {
            return;
        }
        let d = loop {
            let c = self.battle_random("MimicEffect.getRandomMove") & 3;
            if self.halted() {
                return;
            }
            let mv = self.r(from + c as u16);
            if mv != 0 {
                break mv;
            }
        };
        let (moves, idx) = if self.player_turn() {
            (r.wBattleMonMoves, self.r(r.wPlayerMoveListIndex))
        } else {
            (r.wEnemyMonMoves, self.r(r.wEnemyMoveListIndex))
        };
        self.w(moves + idx as u16, d);
        self.w(r.wNamedObjectIndex, d);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `MimicEffect.letPlayerChooseMove`: `MoveSelectionMenu` with `wMoveMenuType` 1 lists the
    /// enemy's moves; the controller picks one (else the cursor's first place, the first move).
    /// The menu takes only up, down and A, so a move is always copied. It goes into the slot
    /// `wCurrentMenuItem` held before the menu (the slot Mimic, or Metronome, was picked from).
    fn player_mimic_menu(&mut self) {
        let r = &self.e.ram;
        let into = self.r(r.wCurrentMenuItem);
        if into > 3 {
            self.unsupported("Mimic with the menu cursor past the move slots");
            return;
        }
        let pick = self.ask_mimic();
        if self.halted() {
            return;
        }
        let known = (0..4u16).take_while(|&i| self.r(r.wEnemyMonMoves + i) != 0).count().max(1) as u8;
        let c = pick.filter(|&c| c < known).unwrap_or(0);
        // The menu's leftovers outside the screen: its type and the swap marker SelectMenuItem
        // clears; wCurrentMenuItem ends 0-based on the pick.
        self.w(r.wMoveMenuType, 1);
        self.w(r.wMenuItemToSwap, 0);
        self.w(r.wCurrentMenuItem, c);
        let d = self.r(r.wEnemyMonMoves + c as u16);
        self.w(r.wBattleMonMoves + into as u16, d);
        self.w(r.wNamedObjectIndex, d);
        self.play_current_move_animation();
        self.note_status_change();
    }

    /// `SplashEffect`.
    pub(crate) fn splash_effect(&mut self) {
        self.play_current_move_animation();
    }

    /// `DisableEffect`.
    pub(crate) fn disable_effect(&mut self) {
        let r = &self.e.ram;
        self.move_hit_test();
        if self.r(r.wMoveMissed) != 0 {
            return;
        }
        let player = self.player_turn();
        let (de, hl) = if player { (r.wEnemyDisabledMove, r.wEnemyMonMoves) } else { (r.wPlayerDisabledMove, r.wBattleMonMoves) };
        if self.r(de) != 0 {
            return;
        }
        // The enemy's Disable (and the player's in a link battle) skips moves with no PP.
        let pp = if !player {
            Some(r.wBattleMonPP)
        } else if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            Some(r.wEnemyMonPP)
        } else {
            None
        };
        let (c, mv) = loop {
            let c = self.battle_random("DisableEffect.pickMoveToDisable") & 3;
            if self.halted() {
                return;
            }
            let mv = self.r(hl + c as u16);
            if mv == 0 {
                continue;
            }
            self.w(r.wNamedObjectIndex, mv);
            if let Some(pp) = pp {
                let any = (self.r(pp) | self.r(pp + 1) | self.r(pp + 2) | self.r(pp + 3)) & PP_MASK;
                if any == 0 {
                    return; // .moveMissedPopHL
                }
                if self.r(pp + c as u16) == 0 {
                    continue;
                }
            }
            break (c, mv);
        };
        // .playerTurnNotLinkBattle
        let turns = (self.battle_random("DisableEffect.playerTurnNotLinkBattle") & 7) + 1;
        self.w(de, ((c + 1) << 4).wrapping_add(turns));
        self.play_current_move_animation2();
        let num = if player { r.wEnemyDisabledMoveNumber } else { r.wPlayerDisabledMoveNumber };
        self.w(num, mv);
        self.note_status_change();
    }
}
