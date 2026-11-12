//! `engine/battle/core.asm`: the turn loop, move order, and what happens between turns.
//!
//! The parts in other files: `residual.rs` (residual damage, weather, held items between turns,
//! Spikes) and `faint.rs` (an enemy fainting: experience, level-ups, the next enemy coming in).

mod faint;
mod residual;

pub(crate) use faint::FaintSyms;
pub(crate) use residual::ResidualSyms;

use crate::consts::*;
use crate::home::percent;
use crate::{Battle, Event, Stop};

impl Battle<'_> {
    /// `BattleTurn`: from the top of turn 1 until the battle ends or stops.
    pub(crate) fn battle_turn(&mut self) {
        loop {
            if self.halted() {
                return;
            }
            if self.turns >= self.max_turns {
                self.stop = Some(Stop::TurnCap);
                return;
            }
            self.turns += 1;
            if let Some(mut f) = self.on_turn.take() {
                f(self);
                self.on_turn = Some(f);
            }
            self.emit(Event::TurnStart);
            // __IncrementTurnCounter (the stp builds' turn counter; the cartridge's
            // Stubbed_Increments5_a89a does nothing).
            if let Some(at) = self.e.variant.turn_counter {
                let t = self.r16(at).wrapping_add(1);
                self.w16(at, t);
            }
            let r = &self.e.ram;
            // CheckContestBattleOver: trainer battles only.
            for a in [r.wPlayerIsSwitching, r.wEnemyIsSwitching, r.wBattleHasJustStarted, r.wPlayerJustGotFrozen, r.wEnemyJustGotFrozen] {
                self.w(a, 0);
            }
            self.w16(r.wCurDamage, 0);

            self.handle_berserk_gene();
            self.update_battle_mon_in_party();
            self.ai_choose_move();
            if self.halted() {
                return;
            }
            let foe = self.r(self.e.ram.wCurEnemyMove);
            self.emit(Event::FoeChose { move_id: foe as u16 });

            if !self.check_player_locked_in() {
                // BattleMenu: the controller picks the move (FIGHT, then the move).
                let Some(choice) = self.ask_move() else {
                    if self.stop.is_none() {
                        self.stop = Some(Stop::Controller);
                    }
                    return;
                };
                if self.halted() {
                    return;
                }
                self.w(self.e.ram.wNumFleeAttempts, 0);
                self.parse_player_action(Some(choice.slot));
            } else {
                self.parse_player_action(None);
            }
            if self.halted() {
                return;
            }
            // EnemyTriesToFlee: link battles only.
            if self.determine_move_order() {
                self.battle_player_first();
            } else {
                self.battle_enemy_first();
            }
            self.flush();
            let r = &self.e.ram;
            if self.halted() || self.r(r.wForcedSwitch) != 0 || self.r(r.wBattleEnded) != 0 {
                if self.r(r.wForcedSwitch) != 0 && !self.halted() {
                    self.unsupported("a forced switch (Roar, Whirlwind)");
                }
                return;
            }
            self.handle_between_turn_effects();
            self.flush();
            if self.halted() || self.r(self.e.ram.wBattleEnded) != 0 {
                return;
            }

        }
    }

    /// `HandleBerserkGene`.
    fn handle_berserk_gene(&mut self) {
        let r = &self.e.ram;
        for player in [true, false] {
            if player { self.set_player_turn() } else { self.set_enemy_turn() }
            let item = self.get_user_item();
            let id = self.r(item.at);
            self.w(r.wNamedObjectIndex, id);
            if id == BERSERK_GENE {
                self.unsupported("Berserk Gene");
                return;
            }
        }
    }

    /// `CheckPlayerLockedIn`: recharging, charging, rampaging or rolling out (no menu). Also
    /// clears both sides' flinch.
    fn check_player_locked_in(&mut self) -> bool {
        let r = &self.e.ram;
        if self.bit(r.wPlayerSubStatus4, SUBSTATUS_RECHARGE) {
            return true;
        }
        self.res(r.wEnemySubStatus3, SUBSTATUS_FLINCHED);
        self.res(r.wPlayerSubStatus3, SUBSTATUS_FLINCHED);
        if self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_CHARGED | 1 << SUBSTATUS_RAMPAGE) != 0 {
            return true;
        }
        self.bit(r.wPlayerSubStatus1, SUBSTATUS_ROLLOUT)
    }

    /// `ParsePlayerAction`, with the move menu's result (`slot`, or `None` when locked in).
    fn parse_player_action(&mut self, slot: Option<u8>) {
        let r = &self.e.ram;
        let locked = self.check_player_locked_in();
        if locked {
            return self.parse_player_action_locked_in();
        }
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_ENCORED) {
            let last = self.r(r.wLastPlayerMove);
            self.w(r.wCurPlayerMove, last);
            return self.parse_player_action_encored();
        }
        // wBattlePlayerAction is "use a move" (0) here: the strategy only fights.
        if self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_BIDE) != 0 {
            return self.parse_player_action_locked_in();
        }
        self.w(r.wMoveSelectionMenuType, 0);
        self.w(r.wFXAnimID, POUND);
        // MoveSelectionScreen: Struggle when no move can be used, else the chosen slot.
        if self.check_player_has_usable_moves() {
            let Some(slot) = slot else {
                self.unsupported("a move menu without a choice");
                return;
            };
            let pp = self.r(r.wBattleMonPP + slot as u16) & PP_MASK;
            let disabled = (self.r(r.wPlayerDisableCount) >> 4).wrapping_sub(1) == slot;
            if pp == 0 || disabled || self.r(r.wBattleMonMoves + slot as u16) == 0 {
                self.unsupported("the strategy chose a move the menu refuses");
                return;
            }
            self.w(r.wSwappingMove, 0);
            self.w(r.wCurMoveNum, slot);
            let mv = if self.r(r.wUnusedPlayerLockedMove) != 0 {
                self.r(r.wUnusedPlayerLockedMove)
            } else {
                self.r(r.wBattleMonMoves + slot as u16)
            };
            self.w(r.wCurPlayerMove, mv);
            self.move_info_box(slot);
        }
        // UpdateBattleHuds, after the menu.
        self.update_battle_huds_state();
        self.parse_player_action_encored();
    }

    /// What `MoveSelectionScreen`'s move info box leaves in memory once the cursor rests on
    /// `slot`: `GetMaxPPOfMove` for the battle mon (`wCurPartyMon`, `wMonType`) and the move's
    /// max PP in `wTempPP` (which shares its byte with `wTypeMatchup`).
    fn move_info_box(&mut self, slot: u8) {
        let r = &self.e.ram;
        let cur = self.r(r.wCurBattleMon);
        self.w(r.wCurPartyMon, cur);
        self.w(self.e.faint.wMonType.addr, WILDMON);
        let mv = self.r(r.wBattleMonMoves + slot as u16);
        let base = self.move_attr(mv, MOVE_PP);
        let pp = self.r(r.wBattleMonPP + slot as u16);
        // ComputeMaxPP: each PP Up adds a fifth of the base PP, at most 7.
        let mut b = (pp & PP_UP_MASK) | base;
        let fifth = (base / 5).min(7);
        for _ in 0..pp >> 6 {
            b = b.wrapping_add(fifth);
        }
        self.w(self.e.faint.wTempPP.addr, b & PP_MASK);
    }

    /// `ParsePlayerAction.encored` and on.
    fn parse_player_action_encored(&mut self) {
        let r = &self.e.ram;
        self.set_player_turn();
        self.update_move_data();
        self.w(r.wPlayerCharging, 0);
        let effect = self.r(r.wPlayerMoveStructEffect);
        if effect != EFFECT_FURY_CUTTER {
            self.w(r.wPlayerFuryCutterCount, 0);
        }
        if effect != EFFECT_RAGE {
            self.res(r.wPlayerSubStatus4, SUBSTATUS_RAGE);
            self.w(r.wPlayerRageCounter, 0);
        }
        if effect != EFFECT_PROTECT && effect != EFFECT_ENDURE {
            self.w(r.wPlayerProtectCount, 0);
        }
        self.parse_enemy_action();
    }

    /// `ParsePlayerAction.locked_in`.
    fn parse_player_action_locked_in(&mut self) {
        let r = &self.e.ram;
        self.w(r.wPlayerFuryCutterCount, 0);
        self.w(r.wPlayerProtectCount, 0);
        self.w(r.wPlayerRageCounter, 0);
        self.res(r.wPlayerSubStatus4, SUBSTATUS_RAGE);
        self.parse_enemy_action();
    }

    /// `CheckPlayerHasUsableMoves`: sets `wCurPlayerMove` to Struggle and returns false when no
    /// move can be used.
    fn check_player_has_usable_moves(&mut self) -> bool {
        let r = &self.e.ram;
        self.w(r.wCurPlayerMove, STRUGGLE);
        let disable = self.r(r.wPlayerDisableCount);
        let pp = r.wBattleMonPP;
        if disable == 0 {
            let any = (self.r(pp) | self.r(pp + 1) | self.r(pp + 2) | self.r(pp + 3)) & PP_MASK;
            return any != 0;
        }
        // The disabled slot's PP is left out (the PP Up bits of the others count: the bug).
        let mut b = disable >> 4;
        let mut acc = 0u8;
        for i in 0..NUM_MOVES as u16 {
            let c = self.r(pp + i);
            b = b.wrapping_sub(1);
            if b == 0 {
                continue;
            }
            acc |= c;
        }
        acc != 0
    }

    /// `ParseEnemyAction` (trainer battles: the move the AI picked stays).
    fn parse_enemy_action(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wEnemyIsSwitching) != 0 {
            return;
        }
        let mut skip_load = false;
        if self.bit(r.wEnemySubStatus5, SUBSTATUS_ENCORED) {
            let last = self.r(r.wLastEnemyMove);
            self.w(r.wCurEnemyMove, last);
        } else if self.check_enemy_locked_in() {
            return self.reset_vars_for_substatus_rage();
        } else {
            // .continue: Struggle when every move is empty, disabled or out of PP.
            let mut usable = false;
            for i in 0..NUM_MOVES as u16 {
                let mv = self.r(r.wEnemyMonMoves + i);
                if mv == 0 {
                    break;
                }
                if self.r(r.wEnemyDisabledMove) == mv {
                    continue;
                }
                if self.r(r.wEnemyMonPP + i) & PP_MASK != 0 {
                    usable = true;
                    break;
                }
            }
            if !usable {
                self.w(r.wCurEnemyMove, STRUGGLE);
            } else if self.r(r.wBattleMode) == 1 {
                self.unsupported("a wild Pokémon's move");
                return;
            } else {
                skip_load = true;
            }
        }
        let _ = skip_load;
        self.set_enemy_turn();
        self.update_move_data();
        if !self.check_enemy_locked_in() {
            self.w(r.wEnemyCharging, 0);
        }
        let effect = self.r(r.wEnemyMoveStructEffect);
        if effect != EFFECT_FURY_CUTTER {
            self.w(r.wEnemyFuryCutterCount, 0);
        }
        if effect != EFFECT_RAGE {
            self.res(r.wEnemySubStatus4, SUBSTATUS_RAGE);
            self.w(r.wEnemyRageCounter, 0);
        }
        if effect != EFFECT_PROTECT && effect != EFFECT_ENDURE {
            self.w(r.wEnemyProtectCount, 0);
        }
    }

    /// `ResetVarsForSubstatusRage`.
    fn reset_vars_for_substatus_rage(&mut self) {
        let r = &self.e.ram;
        self.w(r.wEnemyFuryCutterCount, 0);
        self.w(r.wEnemyProtectCount, 0);
        self.w(r.wEnemyRageCounter, 0);
        self.res(r.wEnemySubStatus4, SUBSTATUS_RAGE);
    }

    /// `CheckEnemyLockedIn`.
    pub(crate) fn check_enemy_locked_in(&self) -> bool {
        let r = &self.e.ram;
        if self.bit(r.wEnemySubStatus4, SUBSTATUS_RECHARGE) {
            return true;
        }
        if self.r(r.wEnemySubStatus3) & (1 << SUBSTATUS_CHARGED | 1 << SUBSTATUS_RAMPAGE | 1 << SUBSTATUS_BIDE) != 0 {
            return true;
        }
        self.bit(r.wEnemySubStatus1, SUBSTATUS_ROLLOUT)
    }

    /// `DetermineMoveOrder`: true when the player goes first.
    fn determine_move_order(&mut self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wBattlePlayerAction) != 0 {
            return true;
        }
        let p = self.get_move_priority(self.r(r.wCurPlayerMove));
        let e = self.get_move_priority(self.r(r.wCurEnemyMove));
        if p != e {
            return p > e;
        }
        self.set_player_turn();
        let mine = self.get_user_item();
        let theirs = self.get_opponent_item();
        let (d, e) = (mine.effect, mine.param);
        let (b, c) = (theirs.effect, theirs.param);
        if d == HELD_QUICK_CLAW {
            if b == HELD_QUICK_CLAW {
                if self.battle_random("DetermineMoveOrder.both_quick_claw") < c {
                    return false;
                }
                if self.battle_random("DetermineMoveOrder.both_quick_claw") < e {
                    return true;
                }
            } else if self.battle_random("DetermineMoveOrder.player_quick_claw") < e {
                return true;
            }
        } else if b == HELD_QUICK_CLAW && self.battle_random("DetermineMoveOrder.enemy_quick_claw") < c {
            return false;
        }
        // .speed_check
        let mine = self.r16(r.wBattleMonSpeed);
        let theirs = self.r16(r.wEnemyMonSpeed);
        if mine != theirs {
            return mine > theirs;
        }
        self.battle_random("DetermineMoveOrder.speed_tie") < percent(50) + 1
    }

    /// `GetMovePriority`: Vital Throw 0; Protect and Endure 3, priority hits 2, Roar, Counter
    /// and Mirror Coat 0, the rest 1 (`MoveEffectPriorities`).
    fn get_move_priority(&self, mv: u8) -> u8 {
        if mv == VITAL_THROW {
            return 0;
        }
        let effect = self.move_attr(mv, MOVE_EFFECT);
        let t = self.e.romsym.MoveEffectPriorities;
        let mut p = t.addr;
        loop {
            let a = self.rom(t.bank, p);
            if a == effect {
                return self.rom(t.bank, p + 1);
            }
            p += 2;
            if a == 0xff {
                return BASE_PRIORITY;
            }
        }
    }

    /// `GetMoveEffect`: move `b`'s effect.
    pub(crate) fn get_move_effect(&mut self, b: u8) -> u8 {
        self.move_attr(b, MOVE_EFFECT)
    }

    /// `Battle_EnemyFirst`.
    fn battle_enemy_first(&mut self) {
        let r = &self.e.ram;
        self.set_enemy_turn();
        self.w(r.wEnemyGoesFirst, 1);
        let switched = self.ai_switch_or_try_item();
        if self.halted() {
            return;
        }
        if !switched {
            self.enemy_turn_end_opponent_protect_endure_destiny_bond();
            self.flush();
            if self.halted() || self.r(r.wForcedSwitch) != 0 {
                return;
            }
            if self.player_fainted() {
                return self.handle_player_mon_faint();
            }
            if self.enemy_fainted() {
                return self.handle_enemy_mon_faint();
            }
        }
        // .switch_item
        self.set_enemy_turn();
        if self.residual_damage() {
            return self.handle_enemy_mon_faint();
        }
        self.update_battle_huds_state();
        self.flush();
        if self.halted() {
            return;
        }
        self.player_turn_end_opponent_protect_endure_destiny_bond();
        self.flush();
        if self.halted() || self.r(r.wForcedSwitch) != 0 {
            return;
        }
        if self.enemy_fainted() {
            return self.handle_enemy_mon_faint();
        }
        if self.player_fainted() {
            return self.handle_player_mon_faint();
        }
        self.set_player_turn();
        if self.residual_damage() {
            return self.handle_player_mon_faint();
        }
        self.update_battle_huds_state();
        self.w(r.wBattlePlayerAction, 0);
    }

    /// `Battle_PlayerFirst`.
    fn battle_player_first(&mut self) {
        let r = &self.e.ram;
        self.w(r.wEnemyGoesFirst, 0);
        self.set_enemy_turn();
        let switched = self.ai_switch_or_try_item();
        if self.halted() {
            return;
        }
        self.player_turn_end_opponent_protect_endure_destiny_bond();
        self.flush();
        if self.halted() || self.r(r.wForcedSwitch) != 0 {
            return;
        }
        if self.enemy_fainted() {
            return self.handle_enemy_mon_faint();
        }
        if self.player_fainted() {
            return self.handle_player_mon_faint();
        }
        self.set_player_turn();
        if self.residual_damage() {
            return self.handle_player_mon_faint();
        }
        self.update_battle_huds_state();
        self.flush();
        if self.halted() {
            return;
        }
        if !switched {
            self.enemy_turn_end_opponent_protect_endure_destiny_bond();
            self.flush();
            if self.halted() || self.r(r.wForcedSwitch) != 0 {
                return;
            }
            if self.player_fainted() {
                return self.handle_player_mon_faint();
            }
            if self.enemy_fainted() {
                return self.handle_enemy_mon_faint();
            }
        }
        // .switched_or_used_item
        self.set_enemy_turn();
        if self.residual_damage() {
            return self.handle_enemy_mon_faint();
        }
        self.update_battle_huds_state();
        self.w(r.wBattlePlayerAction, 0);
    }

    fn player_turn_end_opponent_protect_endure_destiny_bond(&mut self) {
        self.set_player_turn();
        self.end_user_destiny_bond();
        self.do_player_turn();
        self.end_opponent_protect_endure_destiny_bond();
    }

    fn enemy_turn_end_opponent_protect_endure_destiny_bond(&mut self) {
        self.set_enemy_turn();
        self.end_user_destiny_bond();
        self.do_enemy_turn();
        self.end_opponent_protect_endure_destiny_bond();
    }

    fn end_opponent_protect_endure_destiny_bond(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        self.res(a, SUBSTATUS_PROTECT);
        self.res(a, SUBSTATUS_ENDURE);
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        self.res(a, SUBSTATUS_DESTINY_BOND);
    }

    fn end_user_destiny_bond(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS5);
        self.res(a, SUBSTATUS_DESTINY_BOND);
    }

    /// `HandleBetweenTurnEffects`.
    fn handle_between_turn_effects(&mut self) {
        // (Player then enemy: this side is never the link "external clock".)
        if self.check_faint_player_then_enemy() {
            return;
        }
        let steps: [fn(&mut Self); 4] = [Self::handle_future_sight, Self::handle_weather, Self::handle_wrap, Self::handle_perish_song];
        for step in steps {
            step(self);
            self.flush();
            if self.halted() || self.check_faint_player_then_enemy() {
                return;
            }
        }
        self.handle_leftovers();
        self.handle_mysteryberry();
        self.handle_defrost();
        self.handle_safeguard();
        self.handle_screens();
        self.handle_stat_boosting_held_items();
        self.handle_healing_items();
        self.update_battle_mon_in_party();
        self.handle_encore();
        self.flush();
    }

    /// `CheckFaint_PlayerThenEnemy`: true (carry) when the battle is over.
    fn check_faint_player_then_enemy(&mut self) -> bool {
        let r = &self.e.ram;
        if self.player_fainted() {
            self.handle_player_mon_faint();
            if self.halted() || self.r(r.wBattleEnded) != 0 {
                return true;
            }
        }
        if self.enemy_fainted() {
            self.handle_enemy_mon_faint();
            if self.halted() || self.r(r.wBattleEnded) != 0 {
                return true;
            }
        }
        self.halted()
    }

    /// `HandlePlayerMonFaint`: a solo run is over when its Pokémon faints. The controller stops
    /// the battle at the knockout; if it did not, this is as far as the port goes.
    pub(crate) fn handle_player_mon_faint(&mut self) {
        self.flush();
        if !self.halted() {
            self.unsupported("the player's Pokémon fainted with others left to send out");
        }
    }

    /// `HandleEncore`.
    fn handle_encore(&mut self) {
        let r = &self.e.ram;
        // .do_player
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_ENCORED) {
            let c = self.r(r.wPlayerEncoreCount).wrapping_sub(1);
            self.w(r.wPlayerEncoreCount, c);
            let pp = self.r(r.wBattleMonPP + self.r(r.wCurMoveNum) as u16) & PP_MASK;
            if c == 0 || pp == 0 {
                self.res(r.wPlayerSubStatus5, SUBSTATUS_ENCORED);
                self.set_enemy_turn();
                self.emit(Event::Changed);
            }
        }
        // .do_enemy
        if self.bit(r.wEnemySubStatus5, SUBSTATUS_ENCORED) {
            let c = self.r(r.wEnemyEncoreCount).wrapping_sub(1);
            self.w(r.wEnemyEncoreCount, c);
            let pp = self.r(r.wEnemyMonPP + self.r(r.wCurEnemyMoveNum) as u16) & PP_MASK;
            if c == 0 || pp == 0 {
                self.res(r.wEnemySubStatus5, SUBSTATUS_ENCORED);
                self.set_player_turn();
                self.emit(Event::Changed);
            }
        }
    }
}
