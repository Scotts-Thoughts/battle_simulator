//! `effect_commands.asm` from `BattleCommand_SleepTarget` on: status, stat changes and the
//! other commands (the move effect files are in `move_effects.rs`).
//!
//! Text, sound, delays, HUD refreshes and the stp `GameStats*` counters are left out; every
//! write to the battle's state is kept, the animation variables included (`wNumHits`,
//! `wFXAnimID`, `wBattleAnimParam`).

use super::Command;
use crate::Battle;
use crate::consts::*;
use crate::home::percent;

#[cfg(test)]
#[path = "commands2_tests.rs"]
mod tests;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.commands2`. RAM symbols are used
    /// through their `.addr`.
    Commands2Syms: crystal::Sym, |s| s;
    wFailedMessage, wLoweredStat, wTimeOfDay, wCurPartyLevel, wPlayerTrappingMove, wEnemyTrappingMove,
    wOTPartyMon1Status, wBattleMonStats, wEnemyMonStats,
    // The commands scripts jump to (their ids are found in `BattleCommandPointers`).
    BattleCommand_Critical, BattleCommand_Charge, BattleCommand_Rampage,
}

pub(super) fn lookup(name: &str) -> Option<Command> {
    let f: Command = match name {
        "BattleCommand_SleepTarget" => |b| b.battle_command_sleep_target(),
        "BattleCommand_PoisonTarget" => |b| b.battle_command_poison_target(),
        "BattleCommand_Poison" => |b| b.battle_command_poison(),
        "BattleCommand_DrainTarget" => |b| b.battle_command_drain_target(),
        "BattleCommand_EatDream" => |b| b.battle_command_eat_dream(),
        "BattleCommand_BurnTarget" => |b| b.battle_command_burn_target(),
        "BattleCommand_FreezeTarget" => |b| b.battle_command_freeze_target(),
        "BattleCommand_ParalyzeTarget" => |b| b.battle_command_paralyze_target(),
        "BattleCommand_AttackUp" => |b| b.battle_command_stat_up(ATTACK),
        "BattleCommand_DefenseUp" => |b| b.battle_command_stat_up(DEFENSE),
        "BattleCommand_SpeedUp" => |b| b.battle_command_stat_up(SPEED),
        "BattleCommand_SpecialAttackUp" => |b| b.battle_command_stat_up(SP_ATTACK),
        "BattleCommand_SpecialDefenseUp" => |b| b.battle_command_stat_up(SP_DEFENSE),
        "BattleCommand_AccuracyUp" => |b| b.battle_command_stat_up(ACCURACY),
        "BattleCommand_EvasionUp" => |b| b.battle_command_stat_up(EVASION),
        "BattleCommand_AttackUp2" => |b| b.battle_command_stat_up(0x10 | ATTACK),
        "BattleCommand_DefenseUp2" => |b| b.battle_command_stat_up(0x10 | DEFENSE),
        "BattleCommand_SpeedUp2" => |b| b.battle_command_stat_up(0x10 | SPEED),
        "BattleCommand_SpecialAttackUp2" => |b| b.battle_command_stat_up(0x10 | SP_ATTACK),
        "BattleCommand_SpecialDefenseUp2" => |b| b.battle_command_stat_up(0x10 | SP_DEFENSE),
        "BattleCommand_AccuracyUp2" => |b| b.battle_command_stat_up(0x10 | ACCURACY),
        "BattleCommand_EvasionUp2" => |b| b.battle_command_stat_up(0x10 | EVASION),
        // As a script command, `statup` raises the stat in b as the previous command left it.
        "BattleCommand_StatUp" => |b| b.battle_command_stat_up(b.regs.b),
        "BattleCommand_AttackDown" => |b| b.battle_command_stat_down(ATTACK),
        "BattleCommand_DefenseDown" => |b| b.battle_command_stat_down(DEFENSE),
        "BattleCommand_SpeedDown" => |b| b.battle_command_stat_down(SPEED),
        "BattleCommand_SpecialAttackDown" => |b| b.battle_command_stat_down(SP_ATTACK),
        "BattleCommand_SpecialDefenseDown" => |b| b.battle_command_stat_down(SP_DEFENSE),
        "BattleCommand_AccuracyDown" => |b| b.battle_command_stat_down(ACCURACY),
        "BattleCommand_EvasionDown" => |b| b.battle_command_stat_down(EVASION),
        "BattleCommand_AttackDown2" => |b| b.battle_command_stat_down(0x10 | ATTACK),
        "BattleCommand_DefenseDown2" => |b| b.battle_command_stat_down(0x10 | DEFENSE),
        "BattleCommand_SpeedDown2" => |b| b.battle_command_stat_down(0x10 | SPEED),
        "BattleCommand_SpecialAttackDown2" => |b| b.battle_command_stat_down(0x10 | SP_ATTACK),
        "BattleCommand_SpecialDefenseDown2" => |b| b.battle_command_stat_down(0x10 | SP_DEFENSE),
        "BattleCommand_AccuracyDown2" => |b| b.battle_command_stat_down(0x10 | ACCURACY),
        "BattleCommand_EvasionDown2" => |b| b.battle_command_stat_down(0x10 | EVASION),
        // `statdown` takes its stat in a, which the script loop leaves undefined (no script uses it).
        "BattleCommand_StatDown" => |b| b.unsupported("the statdown script command"),
        "BattleCommand_StatUpMessage" => |b| b.battle_command_stat_up_message(),
        "BattleCommand_StatDownMessage" => |b| b.battle_command_stat_down_message(),
        "BattleCommand_StatUpFailText" => |b| b.battle_command_stat_up_fail_text(),
        "BattleCommand_StatDownFailText" => |b| b.battle_command_stat_down_fail_text(),
        "BattleCommand_AllStatsUp" => |b| b.battle_command_all_stats_up(),
        "BattleCommand_TriStatusChance" => |b| b.battle_command_tri_status_chance(),
        "BattleCommand_CheckRampage" => |b| b.battle_command_check_rampage(),
        "BattleCommand_Rampage" => |b| b.battle_command_rampage(),
        "BattleCommand_ForceSwitch" => |b| b.battle_command_force_switch(),
        "BattleCommand_EndLoop" => |b| b.battle_command_end_loop(),
        "BattleCommand_FakeOut" => |b| b.battle_command_fake_out(),
        "BattleCommand_FlinchTarget" => |b| b.battle_command_flinch_target(),
        "BattleCommand_HeldFlinch" => |b| b.battle_command_held_flinch(),
        "BattleCommand_OHKO" => |b| b.battle_command_ohko(),
        "BattleCommand_CheckCharge" => |b| b.battle_command_check_charge(),
        "BattleCommand_Charge" => |b| b.battle_command_charge(),
        "BattleCommand_Unused3C" | "BattleCommand_Unused5D" => |_| {},
        "BattleCommand_TrapTarget" => |b| b.battle_command_trap_target(),
        "BattleCommand_Recoil" => |b| b.battle_command_recoil(),
        "BattleCommand_ConfuseTarget" => |b| b.battle_command_confuse_target(),
        "BattleCommand_Confuse" => |b| b.battle_command_confuse(),
        "BattleCommand_Paralyze" => |b| b.battle_command_paralyze(),
        "BattleCommand_RechargeNextTurn" => |b| b.battle_command_recharge_next_turn(),
        "BattleCommand_DoubleFlyingDamage" => |b| b.battle_command_double_flying_damage(),
        "BattleCommand_DoubleUndergroundDamage" => |b| b.battle_command_double_underground_damage(),
        "BattleCommand_ResetStats" => |b| b.battle_command_reset_stats(),
        "BattleCommand_Heal" => |b| b.battle_command_heal(),
        "BattleCommand_Screen" => |b| b.battle_command_screen(),
        "BattleCommand_ArenaTrap" => |b| b.battle_command_arena_trap(),
        "BattleCommand_Defrost" => |b| b.battle_command_defrost(),
        "BattleCommand_CheckSafeguard" => |b| b.battle_command_check_safeguard(),
        "BattleCommand_HealMorn" => |b| b.battle_command_time_based_heal_continue(MORN_F),
        "BattleCommand_HealDay" => |b| b.battle_command_time_based_heal_continue(DAY_F),
        "BattleCommand_HealNite" => |b| b.battle_command_time_based_heal_continue(NITE_F),
        "BattleCommand_DoubleMinimizeDamage" => |b| b.battle_command_double_minimize_damage(),
        "BattleCommand_SkipSunCharge" => |b| b.battle_command_skip_sun_charge(),
        _ => return None,
    };
    Some(f)
}

/// The commands of `commands.rs` this file calls that are private there, by name.
fn first_half(name: &str) -> Command {
    super::commands::lookup(name).unwrap_or_else(|| panic!("{name} is in commands.rs"))
}

impl Battle<'_> {
    /// The id of a battle command (as scripts have it) from its routine: the routine's entry in
    /// `BattleCommandPointers`.
    fn command_id(&self, routine: crystal::Sym) -> Option<u8> {
        // (The table is in its own bank; the routines are all in the bank `DoMove` runs in.)
        let t = self.e.romsym.BattleCommandPointers;
        (1..self.e.command_names.len().min(255)).find(|&id| self.e.rom_word(t.bank, t.addr + 2 * (id as u16 - 1)) == routine.addr).map(|id| id as u8)
    }

    /// `SkipToBattleCommand` to the command whose routine is `routine`.
    fn skip_to_command(&mut self, routine: crystal::Sym) {
        match self.command_id(routine) {
            Some(id) => self.skip_to_battle_command(id),
            None => self.unsupported("a battle command missing from BattleCommandPointers"),
        }
    }

    /// The player's lock-on (`wPlayerSubStatus5`), which stops the AI's 25% failure.
    fn player_locked_on(&self) -> bool {
        self.bit(self.e.ram.wPlayerSubStatus5, SUBSTATUS_LOCK_ON)
    }

    /// The "25% chance AI fails" checks of the status and stat-down moves: true when the
    /// roll is drawn (the enemy's turn, no link or Battle Tower battle, the player not
    /// locked on).
    fn ai_may_fail(&self) -> bool {
        let r = &self.e.ram;
        !self.player_turn() && self.r(r.wLinkMode) == 0 && self.r(r.wInBattleTowerBattle) == 0 && !self.player_locked_on()
    }

    // --- sleep, poison, drain ----------------------------------------------------------------

    /// `BattleCommand_SleepTarget`.
    pub(crate) fn battle_command_sleep_target(&mut self) {
        let r = &self.e.ram;
        let item = self.get_opponent_item();
        if item.effect == HELD_PREVENT_SLEEP {
            let id = self.r(item.at);
            self.w(r.wNamedObjectIndex, id);
            return self.animate_failed_move();
        }
        let de = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(de) & SLP_MASK != 0 {
            return self.animate_failed_move();
        }
        if self.r(r.wAttackMissed) != 0 {
            return self.print_didnt_affect2();
        }
        if self.battle_command_sleep_target_check_ai_random_fail() {
            return self.animate_failed_move();
        }
        if self.r(de) != 0 || self.check_substitute_opp() {
            return self.animate_failed_move();
        }
        self.animate_current_move();
        let b = if self.r(r.wInBattleTowerBattle) != 0 { 0b011 } else { SLP_MASK };
        let a = loop {
            let a = self.battle_random("BattleCommand_SleepTarget") & b;
            if a != 0 && a != SLP_MASK {
                break a;
            }
        };
        self.w(de, a + 1);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
        if self.use_held_status_healing_item() {
            self.opponent_cant_move();
        }
    }

    /// `BattleCommand_SleepTarget.CheckAIRandomFail`: true (carry) when the AI's move fails.
    fn battle_command_sleep_target_check_ai_random_fail(&mut self) -> bool {
        if !self.ai_may_fail() {
            return false;
        }
        self.battle_random("BattleCommand_SleepTarget.CheckAIRandomFail") < percent(25) + 1
    }

    /// `BattleCommand_PoisonTarget`: a move's added poison.
    pub(crate) fn battle_command_poison_target(&mut self) {
        let r = &self.e.ram;
        if self.check_substitute_opp() {
            return;
        }
        if self.var(BATTLE_VARS_STATUS_OPP) != 0 {
            return;
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return;
        }
        if self.check_if_target_is_poison_type() {
            return;
        }
        if self.get_opponent_item().effect == HELD_PREVENT_POISON {
            return;
        }
        if self.r(r.wEffectFailed) != 0 {
            return;
        }
        if self.safe_check_safeguard() {
            return;
        }
        self.poison_opponent();
        self.play_opponent_battle_anim(ANIM_PSN);
        self.use_held_status_healing_item();
    }

    /// `BattleCommand_Poison`: Poison Powder, Poison Gas, Toxic.
    pub(crate) fn battle_command_poison(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wTypeModifier) & 0x7f == 0 || self.check_if_target_is_poison_type() {
            return self.animate_failed_move();
        }
        if self.var(BATTLE_VARS_STATUS_OPP) & (1 << PSN) != 0 {
            return self.animate_failed_move();
        }
        let item = self.get_opponent_item();
        if item.effect == HELD_PREVENT_POISON {
            let id = self.r(item.at);
            self.w(r.wNamedObjectIndex, id);
            return self.animate_failed_move();
        }
        if self.var(BATTLE_VARS_STATUS_OPP) != 0 {
            return self.animate_failed_move();
        }
        if self.ai_may_fail() && self.battle_random("BattleCommand_Poison") < percent(25) + 1 {
            return self.animate_failed_move();
        }
        if self.check_substitute_opp() || self.r(r.wAttackMissed) != 0 {
            return self.animate_failed_move();
        }
        // .check_toxic
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        let toxic_count = self.opp(r.wPlayerToxicCount, r.wEnemyToxicCount);
        if self.var(BATTLE_VARS_MOVE_EFFECT) == EFFECT_TOXIC {
            self.set(s5, SUBSTATUS_TOXIC);
            self.w(toxic_count, 0);
        }
        // .apply_poison
        self.animate_current_move();
        self.poison_opponent();
        self.use_held_status_healing_item();
    }

    /// `CheckIfTargetIsPoisonType`: true (z) when either of the opponent's types is Poison.
    pub(crate) fn check_if_target_is_poison_type(&self) -> bool {
        let r = &self.e.ram;
        let de = self.opp(r.wBattleMonType1, r.wEnemyMonType1);
        self.r(de) == POISON || self.r(de + 1) == POISON
    }

    /// `PoisonOpponent`.
    pub(crate) fn poison_opponent(&mut self) {
        let a = self.var_addr(BATTLE_VARS_STATUS_OPP);
        self.set(a, PSN);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_DrainTarget`.
    pub(crate) fn battle_command_drain_target(&mut self) {
        self.sap_health();
    }

    /// `BattleCommand_EatDream`.
    pub(crate) fn battle_command_eat_dream(&mut self) {
        self.sap_health();
    }

    /// `SapHealth`: half the damage dealt (at least 1) back to the user, up to its max HP.
    pub(crate) fn sap_health(&mut self) {
        let r = &self.e.ram;
        let dmg = self.r16(r.wCurDamage) >> 1;
        let hi = (dmg >> 8) as u8;
        let mut lo = dmg as u8;
        if hi | lo == 0 {
            lo = 1;
        }
        self.w(r.hDividend, hi);
        self.w(r.hDividend + 1, lo);
        let heal = (hi as u16) << 8 | lo as u16;
        let (hp_at, max_at) = if self.player_turn() { (r.wBattleMonHP, r.wBattleMonMaxHP) } else { (r.wEnemyMonHP, r.wEnemyMonMaxHP) };
        let hp = self.r16(hp_at);
        let max = self.r16(max_at);
        // Little-endian HP buffers: current, max, new.
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        let (sum, carry) = hp.overflowing_add(heal);
        let new = if carry || sum > max { max } else { sum };
        self.w16(hp_at, new);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        self.w(r.wWhichHPBar, if self.player_turn() { 1 } else { 0 });
        if new != hp {
            let on_player = self.player_turn();
            self.emit(crate::Event::Heal { on_player, hp_after: new });
        }
        // (The game updates the player's party struct whoever drained.)
        self.update_battle_mon_in_party();
    }

    // --- burn, freeze, paralysis -------------------------------------------------------------

    /// `BattleCommand_BurnTarget`: a move's added burn (which thaws a frozen target instead).
    pub(crate) fn battle_command_burn_target(&mut self) {
        let r = &self.e.ram;
        self.w(r.wNumHits, 0);
        if self.check_substitute_opp() {
            return;
        }
        let st = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(st) != 0 {
            return self.defrost(st);
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return;
        }
        if self.check_move_type_matches_target() {
            return;
        }
        if self.get_opponent_item().effect == HELD_PREVENT_BURN {
            return;
        }
        if self.r(r.wEffectFailed) != 0 || self.safe_check_safeguard() {
            return;
        }
        self.set(st, BRN);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
        self.apply_brn_effect_on_attack();
        if self.halted() {
            return;
        }
        self.play_opponent_battle_anim(ANIM_BRN);
        self.use_held_status_healing_item();
    }

    /// `Defrost`: a Fire move thaws the frozen opponent (`hl` = its status).
    fn defrost(&mut self, hl: u16) {
        let r = &self.e.ram;
        if self.r(hl) & (1 << FRZ) == 0 {
            return;
        }
        self.w(hl, 0);
        let party = if self.player_turn() {
            self.e.commands2.wOTPartyMon1Status.addr + self.r(r.wCurOTMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
        } else {
            r.wPartyMon1Status + self.r(r.wCurBattleMon) as u16 * PARTYMON_STRUCT_LENGTH as u16
        };
        self.w(party, 0);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_FreezeTarget`.
    pub(crate) fn battle_command_freeze_target(&mut self) {
        let r = &self.e.ram;
        self.w(r.wNumHits, 0);
        if self.check_substitute_opp() {
            return;
        }
        let st = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(st) != 0 {
            return;
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return;
        }
        if self.r(r.wBattleWeather) == WEATHER_SUN {
            return;
        }
        if self.check_move_type_matches_target() {
            return;
        }
        if self.get_opponent_item().effect == HELD_PREVENT_FREEZE {
            return;
        }
        if self.r(r.wEffectFailed) != 0 || self.safe_check_safeguard() {
            return;
        }
        self.set(st, FRZ);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
        self.play_opponent_battle_anim(ANIM_FRZ);
        if !self.use_held_status_healing_item() || self.halted() {
            return;
        }
        self.opponent_cant_move();
        self.end_recharge_opp();
        let at = self.opp(r.wPlayerJustGotFrozen, r.wEnemyJustGotFrozen);
        self.w(at, 1);
    }

    /// `BattleCommand_ParalyzeTarget`.
    pub(crate) fn battle_command_paralyze_target(&mut self) {
        let r = &self.e.ram;
        self.w(r.wNumHits, 0);
        if self.check_substitute_opp() {
            return;
        }
        let st = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(st) != 0 {
            return;
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return;
        }
        if self.get_opponent_item().effect == HELD_PREVENT_PARALYZE {
            return;
        }
        if self.r(r.wEffectFailed) != 0 || self.safe_check_safeguard() {
            return;
        }
        self.set(st, PAR);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
        self.apply_prz_effect_on_speed();
        if self.halted() {
            return;
        }
        self.play_opponent_battle_anim(ANIM_PAR);
        self.use_held_status_healing_item();
    }

    // --- stat changes --------------------------------------------------------------------------

    /// `BattleCommand_StatUp` (`BattleCommand_AttackUp` and the rest): raise the user's stat
    /// `b` (`$10 |` for two stages).
    pub(crate) fn battle_command_stat_up(&mut self, b: u8) {
        self.raise_stat(b);
        if self.r(self.e.commands2.wFailedMessage.addr) != 0 {
            return;
        }
        self.minimize_drop_sub();
    }

    /// `RaiseStat`: one or two stages up on the user's stat `b`; `wFailedMessage` 0 (raised),
    /// 1 (the move missed or failed) or 2 (already at the top: also `wAttackMissed`).
    pub(crate) fn raise_stat(&mut self, b: u8) {
        let r = &self.e.ram;
        let s = &self.e.commands2;
        let (lowered, failed) = (s.wLoweredStat.addr, s.wFailedMessage.addr);
        self.w(lowered, b);
        let levels = self.user(r.wPlayerStatLevels, r.wEnemyStatLevels);
        if self.r(r.wAttackMissed) != 0 || self.r(r.wEffectFailed) != 0 {
            // .stat_raise_failed
            self.w(failed, 1);
            return;
        }
        let c = b & 0xf;
        let hl = levels + c as u16;
        let mut lv = self.r(hl).wrapping_add(1);
        if lv > 13 {
            return self.raise_stat_cant_raise();
        }
        if b & 0xf0 != 0 {
            lv += 1;
            if lv > 13 {
                lv = 13;
            }
        }
        self.w(hl, lv);
        self.emit(crate::Event::Changed);
        if c < 5 {
            let stats = self.user(s.wBattleMonStats.addr, s.wEnemyMonStats.addr) + 2 * c as u16;
            if self.r16(stats) == MAX_STAT_VALUE {
                // .stats_already_max
                let v = self.r(hl).wrapping_sub(1);
                self.w(hl, v);
                return self.raise_stat_cant_raise();
            }
            if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
        }
        self.w(failed, 0);
    }

    /// `RaiseStat.cant_raise_stat`.
    fn raise_stat_cant_raise(&mut self) {
        let r = &self.e.ram;
        self.w(self.e.commands2.wFailedMessage.addr, 2);
        self.w(r.wAttackMissed, 1);
    }

    /// `MinimizeDropSub`: Minimize marks the user minimized (the rest is the picture).
    pub(crate) fn minimize_drop_sub(&mut self) {
        let r = &self.e.ram;
        let bc = self.user(r.wPlayerMinimized, r.wEnemyMinimized);
        if self.var(BATTLE_VARS_MOVE_ANIM) != MINIMIZE {
            return;
        }
        self.w(bc, 1);
    }

    /// `BattleCommand_StatDown` (`BattleCommand_AttackDown` and the rest): lower the
    /// opponent's stat `a`; `wFailedMessage` 0 (lowered), 1 (failed), 2 (Mist) or 3 (can't go
    /// lower).
    pub(crate) fn battle_command_stat_down(&mut self, a: u8) {
        let r = &self.e.ram;
        let s = &self.e.commands2;
        let failed = s.wFailedMessage.addr;
        self.w(s.wLoweredStat.addr, a);
        if self.check_mist() {
            // .Mist
            self.w(failed, 2);
            self.w(r.wAttackMissed, 1);
            return;
        }
        let levels = self.opp(r.wPlayerStatLevels, r.wEnemyStatLevels);
        let c = a & 0xf;
        let hl = levels + c as u16;
        let mut b = self.r(hl).wrapping_sub(1);
        if b == 0 {
            return self.stat_down_cant_lower();
        }
        if a & 0xf0 != 0 {
            b -= 1;
            if b == 0 {
                b = 1;
            }
        }
        // .ComputerMiss
        if self.ai_may_fail() && self.var(BATTLE_VARS_MOVE_EFFECT) != EFFECT_ACCURACY_DOWN_HIT {
            if self.battle_random("BattleCommand_StatDown.ComputerMiss") < percent(25) + 1 {
                return self.stat_down_failed();
            }
        }
        // .DidntMiss
        if self.check_substitute_opp() || self.r(r.wAttackMissed) != 0 || self.r(r.wEffectFailed) != 0 || self.check_hidden_opponent() {
            return self.stat_down_failed();
        }
        self.w(hl, b);
        self.emit(crate::Event::Changed);
        if c < ACCURACY {
            let (stats, buf) = if self.player_turn() {
                (r.wEnemyMonAttack, r.wEnemyStats)
            } else {
                (r.wBattleMonAttack, r.wPlayerStats)
            };
            if !self.try_lower_stat(stats, buf, c) {
                // .CouldntLower
                let v = self.r(hl).wrapping_add(1);
                self.w(hl, v);
                return self.stat_down_cant_lower();
            }
        }
        // .Hit
        self.w(failed, 0);
    }

    fn stat_down_cant_lower(&mut self) {
        let r = &self.e.ram;
        self.w(self.e.commands2.wFailedMessage.addr, 3);
        self.w(r.wAttackMissed, 1);
    }

    fn stat_down_failed(&mut self) {
        let r = &self.e.ram;
        self.w(self.e.commands2.wFailedMessage.addr, 1);
        self.w(r.wAttackMissed, 1);
    }

    /// `CheckMist`: true (nz) when the move lowers stats and the opponent is under Mist.
    pub(crate) fn check_mist(&self) -> bool {
        let e = self.var(BATTLE_VARS_MOVE_EFFECT);
        let lowers = (EFFECT_ATTACK_DOWN..=EFFECT_EVASION_DOWN).contains(&e)
            || (EFFECT_ATTACK_DOWN_2..=EFFECT_EVASION_DOWN_2).contains(&e)
            || (EFFECT_ATTACK_DOWN_HIT..=EFFECT_EVASION_DOWN_HIT).contains(&e);
        lowers && self.var(BATTLE_VARS_SUBSTATUS4_OPP) & (1 << SUBSTATUS_MIST) != 0
    }

    /// `TryLowerStat`: recalculate the stats of the side whose stat `c` (at `stats`, the
    /// battle mon's stat words; `buf` the unboosted copy, unused) went down. False (z) when
    /// the stat is already 1.
    pub(crate) fn try_lower_stat(&mut self, stats: u16, buf: u16, c: u8) -> bool {
        let _ = buf;
        if self.r16(stats + 2 * c as u16) == 1 {
            return false;
        }
        self.switch_turn();
        // On the enemy's turn the player's stats are recalculated, and the other way round.
        if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
        self.switch_turn();
        true
    }

    /// `BattleCommand_StatUpMessage`, `BattleCommand_StatDownMessage`, and the fail texts:
    /// text only (`BattleCommand_MoveDelay` and `TryPrintButItFailed` change nothing).
    pub(crate) fn battle_command_stat_up_message(&mut self) {}

    pub(crate) fn battle_command_stat_down_message(&mut self) {}

    pub(crate) fn battle_command_stat_up_fail_text(&mut self) {}

    pub(crate) fn battle_command_stat_down_fail_text(&mut self) {}

    /// `BattleCommand_AllStatsUp`: Ancient Power's boost.
    pub(crate) fn battle_command_all_stats_up(&mut self) {
        for stat in [ATTACK, DEFENSE, SPEED, SP_ATTACK, SP_DEFENSE] {
            self.reset_miss();
            self.battle_command_stat_up(stat);
            if self.halted() {
                return;
            }
            self.battle_command_stat_up_message();
        }
    }

    /// `ResetMiss`.
    pub(crate) fn reset_miss(&mut self) {
        let a = self.e.ram.wAttackMissed;
        self.w(a, 0);
    }

    /// `LowerStat`: one or two stages down on the user's own stat `a` (Curse);
    /// `wFailedMessage` 0 or 2.
    pub(crate) fn lower_stat(&mut self, a: u8) {
        let r = &self.e.ram;
        let s = &self.e.commands2;
        let failed = s.wFailedMessage.addr;
        self.w(s.wLoweredStat.addr, a);
        let levels = self.user(r.wPlayerStatLevels, r.wEnemyStatLevels);
        let c = a & 0xf;
        let hl = levels + c as u16;
        let mut b = self.r(hl).wrapping_sub(1);
        if b == 0 {
            self.w(failed, 2);
            return;
        }
        if a & 0xf0 != 0 {
            b -= 1;
            if b == 0 {
                b = 1;
            }
        }
        self.w(hl, b);
        self.emit(crate::Event::Changed);
        if c < 5 {
            let (stats, buf) = if self.player_turn() {
                (r.wBattleMonAttack, r.wPlayerStats)
            } else {
                (r.wEnemyMonAttack, r.wEnemyStats)
            };
            if !self.try_lower_stat(stats, buf, c) {
                // .failed
                let v = self.r(hl).wrapping_add(1);
                self.w(hl, v);
                self.w(failed, 2);
                return;
            }
            if self.halted() {
                return;
            }
        }
        // .accuracy_evasion
        if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
        self.w(failed, 0);
    }

    /// `BattleCommand_TriStatusChance`: Tri Attack's paralysis, freeze or burn.
    pub(crate) fn battle_command_tri_status_chance(&mut self) {
        self.battle_command_effect_chance();
        let a = loop {
            let a = self.battle_random("BattleCommand_TriStatusChance").rotate_left(4) & 0b11;
            if a != 0 {
                break a;
            }
        };
        match a - 1 {
            0 => self.battle_command_paralyze_target(),
            1 => self.battle_command_freeze_target(),
            _ => self.battle_command_burn_target(),
        }
    }

    // --- battle stats --------------------------------------------------------------------------

    /// `CalcPlayerStats`: the player's battle stats from the unboosted ones and the stat
    /// stages, then badge boosts, paralysis and burn.
    pub(crate) fn calc_player_stats(&mut self) {
        let r = &self.e.ram;
        self.calc_battle_stats(r.wPlayerAtkLevel, r.wPlayerStats, r.wBattleMonAttack, NUM_BATTLE_STATS);
        self.badge_stat_boosts();
        if self.halted() {
            return;
        }
        self.switch_turn();
        self.apply_prz_effect_on_speed();
        self.apply_brn_effect_on_attack();
        self.switch_turn();
    }

    /// `CalcEnemyStats`.
    pub(crate) fn calc_enemy_stats(&mut self) {
        let r = &self.e.ram;
        self.calc_battle_stats(r.wEnemyAtkLevel, r.wEnemyStats, r.wEnemyMonAttack, NUM_BATTLE_STATS);
        self.switch_turn();
        self.apply_prz_effect_on_speed();
        self.apply_brn_effect_on_attack();
        self.switch_turn();
    }

    /// `CalcBattleStats`: `n` stats, each the unboosted stat at `de` times its stage's
    /// `StatLevelMultipliers` ratio, through the game's multiply and divide, kept in 1-999, into
    /// `bc`.
    pub(crate) fn calc_battle_stats(&mut self, levels: u16, de: u16, bc: u16, n: u8) {
        let r = &self.e.ram;
        let t = self.e.romsym.StatLevelMultipliers;
        for i in 0..n as u16 {
            let level = self.r(levels + i);
            let row = t.addr + 2 * level.wrapping_sub(1) as u16;
            self.w(r.hMultiplicand, 0);
            let (hi, lo) = (self.r(de + 2 * i), self.r(de + 2 * i + 1));
            self.w(r.hMultiplicand + 1, hi);
            self.w(r.hMultiplicand + 2, lo);
            self.w(r.hMultiplier, self.rom(t.bank, row));
            self.multiply();
            self.w(r.hDivisor, self.rom(t.bank, row + 1));
            self.divide(4);
            let q = r.hQuotient;
            let (q2, q3) = (self.r(q + 2), self.r(q + 3));
            if q2 | q3 == 0 {
                self.w(q + 3, 1);
            } else if ((q2 as u16) << 8 | q3 as u16) >= MAX_STAT_VALUE {
                self.w(q + 3, MAX_STAT_VALUE as u8);
                self.w(q + 2, (MAX_STAT_VALUE >> 8) as u8);
            }
            let (q2, q3) = (self.r(q + 2), self.r(q + 3));
            self.w(bc + 2 * i, q2);
            self.w(bc + 2 * i + 1, q3);
        }
    }

    // --- rampage, forced switch, loops ---------------------------------------------------------

    /// `BattleCommand_CheckRampage`: count down Thrash and its kind; at the end the user
    /// becomes confused (unless its side has Safeguard). Skips to `rampage`.
    pub(crate) fn battle_command_check_rampage(&mut self) {
        let r = &self.e.ram;
        let de = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        if !self.bit(hl, SUBSTATUS_RAMPAGE) {
            return;
        }
        let n = self.r(de).wrapping_sub(1);
        self.w(de, n);
        if n == 0 {
            self.res(hl, SUBSTATUS_RAMPAGE);
            self.switch_turn();
            let safeguard = self.safe_check_safeguard();
            self.switch_turn();
            if !safeguard {
                self.set(hl, SUBSTATUS_CONFUSED);
                let a = (self.battle_random("BattleCommand_CheckRampage") & 1) + 2;
                // The confuse count follows the rollout count.
                self.w(de + 1, a);
            }
            self.emit(crate::Event::Changed);
        }
        let rampage = self.e.commands2.BattleCommand_Rampage;
        self.skip_to_command(rampage);
    }

    /// `BattleCommand_Rampage`: start Thrash, Outrage, Petal Dance (1 or 2 more turns).
    pub(crate) fn battle_command_rampage(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_STATUS) & SLP_MASK != 0 {
            return;
        }
        let de = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.set(hl, SUBSTATUS_RAMPAGE);
        let a = (self.battle_random("BattleCommand_Rampage") & 1) + 1;
        self.w(de, a);
        self.w(r.wSomeoneIsRampaging, 1);
    }

    /// `SetBattleDraw`.
    pub(crate) fn set_battle_draw(&mut self) {
        let a = self.e.ram.wBattleResult;
        let v = (self.r(a) & BATTLERESULT_BITMASK) | DRAW;
        self.w(a, v);
    }

    /// `BattleCommand_ForceSwitch`: Roar and Whirlwind.
    pub(crate) fn battle_command_force_switch(&mut self) {
        let r = &self.e.ram;
        let bt = self.r(r.wBattleType);
        if matches!(bt, BATTLETYPE_SHINY | BATTLETYPE_TRAP | BATTLETYPE_CELEBI | BATTLETYPE_SUICUNE) {
            return self.battle_command_force_switch_fail();
        }
        if self.player_turn() {
            if self.r(r.wAttackMissed) != 0 {
                return self.battle_command_force_switch_fail();
            }
            if self.r(r.wBattleMode) == WILD_BATTLE {
                return self.unsupported("Roar or Whirlwind in a wild battle");
            }
            // .trainer
            if self.find_alive_enemy_mons() || self.halted() {
                return self.battle_command_force_switch_fail();
            }
            if self.r(r.wEnemyGoesFirst) == 0 {
                return self.battle_command_force_switch_fail();
            }
            self.update_enemy_mon_in_party();
            self.w(r.wBattleAnimParam, 1);
            self.animate_current_move();
            let b = self.r(r.wOTPartyCount);
            let c = self.r(r.wCurOTMon);
            let d = loop {
                let a = self.battle_random("BattleCommand_ForceSwitch") & 7;
                if a >= b || a == c {
                    continue;
                }
                let hp = r.wOTPartyMon1HP + a as u16 * PARTYMON_STRUCT_LENGTH as u16;
                if self.r16(hp) == 0 {
                    continue;
                }
                break a;
            };
            self.w(r.wEnemySwitchMonIndex, d + 1);
            self.force_enemy_switch();
            if self.halted() {
                return;
            }
            self.spikes_damage();
        } else {
            // .force_player_switch
            if self.r(r.wAttackMissed) != 0 {
                return self.battle_command_force_switch_fail();
            }
            if self.r(r.wBattleMode) == WILD_BATTLE {
                return self.unsupported("Roar or Whirlwind in a wild battle");
            }
            // .vs_trainer
            if self.check_player_has_mon_to_switch_to() {
                return self.battle_command_force_switch_fail();
            }
            if self.r(r.wEnemyGoesFirst) == 1 {
                return self.battle_command_force_switch_fail();
            }
            self.update_battle_mon_in_party();
            self.w(r.wBattleAnimParam, 1);
            self.animate_current_move();
            let b = self.r(r.wPartyCount);
            let c = self.r(r.wCurBattleMon);
            let d = loop {
                let a = self.battle_random("BattleCommand_ForceSwitch") & 7;
                if a >= b || a == c {
                    continue;
                }
                let hp = r.wPartyMon1HP + a as u16 * PARTYMON_STRUCT_LENGTH as u16;
                if self.r16(hp) == 0 {
                    continue;
                }
                break a;
            };
            self.w(r.wCurPartyMon, d);
            self.switch_player_mon();
            if self.halted() {
                return;
            }
            self.spikes_damage();
        }
    }

    /// `BattleCommand_ForceSwitch.fail`.
    fn battle_command_force_switch_fail(&mut self) {
        self.battle_command_lower_sub();
        self.battle_command_move_delay();
        self.battle_command_raise_sub();
    }

    /// `CheckPlayerHasMonToSwitchTo`: true (carry) when no other party Pokémon has HP.
    pub(crate) fn check_player_has_mon_to_switch_to(&self) -> bool {
        let r = &self.e.ram;
        let cur = self.r(r.wCurBattleMon);
        for e in 0..self.r(r.wPartyCount) {
            if e == cur {
                continue;
            }
            if self.r16(r.wPartyMon1HP + e as u16 * PARTYMON_STRUCT_LENGTH as u16) != 0 {
                return false;
            }
        }
        true
    }

    /// `BattleCommand_EndLoop`: the hit count of multi-hit moves, and the loop back to
    /// `critical`. The count is kept in the user's rollout count; the first byte of its
    /// damage-taken word holds the number of hits for the text.
    pub(crate) fn battle_command_end_loop(&mut self) {
        let r = &self.e.ram;
        let (de, bc) = if self.player_turn() {
            (r.wPlayerRolloutCount, r.wPlayerDamageTaken)
        } else {
            (r.wEnemyRolloutCount, r.wEnemyDamageTaken)
        };
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        if self.bit(s3, SUBSTATUS_IN_LOOP) {
            // .in_loop
            let n = self.r(de).wrapping_sub(1);
            self.w(de, n);
            if n != 0 {
                return self.loop_back_to_critical();
            }
            return self.end_loop_done(bc);
        }
        self.set(s3, SUBSTATUS_IN_LOOP);
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let a = if effect == EFFECT_POISON_MULTI_HIT || effect == EFFECT_DOUBLE_HIT {
            1
        } else if effect == EFFECT_BEAT_UP {
            let count = if self.player_turn() {
                self.r(r.wPartyCount)
            } else if self.r(r.wBattleMode) == WILD_BATTLE {
                1
            } else {
                self.r(r.wOTPartyCount)
            };
            if count == 1 {
                // .only_one_beatup
                self.res(s3, SUBSTATUS_IN_LOOP);
                self.battle_command_beat_up_fail_text();
                return self.end_move_effect();
            }
            count - 1
        } else if effect == EFFECT_TRIPLE_KICK {
            let a = loop {
                let a = self.battle_random("BattleCommand_EndLoop") & 3;
                if a != 0 {
                    break a;
                }
            };
            let a = a - 1;
            if a == 0 {
                self.w(bc, 1);
                return self.end_loop_done(bc);
            }
            a
        } else {
            let mut a = self.battle_random("BattleCommand_EndLoop") & 3;
            if a >= 2 {
                a = self.battle_random("BattleCommand_EndLoop") & 3;
            }
            a + 1
        };
        // .double_hit
        self.w(de, a);
        self.w(bc, a + 1);
        self.loop_back_to_critical();
    }

    /// `BattleCommand_EndLoop.done_loop`.
    fn end_loop_done(&mut self, bc: u16) {
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.res(s3, SUBSTATUS_IN_LOOP);
        self.w(bc, 0);
    }

    /// `BattleCommand_EndLoop.loop_back_to_critical`: back up the script pointer to the
    /// `critical` command before it.
    fn loop_back_to_critical(&mut self) {
        let Some(critical) = self.command_id(self.e.commands2.BattleCommand_Critical) else {
            return self.unsupported("critical missing from BattleCommandPointers");
        };
        let at = self.e.ram.wBattleScriptBufferAddress;
        let mut p = u16::from_le_bytes([self.r(at), self.r(at + 1)]);
        loop {
            let a = self.r(p);
            p = p.wrapping_sub(1);
            if a == critical {
                break;
            }
        }
        self.set_script_ptr(p.wrapping_add(1));
    }

    // --- flinching, OHKO, charging -------------------------------------------------------------

    /// `BattleCommand_FakeOut`.
    pub(crate) fn battle_command_fake_out(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return;
        }
        if !self.check_substitute_opp()
            && self.var(BATTLE_VARS_STATUS_OPP) & (1 << FRZ | SLP_MASK) == 0
            && !self.check_opponent_went_first()
        {
            return self.flinch_target();
        }
        self.w(r.wAttackMissed, 1);
    }

    /// `BattleCommand_FlinchTarget`.
    pub(crate) fn battle_command_flinch_target(&mut self) {
        if self.check_substitute_opp() {
            return;
        }
        if self.var(BATTLE_VARS_STATUS_OPP) & (1 << FRZ | SLP_MASK) != 0 {
            return;
        }
        if self.check_opponent_went_first() {
            return;
        }
        if self.r(self.e.ram.wEffectFailed) != 0 {
            return;
        }
        self.flinch_target();
    }

    /// `FlinchTarget`.
    pub(crate) fn flinch_target(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        self.set(a, SUBSTATUS_FLINCHED);
        self.end_recharge_opp();
    }

    /// `CheckOpponentWentFirst`: true (nz) when the opponent moved first this turn.
    pub(crate) fn check_opponent_went_first(&self) -> bool {
        (self.r(self.e.ram.wEnemyGoesFirst) ^ self.turn()) != 0
    }

    /// `BattleCommand_HeldFlinch`: King's Rock.
    pub(crate) fn battle_command_held_flinch(&mut self) {
        if self.r(self.e.ram.wAttackMissed) != 0 {
            return;
        }
        if self.get_user_item().effect != HELD_FLINCH {
            return;
        }
        if self.check_substitute_opp() {
            return;
        }
        let c = self.get_user_item().param;
        if self.battle_random("BattleCommand_HeldFlinch") >= c {
            return;
        }
        self.end_recharge_opp();
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        self.set(a, SUBSTATUS_FLINCHED);
    }

    /// `BattleCommand_OHKO`: the level difference adds to the accuracy, then `CheckHit`.
    pub(crate) fn battle_command_ohko(&mut self) {
        let r = &self.e.ram;
        self.reset_damage();
        let no_effect = |b: &mut Self| {
            b.w(r.wCriticalHit, 0xff);
            b.w(r.wAttackMissed, 1);
        };
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return no_effect(self);
        }
        let (opp_level, user_level, acc) = if self.player_turn() {
            (r.wEnemyMonLevel, r.wBattleMonLevel, r.wPlayerMoveStruct + MOVE_ACC as u16)
        } else {
            (r.wBattleMonLevel, r.wEnemyMonLevel, r.wEnemyMoveStruct + MOVE_ACC as u16)
        };
        let Some(diff) = self.r(user_level).checked_sub(self.r(opp_level)) else {
            return no_effect(self);
        };
        let e = diff.wrapping_add(diff);
        let a = self.r(acc).checked_add(e).unwrap_or(0xff);
        self.w(acc, a);
        first_half("BattleCommand_CheckHit")(self);
        self.w16(r.wCurDamage, 0xffff);
        self.w(r.wCriticalHit, 2);
    }

    /// `BattleCommand_CheckCharge`: on a charge move's second turn, skip past `charge`.
    pub(crate) fn battle_command_check_charge(&mut self) {
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        if !self.bit(hl, SUBSTATUS_CHARGED) {
            return;
        }
        self.res(hl, SUBSTATUS_CHARGED);
        self.res(hl, SUBSTATUS_UNDERGROUND);
        self.res(hl, SUBSTATUS_FLYING);
        self.emit(crate::Event::Changed);
        let charge = self.e.commands2.BattleCommand_Charge;
        self.skip_to_command(charge);
    }

    /// `BattleCommand_Charge`: the first turn of a charge move (Fly and Dig go out of reach).
    pub(crate) fn battle_command_charge(&mut self) {
        let r = &self.e.ram;
        // (BattleCommand_ClearText: nothing to do.)
        if self.var(BATTLE_VARS_STATUS) & SLP_MASK != 0 {
            self.battle_command_move_delay();
            self.battle_command_raise_sub();
            return self.end_move_effect();
        }
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.set(s3, SUBSTATUS_CHARGED);
        self.battle_command_lower_sub();
        self.w(r.wNumHits, 0);
        self.w(r.wBattleAnimParam, 1);
        self.load_move_anim();
        let b = self.var(BATTLE_VARS_MOVE_ANIM);
        // (Flying and digging users disappear: the picture only.)
        if b != FLY && b != DIG {
            self.battle_command_raise_sub();
        }
        if b == FLY {
            self.set(s3, SUBSTATUS_FLYING);
        } else if b == DIG {
            self.set(s3, SUBSTATUS_UNDERGROUND);
        }
        self.emit(crate::Event::Changed);
        if !self.check_user_is_charging() {
            self.set_var(BATTLE_VARS_LAST_COUNTER_MOVE, b);
            self.set_var(BATTLE_VARS_LAST_MOVE, b);
        }
        // .mimic
        self.reset_damage();
        if self.var(BATTLE_VARS_MOVE_EFFECT) == EFFECT_SKULL_BASH {
            return self.skip_to_battle_command(super::ENDTURN);
        }
        self.end_move_effect();
    }

    /// `BattleCommand_TrapTarget`: Bind, Wrap, Fire Spin, Clamp, Whirlpool (2-5 turns).
    pub(crate) fn battle_command_trap_target(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return;
        }
        let s = &self.e.commands2;
        let (hl, de) = if self.player_turn() {
            (r.wEnemyWrapCount, s.wEnemyTrappingMove.addr)
        } else {
            (r.wPlayerWrapCount, s.wPlayerTrappingMove.addr)
        };
        if self.r(hl) != 0 {
            return;
        }
        if self.var(BATTLE_VARS_SUBSTATUS4_OPP) & (1 << SUBSTATUS_SUBSTITUTE) != 0 {
            return;
        }
        let a = (self.battle_random("BattleCommand_TrapTarget") & 0b11) + 3;
        self.w(hl, a);
        let anim = self.var(BATTLE_VARS_MOVE_ANIM);
        self.w(de, anim);
        self.emit(crate::Event::Changed);
    }

    // --- recoil, confusion, paralysis ------------------------------------------------------------

    /// `BattleCommand_Recoil`: a quarter of the damage dealt (at least 1) off the user.
    pub(crate) fn battle_command_recoil(&mut self) {
        let r = &self.e.ram;
        let max_at = self.user(r.wBattleMonMaxHP, r.wEnemyMonMaxHP);
        let hp_at = max_at - 2;
        let mut bc = self.r16(r.wCurDamage) >> 2;
        if bc == 0 {
            bc = 1;
        }
        self.w(r.wHPBuffer1 + 1, self.r(max_at));
        self.w(r.wHPBuffer1, self.r(max_at + 1));
        let hp = self.r16(hp_at);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let new = hp.checked_sub(bc).unwrap_or(0);
        self.w16(hp_at, new);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        self.w(r.wWhichHPBar, if self.player_turn() { 1 } else { 0 });
        let on_player = self.player_turn();
        self.damage_event(on_player, hp - new);
    }

    /// `BattleCommand_ConfuseTarget`: a move's added confusion.
    pub(crate) fn battle_command_confuse_target(&mut self) {
        if self.get_opponent_item().effect == HELD_PREVENT_CONFUSE {
            return;
        }
        if self.r(self.e.ram.wEffectFailed) != 0 || self.safe_check_safeguard() || self.check_substitute_opp() {
            return;
        }
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        if self.bit(hl, SUBSTATUS_CONFUSED) {
            return;
        }
        self.battle_command_finish_confusing_target();
    }

    /// `BattleCommand_Confuse`: Supersonic, Confuse Ray, Sweet Kiss.
    pub(crate) fn battle_command_confuse(&mut self) {
        let r = &self.e.ram;
        let item = self.get_opponent_item();
        if item.effect == HELD_PREVENT_CONFUSE {
            let id = self.r(item.at);
            self.w(r.wNamedObjectIndex, id);
            return self.animate_failed_move();
        }
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        if self.bit(hl, SUBSTATUS_CONFUSED) {
            return self.animate_failed_move();
        }
        if self.check_substitute_opp() || self.r(r.wAttackMissed) != 0 {
            return self.battle_command_confuse_check_snore_swagger_confuse_hit();
        }
        self.battle_command_finish_confusing_target();
    }

    /// `BattleCommand_FinishConfusingTarget`: confuse the opponent for 2-5 turns.
    pub(crate) fn battle_command_finish_confusing_target(&mut self) {
        let r = &self.e.ram;
        let bc = self.opp(r.wPlayerConfuseCount, r.wEnemyConfuseCount);
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        self.set(hl, SUBSTATUS_CONFUSED);
        let a = (self.battle_random("BattleCommand_FinishConfusingTarget") & 0b11) + 2;
        self.w(bc, a);
        self.emit(crate::Event::Changed);
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        if !matches!(effect, EFFECT_CONFUSE_HIT | EFFECT_SNORE | EFFECT_SWAGGER) {
            self.animate_current_move();
        }
        self.play_opponent_battle_anim(ANIM_CONFUSED);
        let item = self.get_opponent_item();
        if item.effect == HELD_HEAL_STATUS || item.effect == HELD_HEAL_CONFUSION {
            self.use_confusion_healing_item();
        }
    }

    /// `BattleCommand_Confuse_CheckSnore_Swagger_ConfuseHit`.
    fn battle_command_confuse_check_snore_swagger_confuse_hit(&mut self) {
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        if matches!(effect, EFFECT_CONFUSE_HIT | EFFECT_SNORE | EFFECT_SWAGGER) {
            return;
        }
        self.print_didnt_affect2();
    }

    /// `BattleCommand_Paralyze`: Thunder Wave, Stun Spore, Glare.
    pub(crate) fn battle_command_paralyze(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_STATUS_OPP) & (1 << PAR) != 0 {
            return self.animate_failed_move();
        }
        if self.r(r.wTypeModifier) & 0x7f == 0 {
            return self.animate_failed_move();
        }
        let item = self.get_opponent_item();
        if item.effect == HELD_PREVENT_PARALYZE {
            let id = self.r(item.at);
            self.w(r.wNamedObjectIndex, id);
            return self.animate_failed_move();
        }
        if self.ai_may_fail() && self.battle_random("BattleCommand_Paralyze") < percent(25) + 1 {
            return self.print_didnt_affect2();
        }
        let st = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(st) != 0 || self.r(r.wAttackMissed) != 0 || self.check_substitute_opp() {
            return self.print_didnt_affect2();
        }
        self.animate_current_move();
        self.set(st, PAR);
        self.update_opponent_in_party();
        self.emit(crate::Event::Changed);
        self.apply_prz_effect_on_speed();
        if self.halted() {
            return;
        }
        self.use_held_status_healing_item();
    }

    /// `CheckMoveTypeMatchesTarget`: true (z) when the move's type is one of the opponent's
    /// types (never for a Normal move).
    pub(crate) fn check_move_type_matches_target(&self) -> bool {
        let r = &self.e.ram;
        let hl = self.opp(r.wBattleMonType1, r.wEnemyMonType1);
        let t = self.var(BATTLE_VARS_MOVE_TYPE);
        if t == NORMAL {
            return false;
        }
        t == self.r(hl) || t == self.r(hl + 1)
    }

    /// `BattleCommand_RechargeNextTurn`.
    pub(crate) fn battle_command_recharge_next_turn(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        self.set(a, SUBSTATUS_RECHARGE);
    }

    /// `EndRechargeOpp`.
    pub(crate) fn end_recharge_opp(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS4_OPP);
        self.res(a, SUBSTATUS_RECHARGE);
    }

    /// `BattleCommand_DoubleFlyingDamage`: Gust and Twister on a flying target.
    pub(crate) fn battle_command_double_flying_damage(&mut self) {
        if self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_FLYING) == 0 {
            return;
        }
        self.double_damage();
    }

    /// `BattleCommand_DoubleUndergroundDamage`: Earthquake and Magnitude on a digging target.
    pub(crate) fn battle_command_double_underground_damage(&mut self) {
        if self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_UNDERGROUND) == 0 {
            return;
        }
        self.double_damage();
    }

    /// `DoubleDamage`: `wCurDamage` doubled, $ffff on overflow.
    pub(crate) fn double_damage(&mut self) {
        let a = self.e.ram.wCurDamage;
        let d = self.r16(a) as u32 * 2;
        self.w16(a, if d > 0xffff { 0xffff } else { d as u16 });
    }

    // --- stats reset, healing, screens -----------------------------------------------------------

    /// `BattleCommand_ResetStats`: Haze.
    pub(crate) fn battle_command_reset_stats(&mut self) {
        let r = &self.e.ram;
        self.fill(r.wPlayerStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
        self.fill(r.wEnemyStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
        self.emit(crate::Event::Changed);
        let turn = self.turn();
        self.set_player_turn();
        self.calc_player_stats();
        if self.halted() {
            return;
        }
        self.set_enemy_turn();
        self.calc_enemy_stats();
        self.w(r.hBattleTurn, turn);
        self.animate_current_move();
    }

    /// `BattleCommand_Heal`: Recover, Soft-Boiled, Milk Drink, Rest.
    pub(crate) fn battle_command_heal(&mut self) {
        let r = &self.e.ram;
        let (hp, max) = if self.player_turn() { (r.wBattleMonHP, r.wBattleMonMaxHP) } else { (r.wEnemyMonHP, r.wEnemyMonMaxHP) };
        let b = self.var(BATTLE_VARS_MOVE_ANIM);
        if self.r16(hp) == self.r16(max) {
            // .hp_full
            return self.animate_failed_move();
        }
        let bc = if b == REST {
            self.battle_command_move_delay();
            let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5);
            self.res(s5, SUBSTATUS_TOXIC);
            let st = self.var_addr(BATTLE_VARS_STATUS);
            self.w(st, REST_SLEEP_TURNS + 1);
            self.emit(crate::Event::Changed);
            if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
            if self.halted() {
                return;
            }
            self.get_max_hp()
        } else {
            self.get_half_max_hp()
        };
        if self.halted() {
            return;
        }
        self.animate_current_move();
        self.switch_turn();
        self.restore_hp(bc);
        self.switch_turn();
        self.update_user_in_party();
    }

    /// `BattleCommand_Screen`: Light Screen and Reflect (5 turns).
    pub(crate) fn battle_command_screen(&mut self) {
        let r = &self.e.ram;
        let (hl, bc) = if self.player_turn() {
            (r.wPlayerScreens, r.wPlayerLightScreenCount)
        } else {
            (r.wEnemyScreens, r.wEnemyLightScreenCount)
        };
        let (bit, count) = if self.var(BATTLE_VARS_MOVE_EFFECT) == EFFECT_LIGHT_SCREEN {
            (SCREENS_LIGHT_SCREEN, bc)
        } else {
            // The Reflect count follows the Light Screen count.
            (SCREENS_REFLECT, bc + 1)
        };
        if self.bit(hl, bit) {
            return self.animate_failed_move();
        }
        self.set(hl, bit);
        self.w(count, 5);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_ArenaTrap`: Mean Look, Spider Web (the flag goes on the user's
    /// SubStatus5, as in the game).
    pub(crate) fn battle_command_arena_trap(&mut self) {
        if self.check_hidden_opponent() {
            return self.animate_failed_move();
        }
        let hl = self.var_addr(BATTLE_VARS_SUBSTATUS5);
        if self.bit(hl, SUBSTATUS_CANT_RUN) {
            return self.animate_failed_move();
        }
        self.set(hl, SUBSTATUS_CANT_RUN);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Defrost`: Flame Wheel and Sacred Fire thaw the user.
    pub(crate) fn battle_command_defrost(&mut self) {
        let r = &self.e.ram;
        let hl = self.var_addr(BATTLE_VARS_STATUS);
        if !self.bit(hl, FRZ) {
            return;
        }
        self.res(hl, FRZ);
        if self.player_turn() || self.r(r.wBattleMode) != WILD_BATTLE {
            let p = self.user_party_attr(MON_STATUS);
            self.res(p, FRZ);
        }
        self.emit(crate::Event::Changed);
    }

    /// `SafeCheckSafeguard`: true (nz) when the opponent's side has Safeguard.
    pub(crate) fn safe_check_safeguard(&self) -> bool {
        let r = &self.e.ram;
        self.bit(self.opp(r.wPlayerScreens, r.wEnemyScreens), SCREENS_SAFEGUARD)
    }

    /// `BattleCommand_CheckSafeguard`.
    pub(crate) fn battle_command_check_safeguard(&mut self) {
        let r = &self.e.ram;
        if !self.safe_check_safeguard() {
            return;
        }
        self.w(r.wAttackMissed, 1);
        self.battle_command_move_delay();
        self.end_move_effect();
    }

    /// `BattleCommand_TimeBasedHealContinue` (`HealMorn`, `HealDay`, `HealNite`): Morning
    /// Sun, Synthesis, Moonlight. Half the max HP, a quarter outside the move's time of day;
    /// doubled in sun, halved in other weather.
    pub(crate) fn battle_command_time_based_heal_continue(&mut self, b: u8) {
        let r = &self.e.ram;
        let (max, hp) = if self.player_turn() { (r.wBattleMonMaxHP, r.wBattleMonHP) } else { (r.wEnemyMonMaxHP, r.wEnemyMonHP) };
        if self.r16(max) == self.r16(hp) {
            // .Full
            return self.animate_failed_move();
        }
        let mut c: u8 = 2;
        if self.r(r.wLinkMode) == 0 && self.r(self.e.commands2.wTimeOfDay.addr) != b {
            c -= 1;
        }
        let weather = self.r(r.wBattleWeather);
        if weather != 0 {
            c += 1;
            if weather != WEATHER_SUN {
                c -= 2;
            }
        }
        let bc = match c {
            0 => self.get_eighth_max_hp(),
            1 => self.get_quarter_max_hp(),
            2 => self.get_half_max_hp(),
            _ => self.get_max_hp(),
        };
        if self.halted() {
            return;
        }
        self.animate_current_move();
        self.switch_turn();
        self.restore_hp(bc);
        self.switch_turn();
        self.update_user_in_party();
    }

    /// `BattleCommand_DoubleMinimizeDamage`: Stomp on a minimized target.
    pub(crate) fn battle_command_double_minimize_damage(&mut self) {
        let r = &self.e.ram;
        let hl = self.opp(r.wPlayerMinimized, r.wEnemyMinimized);
        if self.r(hl) == 0 {
            return;
        }
        self.double_damage();
    }

    /// `BattleCommand_SkipSunCharge`: SolarBeam in sun skips the charging turn.
    pub(crate) fn battle_command_skip_sun_charge(&mut self) {
        if self.r(self.e.ram.wBattleWeather) != WEATHER_SUN {
            return;
        }
        let charge = self.e.commands2.BattleCommand_Charge;
        self.skip_to_command(charge);
    }

    // --- small helpers other effects use ---------------------------------------------------------

    /// `CheckHiddenOpponent`: true (nz) when the opponent is flying or underground.
    pub(crate) fn check_hidden_opponent(&self) -> bool {
        self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) != 0
    }

    /// `PlayOpponentBattleAnim`: animation `de` on the opponent (`wFXAnimID`, `wNumHits`).
    pub(crate) fn play_opponent_battle_anim(&mut self, de: u16) {
        let r = &self.e.ram;
        self.w(r.wFXAnimID, de as u8);
        self.w(r.wFXAnimID + 1, (de >> 8) as u8);
        self.w(r.wNumHits, 0);
    }

    /// `ClearLastMove`.
    pub(crate) fn clear_last_move(&mut self) {
        self.set_var(BATTLE_VARS_LAST_COUNTER_MOVE, 0);
        self.set_var(BATTLE_VARS_LAST_MOVE, 0);
    }

    /// `ResetActorDisable`.
    pub(crate) fn reset_actor_disable(&mut self) {
        let r = &self.e.ram;
        if self.player_turn() {
            self.w(r.wPlayerDisableCount, 0);
            self.w(r.wDisabledMove, 0);
        } else {
            self.w(r.wEnemyDisableCount, 0);
            self.w(r.wEnemyDisabledMove, 0);
        }
    }

    /// `CheckUserMove`: true (z) when the user knows move `a`.
    pub(crate) fn check_user_move(&self, a: u8) -> bool {
        let r = &self.e.ram;
        let de = self.user(r.wBattleMonMoves, r.wEnemyMonMoves);
        (0..NUM_MOVES as u16).any(|i| self.r(de + i) == a)
    }

    /// `ResetTurn`: run the move just chosen (Metronome, Mirror Move, Sleep Talk) as a charged
    /// move, then end the calling script.
    pub(crate) fn reset_turn(&mut self) {
        let r = &self.e.ram;
        let hl = self.user(r.wPlayerCharging, r.wEnemyCharging);
        self.w(hl, 1);
        self.w(r.wAlreadyDisobeyed, 0);
        self.do_move();
        self.end_move_effect();
    }

    /// `PrintDidntAffect2`, `FailMove`, `BattleEffect_ButItFailed`: the failed animation (the
    /// text changes nothing).
    pub(crate) fn print_didnt_affect2(&mut self) {
        self.animate_failed_move();
    }

    pub(crate) fn fail_move(&mut self) {
        self.animate_failed_move();
    }

    pub(crate) fn battle_effect_but_it_failed(&mut self) {
        self.animate_failed_move();
    }

    /// `FailMimic`, `PrintButItFailed`, `TryPrintButItFailed`, `PrintDidntAffect`,
    /// `PrintDoesntAffect`, `PrintNothingHappened`, `PrintParalyze`: text only.
    pub(crate) fn fail_mimic(&mut self) {}

    pub(crate) fn print_but_it_failed(&mut self) {}

    pub(crate) fn try_print_but_it_failed(&mut self) {}

    pub(crate) fn print_didnt_affect(&mut self) {}

    pub(crate) fn print_doesnt_affect(&mut self) {}

    pub(crate) fn print_nothing_happened(&mut self) {}

    pub(crate) fn print_paralyze(&mut self) {}

    // --- stubs of routines owned by other modules (removed at merge) ---

    /// `UseHeldStatusHealingItem` (core.asm): true (z) when no item was used.
    pub(crate) fn use_held_status_healing_item(&mut self) -> bool {
        self.unsupported("UseHeldStatusHealingItem");
        true
    }

    /// `UseConfusionHealingItem` (core.asm).
    pub(crate) fn use_confusion_healing_item(&mut self) {
        self.unsupported("UseConfusionHealingItem");
    }

    /// `ApplyPrzEffectOnSpeed` (core.asm): quarters the speed of the side whose turn it is not.
    pub(crate) fn apply_prz_effect_on_speed(&mut self) {
        self.unsupported("ApplyPrzEffectOnSpeed");
    }

    /// `ApplyBrnEffectOnAttack` (core.asm): halves the attack of the side whose turn it is not.
    pub(crate) fn apply_brn_effect_on_attack(&mut self) {
        self.unsupported("ApplyBrnEffectOnAttack");
    }

    /// `BadgeStatBoosts` (core.asm).
    pub(crate) fn badge_stat_boosts(&mut self) {
        self.unsupported("BadgeStatBoosts");
    }

    /// `GetMaxHP` (core.asm): bc.
    pub(crate) fn get_max_hp(&mut self) -> u16 {
        self.unsupported("GetMaxHP");
        0
    }

    /// `GetHalfMaxHP` (core.asm): bc.
    pub(crate) fn get_half_max_hp(&mut self) -> u16 {
        self.unsupported("GetHalfMaxHP");
        0
    }

    /// `GetQuarterMaxHP` (core.asm): bc.
    pub(crate) fn get_quarter_max_hp(&mut self) -> u16 {
        self.unsupported("GetQuarterMaxHP");
        0
    }

    /// `GetEighthMaxHP` (core.asm): bc.
    pub(crate) fn get_eighth_max_hp(&mut self) -> u16 {
        self.unsupported("GetEighthMaxHP");
        0
    }

    /// `RestoreHP` (core.asm): bc HP to the side whose turn it is not.
    pub(crate) fn restore_hp(&mut self, bc: u16) {
        let _ = bc;
        self.unsupported("RestoreHP");
    }

    /// `ForceEnemySwitch` (core.asm).
    pub(crate) fn force_enemy_switch(&mut self) {
        self.unsupported("ForceEnemySwitch");
    }

    /// `SwitchPlayerMon` (core.asm).
    pub(crate) fn switch_player_mon(&mut self) {
        self.unsupported("SwitchPlayerMon");
    }

    /// `SpikesDamage` (core.asm).
    pub(crate) fn spikes_damage(&mut self) {
        self.unsupported("SpikesDamage");
    }

    /// `FindAliveEnemyMons` (ai/switch.asm): true (carry) when no other enemy can come in.
    pub(crate) fn find_alive_enemy_mons(&mut self) -> bool {
        self.unsupported("FindAliveEnemyMons");
        true
    }

    /// `BattleCommand_BeatUpFailText` (move_effects/beat_up.asm).
    pub(crate) fn battle_command_beat_up_fail_text(&mut self) {
        self.unsupported("BattleCommand_BeatUpFailText");
    }
}
