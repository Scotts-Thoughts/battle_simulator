//! `effect_commands.asm` up to `UpdateMoveData`: the turn checks, the damage pipeline (critical
//! hit, damage stats and formula, STAB and type matchups, the roll, accuracy, applying damage,
//! fainting) and the helpers every other command uses (held items, the substitute, move data).

use super::Command;
use crate::Battle;
use crate::consts::*;
use crate::home::percent;

pub(super) fn lookup(name: &str) -> Option<Command> {
    let f: Command = match name {
        "CheckTurn" | "BattleCommand_CheckTurn" => |b| b.check_turn(),
        "BattleCommand_CheckObedience" => |b| b.battle_command_check_obedience(),
        "BattleCommand_UsedMoveText" => |b| b.battle_command_used_move_text(),
        "BattleCommand_DoTurn" => |b| b.battle_command_do_turn(),
        "BattleCommand_Critical" => |b| b.battle_command_critical(),
        "BattleCommand_DamageStats" => |b| b.battle_command_damage_stats(),
        "BattleCommand_Stab" => |b| b.battle_command_stab(),
        "BattleCommand_DamageVariation" => |b| b.battle_command_damage_variation(),
        "BattleCommand_CheckHit" => |b| b.battle_command_check_hit(),
        "BattleCommand_EffectChance" => |b| b.battle_command_effect_chance(),
        "BattleCommand_LowerSub" => |b| b.battle_command_lower_sub(),
        "BattleCommand_RaiseSub" => |b| b.battle_command_raise_sub(),
        "BattleCommand_MoveAnim" => |b| b.battle_command_move_anim(),
        "BattleCommand_MoveAnimNoSub" => |b| b.battle_command_move_anim_no_sub(),
        "BattleCommand_StatUpAnim" => |b| b.battle_command_stat_up_anim(),
        "BattleCommand_StatDownAnim" => |b| b.battle_command_stat_down_anim(),
        "BattleCommand_SwitchTurn" => |b| b.battle_command_switch_turn(),
        "BattleCommand_FailureText" => |b| b.battle_command_failure_text(),
        "BattleCommand_ApplyDamage" => |b| b.battle_command_apply_damage(),
        "BattleCommand_BideFailText" => |b| b.battle_command_bide_fail_text(),
        "BattleCommand_CriticalText" => |b| b.battle_command_critical_text(),
        "BattleCommand_StartLoop" => |b| b.battle_command_start_loop(),
        "BattleCommand_SuperEffectiveLoopText" => |b| b.battle_command_super_effective_loop_text(),
        "BattleCommand_SuperEffectiveText" => |b| b.battle_command_super_effective_text(),
        "BattleCommand_CheckFaint" => |b| b.battle_command_check_faint(),
        "BattleCommand_BuildOpponentRage" => |b| b.battle_command_build_opponent_rage(),
        "BattleCommand_RageDamage" => |b| b.battle_command_rage_damage(),
        "BattleCommand_DamageCalc" => |b| b.battle_command_damage_calc(),
        "BattleCommand_ClearMissDamage" => |b| b.battle_command_clear_miss_damage(),
        "BattleCommand_ConstantDamage" => |b| b.battle_command_constant_damage(),
        "BattleCommand_ResetTypeMatchup" => |b| b.battle_command_reset_type_matchup(),
        "BattleCommand_MoveDelay" => |b| b.battle_command_move_delay(),
        "BattleCommand_ClearText" => |b| b.battle_command_clear_text(),
        "BattleCommand_Curl" => |b| b.battle_command_curl(),
        "BattleCommand_RaiseSubNoAnim" => |b| b.battle_command_raise_sub_no_anim(),
        "BattleCommand_LowerSubNoAnim" => |b| b.battle_command_lower_sub_no_anim(),
        "BattleCommand_FalseSwipe" => |b| b.battle_command_false_swipe_cmd(),
        _ => return None,
    };
    Some(f)
}

/// Held item effect and parameter (`GetItemHeldEffect`'s b and c), and where the item byte is.
#[derive(Copy, Clone, Debug)]
pub(crate) struct HeldItem {
    pub at: u16,
    pub effect: u8,
    pub param: u8,
}

impl Battle<'_> {
    // --- CheckTurn ----------------------------------------------------------------------------

    /// `CheckTurn`: recharge, sleep, freeze, flinch, Disable wearing off, confusion,
    /// attraction, a disabled move, paralysis. Ends the turn (`EndTurn`) when the user cannot
    /// move.
    pub(crate) fn check_turn(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_MOVE) == 0xff {
            return self.end_turn();
        }
        for a in [r.wAttackMissed, r.wEffectFailed, r.wBattleAnimParam, r.wAlreadyDisobeyed, r.wAlreadyFailed, r.wSomeoneIsRampaging] {
            self.w(a, 0);
        }
        self.w(r.wTypeModifier, EFFECTIVE);
        if self.player_turn() { self.check_player_turn() } else { self.check_enemy_turn() }
    }

    fn check_player_turn(&mut self) {
        let r = &self.e.ram;
        if self.bit(r.wPlayerSubStatus4, SUBSTATUS_RECHARGE) {
            self.res(r.wPlayerSubStatus4, SUBSTATUS_RECHARGE);
            self.cant_move();
            return self.end_turn();
        }
        let status = self.r(r.wBattleMonStatus);
        if status & SLP_MASK != 0 {
            let s = status.wrapping_sub(1);
            self.w(r.wBattleMonStatus, s);
            if s & SLP_MASK == 0 {
                // .woke_up
                self.cant_move();
                self.update_battle_mon_in_party();
                self.res(r.wPlayerSubStatus1, SUBSTATUS_NIGHTMARE);
                self.emit(crate::Event::Changed);
            } else {
                self.w(r.wNumHits, 0);
                let mv = self.r(r.wCurPlayerMove);
                if mv != SNORE && mv != SLEEP_TALK {
                    self.cant_move();
                    return self.end_turn();
                }
            }
        }
        if self.bit(r.wBattleMonStatus, FRZ) {
            let mv = self.r(r.wCurPlayerMove);
            if mv != FLAME_WHEEL && mv != SACRED_FIRE {
                self.cant_move();
                return self.end_turn();
            }
        }
        if self.bit(r.wPlayerSubStatus3, SUBSTATUS_FLINCHED) {
            self.res(r.wPlayerSubStatus3, SUBSTATUS_FLINCHED);
            self.cant_move();
            return self.end_turn();
        }
        let d = self.r(r.wPlayerDisableCount);
        if d != 0 {
            let d = d - 1;
            self.w(r.wPlayerDisableCount, d);
            if d & 0xf == 0 {
                self.w(r.wPlayerDisableCount, 0);
                self.w(r.wDisabledMove, 0);
            }
        }
        if self.bit(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED) {
            let c = self.r(r.wPlayerConfuseCount).wrapping_sub(1);
            self.w(r.wPlayerConfuseCount, c);
            if c == 0 {
                self.res(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED);
                self.emit(crate::Event::Changed);
            } else {
                self.w(r.wNumHits, 0);
                if self.battle_random("CheckTurn.confused") < percent(50) + 1 {
                    let s = self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_CONFUSED);
                    self.w(r.wPlayerSubStatus3, s);
                    self.hit_confusion();
                    self.cant_move();
                    return self.end_turn();
                }
            }
        }
        if self.bit(r.wPlayerSubStatus1, SUBSTATUS_IN_LOVE) {
            self.w(r.wNumHits, 0);
            if self.battle_random("CheckTurn.in_love") >= percent(50) + 1 {
                self.cant_move();
                return self.end_turn();
            }
        }
        let disabled = self.r(r.wDisabledMove);
        if disabled != 0 && disabled == self.r(r.wCurPlayerMove) {
            self.move_disabled();
            self.cant_move();
            return self.end_turn();
        }
        if !self.bit(r.wBattleMonStatus, PAR) {
            return;
        }
        if self.battle_random("CheckTurn.paralyzed") >= percent(25) {
            return;
        }
        self.cant_move();
        self.end_turn();
    }

    fn check_enemy_turn(&mut self) {
        let r = &self.e.ram;
        if self.bit(r.wEnemySubStatus4, SUBSTATUS_RECHARGE) {
            self.res(r.wEnemySubStatus4, SUBSTATUS_RECHARGE);
            self.cant_move();
            return self.end_turn();
        }
        let status = self.r(r.wEnemyMonStatus);
        if status & SLP_MASK != 0 {
            let s = status.wrapping_sub(1);
            self.w(r.wEnemyMonStatus, s);
            // (`and a`, not `and SLP_MASK`: the enemy wakes only when the whole byte is 0.)
            if s == 0 {
                self.cant_move();
                self.update_enemy_mon_in_party();
                self.res(r.wEnemySubStatus1, SUBSTATUS_NIGHTMARE);
                self.emit(crate::Event::Changed);
            } else {
                self.w(r.wNumHits, 0);
                let mv = self.r(r.wCurEnemyMove);
                if mv != SNORE && mv != SLEEP_TALK {
                    self.cant_move();
                    return self.end_turn();
                }
            }
        }
        if self.bit(r.wEnemyMonStatus, FRZ) {
            let mv = self.r(r.wCurEnemyMove);
            if mv != FLAME_WHEEL && mv != SACRED_FIRE {
                self.cant_move();
                return self.end_turn();
            }
        }
        if self.bit(r.wEnemySubStatus3, SUBSTATUS_FLINCHED) {
            self.res(r.wEnemySubStatus3, SUBSTATUS_FLINCHED);
            self.cant_move();
            return self.end_turn();
        }
        let d = self.r(r.wEnemyDisableCount);
        if d != 0 {
            let d = d - 1;
            self.w(r.wEnemyDisableCount, d);
            if d & 0xf == 0 {
                self.w(r.wEnemyDisableCount, 0);
                self.w(r.wEnemyDisabledMove, 0);
            }
        }
        if self.bit(r.wEnemySubStatus3, SUBSTATUS_CONFUSED) {
            let c = self.r(r.wEnemyConfuseCount).wrapping_sub(1);
            self.w(r.wEnemyConfuseCount, c);
            if c == 0 {
                self.res(r.wEnemySubStatus3, SUBSTATUS_CONFUSED);
                self.emit(crate::Event::Changed);
            } else {
                self.w(r.wNumHits, 0);
                if self.battle_random("CheckEnemyTurn.confused") < percent(50) + 1 {
                    let s = self.r(r.wEnemySubStatus3) & (1 << SUBSTATUS_CONFUSED);
                    self.w(r.wEnemySubStatus3, s);
                    // Unlike the player's (HitConfusion), wCriticalHit is not cleared here.
                    self.hit_self_in_confusion();
                    self.battle_command_damage_calc();
                    self.battle_command_lower_sub();
                    self.w(r.wNumHits, 0);
                    self.do_enemy_damage(true);
                    self.battle_command_raise_sub();
                    self.cant_move();
                    return self.end_turn();
                }
            }
        }
        if self.bit(r.wEnemySubStatus1, SUBSTATUS_IN_LOVE) {
            self.w(r.wNumHits, 0);
            if self.battle_random("CheckEnemyTurn.in_love") >= percent(50) + 1 {
                self.cant_move();
                return self.end_turn();
            }
        }
        let disabled = self.r(r.wEnemyDisabledMove);
        if disabled != 0 && disabled == self.r(r.wCurEnemyMove) {
            self.move_disabled();
            self.cant_move();
            return self.end_turn();
        }
        if !self.bit(r.wEnemyMonStatus, PAR) {
            return;
        }
        if self.battle_random("CheckEnemyTurn.paralyzed") >= percent(25) {
            return;
        }
        self.cant_move();
        self.end_turn();
    }

    /// `CantMove`: end Rollout, Bide, rampages and charging; reset Fury Cutter; bring a user
    /// back from Fly or Dig.
    pub(crate) fn cant_move(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        self.res(a, SUBSTATUS_ROLLOUT);
        let a3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        let v = self.r(a3) & !(1 << SUBSTATUS_BIDE | 1 << SUBSTATUS_RAMPAGE | 1 << SUBSTATUS_CHARGED);
        self.w(a3, v);
        self.reset_fury_cutter_count();
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        if anim == FLY || anim == DIG {
            self.res(a3, SUBSTATUS_UNDERGROUND);
            self.res(a3, SUBSTATUS_FLYING);
            self.appear_user_raise_sub();
        }
    }

    /// `OpponentCantMove`.
    pub(crate) fn opponent_cant_move(&mut self) {
        self.switch_turn();
        self.cant_move();
        self.switch_turn();
    }

    /// `EndTurn`.
    pub(crate) fn end_turn(&mut self) {
        let r = &self.e.ram;
        self.w(r.wTurnEnded, 1);
        self.reset_damage();
    }

    /// `ResetDamage`.
    pub(crate) fn reset_damage(&mut self) {
        let a = self.e.ram.wCurDamage;
        self.w16(a, 0);
    }

    /// `MoveDisabled`.
    fn move_disabled(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.res(a, SUBSTATUS_CHARGED);
        let mv = self.var(BATTLE_VARS_MOVE);
        let n = self.e.ram.wNamedObjectIndex;
        self.w(n, mv);
    }

    /// `HitConfusion` (the player's).
    pub(crate) fn hit_confusion(&mut self) {
        let r = &self.e.ram;
        self.w(r.wCriticalHit, 0);
        self.hit_self_in_confusion();
        self.battle_command_damage_calc();
        self.battle_command_lower_sub();
        self.w(r.wNumHits, 0);
        self.do_player_damage(true);
        self.battle_command_raise_sub();
    }

    /// `ResetFuryCutterCount`.
    pub(crate) fn reset_fury_cutter_count(&mut self) {
        let r = &self.e.ram;
        let a = self.user(r.wPlayerFuryCutterCount, r.wEnemyFuryCutterCount);
        self.w(a, 0);
    }

    /// `AppearUserRaiseSub`, `AppearUserLowerSub`, `DisappearUser`: pictures only.
    pub(crate) fn appear_user_raise_sub(&mut self) {}

    pub(crate) fn appear_user_lower_sub(&mut self) {}

    // --- obedience, used move, PP ---------------------------------------------------------------

    fn battle_command_check_obedience(&mut self) {
        let r = &self.e.ram;
        if !self.player_turn() || self.check_user_is_charging() || self.r(r.wAlreadyDisobeyed) != 0 {
            return;
        }
        self.w(r.wAlreadyDisobeyed, 0);
        if self.r(r.wLinkMode) != 0 || self.r(r.wInBattleTowerBattle) != 0 {
            return;
        }
        let id = self.battle_party_attr(MON_ID);
        if self.r(id) == self.r(r.wPlayerID) && self.r(id + 1) == self.r(r.wPlayerID + 1) {
            return;
        }
        let badges = self.r(r.wJohtoBadges);
        let c = if badges & (1 << RISINGBADGE) != 0 {
            MAX_LEVEL + 1
        } else if badges & (1 << STORMBADGE) != 0 {
            70
        } else if badges & (1 << FOGBADGE) != 0 {
            50
        } else if badges & (1 << HIVEBADGE) != 0 {
            30
        } else {
            10
        };
        let d = self.r(r.wBattleMonLevel);
        if c >= d {
            return;
        }
        // A traded Pokémon above the obedience level: the disobedience paths (napping, loafing,
        // another move, hurting itself) are not ported yet.
        self.unsupported("a traded Pokémon above its obedience level (disobedience)");
    }

    /// `BattleCommand_UsedMoveText`. The text itself is not printed, but `UsedMoveText`'s
    /// `text_asm` records the move: the player's goes in `wPlayerUsedMoves` (what the AI knows
    /// of the player's moves), and the user's last move and last counter move are set unless it
    /// is charging.
    fn battle_command_used_move_text(&mut self) {
        let r = &self.e.ram;
        if self.player_turn() {
            let anim = self.r(r.wPlayerMoveStruct + MOVE_ANIM as u16);
            self.update_used_moves(anim);
        }
        let last = self.var_addr(BATTLE_VARS_LAST_MOVE);
        let counter = self.var_addr(BATTLE_VARS_LAST_COUNTER_MOVE);
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        if !self.check_user_is_charging() {
            self.w(counter, anim);
            self.w(last, anim);
        }
    }

    /// `UpdateUsedMoves`: add move `b` to `wPlayerUsedMoves` unless it is there; a full list
    /// drops its first move.
    fn update_used_moves(&mut self, b: u8) {
        let list = self.e.ram.wPlayerUsedMoves;
        for i in 0..NUM_MOVES as u16 {
            let m = self.r(list + i);
            if m == 0 {
                self.w(list + i, b);
                return;
            }
            if m == b {
                return;
            }
        }
        self.copy(list + 1, list, 3);
        self.w(list + 3, b);
    }

    /// `CheckUserIsCharging`.
    pub(crate) fn check_user_is_charging(&self) -> bool {
        let r = &self.e.ram;
        self.r(self.user(r.wPlayerCharging, r.wEnemyCharging)) != 0
    }

    /// `BattleCommand_DoTurn`: count the turn and use up a PP.
    fn battle_command_do_turn(&mut self) {
        let r = &self.e.ram;
        if self.check_user_is_charging() {
            return;
        }
        let (pp, sub3, turns) = if self.player_turn() {
            (r.wBattleMonPP, r.wPlayerSubStatus3, r.wPlayerTurnsTaken)
        } else {
            (r.wEnemyMonPP, r.wEnemySubStatus3, r.wEnemyTurnsTaken)
        };
        let t = self.r(turns).wrapping_add(1);
        self.w(turns, t);
        if self.var(BATTLE_VARS_MOVE) == STRUGGLE {
            return;
        }
        if self.r(sub3) & (1 << SUBSTATUS_IN_LOOP | 1 << SUBSTATUS_RAMPAGE | 1 << SUBSTATUS_BIDE) != 0 {
            return;
        }
        if self.consume_pp(pp) {
            return self.end_move_effect();
        }
        // SubStatus5
        if self.bit(sub3 + 2, SUBSTATUS_TRANSFORMED) {
            return;
        }
        let party_pp = if self.player_turn() {
            r.wPartyMon1PP + self.r(r.wCurBattleMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
        } else {
            if self.r(r.wBattleMode) == 1 {
                self.unsupported("a wild battle's PP");
                return;
            }
            r.wOTPartyMon1PP + self.r(r.wCurOTMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
        };
        if self.check_mimic_used() {
            return;
        }
        self.consume_pp(party_pp);
    }

    /// `BattleCommand_DoTurn.consume_pp`: one PP off the move at `base` + the move number.
    /// True when it had none left (`.out_of_pp`, b = 1).
    fn consume_pp(&mut self, base: u16) -> bool {
        let r = &self.e.ram;
        let n = self.r(self.user(r.wCurMoveNum, r.wCurEnemyMoveNum));
        let at = base + n as u16;
        let v = self.r(at);
        if v & PP_MASK == 0 {
            self.battle_command_move_delay();
            return true;
        }
        self.w(at, v - 1);
        false
    }

    /// `CheckMimicUsed`: true (carry) when the move in this slot of the party struct is Mimic but
    /// the move being used is not (the slot holds a copied move: no party PP is used).
    fn check_mimic_used(&self) -> bool {
        let r = &self.e.ram;
        let n = self.r(self.user(r.wCurMoveNum, r.wCurEnemyMoveNum));
        let moves = self.user_party_attr(MON_MOVES);
        if self.var(BATTLE_VARS_MOVE) == MIMIC {
            return false;
        }
        self.r(moves + n as u16) == MIMIC
    }

    // --- critical hits --------------------------------------------------------------------------

    fn battle_command_critical(&mut self) {
        let r = &self.e.ram;
        self.w(r.wCriticalHit, 0);
        if self.var(BATTLE_VARS_MOVE_POWER) == 0 {
            return;
        }
        let (item, species) = if self.player_turn() {
            (self.r(r.wBattleMonItem), self.r(r.wBattleMonSpecies))
        } else {
            (self.r(r.wEnemyMonItem), self.r(r.wEnemyMonSpecies))
        };
        let mut c: u8 = 0;
        let special = (species == CHANSEY && item == LUCKY_PUNCH) || (species == FARFETCH_D && item == STICK);
        if special {
            c = 2;
        } else {
            // A Chansey or Farfetch'd without its item skips straight to Focus Energy, as here.
            if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_FOCUS_ENERGY) != 0 {
                c += 1;
            }
            let anim = self.var(BATTLE_VARS_MOVE_ANIM);
            if self.in_rom_array(self.e.romsym.CriticalHitMoves, 1, anim) {
                c += 2;
            }
            if self.get_user_item().effect == HELD_CRITICAL_UP {
                c += 1;
            }
        }
        let t = self.e.romsym.CriticalHitChances;
        let chance = self.rom(t.bank, t.addr + c as u16);
        if self.battle_random("BattleCommand_Critical") < chance {
            self.w(r.wCriticalHit, 1);
        }
    }

    /// `IsInArray` over a ROM table of `stride`-byte entries ending in -1: is `v` a first byte?
    pub(crate) fn in_rom_array(&self, table: crystal::Sym, stride: u16, v: u8) -> bool {
        let mut p = table.addr;
        loop {
            let b = self.rom(table.bank, p);
            if b == 0xff {
                return false;
            }
            if b == v {
                return true;
            }
            p += stride;
        }
    }

    // --- held items -----------------------------------------------------------------------------

    /// `GetItemHeldEffect`: the held effect and parameter of item `id`.
    pub(crate) fn item_held_effect(&self, id: u8) -> (u8, u8) {
        if id == 0 {
            return (0, 0);
        }
        let t = self.e.romsym.ItemAttributes;
        let at = t.addr + (id as u16 - 1) * ITEMATTR_STRUCT_LENGTH as u16 + ITEMATTR_EFFECT as u16;
        (self.rom(t.bank, at), self.rom(t.bank, at + 1))
    }

    /// `GetUserItem`.
    pub(crate) fn get_user_item(&self) -> HeldItem {
        let r = &self.e.ram;
        let at = self.user(r.wBattleMonItem, r.wEnemyMonItem);
        let (effect, param) = self.item_held_effect(self.r(at));
        // (With no item, GetItemHeldEffect returns at once: b = 0 and c unchanged; c is then
        // whatever it held, which callers only read for an effect they matched.)
        HeldItem { at, effect, param }
    }

    /// `GetOpponentItem`.
    pub(crate) fn get_opponent_item(&self) -> HeldItem {
        let r = &self.e.ram;
        let at = self.opp(r.wBattleMonItem, r.wEnemyMonItem);
        let (effect, param) = self.item_held_effect(self.r(at));
        HeldItem { at, effect, param }
    }

    /// `CheckSubstituteOpp`: the opponent is behind a substitute.
    pub(crate) fn check_substitute_opp(&self) -> bool {
        self.var(BATTLE_VARS_SUBSTATUS4_OPP) & (1 << SUBSTATUS_SUBSTITUTE) != 0
    }

    // --- damage stats ---------------------------------------------------------------------------

    /// `BattleCommand_DamageStats`: power, level, attack and defense into d, e, b, c.
    pub(crate) fn battle_command_damage_stats(&mut self) {
        let _ = if self.player_turn() { self.player_attack_damage() } else { self.enemy_attack_damage() };
    }

    /// `PlayerAttackDamage`. Returns false (z) for a move with no power.
    pub(crate) fn player_attack_damage(&mut self) -> bool {
        let r = &self.e.ram;
        self.attack_damage(
            r.wPlayerMoveStructPower,
            [r.wEnemyMonDefense, r.wEnemyMonSpclDef],
            r.wEnemyScreens,
            [r.wBattleMonAttack, r.wBattleMonSpclAtk],
            [r.wEnemyDefense, r.wEnemySpDef],
            [r.wPlayerAttack, r.wPlayerSpAtk],
            r.wBattleMonLevel,
        )
    }

    /// `EnemyAttackDamage`.
    pub(crate) fn enemy_attack_damage(&mut self) -> bool {
        let r = &self.e.ram;
        self.attack_damage(
            r.wEnemyMoveStructPower,
            [r.wBattleMonDefense, r.wBattleMonSpclDef],
            r.wPlayerScreens,
            [r.wEnemyMonAttack, r.wEnemyMonSpclAtk],
            [r.wPlayerDefense, r.wPlayerSpDef],
            [r.wEnemyAttack, r.wEnemySpAtk],
            r.wEnemyMonLevel,
        )
    }

    /// The body of both: `[physical, special]` addresses for the defender's battle stat, the
    /// attacker's battle stat, and the unboosted pair used on a critical hit.
    #[allow(clippy::too_many_arguments)]
    fn attack_damage(&mut self, power: u16, def: [u16; 2], screens: u16, atk: [u16; 2], raw_def: [u16; 2], raw_atk: [u16; 2], level: u16) -> bool {
        self.reset_damage();
        let d = self.r(power);
        self.regs.d = d;
        if d == 0 {
            return false;
        }
        let special = self.r(power + 1) >= SPECIAL;
        let i = special as usize;
        let mut bc = self.r16(def[i]);
        let screen = if special { SCREENS_LIGHT_SCREEN } else { SCREENS_REFLECT };
        if self.bit(screens, screen) {
            bc <<= 1;
        }
        let mut hl_at = atk[i];
        if !self.check_damage_stats_critical() {
            bc = self.r16(raw_def[i]);
            hl_at = raw_atk[i];
        }
        let hl = if special { self.light_ball_boost(hl_at) } else { self.thick_club_boost(hl_at) };
        let (b, c) = self.truncate_hl_bc(hl, bc);
        self.regs.b = b;
        self.regs.c = c;
        self.regs.e = self.r(level);
        self.ditto_metal_powder();
        true
    }

    /// `TruncateHL_BC`: quarter both until they fit in a byte; returns (b = hl, c = bc).
    pub(crate) fn truncate_hl_bc(&self, mut hl: u16, mut bc: u16) -> (u8, u8) {
        loop {
            if (hl >> 8) | (bc >> 8) == 0 {
                break;
            }
            bc >>= 2;
            if bc == 0 {
                bc = 1;
            }
            hl >>= 2;
            if hl == 0 {
                hl = 1;
            }
            // (The link-colosseum check sits here; never a link battle.)
            if (hl >> 8) | (bc >> 8) == 0 {
                break;
            }
        }
        (hl as u8, bc as u8)
    }

    /// `CheckDamageStatsCritical`: true (carry) when the boosted stats are used.
    fn check_damage_stats_critical(&self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wCriticalHit) == 0 {
            return true;
        }
        let (b, a) = if self.player_turn() {
            if self.r(r.wPlayerMoveStructType) >= SPECIAL {
                (self.r(r.wPlayerSAtkLevel), self.r(r.wEnemySDefLevel))
            } else {
                (self.r(r.wPlayerAtkLevel), self.r(r.wEnemyDefLevel))
            }
        } else if self.r(r.wEnemyMoveStructType) >= SPECIAL {
            (self.r(r.wEnemySAtkLevel), self.r(r.wPlayerSDefLevel))
        } else {
            (self.r(r.wEnemyAtkLevel), self.r(r.wPlayerDefLevel))
        };
        a < b
    }

    fn thick_club_boost(&self, at: u16) -> u16 {
        self.species_item_boost(at, CUBONE, MAROWAK, THICK_CLUB)
    }

    fn light_ball_boost(&self, at: u16) -> u16 {
        self.species_item_boost(at, PIKACHU, PIKACHU, LIGHT_BALL)
    }

    /// `SpeciesItemBoost`: the stat at `at`, doubled (16-bit) for species `b` or `c` holding `d`.
    fn species_item_boost(&self, at: u16, b: u8, c: u8, d: u8) -> u16 {
        let hl = self.r16(at);
        let species = if self.player_turn() {
            self.r(self.battle_party_attr(MON_SPECIES))
        } else {
            self.r(self.e.ram.wTempEnemyMonSpecies)
        };
        if species != b && species != c {
            return hl;
        }
        if self.r(self.get_user_item().at) != d {
            return hl;
        }
        hl << 1
    }

    /// `DittoMetalPowder`: on c (the defense) and b, with the regs.
    fn ditto_metal_powder(&mut self) {
        let r = &self.e.ram;
        let species = if self.player_turn() {
            self.r(r.wTempEnemyMonSpecies)
        } else {
            self.r(self.battle_party_attr(MON_SPECIES))
        };
        if species != DITTO {
            return;
        }
        if self.r(self.get_opponent_item().at) != METAL_POWDER {
            return;
        }
        let c = self.regs.c;
        let sum = (c >> 1) as u16 + c as u16;
        if sum <= 0xff {
            self.regs.c = sum as u8;
            return;
        }
        let mut b = self.regs.b >> 1;
        if b == 0 {
            b = 1;
        }
        self.regs.b = b;
        self.regs.c = 0x80 | ((sum as u8) >> 1);
    }

    /// `HitSelfInConfusion`: a 40-power typeless hit on the user's own Defense.
    pub(crate) fn hit_self_in_confusion(&mut self) {
        let r = &self.e.ram;
        self.reset_damage();
        let (def, screens, level) = if self.player_turn() {
            (r.wBattleMonDefense, r.wPlayerScreens, r.wBattleMonLevel)
        } else {
            (r.wEnemyMonDefense, r.wEnemyScreens, r.wEnemyMonLevel)
        };
        let mut bc = self.r16(def);
        if self.bit(screens, SCREENS_REFLECT) {
            bc <<= 1;
        }
        // The Attack stat is the word just before Defense.
        let hl = self.r16(def - 2);
        let (b, c) = self.truncate_hl_bc(hl, bc);
        self.regs.b = b;
        self.regs.c = c;
        self.regs.d = 40;
        self.regs.e = self.r(level);
    }

    /// `BattleCommand_DamageCalc`: the formula, from d (power), e (level), b (attack), c (defense).
    pub(crate) fn battle_command_damage_calc(&mut self) {
        let r = &self.e.ram;
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let (b, mut c, d, e) = (self.regs.b, self.regs.c, self.regs.d, self.regs.e);
        if effect == EFFECT_SELFDESTRUCT {
            c >>= 1;
            if c == 0 {
                c = 1;
            }
        }
        if effect != EFFECT_MULTI_HIT && effect != EFFECT_CONVERSION && d == 0 {
            return;
        }
        if c == 0 {
            c = 1;
        }
        let dd = r.hDividend;
        self.w(dd, 0);
        self.w(dd + 1, 0);
        self.w(dd + 2, 0);
        let (lv2, carry) = e.overflowing_add(e);
        if carry {
            self.w(dd + 2, 1);
        }
        self.w(dd + 3, lv2);
        self.w(dd + 4, 5);
        self.divide(4);
        let q3 = self.r(dd + 3).wrapping_add(2);
        self.w(dd + 3, q3);
        self.w(dd + 4, d);
        self.multiply();
        self.w(dd + 4, b);
        self.multiply();
        self.w(dd + 4, c);
        self.divide(4);
        self.w(dd + 4, 50);
        self.divide(4);

        let item = self.get_user_item();
        if item.effect != 0 {
            let t = self.e.romsym.TypeBoostItems;
            let mut p = t.addr;
            loop {
                let eff = self.rom(t.bank, p);
                if eff == 0xff {
                    break;
                }
                let kind = self.rom(t.bank, p + 1);
                p += 2;
                if eff != item.effect {
                    continue;
                }
                if self.var(BATTLE_VARS_MOVE_TYPE) == kind {
                    self.w(r.hMultiplier, item.param.wrapping_add(100));
                    self.multiply();
                    self.w(r.hDivisor, 100);
                    self.divide(4);
                }
                break;
            }
        }

        // .CriticalMultiplier
        let q = r.hQuotient;
        if self.r(r.wCriticalHit) != 0 {
            let v = self.r16(q + 2) as u32 * 2;
            if v > 0xffff {
                self.w16(q + 2, 0xffff);
            } else {
                self.w16(q + 2, v as u16);
            }
        }

        // Add to wCurDamage, capped at 997, then add 2 (capping at 999).
        const DAMAGE_CAP: u16 = 997;
        let cd = r.wCurDamage;
        let (q3, c1) = self.r(q + 3).overflowing_add(self.r(cd));
        self.w(q + 3, q3);
        let mut cap = false;
        if c1 {
            let q2 = self.r(q + 2).wrapping_add(1);
            self.w(q + 2, q2);
            if q2 == 0 {
                cap = true;
            }
        }
        if !cap {
            if self.r(q + 1) != 0 {
                cap = true;
            } else {
                let q2 = self.r(q + 2);
                let hi = ((DAMAGE_CAP + 1) >> 8) as u8;
                let lo = (DAMAGE_CAP + 1) as u8;
                if q2 >= hi && (q2 >= hi + 1 || self.r(q + 3) >= lo) {
                    cap = true;
                }
            }
        }
        if !cap {
            // .dont_cap_2: wCurDamage += hQuotient[2..4]
            let (lo, c2) = self.r(q + 3).overflowing_add(self.r(cd + 1));
            self.w(cd + 1, lo);
            let s = self.r(q + 2) as u16 + self.r(cd) as u16 + c2 as u16;
            self.w(cd, s as u8);
            if s > 0xff {
                cap = true;
            } else {
                let hi = ((DAMAGE_CAP + 1) >> 8) as u8;
                let lo = (DAMAGE_CAP + 1) as u8;
                let h = s as u8;
                if h >= hi && (h >= hi + 1 || self.r(cd + 1) >= lo) {
                    cap = true;
                }
            }
        }
        if cap {
            self.w16(cd, DAMAGE_CAP);
        }
        let (lo, c3) = self.r(cd + 1).overflowing_add(2);
        self.w(cd + 1, lo);
        if c3 {
            let h = self.r(cd).wrapping_add(1);
            self.w(cd, h);
        }
    }

    /// `BattleCommand_ConstantDamage`: level damage, Psywave, Super Fang, Reversal and the rest
    /// of the fixed-damage moves.
    fn battle_command_constant_damage(&mut self) {
        let r = &self.e.ram;
        let level = self.r(self.user(r.wBattleMonLevel, r.wEnemyMonLevel));
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let (hi, lo) = if effect == EFFECT_LEVEL_DAMAGE {
            (0, level)
        } else if effect == EFFECT_PSYWAVE {
            let b = (level >> 1).wrapping_add(level);
            let v = loop {
                let a = self.battle_random("BattleCommand_ConstantDamage.psywave");
                if a != 0 && a < b {
                    break a;
                }
            };
            (0, v)
        } else if effect == EFFECT_SUPER_FANG {
            let hp = self.r16(self.opp(r.wBattleMonHP, r.wEnemyMonHP)) >> 1;
            let (hi, lo) = ((hp >> 8) as u8, hp as u8);
            if hi == 0 && lo == 0 { (0, 1) } else { (hi, lo) }
        } else if effect == EFFECT_REVERSAL {
            return self.reversal();
        } else {
            (0, self.var(BATTLE_VARS_MOVE_POWER))
        };
        self.w(r.wCurDamage, hi);
        self.w(r.wCurDamage + 1, lo);
    }

    /// `BattleCommand_ConstantDamage.reversal`: Flail and Reversal's power from the HP left.
    fn reversal(&mut self) {
        let r = &self.e.ram;
        let hp = self.user(r.wBattleMonHP, r.wEnemyMonHP);
        self.w(r.hDividend, 0);
        self.w(r.hMultiplicand, 0);
        self.w(r.hMultiplicand + 1, self.r(hp));
        self.w(r.hMultiplicand + 2, self.r(hp + 1));
        self.w(r.hMultiplier, 48);
        self.multiply();
        let mut b = self.r(hp + 2);
        let max_lo = self.r(hp + 3);
        self.w(r.hDivisor, max_lo);
        if b != 0 {
            // hProduct + 4 is hDivisor (= the max HP's low byte just written).
            let mut a = self.r(r.hProduct + 4);
            // srl b / rr a twice
            a = (a >> 1) | ((b & 1) << 7);
            b >>= 1;
            a = (a >> 1) | ((b & 1) << 7);
            self.w(r.hDivisor, a);
            let mut b2 = self.r(r.hProduct + 2);
            let mut a2 = self.r(r.hProduct + 3);
            a2 = (a2 >> 1) | ((b2 & 1) << 7);
            b2 >>= 1;
            a2 = (a2 >> 1) | ((b2 & 1) << 7);
            b2 >>= 1;
            self.w(r.hDividend + 3, a2);
            self.w(r.hDividend + 2, b2);
        }
        self.divide(4);
        let q = self.r(r.hQuotient + 3);
        let t = self.e.romsym.FlailReversalPower;
        let mut p = t.addr;
        while self.rom(t.bank, p) < q {
            p += 2;
        }
        let power = self.rom(t.bank, p + 1);
        let at = self.user(r.wPlayerMoveStructPower, r.wEnemyMoveStructPower);
        self.w(at, power);
        let _ = if self.player_turn() { self.player_attack_damage() } else { self.enemy_attack_damage() };
        self.battle_command_damage_calc();
        self.w(at, 1);
    }

    // --- STAB, type matchups, the roll ------------------------------------------------------------

    fn battle_command_stab(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_MOVE_ANIM) == STRUGGLE {
            return;
        }
        let (b, c, d, e) = if self.player_turn() {
            (self.r(r.wBattleMonType1), self.r(r.wBattleMonType2), self.r(r.wEnemyMonType1), self.r(r.wEnemyMonType2))
        } else {
            (self.r(r.wEnemyMonType1), self.r(r.wEnemyMonType2), self.r(r.wBattleMonType1), self.r(r.wBattleMonType2))
        };
        let t = self.var(BATTLE_VARS_MOVE_TYPE);
        self.w(r.wCurType, t);
        self.do_weather_modifiers();
        self.do_badge_type_boosts();
        let cur = self.r(r.wCurType);
        if cur == b || cur == c {
            let dmg = self.r16(r.wCurDamage);
            self.w16(r.wCurDamage, dmg.wrapping_add(dmg >> 1));
            self.set(r.wTypeModifier, 7);
        }
        let kind = self.var(BATTLE_VARS_MOVE_TYPE);
        let tm = self.e.romsym.TypeMatchups;
        let mut p = tm.addr;
        loop {
            let a = self.rom(tm.bank, p);
            p += 1;
            if a == 0xff {
                break;
            }
            if a == 0xfe {
                if self.var(BATTLE_VARS_SUBSTATUS1_OPP) & (1 << SUBSTATUS_IDENTIFIED) != 0 {
                    break;
                }
                continue;
            }
            let def = self.rom(tm.bank, p);
            if a == kind && (def == d || def == e) {
                let tenths = self.rom(tm.bank, p + 1);
                let top = self.r(r.wTypeModifier) & 0x80;
                let mult = if tenths == 0 {
                    self.w(r.wAttackMissed, 1);
                    0
                } else {
                    tenths
                };
                self.w(r.hMultiplier, mult);
                self.w(r.wTypeModifier, mult.wrapping_add(top));
                self.w(r.hMultiplicand, 0);
                let dmg = self.r16(r.wCurDamage);
                self.w16(r.hMultiplicand + 1, dmg);
                self.multiply();
                let p1 = self.r(r.hProduct + 1) | self.r(r.hProduct + 2) | self.r(r.hProduct + 3);
                if p1 != 0 {
                    self.w(r.hDivisor, 10);
                    self.divide(4);
                    if self.r(r.hQuotient + 2) | self.r(r.hQuotient + 3) == 0 {
                        self.w(r.hMultiplicand + 2, 1);
                    }
                }
                let v = self.r16(r.hMultiplicand + 1);
                self.w16(r.wCurDamage, v);
            }
            p += 2;
        }
        self.battle_check_type_matchup();
        let tmu = self.r(r.wTypeMatchup);
        let v = (self.r(r.wTypeModifier) & 0x80) | tmu;
        self.w(r.wTypeModifier, v);
    }

    /// `BattleCheckTypeMatchup`: `CheckTypeMatchup` against the opponent's types.
    pub(crate) fn battle_check_type_matchup(&mut self) {
        let r = &self.e.ram;
        let types = self.opp(r.wBattleMonType1, r.wEnemyMonType1);
        self.check_type_matchup(types);
    }

    /// `CheckTypeMatchup`: `wTypeMatchup` for the user's move type against the two types at
    /// `types`, through the game's own multiply and divide.
    pub(crate) fn check_type_matchup(&mut self, types: u16) {
        let r = &self.e.ram;
        let d = self.var(BATTLE_VARS_MOVE_TYPE);
        let (b, c) = (self.r(types), self.r(types + 1));
        self.w(r.wTypeMatchup, EFFECTIVE);
        let tm = self.e.romsym.TypeMatchups;
        let mut p = tm.addr;
        loop {
            let a = self.rom(tm.bank, p);
            p += 1;
            if a == 0xff {
                break;
            }
            if a == 0xfe {
                if self.var(BATTLE_VARS_SUBSTATUS1_OPP) & (1 << SUBSTATUS_IDENTIFIED) != 0 {
                    break;
                }
                continue;
            }
            if a != d {
                p += 2;
                continue;
            }
            let def = self.rom(tm.bank, p);
            p += 1;
            if def != b && def != c {
                p += 1;
                continue;
            }
            let tenths = self.rom(tm.bank, p);
            p += 1;
            self.w(r.hDividend, 0);
            self.w(r.hMultiplicand, 0);
            self.w(r.hMultiplicand + 1, 0);
            self.w(r.hMultiplicand + 2, tenths);
            let cur = self.r(r.wTypeMatchup);
            self.w(r.hMultiplier, cur);
            self.multiply();
            self.w(r.hDivisor, 10);
            self.divide(4);
            let q = self.r(r.hQuotient + 3);
            self.w(r.wTypeMatchup, q);
        }
    }

    fn battle_command_reset_type_matchup(&mut self) {
        let r = &self.e.ram;
        self.battle_check_type_matchup();
        if self.r(r.wTypeMatchup) == 0 {
            self.reset_damage();
            self.w(r.wTypeModifier, 0);
            self.w(r.wAttackMissed, 1);
        } else {
            self.w(r.wTypeMatchup, EFFECTIVE);
        }
    }

    /// `BattleCommand_DamageVariation`: the 217-255 roll, rejection-sampled from `BattleRandom`.
    fn battle_command_damage_variation(&mut self) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wCurDamage);
        if dmg >> 8 == 0 && (dmg as u8) < 2 {
            return;
        }
        self.w(r.hMultiplicand, 0);
        self.w16(r.hMultiplicand + 1, dmg);
        let roll = loop {
            let a = self.battle_random("BattleCommand_DamageVariation").rotate_right(1);
            if a >= percent(85) + 1 {
                break a;
            }
        };
        self.w(r.hMultiplier, roll);
        self.multiply();
        self.w(r.hDivisor, percent(100));
        self.divide(4);
        let q = self.r16(r.hQuotient + 2);
        self.w16(r.wCurDamage, q);
    }

    // --- accuracy -------------------------------------------------------------------------------

    fn battle_command_check_hit(&mut self) {
        let r = &self.e.ram;
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        // .DreamEater
        if effect == EFFECT_DREAM_EATER && self.var(BATTLE_VARS_STATUS_OPP) & SLP_MASK == 0 {
            return self.check_hit_miss();
        }
        // .Protect
        if self.var(BATTLE_VARS_SUBSTATUS1_OPP) & (1 << SUBSTATUS_PROTECT) != 0 {
            return self.check_hit_miss();
        }
        // .DrainSub
        if self.check_substitute_opp() && (effect == EFFECT_LEECH_HIT || effect == EFFECT_DREAM_EATER) {
            return self.check_hit_miss();
        }
        // .LockOn
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        let locked = self.bit(s5, SUBSTATUS_LOCK_ON);
        self.res(s5, SUBSTATUS_LOCK_ON);
        if locked {
            let flying = self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_FLYING) != 0;
            let anim = self.var(BATTLE_VARS_MOVE_ANIM);
            if !(flying && (anim == EARTHQUAKE || anim == FISSURE || anim == MAGNITUDE)) {
                return;
            }
        }
        // .FlyDigMoves
        let s3 = self.var(BATTLE_VARS_SUBSTATUS3_OPP);
        if s3 & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) != 0 {
            let anim = self.var(BATTLE_VARS_MOVE_ANIM);
            let hits = if s3 & (1 << SUBSTATUS_FLYING) != 0 {
                matches!(anim, GUST | WHIRLWIND | THUNDER | TWISTER)
            } else {
                matches!(anim, EARTHQUAKE | FISSURE | MAGNITUDE)
            };
            if !hits {
                return self.check_hit_miss();
            }
        }
        // .ThunderRain
        if effect == EFFECT_THUNDER && self.r(r.wBattleWeather) == WEATHER_RAIN {
            return;
        }
        // .XAccuracy
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_X_ACCURACY) != 0 {
            return;
        }
        if effect == EFFECT_ALWAYS_HIT {
            return;
        }
        self.check_hit_stat_modifiers();
        let mut b = self.r(self.user(r.wPlayerMoveStruct, r.wEnemyMoveStruct) + MOVE_ACC as u16);
        let item = self.get_opponent_item();
        if item.effect == HELD_BRIGHTPOWDER {
            b = b.saturating_sub(item.param);
        }
        if b == 0xff {
            return;
        }
        if self.battle_random("BattleCommand_CheckHit") >= b {
            self.check_hit_miss();
        }
    }

    /// `BattleCommand_CheckHit.Miss`.
    fn check_hit_miss(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_MOVE_EFFECT) != EFFECT_JUMP_KICK {
            self.reset_damage();
        }
        self.w(r.wAttackMissed, 1);
    }

    /// `BattleCommand_CheckHit.StatModifiers`: scale the move's accuracy by the user's accuracy
    /// and the target's evasion stages, in place.
    fn check_hit_stat_modifiers(&mut self) {
        let r = &self.e.ram;
        let (acc_at, b, mut c) = if self.player_turn() {
            (r.wPlayerMoveStruct + MOVE_ACC as u16, self.r(r.wPlayerAccLevel), self.r(r.wEnemyEvaLevel))
        } else {
            (r.wEnemyMoveStruct + MOVE_ACC as u16, self.r(r.wEnemyAccLevel), self.r(r.wPlayerEvaLevel))
        };
        if c >= b && self.var(BATTLE_VARS_SUBSTATUS1_OPP) & (1 << SUBSTATUS_IDENTIFIED) != 0 {
            return;
        }
        c = (MAX_STAT_LEVEL + 1).wrapping_sub(c);
        self.w(r.hMultiplicand, 0);
        self.w(r.hMultiplicand + 1, 0);
        let acc = self.r(acc_at);
        self.w(r.hMultiplicand + 2, acc);
        let t = self.e.romsym.AccuracyLevelMultipliers;
        let mut level = b;
        for _ in 0..2 {
            let row = t.addr + (level.wrapping_sub(1) as u16) * 2;
            let num = self.rom(t.bank, row);
            let den = self.rom(t.bank, row + 1);
            self.w(r.hMultiplier, num);
            self.multiply();
            self.w(r.hDivisor, den);
            self.divide(4);
            if self.r(r.hQuotient + 3) | self.r(r.hQuotient + 2) == 0 {
                self.w(r.hQuotient + 2, 0);
                self.w(r.hQuotient + 3, 1);
            }
            level = c;
        }
        let a = if self.r(r.hQuotient + 2) != 0 { 0xff } else { self.r(r.hQuotient + 3) };
        self.w(acc_at, a);
    }

    /// `BattleCommand_EffectChance`: roll for a move's added effect (`wEffectFailed`).
    pub(crate) fn battle_command_effect_chance(&mut self) {
        let r = &self.e.ram;
        self.w(r.wEffectFailed, 0);
        if self.check_substitute_opp() {
            self.w(r.wEffectFailed, 1);
            return;
        }
        let chance_at = self.user(r.wPlayerMoveStruct, r.wEnemyMoveStruct) + MOVE_CHANCE as u16;
        if self.battle_random("BattleCommand_EffectChance") < self.r(chance_at) {
            return;
        }
        self.w(r.wEffectFailed, 1);
    }

    // --- substitute and animations (state only) ---------------------------------------------------

    /// `BattleCommand_LowerSub`: with a substitute, the picture drops for the attack; the
    /// state it touches is `wSomeoneIsRampaging` (`.Rampage`) and animation parameters.
    pub(crate) fn battle_command_lower_sub(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) == 0 {
            return;
        }
        let charged = self.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_CHARGED) != 0;
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let charge_move = matches!(effect, EFFECT_RAZOR_WIND | EFFECT_SKY_ATTACK | EFFECT_SKULL_BASH | EFFECT_SOLARBEAM | EFFECT_FLY);
        let charge_turn = if !charged && charge_move {
            true
        } else {
            // .already_charged: .Rampage returns z when rolling out/rampaging with the flag set.
            let rampage_z = if effect == EFFECT_ROLLOUT || effect == EFFECT_RAMPAGE {
                let was = self.r(r.wSomeoneIsRampaging);
                self.w(r.wSomeoneIsRampaging, 0);
                was == 0
            } else {
                false
            };
            rampage_z || !self.check_user_is_charging()
        };
        if !charge_turn {
            return;
        }
        if self.check_battle_scene() {
            self.w(r.wNumHits, 0);
            self.w(r.wFXAnimID + 1, 0);
            self.w(r.wBattleAnimParam, 1);
            self.w(r.wFXAnimID, SUBSTITUTE);
        }
    }

    /// `BattleCommand_RaiseSub`.
    pub(crate) fn battle_command_raise_sub(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) == 0 {
            return;
        }
        if self.check_battle_scene() {
            self.w(r.wNumHits, 0);
            self.w(r.wFXAnimID + 1, 0);
            self.w(r.wBattleAnimParam, 2);
            self.w(r.wFXAnimID, SUBSTITUTE);
        }
    }

    pub(crate) fn battle_command_raise_sub_no_anim(&mut self) {}

    pub(crate) fn battle_command_lower_sub_no_anim(&mut self) {}

    /// `_CheckBattleScene`, inverted: true when battle animations are on.
    pub(crate) fn check_battle_scene(&self) -> bool {
        self.r(self.e.ram.wOptions) & (1 << BATTLE_SCENE) == 0
    }

    pub(crate) fn battle_command_move_anim(&mut self) {
        self.battle_command_lower_sub();
        self.battle_command_move_anim_no_sub();
        self.battle_command_raise_sub();
    }

    /// `BattleCommand_MoveAnimNoSub`: the animation parameters multi-hit moves keep.
    pub(crate) fn battle_command_move_anim_no_sub(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.battle_command_move_delay();
        }
        let (rollout, hits) = if self.player_turn() {
            (r.wPlayerRolloutCount, BATTLEANIM_ENEMY_DAMAGE)
        } else {
            (r.wEnemyRolloutCount, BATTLEANIM_PLAYER_DAMAGE)
        };
        self.w(r.wNumHits, hits);
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        if matches!(effect, EFFECT_MULTI_HIT | EFFECT_CONVERSION | EFFECT_DOUBLE_HIT | EFFECT_POISON_MULTI_HIT) {
            let p = (self.r(r.wBattleAnimParam) & 1) ^ 1;
            self.w(r.wBattleAnimParam, p);
            let anim = self.var(BATTLE_VARS_MOVE_ANIM);
            if self.r(rollout) != 1 {
                self.w(r.wNumHits, 0);
            }
            self.w(r.wFXAnimID, anim);
            self.w(r.wFXAnimID + 1, 0);
            return;
        }
        if effect != EFFECT_TRIPLE_KICK {
            self.w(r.wBattleAnimParam, 0);
        }
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        self.w(r.wFXAnimID, anim);
        self.w(r.wFXAnimID + 1, 0);
    }

    fn battle_command_stat_up_anim(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.battle_command_move_delay();
        }
        self.stat_up_down_anim(0);
    }

    fn battle_command_stat_down_anim(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.battle_command_move_delay();
        }
        let a = if self.player_turn() { BATTLEANIM_ENEMY_STAT_DOWN } else { BATTLEANIM_WOBBLE };
        self.stat_up_down_anim(a);
    }

    fn stat_up_down_anim(&mut self, hits: u8) {
        let r = &self.e.ram;
        self.w(r.wNumHits, hits);
        self.w(r.wBattleAnimParam, 0);
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        self.w(r.wFXAnimID, anim);
        self.w(r.wFXAnimID + 1, 0);
    }

    fn battle_command_switch_turn(&mut self) {
        self.switch_turn();
    }

    /// `BattleCommand_MoveDelay` (40 frames), `BattleCommand_ClearText`: nothing to do.
    pub(crate) fn battle_command_move_delay(&mut self) {}

    fn battle_command_clear_text(&mut self) {}

    fn battle_command_curl(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS2);
        self.set(a, SUBSTATUS_CURLED);
    }

    /// `AnimateCurrentMove`, `AnimateFailedMove`, `PlayDamageAnim`, `LoadMoveAnim`: the
    /// substitute picture's state, and the animation ids left behind.
    pub(crate) fn animate_current_move(&mut self) {
        let r = &self.e.ram;
        let p = self.r(r.wBattleAnimParam);
        self.battle_command_lower_sub();
        self.w(r.wBattleAnimParam, p);
        self.load_move_anim();
        self.battle_command_raise_sub();
    }

    pub(crate) fn animate_failed_move(&mut self) {
        self.battle_command_lower_sub();
        self.battle_command_raise_sub();
    }

    pub(crate) fn load_move_anim(&mut self) {
        let r = &self.e.ram;
        self.w(r.wNumHits, 0);
        self.w(r.wFXAnimID + 1, 0);
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        if anim != 0 {
            self.w(r.wFXAnimID, anim);
        }
    }

    pub(crate) fn play_damage_anim(&mut self) {
        let r = &self.e.ram;
        self.w(r.wFXAnimID + 1, 0);
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        if anim == 0 {
            return;
        }
        self.w(r.wFXAnimID, anim);
        let hits = if self.player_turn() { BATTLEANIM_ENEMY_DAMAGE } else { BATTLEANIM_PLAYER_DAMAGE };
        self.w(r.wNumHits, hits);
    }

    /// `AnimateCurrentMoveEitherSide`.
    pub(crate) fn animate_current_move_either_side(&mut self) {
        let r = &self.e.ram;
        let p = self.r(r.wBattleAnimParam);
        self.battle_command_lower_sub();
        self.w(r.wBattleAnimParam, p);
        self.play_damage_anim();
        self.battle_command_raise_sub();
    }

    /// `PlayFXAnimID` / `FarPlayBattleAnimation`: the animation id `de` is left in `wFXAnimID`.
    pub(crate) fn play_fx_anim_id(&mut self, de: u16) {
        let r = &self.e.ram;
        self.w(r.wFXAnimID, de as u8);
        self.w(r.wFXAnimID + 1, (de >> 8) as u8);
    }

    pub(crate) fn far_play_battle_animation(&mut self, de: u16) {
        if self.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) != 0 {
            return;
        }
        self.play_fx_anim_id(de);
    }

    // --- failure, damage, fainting ----------------------------------------------------------------

    fn battle_command_failure_text(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) == 0 {
            return;
        }
        self.get_failure_result_text();
        if self.halted() {
            return;
        }
        let anim_at = self.var_addr(BATTLE_VARS_MOVE_ANIM);
        let anim = self.r(anim_at);
        if anim == FLY || anim == DIG {
            let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
            self.res(s3, SUBSTATUS_UNDERGROUND);
            self.res(s3, SUBSTATUS_FLYING);
            self.appear_user_raise_sub();
            return self.end_move_effect();
        }
        let effect = self.r(anim_at + 1);
        if matches!(effect, EFFECT_MULTI_HIT | EFFECT_DOUBLE_HIT | EFFECT_POISON_MULTI_HIT) {
            self.battle_command_raise_sub();
        }
        self.end_move_effect();
    }

    /// `GetFailureResultText`: clears `wCriticalHit`, and (Jump Kick) crashes.
    fn get_failure_result_text(&mut self) {
        let r = &self.e.ram;
        self.w(r.wCriticalHit, 0);
        if self.var(BATTLE_VARS_MOVE_EFFECT) != EFFECT_JUMP_KICK {
            return;
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return;
        }
        let dmg = self.r16(r.wCurDamage) >> 3;
        let dmg = if dmg == 0 { 1 } else { dmg };
        self.w16(r.wCurDamage, dmg);
        self.w(r.wBattleAnimParam, 1);
        self.load_move_anim();
        // The crash hits the user: DoEnemyDamage on the enemy's turn, DoPlayerDamage on the
        // player's (c = TRUE: through a substitute).
        if self.player_turn() { self.do_player_damage(true) } else { self.do_enemy_damage(true) }
    }

    fn battle_command_bide_fail_text(&mut self) {}

    fn battle_command_apply_damage(&mut self) {
        let r = &self.e.ram;
        let b;
        if self.var(BATTLE_VARS_SUBSTATUS1_OPP) & (1 << SUBSTATUS_ENDURE) != 0 {
            b = if self.false_swipe() { 1 } else { 0 };
        } else {
            let item = self.get_opponent_item();
            if item.effect != HELD_FOCUS_BAND {
                b = 0;
            } else if self.battle_random("BattleCommand_ApplyDamage.focus_band") >= item.param {
                b = 0;
            } else {
                b = if self.false_swipe() { 2 } else { 0 };
            }
        }
        // .update_damage_taken
        if self.var(BATTLE_VARS_SUBSTATUS4_OPP) & (1 << SUBSTATUS_SUBSTITUTE) == 0 {
            let de = self.user(r.wEnemyDamageTaken, r.wPlayerDamageTaken);
            let sum = self.r16(de) as u32 + self.r16(r.wCurDamage) as u32;
            self.w16(de, if sum > 0xffff { 0xffff } else { sum as u16 });
        }
        if self.player_turn() { self.do_enemy_damage(false) } else { self.do_player_damage(false) }
        let _ = b;
    }

    /// `BattleCommand_FalseSwipe`: keep the damage below the target's HP. True (carry) when it
    /// was capped.
    pub(crate) fn false_swipe(&mut self) -> bool {
        let r = &self.e.ram;
        let hp_at = self.opp(r.wBattleMonHP, r.wEnemyMonHP);
        let hp = self.r16(hp_at);
        if self.r16(r.wCurDamage) < hp {
            return false;
        }
        self.w16(r.wCurDamage, hp.wrapping_sub(1));
        if self.r(r.wCriticalHit) == 2 {
            self.w(r.wCriticalHit, 0);
        }
        true
    }

    fn battle_command_false_swipe_cmd(&mut self) {
        self.false_swipe();
    }

    fn battle_command_critical_text(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wCriticalHit) != 0 {
            self.w(r.wCriticalHit, 0);
        }
    }

    fn battle_command_start_loop(&mut self) {
        let r = &self.e.ram;
        let a = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        self.w(a, 0);
    }

    fn battle_command_super_effective_loop_text(&mut self) {}

    fn battle_command_super_effective_text(&mut self) {}

    /// `BattleCommand_CheckFaint`: end the move when the opponent fainted; Destiny Bond takes the
    /// user down with it.
    fn battle_command_check_faint(&mut self) {
        let r = &self.e.ram;
        let hp = self.opp(r.wBattleMonHP, r.wEnemyMonHP);
        if self.r16(hp) != 0 {
            return;
        }
        if self.var(BATTLE_VARS_SUBSTATUS5_OPP) & (1 << SUBSTATUS_DESTINY_BOND) != 0 {
            let (max, which) = if self.player_turn() { (r.wBattleMonMaxHP, 1) } else { (r.wEnemyMonMaxHP, 0) };
            self.w(r.wWhichHPBar, which);
            // HP buffers as the game fills them, then the user's HP to zero.
            self.w(r.wHPBuffer1, self.r(max + 1));
            self.w(r.wHPBuffer1 + 1, self.r(max));
            let hp_at = max - 2;
            let old = self.r16(hp_at);
            self.w(r.wHPBuffer2, self.r(hp_at + 1));
            self.w(r.wHPBuffer2 + 1, self.r(hp_at));
            self.w16(hp_at, 0);
            self.w16(r.wHPBuffer3, 0);
            let on_player = self.player_turn();
            self.emit(crate::Event::Damage { on_player, amount: old, hp_after: 0, by_move: 0, crit: false });
            self.switch_turn();
            self.w(r.wNumHits, 0);
            self.w(r.wFXAnimID + 1, 0);
            self.w(r.wBattleAnimParam, 1);
            self.w(r.wFXAnimID, DESTINY_BOND);
            self.switch_turn();
        } else {
            let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
            if matches!(effect, EFFECT_MULTI_HIT | EFFECT_DOUBLE_HIT | EFFECT_POISON_MULTI_HIT | EFFECT_TRIPLE_KICK | EFFECT_BEAT_UP) {
                self.battle_command_raise_sub();
            }
        }
        self.end_move_effect();
    }

    fn battle_command_build_opponent_rage(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return;
        }
        if self.var(BATTLE_VARS_SUBSTATUS4_OPP) & (1 << SUBSTATUS_RAGE) == 0 {
            return;
        }
        let de = self.user(r.wEnemyRageCounter, r.wPlayerRageCounter);
        let v = self.r(de).wrapping_add(1);
        if v == 0 {
            return;
        }
        self.w(de, v);
    }

    fn battle_command_rage_damage(&mut self) {
        let r = &self.e.ram;
        let bc = self.r16(r.wCurDamage);
        let mut hl = bc as u32;
        let mut n = self.r(self.user(r.wPlayerRageCounter, r.wEnemyRageCounter));
        while n != 0 {
            n -= 1;
            hl += bc as u32;
            if hl > 0xffff {
                hl = 0xffff;
                break;
            }
        }
        self.w16(r.wCurDamage, hl as u16);
    }

    fn battle_command_clear_miss_damage(&mut self) {
        if self.r(self.e.ram.wAttackMissed) != 0 {
            self.reset_damage();
        }
    }

    /// `DoEnemyDamage`: `wCurDamage` off the enemy's HP (or its substitute's, unless
    /// `ignore_sub`).
    pub(crate) fn do_enemy_damage(&mut self, ignore_sub: bool) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wCurDamage);
        if dmg == 0 {
            return self.update_battle_huds_state();
        }
        if !ignore_sub && self.bit(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE) {
            return self.do_substitute_damage();
        }
        let hp = self.r16(r.wEnemyMonHP);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let new = if dmg > hp {
            // The damage becomes the HP there was.
            self.w16(r.wCurDamage, hp);
            0
        } else {
            hp - dmg
        };
        self.w16(r.wEnemyMonHP, new);
        let max = self.r16(r.wEnemyMonMaxHP);
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wWhichHPBar, 0);
        self.damage_event(false, hp - new);
        self.update_battle_huds_state();
    }

    /// `DoPlayerDamage`.
    pub(crate) fn do_player_damage(&mut self, ignore_sub: bool) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wCurDamage);
        if dmg == 0 {
            return self.update_battle_huds_state();
        }
        if !ignore_sub && self.bit(r.wPlayerSubStatus4, SUBSTATUS_SUBSTITUTE) {
            return self.do_substitute_damage();
        }
        let hp = self.r16(r.wBattleMonHP);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let new = if dmg > hp {
            self.w16(r.wCurDamage, hp);
            0
        } else {
            hp - dmg
        };
        self.w16(r.wBattleMonHP, new);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        let max = self.r16(r.wBattleMonMaxHP);
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        self.w(r.wWhichHPBar, 1);
        self.damage_event(true, hp - new);
        self.update_battle_huds_state();
    }

    /// A [`crate::Event::Damage`]: by the current move when the damage is the attack's
    /// (`wCurDamage`, on the other side from the user).
    pub(crate) fn damage_event(&mut self, on_player: bool, amount: u16) {
        let r = &self.e.ram;
        if amount == 0 {
            return;
        }
        let hp_after = self.r16(if on_player { r.wBattleMonHP } else { r.wEnemyMonHP });
        let attacker_is_player = self.player_turn();
        let by_move = if attacker_is_player != on_player { self.var(BATTLE_VARS_MOVE) } else { 0 };
        let crit = by_move != 0 && self.r(r.wCriticalHit) != 0;
        self.emit(crate::Event::Damage { on_player, amount, hp_after, by_move: by_move as u16, crit });
    }

    /// `DoSubstituteDamage`.
    fn do_substitute_damage(&mut self) {
        let r = &self.e.ram;
        let de = self.user(r.wEnemySubstituteHP, r.wPlayerSubstituteHP);
        let dmg = self.r16(r.wCurDamage);
        let broke = if dmg >> 8 != 0 {
            true
        } else {
            let (v, borrow) = self.r(de).overflowing_sub(dmg as u8);
            self.w(de, v);
            v == 0 || borrow
        };
        if broke {
            let s4 = self.var_addr(BATTLE_VARS_SUBSTATUS4_OPP);
            self.res(s4, SUBSTATUS_SUBSTITUTE);
            self.emit(crate::Event::Changed);
            let effect_at = self.var_addr(BATTLE_VARS_MOVE_EFFECT);
            let effect = self.r(effect_at);
            if !matches!(effect, EFFECT_MULTI_HIT | EFFECT_DOUBLE_HIT | EFFECT_POISON_MULTI_HIT | EFFECT_TRIPLE_KICK | EFFECT_BEAT_UP) {
                self.w(effect_at, 0);
            }
        }
        self.reset_damage();
    }

    // --- move data ------------------------------------------------------------------------------

    /// `UpdateMoveData`: copy the user's move's data into its move struct.
    pub(crate) fn update_move_data(&mut self) {
        let r = &self.e.ram;
        let de = self.var_addr(BATTLE_VARS_MOVE_ANIM);
        let mv = self.var(BATTLE_VARS_MOVE);
        self.w(r.wCurSpecies, mv);
        self.w(r.wNamedObjectIndex, mv);
        self.get_move_data(mv.wrapping_sub(1), de);
    }

    /// `GetMoveData`: move struct `index` (move id - 1) to `de`.
    pub(crate) fn get_move_data(&mut self, index: u8, de: u16) {
        let t = self.e.romsym.Moves;
        for i in 0..MOVE_LENGTH as u16 {
            let v = self.rom(t.bank, t.addr + index as u16 * MOVE_LENGTH as u16 + i);
            self.w(de + i, v);
        }
    }

    /// One byte of a move's data (`GetMoveAttr` on `Moves + attr`).
    pub(crate) fn move_attr(&self, move_id: u8, attr: u8) -> u8 {
        let t = self.e.romsym.Moves;
        self.rom(t.bank, t.addr + (move_id.wrapping_sub(1)) as u16 * MOVE_LENGTH as u16 + attr as u16)
    }

    // --- engine/battle/misc.asm ---------------------------------------------------------------

    /// `DoWeatherModifiers`: rain and sun on the move's type (or effect), in tenths.
    pub(crate) fn do_weather_modifiers(&mut self) {
        let r = &self.e.ram;
        let weather = self.r(r.wBattleWeather);
        let kind = self.r(r.wCurType);
        let rs = &self.e.romsym;
        let find = |b: &Self, t: crystal::Sym, c: u8| -> Option<u8> {
            let mut p = t.addr;
            loop {
                let w = b.rom(t.bank, p);
                if w == 0xff {
                    return None;
                }
                if w == weather && b.rom(t.bank, p + 1) == c {
                    return Some(b.rom(t.bank, p + 2));
                }
                p += 3;
            }
        };
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let Some(m) = find(self, rs.WeatherTypeModifiers, kind).or_else(|| find(self, rs.WeatherMoveModifiers, effect)) else { return };
        self.w(r.hMultiplicand, 0);
        let dmg = self.r16(r.wCurDamage);
        self.w16(r.hMultiplicand + 1, dmg);
        self.w(r.hMultiplier, m);
        self.multiply();
        self.w(r.hDivisor, 10);
        self.divide(4);
        let v = if self.r(r.hQuotient + 1) != 0 {
            0xffff
        } else {
            let q = self.r16(r.hQuotient + 2);
            if q == 0 { 1 } else { q }
        };
        self.w16(r.wCurDamage, v);
    }

    /// `DoBadgeTypeBoosts`: the player's badge for the move's type adds an eighth.
    pub(crate) fn do_badge_type_boosts(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 || self.r(r.wInBattleTowerBattle) != 0 || !self.player_turn() {
            return;
        }
        let t = self.e.romsym.BadgeTypeBoosts;
        let mut badges = (self.r(r.wKantoBadges) as u16) << 8 | self.r(r.wJohtoBadges) as u16;
        let kind = self.r(r.wCurType);
        let mut p = t.addr;
        loop {
            let ty = self.rom(t.bank, p);
            if ty == 0xff {
                return;
            }
            let has = badges & 1 != 0;
            badges >>= 1;
            if has && ty == kind {
                break;
            }
            p += 1;
        }
        let hl = self.r16(r.wCurDamage);
        let de = (hl >> 3).max(1);
        let (v, over) = hl.overflowing_add(de);
        self.w16(r.wCurDamage, if over { 0xffff } else { v });
    }
}
