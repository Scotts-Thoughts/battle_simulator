//! `ExecutePlayerMove` and `ExecuteEnemyMove`, with the status checks before a move
//! (`CheckPlayerStatusConditions`, `CheckEnemyStatusConditions`) and `CheckForDisobedience`.
//!
//! The assembly jumps between labels (the status checks return the label to continue at in `hl`),
//! so each side is a loop over its labels. The two sides differ (the enemy never loses PP, never
//! disobeys, and swaps the two levels around its damage calculation), so each has its own copy, as
//! in the game. Both return the game's `b`: 0 when the target fainted.

use crate::Battle;
use crate::consts::*;

/// `ExecutePlayerMove`'s labels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum P {
    ChargeUpCheck,
    CanExecuteCharging,
    CanExecute,
    CalcDamage,
    HitTest,
    IfMissed,
    AnimType,
    PlayAnim,
    FlyOrCharge,
    MirrorCheck,
    Done,
    /// `ret z` with the target fainted (`b` = 0).
    Fainted,
}

/// `ExecuteEnemyMove`'s labels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum E {
    ChargeUpCheck,
    CanExecuteCharging,
    CanExecute,
    CalcDamage,
    HitTest,
    IfMissed,
    AnimType,
    ExplosionMiss,
    PlayAnim,
    FlyOrCharge,
    MirrorCheck,
    Done,
    Fainted,
}

impl Battle<'_> {
    /// `ExecutePlayerMove`.
    pub(crate) fn execute_player_move(&mut self) -> u8 {
        let r = &self.e.ram;
        self.set_turn(0);
        if self.r(r.wPlayerSelectedMove) == CANNOT_MOVE {
            return self.player_move_done();
        }
        self.w(r.wMoveMissed, 0);
        self.w(r.wMonIsDisobedient, 0);
        self.w(r.wMoveDidntMiss, 0);
        self.w(r.wDamageMultipliers, EFFECTIVE);
        if self.r(r.wActionResultOrTookBattleTurn) != 0 {
            return self.player_move_done();
        }
        // PrintGhostText: only in wild battles.
        if self.r(r.wIsInBattle) == 1 {
            self.unsupported("a wild battle");
            return 1;
        }
        let mut at = match self.check_player_status_conditions() {
            Some(l) => l,
            None => {
                self.get_current_move();
                if self.bit(r.wPlayerBattleStatus1, CHARGING_UP) {
                    P::CanExecuteCharging
                } else if !self.check_for_disobedience() {
                    P::Done
                } else {
                    P::ChargeUpCheck
                }
            }
        };
        loop {
            if self.halted() {
                return 1;
            }
            let effect = self.r(r.wPlayerMoveEffect);
            at = match at {
                P::ChargeUpCheck => {
                    if effect == CHARGE_EFFECT || effect == FLY_EFFECT {
                        return self.jump_move_effect();
                    }
                    P::CanExecute
                }
                P::CanExecuteCharging => {
                    self.res(r.wPlayerBattleStatus1, CHARGING_UP);
                    self.res(r.wPlayerBattleStatus1, INVULNERABLE);
                    P::CanExecute
                }
                P::CanExecute => {
                    self.display_used_move_text();
                    self.decrement_pp();
                    let effect = self.r(r.wPlayerMoveEffect);
                    if Self::in_list(&self.e.residual1, effect) {
                        return self.jump_move_effect();
                    }
                    if Self::in_list(&self.e.special_cont, effect) {
                        self.jump_move_effect();
                    }
                    P::CalcDamage
                }
                P::CalcDamage => {
                    if Self::in_list(&self.e.set_damage, effect) {
                        P::HitTest
                    } else {
                        self.critical_hit_test();
                        if self.handle_counter_move() {
                            P::IfMissed
                        } else {
                            let regs = self.get_damage_vars_for_player_attack();
                            if !self.calculate_damage(regs) {
                                P::FlyOrCharge
                            } else {
                                self.adjust_damage_for_move_type();
                                self.randomize_damage();
                                P::HitTest
                            }
                        }
                    }
                }
                P::HitTest => {
                    self.move_hit_test();
                    P::IfMissed
                }
                P::IfMissed => {
                    if self.r(r.wMoveMissed) == 0 {
                        P::AnimType
                    } else if effect == EXPLODE_EFFECT {
                        P::PlayAnim
                    } else {
                        P::FlyOrCharge
                    }
                }
                P::AnimType => P::PlayAnim,
                P::PlayAnim => {
                    if self.bit(r.wPlayerBattleStatus2, HAS_SUBSTITUTE_UP) {
                        self.hide_substitute_show_mon_anim();
                    }
                    self.draw_player_hud();
                    P::MirrorCheck
                }
                P::FlyOrCharge => P::MirrorCheck,
                P::MirrorCheck => {
                    if effect == MIRROR_MOVE_EFFECT {
                        if !self.mirror_move_copy_move() {
                            P::Done
                        } else {
                            self.w(r.wMonIsDisobedient, 0);
                            P::ChargeUpCheck
                        }
                    } else if effect == METRONOME_EFFECT {
                        self.metronome_pick_move();
                        P::ChargeUpCheck
                    } else if Self::in_list(&self.e.residual2, effect) {
                        return self.jump_move_effect();
                    } else {
                        let mut done = false;
                        if self.r(r.wMoveMissed) != 0 {
                            self.print_move_failure_text();
                            if self.r(r.wPlayerMoveEffect) != EXPLODE_EFFECT {
                                done = true;
                            }
                        } else {
                            self.apply_attack_to_enemy_pokemon();
                            self.print_critical_ohko_text();
                            self.w(r.wMoveDidntMiss, 1);
                        }
                        if done { P::Done } else { self.player_move_after_attack() }
                    }
                }
                P::Done => return self.player_move_done(),
                P::Fainted => return 0,
            };
        }
    }

    /// `ExecutePlayerMove.notDone` onwards.
    fn player_move_after_attack(&mut self) -> P {
        let r = &self.e.ram;
        let effect = self.r(r.wPlayerMoveEffect);
        if Self::in_list(&self.e.always_happen, effect) {
            self.jump_move_effect();
        }
        if self.r16(r.wEnemyMonHP) == 0 {
            return P::Fainted;
        }
        self.handle_building_rage();
        if self.bit(r.wPlayerBattleStatus1, ATTACKING_MULTIPLE_TIMES) {
            let n = self.r(r.wPlayerNumAttacksLeft).wrapping_sub(1);
            self.w(r.wPlayerNumAttacksLeft, n);
            if n != 0 {
                return P::AnimType;
            }
            self.res(r.wPlayerBattleStatus1, ATTACKING_MULTIPLE_TIMES);
            self.w(r.wPlayerNumHits, 0);
        }
        let effect = self.r(r.wPlayerMoveEffect);
        if effect != 0 && !Self::in_list(&self.e.special, effect) {
            self.jump_move_effect();
        }
        P::Done
    }

    /// `ExecutePlayerMoveDone`.
    fn player_move_done(&mut self) -> u8 {
        let r = &self.e.ram;
        self.w(r.wActionResultOrTookBattleTurn, 0);
        1
    }

    /// `ExecuteEnemyMove`.
    pub(crate) fn execute_enemy_move(&mut self) -> u8 {
        let r = &self.e.ram;
        if self.r(r.wEnemySelectedMove) == CANNOT_MOVE {
            return 1;
        }
        if self.r(r.wIsInBattle) == 1 {
            self.unsupported("a wild battle");
            return 1;
        }
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("a link battle");
            return 1;
        }
        let enc = self.r(r.wAILayer2Encouragement).wrapping_add(1);
        self.w(r.wAILayer2Encouragement, enc);
        self.w(r.wMoveMissed, 0);
        self.w(r.wMoveDidntMiss, 0);
        self.w(r.wDamageMultipliers, EFFECTIVE);
        let mut at = match self.check_enemy_status_conditions() {
            Some(l) => l,
            None => {
                if self.bit(r.wEnemyBattleStatus1, CHARGING_UP) {
                    E::CanExecuteCharging
                } else {
                    self.get_current_move();
                    E::ChargeUpCheck
                }
            }
        };
        loop {
            if self.halted() {
                return 1;
            }
            let effect = self.r(r.wEnemyMoveEffect);
            at = match at {
                E::ChargeUpCheck => {
                    if effect == CHARGE_EFFECT || effect == FLY_EFFECT {
                        return self.jump_move_effect();
                    }
                    E::CanExecute
                }
                E::CanExecuteCharging => {
                    self.res(r.wEnemyBattleStatus1, CHARGING_UP);
                    self.res(r.wEnemyBattleStatus1, INVULNERABLE);
                    E::CanExecute
                }
                E::CanExecute => {
                    self.w(r.wMonIsDisobedient, 0);
                    self.display_used_move_text();
                    if Self::in_list(&self.e.residual1, effect) {
                        return self.jump_move_effect();
                    }
                    if Self::in_list(&self.e.special_cont, effect) {
                        self.jump_move_effect();
                    }
                    E::CalcDamage
                }
                E::CalcDamage => {
                    self.swap_player_and_enemy_levels();
                    if Self::in_list(&self.e.set_damage, effect) {
                        E::HitTest
                    } else {
                        self.critical_hit_test();
                        if self.handle_counter_move() {
                            E::IfMissed
                        } else {
                            self.swap_player_and_enemy_levels();
                            let regs = self.get_damage_vars_for_enemy_attack();
                            self.swap_player_and_enemy_levels();
                            if !self.calculate_damage(regs) {
                                E::FlyOrCharge
                            } else {
                                self.adjust_damage_for_move_type();
                                self.randomize_damage();
                                E::HitTest
                            }
                        }
                    }
                }
                E::HitTest => {
                    self.move_hit_test();
                    E::IfMissed
                }
                E::IfMissed => {
                    if self.r(r.wMoveMissed) == 0 {
                        self.swap_player_and_enemy_levels();
                        E::AnimType
                    } else if effect == EXPLODE_EFFECT {
                        E::ExplosionMiss
                    } else {
                        E::FlyOrCharge
                    }
                }
                E::AnimType => E::PlayAnim,
                E::ExplosionMiss => {
                    self.swap_player_and_enemy_levels();
                    E::PlayAnim
                }
                E::PlayAnim => {
                    if self.bit(r.wEnemyBattleStatus2, HAS_SUBSTITUTE_UP) {
                        self.hide_substitute_show_mon_anim();
                    }
                    self.draw_enemy_hud();
                    E::MirrorCheck
                }
                E::FlyOrCharge => {
                    self.swap_player_and_enemy_levels();
                    E::MirrorCheck
                }
                E::MirrorCheck => {
                    if effect == MIRROR_MOVE_EFFECT {
                        if !self.mirror_move_copy_move() { E::Done } else { E::ChargeUpCheck }
                    } else if effect == METRONOME_EFFECT {
                        self.metronome_pick_move();
                        E::ChargeUpCheck
                    } else if Self::in_list(&self.e.residual2, effect) {
                        return self.jump_move_effect();
                    } else {
                        let mut done = false;
                        if self.r(r.wMoveMissed) != 0 {
                            self.print_move_failure_text();
                            if self.r(r.wEnemyMoveEffect) != EXPLODE_EFFECT {
                                done = true;
                            }
                        } else {
                            self.apply_attack_to_player_pokemon();
                            self.print_critical_ohko_text();
                            self.w(r.wMoveDidntMiss, 1);
                        }
                        if done { E::Done } else { self.enemy_move_after_attack() }
                    }
                }
                E::Done => return 1,
                E::Fainted => return 0,
            };
        }
    }

    /// `ExecuteEnemyMove.handleExplosionMiss` onwards.
    fn enemy_move_after_attack(&mut self) -> E {
        let r = &self.e.ram;
        let effect = self.r(r.wEnemyMoveEffect);
        if Self::in_list(&self.e.always_happen, effect) {
            self.jump_move_effect();
        }
        if self.r16(r.wBattleMonHP) == 0 {
            return E::Fainted;
        }
        self.handle_building_rage();
        if self.bit(r.wEnemyBattleStatus1, ATTACKING_MULTIPLE_TIMES) {
            let n = self.r(r.wEnemyNumAttacksLeft).wrapping_sub(1);
            self.w(r.wEnemyNumAttacksLeft, n);
            if n != 0 {
                return E::AnimType;
            }
            self.res(r.wEnemyBattleStatus1, ATTACKING_MULTIPLE_TIMES);
            self.w(r.wEnemyNumHits, 0);
        }
        let effect = self.r(r.wEnemyMoveEffect);
        if effect != 0 && !Self::in_list(&self.e.special, effect) {
            self.jump_move_effect();
        }
        E::Done
    }

    /// `DisplayUsedMoveText`'s `UsedMoveText`: the move number into `wPlayerUsedMove` or
    /// `wEnemyUsedMove` (Mirror Move reads them).
    pub(crate) fn display_used_move_text(&mut self) {
        let r = &self.e.ram;
        let (num, used) = if self.player_turn() { (r.wPlayerMoveNum, r.wPlayerUsedMove) } else { (r.wEnemyMoveNum, r.wEnemyUsedMove) };
        let v = self.r(num);
        self.w(used, v);
    }

    /// `DecrementPP` for the player's selected move.
    fn decrement_pp(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wPlayerSelectedMove) == self.e.ids.STRUGGLE {
            return;
        }
        if self.r(r.wPlayerBattleStatus1) & (1 << STORING_ENERGY | 1 << THRASHING_ABOUT | 1 << ATTACKING_MULTIPLE_TIMES) != 0 {
            return;
        }
        if self.bit(r.wPlayerBattleStatus2, USING_RAGE) {
            return;
        }
        let i = self.r(r.wPlayerMoveListIndex) as u16;
        let a = r.wBattleMonPP + i;
        let v = self.r(a).wrapping_sub(1);
        self.w(a, v);
        if self.bit(r.wPlayerBattleStatus3, TRANSFORMED) {
            return;
        }
        let n = self.r(r.wPlayerMonNumber) as u16;
        let a = r.wPartyMon1PP + n * PARTYMON_STRUCT_LENGTH + i;
        let v = self.r(a).wrapping_sub(1);
        self.w(a, v);
    }

    /// `CheckPlayerStatusConditions`: `None` when the mon moves normally, else the label to go
    /// on at.
    fn check_player_status_conditions(&mut self) -> Option<P> {
        let r = &self.e.ram;
        let st = self.r(r.wBattleMonStatus);
        if st & SLP_MASK != 0 {
            let n = st.wrapping_sub(1);
            self.w(r.wBattleMonStatus, n);
            self.w(r.wPlayerUsedMove, 0);
            self.note_status_change();
            return Some(P::Done);
        }
        if st & (1 << FRZ) != 0 {
            self.w(r.wPlayerUsedMove, 0);
            return Some(P::Done);
        }
        if self.bit(r.wEnemyBattleStatus1, USING_TRAPPING_MOVE) {
            return Some(P::Done);
        }
        if self.bit(r.wPlayerBattleStatus1, FLINCHED) {
            self.res(r.wPlayerBattleStatus1, FLINCHED);
            return Some(P::Done);
        }
        if self.bit(r.wPlayerBattleStatus2, NEEDS_TO_RECHARGE) {
            self.res(r.wPlayerBattleStatus2, NEEDS_TO_RECHARGE);
            return Some(P::Done);
        }
        // .AnyMoveDisabledCheck
        let d = self.r(r.wPlayerDisabledMove);
        if d != 0 {
            let d = d - 1;
            self.w(r.wPlayerDisabledMove, d);
            if d & 0xf == 0 {
                self.w(r.wPlayerDisabledMove, 0);
                self.w(r.wPlayerDisabledMoveNumber, 0);
            }
        }
        // .ConfusedCheck
        let mut hurt = false;
        if self.bit(r.wPlayerBattleStatus1, CONFUSED) {
            let c = self.r(r.wPlayerConfusedCounter).wrapping_sub(1);
            self.w(r.wPlayerConfusedCounter, c);
            if c == 0 {
                self.res(r.wPlayerBattleStatus1, CONFUSED);
            } else if self.battle_random("CheckPlayerStatusConditions.IsConfused") >= percent(50) + 1 {
                let s = self.r(r.wPlayerBattleStatus1) & (1 << CONFUSED);
                self.w(r.wPlayerBattleStatus1, s);
                self.handle_self_confusion_damage();
                hurt = true;
            }
        }
        if !hurt {
            // .TriedToUseDisabledMoveCheck
            let dn = self.r(r.wPlayerDisabledMoveNumber);
            if dn != 0 && dn == self.r(r.wPlayerSelectedMove) {
                self.print_move_is_disabled_text();
                return Some(P::Done);
            }
            // .ParalysisCheck
            let par = self.bit(r.wBattleMonStatus, PAR) && self.battle_random("CheckPlayerStatusConditions.ParalysisCheck") < percent(25);
            if !par {
                return self.player_status_bide_and_on();
            }
        }
        // .MonHurtItselfOrFullyParalysed
        let s = self.r(r.wPlayerBattleStatus1) & !(1 << STORING_ENERGY | 1 << THRASHING_ABOUT | 1 << CHARGING_UP | 1 << USING_TRAPPING_MOVE);
        self.w(r.wPlayerBattleStatus1, s);
        Some(P::Done)
    }

    /// `CheckPlayerStatusConditions.BideCheck` onwards.
    fn player_status_bide_and_on(&mut self) -> Option<P> {
        let r = &self.e.ram;
        if self.bit(r.wPlayerBattleStatus1, STORING_ENERGY) {
            self.w(r.wPlayerMoveNum, 0);
            let dmg = self.r16(r.wDamage);
            let acc = self.r16(r.wPlayerBideAccumulatedDamage).wrapping_add(dmg);
            self.w16(r.wPlayerBideAccumulatedDamage, acc);
            let n = self.r(r.wPlayerNumAttacksLeft).wrapping_sub(1);
            self.w(r.wPlayerNumAttacksLeft, n);
            if n != 0 {
                return Some(P::Done);
            }
            self.res(r.wPlayerBattleStatus1, STORING_ENERGY);
            self.w(r.wPlayerMovePower, 1);
            let doubled = acc.wrapping_shl(1);
            self.w16(r.wDamage, doubled);
            if doubled == 0 {
                self.w(r.wMoveMissed, 1);
            }
            self.w16(r.wPlayerBideAccumulatedDamage, 0);
            self.w(r.wPlayerMoveNum, self.e.ids.BIDE);
            return Some(P::IfMissed);
        }
        if self.bit(r.wPlayerBattleStatus1, THRASHING_ABOUT) {
            self.w(r.wPlayerMoveNum, self.e.ids.THRASH);
            let n = self.r(r.wPlayerNumAttacksLeft).wrapping_sub(1);
            self.w(r.wPlayerNumAttacksLeft, n);
            if n == 0 {
                self.res(r.wPlayerBattleStatus1, THRASHING_ABOUT);
                self.set(r.wPlayerBattleStatus1, CONFUSED);
                let c = (self.battle_random("CheckPlayerStatusConditions.ThrashingAboutCheck") & 3) + 2;
                self.w(r.wPlayerConfusedCounter, c);
            }
            return Some(P::CalcDamage);
        }
        if self.bit(r.wPlayerBattleStatus1, USING_TRAPPING_MOVE) {
            let n = self.r(r.wPlayerNumAttacksLeft).wrapping_sub(1);
            self.w(r.wPlayerNumAttacksLeft, n);
            return Some(P::AnimType);
        }
        if self.bit(r.wPlayerBattleStatus2, USING_RAGE) {
            self.w(r.wNamedObjectIndex, self.e.ids.RAGE);
            self.w(r.wPlayerMoveEffect, 0);
            return Some(P::CanExecute);
        }
        None
    }

    /// `CheckEnemyStatusConditions`.
    fn check_enemy_status_conditions(&mut self) -> Option<E> {
        let r = &self.e.ram;
        let st = self.r(r.wEnemyMonStatus);
        if st & SLP_MASK != 0 {
            let n = st.wrapping_sub(1);
            self.w(r.wEnemyMonStatus, n);
            self.w(r.wEnemyUsedMove, 0);
            self.note_status_change();
            return Some(E::Done);
        }
        if st & (1 << FRZ) != 0 {
            self.w(r.wEnemyUsedMove, 0);
            return Some(E::Done);
        }
        if self.bit(r.wPlayerBattleStatus1, USING_TRAPPING_MOVE) {
            return Some(E::Done);
        }
        if self.bit(r.wEnemyBattleStatus1, FLINCHED) {
            self.res(r.wEnemyBattleStatus1, FLINCHED);
            return Some(E::Done);
        }
        if self.bit(r.wEnemyBattleStatus2, NEEDS_TO_RECHARGE) {
            self.res(r.wEnemyBattleStatus2, NEEDS_TO_RECHARGE);
            return Some(E::Done);
        }
        let d = self.r(r.wEnemyDisabledMove);
        if d != 0 {
            let d = d - 1;
            self.w(r.wEnemyDisabledMove, d);
            if d & 0xf == 0 {
                self.w(r.wEnemyDisabledMove, 0);
                self.w(r.wEnemyDisabledMoveNumber, 0);
            }
        }
        let mut hurt = false;
        if self.bit(r.wEnemyBattleStatus1, CONFUSED) {
            let c = self.r(r.wEnemyConfusedCounter).wrapping_sub(1);
            self.w(r.wEnemyConfusedCounter, c);
            if c == 0 {
                self.res(r.wEnemyBattleStatus1, CONFUSED);
            } else if self.battle_random("CheckEnemyStatusConditions.isConfused") >= 0x80 {
                let s = self.r(r.wEnemyBattleStatus1) & (1 << CONFUSED);
                self.w(r.wEnemyBattleStatus1, s);
                // The enemy hurts itself: its own defense against its own attack, 40 power.
                let saved_def = self.r16(r.wBattleMonDefense);
                let def = self.r16(r.wEnemyMonDefense);
                self.w16(r.wBattleMonDefense, def);
                let saved_effect = self.r(r.wEnemyMoveEffect);
                self.w(r.wEnemyMoveEffect, 0);
                self.w(r.wCriticalHitOrOHKO, 0);
                self.w(r.wEnemyMovePower, 40);
                self.w(r.wEnemyMoveType, 0);
                let regs = self.get_damage_vars_for_enemy_attack();
                self.calculate_damage(regs);
                self.w(r.wEnemyMoveEffect, saved_effect);
                self.w16(r.wBattleMonDefense, saved_def);
                self.set_turn(0);
                self.set_turn(1);
                self.apply_damage_to_enemy_pokemon();
                hurt = true;
            }
        }
        if !hurt {
            let dn = self.r(r.wEnemyDisabledMoveNumber);
            if dn != 0 && dn == self.r(r.wEnemySelectedMove) {
                self.print_move_is_disabled_text();
                return Some(E::Done);
            }
            let par = self.bit(r.wEnemyMonStatus, PAR) && self.battle_random("CheckEnemyStatusConditions.checkIfParalysed") < percent(25);
            if !par {
                return self.enemy_status_bide_and_on();
            }
        }
        let s = self.r(r.wEnemyBattleStatus1) & !(1 << STORING_ENERGY | 1 << THRASHING_ABOUT | 1 << CHARGING_UP | 1 << USING_TRAPPING_MOVE);
        self.w(r.wEnemyBattleStatus1, s);
        Some(E::Done)
    }

    /// `CheckEnemyStatusConditions.checkIfUsingBide` onwards.
    fn enemy_status_bide_and_on(&mut self) -> Option<E> {
        let r = &self.e.ram;
        if self.bit(r.wEnemyBattleStatus1, STORING_ENERGY) {
            self.w(r.wEnemyMoveNum, 0);
            let dmg = self.r16(r.wDamage);
            let acc = self.r16(r.wEnemyBideAccumulatedDamage).wrapping_add(dmg);
            self.w16(r.wEnemyBideAccumulatedDamage, acc);
            let n = self.r(r.wEnemyNumAttacksLeft).wrapping_sub(1);
            self.w(r.wEnemyNumAttacksLeft, n);
            if n != 0 {
                return Some(E::Done);
            }
            self.res(r.wEnemyBattleStatus1, STORING_ENERGY);
            self.w(r.wEnemyMovePower, 1);
            let doubled = acc.wrapping_shl(1);
            self.w16(r.wDamage, doubled);
            if doubled == 0 {
                self.w(r.wMoveMissed, 1);
            }
            self.w16(r.wEnemyBideAccumulatedDamage, 0);
            self.w(r.wEnemyMoveNum, self.e.ids.BIDE);
            self.swap_player_and_enemy_levels();
            return Some(E::IfMissed);
        }
        if self.bit(r.wEnemyBattleStatus1, THRASHING_ABOUT) {
            self.w(r.wEnemyMoveNum, self.e.ids.THRASH);
            let n = self.r(r.wEnemyNumAttacksLeft).wrapping_sub(1);
            self.w(r.wEnemyNumAttacksLeft, n);
            if n == 0 {
                self.res(r.wEnemyBattleStatus1, THRASHING_ABOUT);
                self.set(r.wEnemyBattleStatus1, CONFUSED);
                let c = (self.battle_random("CheckEnemyStatusConditions.checkIfThrashingAbout") & 3) + 2;
                self.w(r.wEnemyConfusedCounter, c);
            }
            return Some(E::CalcDamage);
        }
        if self.bit(r.wEnemyBattleStatus1, USING_TRAPPING_MOVE) {
            let n = self.r(r.wEnemyNumAttacksLeft).wrapping_sub(1);
            self.w(r.wEnemyNumAttacksLeft, n);
            return Some(E::AnimType);
        }
        if self.bit(r.wEnemyBattleStatus2, USING_RAGE) {
            self.w(r.wNamedObjectIndex, self.e.ids.RAGE);
            self.w(r.wEnemyMoveEffect, 0);
            return Some(E::CanExecute);
        }
        None
    }

    /// `HandleSelfConfusionDamage` (the player hurting itself, or disobeying).
    fn handle_self_confusion_damage(&mut self) {
        let r = &self.e.ram;
        let saved_def = self.r16(r.wEnemyMonDefense);
        let def = self.r16(r.wBattleMonDefense);
        self.w16(r.wEnemyMonDefense, def);
        let saved_effect = self.r(r.wPlayerMoveEffect);
        self.w(r.wPlayerMoveEffect, 0);
        self.w(r.wCriticalHitOrOHKO, 0);
        self.w(r.wPlayerMovePower, 40);
        self.w(r.wPlayerMoveType, 0);
        let regs = self.get_damage_vars_for_player_attack();
        self.calculate_damage(regs);
        self.w(r.wPlayerMoveEffect, saved_effect);
        self.w16(r.wEnemyMonDefense, saved_def);
        self.set_turn(1);
        self.draw_player_hud();
        self.set_turn(0);
        self.apply_damage_to_player_pokemon();
    }

    /// `PrintMoveIsDisabledText`: the user stops charging up.
    fn print_move_is_disabled_text(&mut self) {
        let r = &self.e.ram;
        let s1 = self.user(r.wPlayerBattleStatus1, r.wEnemyBattleStatus1);
        self.res(s1, CHARGING_UP);
        let sel = self.user(r.wPlayerSelectedMove, r.wEnemySelectedMove);
        let mv = self.r(sel);
        self.w(r.wNamedObjectIndex, mv);
    }

    /// `CheckForDisobedience`: true when the mon will use its move. A traded mon above the
    /// badges' level limit is handed over (its disobedience runs through the move menu's
    /// variables).
    fn check_for_disobedience(&mut self) -> bool {
        let r = &self.e.ram;
        self.w(r.wMonIsDisobedient, 0);
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            return true;
        }
        let n = self.r(r.wPlayerMonNumber) as u16;
        let ot = r.wPartyMon1OTID + n * PARTYMON_STRUCT_LENGTH;
        if self.r16(ot) == self.r16(r.wPlayerID) {
            return true;
        }
        let badges = self.r(r.wObtainedBadges);
        let limit = if badges & 1 << 7 != 0 {
            101
        } else if badges & 1 << 5 != 0 {
            70
        } else if badges & 1 << 3 != 0 {
            50
        } else if badges & 1 << 1 != 0 {
            30
        } else {
            10
        };
        if limit >= self.r(r.wBattleMonLevel) {
            return true;
        }
        self.unsupported("a traded Pokémon that may disobey");
        true
    }
}
