//! `engine/battle/move_effects/*.asm` and `engine/battle/hidden_power.asm`: the commands of
//! individual moves.
//!
//! Also here, because only these files call them: `ClearLastMove`, `ResetActorDisable`,
//! `CheckUserMove`, `ResetTurn`, `BattleEffect_ButItFailed` and `FailMimic` from
//! `effect_commands.asm`.
//!
//! What is not covered (the battle stops as unsupported): link and Battle Tower paths, the
//! player's Baton Pass (its party menu), Teleport out of a wild battle, Future Sight failing
//! (the game pops `DoMove`'s return address, which `run_script` cannot do yet), and the scans
//! for a move that run off the end of work RAM.

use super::Command;
use crate::Battle;
use crate::consts::*;
use crate::home::percent;

#[cfg(test)]
mod tests;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.move_effects`. RAM symbols are used
    /// through their `.addr`.
    MoveEffectSyms: crystal::Sym, |s| s;
    // ROM tables
    MetronomeExcepts, PresentPower, MagnitudePower, MailItems,
    // RAM
    wStringBuffer1, wPayDayMoney, wTextDecimalByte, wNamedObjectType, wEnemyBackupDVs,
    wBattleMonStats, wBattleMonStructEnd, wOTPartyMon1Status, wPlayerTrappingMove,
    wEnemyTrappingMove, wWildMonPP, wWildMonMoves, wCurPartyLevel, wCurBeatUpPartyMon,
    wBeatUpHitAtLeastOnce, wBaseDefense, wBaseAttack, wMonType, wTempMonDVs,
    wApplyStatLevelMultipliersToEnemy,
}

pub(super) fn lookup(name: &str) -> Option<Command> {
    let f: Command = match name {
        "BattleCommand_Splash" => |b| b.battle_command_splash(),
        "BattleCommand_Rage" => |b| b.battle_command_rage(),
        "BattleCommand_HiddenPower" => |b| b.battle_command_hidden_power(),
        "BattleCommand_DestinyBond" => |b| b.battle_command_destiny_bond(),
        "BattleCommand_StartRain" => |b| b.battle_command_start_rain(),
        "BattleCommand_StartSun" => |b| b.battle_command_start_sun(),
        "BattleCommand_StartSandstorm" => |b| b.battle_command_start_sandstorm(),
        "BattleCommand_Snore" => |b| b.battle_command_snore(),
        "BattleCommand_FocusEnergy" => |b| b.battle_command_focus_energy(),
        "BattleCommand_Mist" => |b| b.battle_command_mist(),
        "BattleCommand_Endure" => |b| b.battle_command_endure(),
        "BattleCommand_Protect" => |b| b.battle_command_protect(),
        "BattleCommand_ThunderAccuracy" => |b| b.battle_command_thunder_accuracy(),
        "BattleCommand_LockOn" => |b| b.battle_command_lock_on(),
        "BattleCommand_Foresight" => |b| b.battle_command_foresight(),
        "BattleCommand_Safeguard" => |b| b.battle_command_safeguard(),
        "BattleCommand_Pursuit" => |b| b.battle_command_pursuit(),
        "BattleCommand_PayDay" => |b| b.battle_command_pay_day(),
        "BattleCommand_Spikes" => |b| b.battle_command_spikes(),
        "BattleCommand_HappinessPower" => |b| b.battle_command_happiness_power(),
        "BattleCommand_FrustrationPower" => |b| b.battle_command_frustration_power(),
        "BattleCommand_GetMagnitude" => |b| b.battle_command_get_magnitude(),
        "BattleCommand_Selfdestruct" => |b| b.battle_command_selfdestruct(),
        "BattleCommand_TripleKick" => |b| b.battle_command_triple_kick(),
        "BattleCommand_KickCounter" => |b| b.battle_command_kick_counter(),
        "BattleCommand_BellyDrum" => |b| b.battle_command_belly_drum(),
        "BattleCommand_HealBell" => |b| b.battle_command_heal_bell(),
        "BattleCommand_ClearHazards" => |b| b.battle_command_clear_hazards(),
        "BattleCommand_Nightmare" => |b| b.battle_command_nightmare(),
        "BattleCommand_PerishSong" => |b| b.battle_command_perish_song(),
        "BattleCommand_LeechSeed" => |b| b.battle_command_leech_seed(),
        "BattleCommand_Metronome" => |b| b.battle_command_metronome(),
        "BattleCommand_PsychUp" => |b| b.battle_command_psych_up(),
        "BattleCommand_Mimic" => |b| b.battle_command_mimic(),
        "BattleCommand_MirrorMove" => |b| b.battle_command_mirror_move(),
        "BattleCommand_FuryCutter" => |b| b.battle_command_fury_cutter(),
        "BattleCommand_Counter" => |b| b.battle_command_counter(),
        "BattleCommand_MirrorCoat" => |b| b.battle_command_mirror_coat(),
        "BattleCommand_Conversion" => |b| b.battle_command_conversion(),
        "BattleCommand_Conversion2" => |b| b.battle_command_conversion2(),
        "BattleCommand_Disable" => |b| b.battle_command_disable(),
        "BattleCommand_Attract" => |b| b.battle_command_attract(),
        "BattleCommand_CheckFutureSight" => |b| b.battle_command_check_future_sight(),
        "BattleCommand_FutureSight" => |b| b.battle_command_future_sight(),
        "BattleCommand_Curse" => |b| b.battle_command_curse(),
        "BattleCommand_PainSplit" => |b| b.battle_command_pain_split(),
        "BattleCommand_CheckCurl" => |b| b.battle_command_check_curl(),
        "BattleCommand_RolloutPower" => |b| b.battle_command_rollout_power(),
        "BattleCommand_StoreEnergy" => |b| b.battle_command_store_energy(),
        "BattleCommand_UnleashEnergy" => |b| b.battle_command_unleash_energy(),
        "BattleCommand_Spite" => |b| b.battle_command_spite(),
        "BattleCommand_Present" => |b| b.battle_command_present(),
        "BattleCommand_Substitute" => |b| b.battle_command_substitute(),
        "BattleCommand_Teleport" => |b| b.battle_command_teleport(),
        "BattleCommand_Thief" => |b| b.battle_command_thief(),
        "BattleCommand_Sketch" => |b| b.battle_command_sketch(),
        "BattleCommand_Encore" => |b| b.battle_command_encore(),
        "BattleCommand_SleepTalk" => |b| b.battle_command_sleep_talk(),
        "BattleCommand_Transform" => |b| b.battle_command_transform(),
        "BattleCommand_BatonPass" => |b| b.battle_command_baton_pass(),
        "BattleCommand_BeatUp" => |b| b.battle_command_beat_up(),
        "BattleCommand_BeatUpFailText" => |b| b.battle_command_beat_up_fail_text(),
        _ => return None,
    };
    Some(f)
}

// --- helpers of this file (free functions, so they cannot clash with other modules' methods) ---

/// The script byte of the battle command routine `name` (`foo_command` in the asm), from the
/// ROM's own command table.
fn command_id(b: &Battle, name: &str) -> Option<u8> {
    b.e.command_names.iter().position(|n| n == name).map(|i| i as u8)
}

/// `ld b, foo_command` / `jp SkipToBattleCommand` (b is left holding the command).
fn skip_to(b: &mut Battle, name: &str) {
    let Some(id) = command_id(b, name) else {
        return b.unsupported(format!("{name} is not in this ROM's command table"));
    };
    b.regs.b = id;
    b.skip_to_battle_command(id);
}

/// Call another battle command by its routine name (for the ones another module keeps
/// private: `BattleCommand_Stab`, `BattleCommand_ResetTypeMatchup`).
fn call_command(b: &mut Battle, name: &str) {
    match super::handler(name) {
        Some(f) => f(b),
        None => b.unsupported(format!("{name} (called from a move effect)")),
    }
}

/// `GetMoveName` (the name itself is not needed): the `GetName` state it leaves.
fn get_move_name(b: &mut Battle) {
    let r = &b.e.ram;
    b.w(b.e.move_effects.wNamedObjectType.addr, MOVE_NAME);
    let v = b.r(r.wNamedObjectIndex);
    b.w(r.wCurSpecies, v);
}

/// `GetItemName`: as [`get_move_name`] (TM and HM names keep `wNamedObjectIndex` as it was).
fn get_item_name(b: &mut Battle) {
    let r = &b.e.ram;
    let v = b.r(r.wNamedObjectIndex);
    if v < TM01 {
        b.w(r.wCurSpecies, v);
        b.w(b.e.move_effects.wNamedObjectType.addr, ITEM_NAME);
    }
}

/// `ItemIsMail` (`engine/pokemon/mail_2.asm`): true (carry) when item `d` is a mail.
fn item_is_mail(b: &Battle, d: u8) -> bool {
    b.in_rom_array(b.e.move_effects.MailItems, 1, d)
}

/// The asm's `ld hl, wCurDamage + 1 / sla [hl] / dec hl / rl [hl]`, capped at `$ffff` on
/// overflow. True when it overflowed (and was capped).
fn double_damage(b: &mut Battle) -> bool {
    let at = b.e.ram.wCurDamage;
    let v = b.r16(at) as u32 * 2;
    if v > 0xffff {
        b.w16(at, 0xffff);
        true
    } else {
        b.w16(at, v as u16);
        false
    }
}

/// `BattleCommand_LowerSub` with `wBattleAnimParam` kept (the `push af` / `pop af` around it).
fn lower_sub_keep_anim_param(b: &mut Battle) {
    let at = b.e.ram.wBattleAnimParam;
    let p = b.r(at);
    b.battle_command_lower_sub();
    b.w(at, p);
}

/// The asm's unbounded `inc c / ld a, [hli] / cp b / jr nz` scans for move `mv` from `from`:
/// the index of the first match. The game would read on through memory; this stops (None) at
/// the end of work RAM, where the image ends.
fn scan_for_move(b: &Battle, from: u16, mv: u8) -> Option<u8> {
    let mut p = from;
    let mut c: u8 = 0;
    while p <= 0xdfff {
        if b.r(p) == mv {
            return Some(c);
        }
        p += 1;
        c = c.wrapping_add(1);
    }
    None
}

/// `FailMimic`: "But it failed!" (text only).
fn fail_mimic(_b: &mut Battle) {}

/// The HP of one side changed from `old` (for the events).
fn hp_event(b: &mut Battle, on_player: bool, old: u16) {
    let r = &b.e.ram;
    let new = b.r16(if on_player { r.wBattleMonHP } else { r.wEnemyMonHP });
    if new < old {
        b.damage_event(on_player, old - new);
    } else if new > old {
        b.emit(crate::Event::Heal { on_player, hp_after: new });
    }
}

impl Battle<'_> {
    // --- helpers from effect_commands.asm only the move effects use -----------------------------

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

    /// `CheckUserMove`: true (z) when the user's battle moves include `a`.
    pub(crate) fn check_user_move(&self, a: u8) -> bool {
        let r = &self.e.ram;
        let moves = self.user(r.wBattleMonMoves, r.wEnemyMonMoves);
        (0..NUM_MOVES as u16).any(|i| self.r(moves + i) == a)
    }

    /// `ResetTurn`: run the move now in the user's move struct as if charging (no PP, no
    /// "last move"), then end the calling move's script.
    pub(crate) fn reset_turn(&mut self) {
        let r = &self.e.ram;
        let at = self.user(r.wPlayerCharging, r.wEnemyCharging);
        self.w(at, 1);
        self.w(r.wAlreadyDisobeyed, 0);
        self.do_move();
        if self.halted() {
            return;
        }
        self.end_move_effect();
    }

    /// `BattleEffect_ButItFailed`.
    pub(crate) fn battle_effect_but_it_failed(&mut self) {
        self.animate_failed_move();
        self.print_but_it_failed();
    }

    // --- one-liners: splash, rage, destiny_bond, weather, mist, focus_energy, ... ----------------

    /// `BattleCommand_Splash`.
    fn battle_command_splash(&mut self) {
        self.animate_current_move();
        self.print_nothing_happened();
    }

    /// `BattleCommand_Rage`.
    fn battle_command_rage(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        self.set(a, SUBSTATUS_RAGE);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_DestinyBond`.
    fn battle_command_destiny_bond(&mut self) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS5);
        self.set(a, SUBSTATUS_DESTINY_BOND);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_StartRain`, `BattleCommand_StartSun`: five turns of the weather.
    fn start_weather(&mut self, weather: u8) {
        let r = &self.e.ram;
        self.w(r.wBattleWeather, weather);
        self.w(r.wWeatherCount, 5);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    fn battle_command_start_rain(&mut self) {
        self.start_weather(WEATHER_RAIN);
    }

    fn battle_command_start_sun(&mut self) {
        self.start_weather(WEATHER_SUN);
    }

    /// `BattleCommand_StartSandstorm`: fails when a sandstorm is already up.
    fn battle_command_start_sandstorm(&mut self) {
        if self.r(self.e.ram.wBattleWeather) == WEATHER_SANDSTORM {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.start_weather(WEATHER_SANDSTORM);
    }

    /// `BattleCommand_Snore`: fails unless the user is asleep.
    fn battle_command_snore(&mut self) {
        if self.var(BATTLE_VARS_STATUS) & SLP_MASK != 0 {
            return;
        }
        self.reset_damage();
        self.w(self.e.ram.wAttackMissed, 1);
        self.fail_move();
        self.end_move_effect();
    }

    /// `BattleCommand_FocusEnergy` and `BattleCommand_Mist`: set a SubStatus4 flag, failing
    /// when it is already set.
    fn set_substatus4_once(&mut self, flag: u8) {
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        if self.bit(a, flag) {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.set(a, flag);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    fn battle_command_focus_energy(&mut self) {
        self.set_substatus4_once(SUBSTATUS_FOCUS_ENERGY);
    }

    fn battle_command_mist(&mut self) {
        self.set_substatus4_once(SUBSTATUS_MIST);
    }

    /// `BattleCommand_ThunderAccuracy`: Thunder's accuracy in rain (100%) and sun (50%).
    fn battle_command_thunder_accuracy(&mut self) {
        let at = self.var_addr(BATTLE_VARS_MOVE_TYPE) + 1;
        let weather = self.r(self.e.ram.wBattleWeather);
        if weather == WEATHER_RAIN {
            self.w(at, percent(100));
        } else if weather == WEATHER_SUN {
            self.w(at, percent(50) + 1);
        }
    }

    /// `BattleCommand_LockOn`.
    fn battle_command_lock_on(&mut self) {
        if self.check_substitute_opp() || self.r(self.e.ram.wAttackMissed) != 0 {
            self.animate_failed_move();
            return self.print_didnt_affect();
        }
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        self.set(a, SUBSTATUS_LOCK_ON);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Foresight`.
    fn battle_command_foresight(&mut self) {
        if self.r(self.e.ram.wAttackMissed) != 0 || self.check_hidden_opponent() {
            return self.fail_move();
        }
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        if self.bit(a, SUBSTATUS_IDENTIFIED) {
            return self.fail_move();
        }
        self.set(a, SUBSTATUS_IDENTIFIED);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Safeguard`.
    fn battle_command_safeguard(&mut self) {
        let r = &self.e.ram;
        let (screens, count) = if self.player_turn() {
            (r.wPlayerScreens, r.wPlayerSafeguardCount)
        } else {
            (r.wEnemyScreens, r.wEnemySafeguardCount)
        };
        if self.bit(screens, SCREENS_SAFEGUARD) {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.set(screens, SCREENS_SAFEGUARD);
        self.w(count, 5);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Spikes`: on the opponent's side.
    fn battle_command_spikes(&mut self) {
        let r = &self.e.ram;
        let screens = self.opp(r.wPlayerScreens, r.wEnemyScreens);
        if self.bit(screens, SCREENS_SPIKES) {
            return self.fail_move();
        }
        self.set(screens, SCREENS_SPIKES);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Pursuit`: double damage on an opponent that is switching out.
    fn battle_command_pursuit(&mut self) {
        let r = &self.e.ram;
        let switching = self.opp(r.wPlayerIsSwitching, r.wEnemyIsSwitching);
        if self.r(switching) == 0 {
            return;
        }
        double_damage(self);
    }

    /// `BattleCommand_PayDay`: twice the user's level into `wPayDayMoney` (3 bytes).
    fn battle_command_pay_day(&mut self) {
        let r = &self.e.ram;
        let m = &self.e.move_effects;
        self.w(m.wStringBuffer1.addr, 0);
        let level = self.r(self.user(r.wBattleMonLevel, r.wEnemyMonLevel));
        let money = m.wPayDayMoney.addr;
        let (lo, carry) = level.wrapping_add(level).overflowing_add(self.r(money + 2));
        self.w(money + 2, lo);
        if carry {
            let mid = self.r(money + 1).wrapping_add(1);
            self.w(money + 1, mid);
            if mid == 0 {
                let hi = self.r(money).wrapping_add(1);
                self.w(money, hi);
            }
        }
    }

    // --- protect.asm, endure.asm ------------------------------------------------------------------

    /// `ProtectChance`: true (carry) when Protect or Endure fails (the failure already shown).
    /// Each use in a row halves the chance.
    fn protect_chance(&mut self) -> bool {
        let r = &self.e.ram;
        let de = self.user(r.wPlayerProtectCount, r.wEnemyProtectCount);
        let failed = 'roll: {
            if self.check_opponent_went_first() {
                break 'roll true;
            }
            if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) != 0 {
                break 'roll true;
            }
            let mut b: u8 = 0xff;
            let mut c = self.r(de);
            while c != 0 {
                c -= 1;
                b >>= 1;
                if b == 0 {
                    break 'roll true;
                }
            }
            let a = loop {
                let a = self.battle_random("ProtectChance");
                if a != 0 {
                    break a;
                }
            };
            // (dec a / cp b / jr nc: a - 1 >= b.)
            if a > b {
                break 'roll true;
            }
            false
        };
        if failed {
            self.w(de, 0);
            self.animate_failed_move();
            self.print_but_it_failed();
            return true;
        }
        let n = self.r(de).wrapping_add(1);
        self.w(de, n);
        false
    }

    /// `BattleCommand_Protect`.
    fn battle_command_protect(&mut self) {
        if self.protect_chance() || self.halted() {
            return;
        }
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        self.set(a, SUBSTATUS_PROTECT);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Endure`.
    fn battle_command_endure(&mut self) {
        if self.protect_chance() || self.halted() {
            return;
        }
        let a = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        self.set(a, SUBSTATUS_ENDURE);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    // --- power: return, frustration, magnitude, present, hidden power, the doublers -------------

    /// `BattleCommand_HappinessPower`: Return's power, happiness * 10 / 25, in d.
    fn battle_command_happiness_power(&mut self) {
        let r = &self.e.ram;
        let h = self.r(self.user(r.wBattleMonHappiness, r.wEnemyMonHappiness));
        self.happiness_power(h);
    }

    /// `BattleCommand_FrustrationPower`: (255 - happiness) * 10 / 25.
    fn battle_command_frustration_power(&mut self) {
        let r = &self.e.ram;
        let h = self.r(self.user(r.wBattleMonHappiness, r.wEnemyMonHappiness));
        self.happiness_power(0xff - h);
    }

    fn happiness_power(&mut self, a: u8) {
        let r = &self.e.ram;
        self.w(r.hMultiplicand, 0);
        self.w(r.hMultiplicand + 1, 0);
        self.w(r.hMultiplicand + 2, a);
        self.w(r.hMultiplier, 10);
        self.multiply();
        self.w(r.hDivisor, 25);
        self.divide(4);
        self.regs.d = self.r(r.hQuotient + 3);
    }

    /// `BattleCommand_GetMagnitude`: the power (d) and the magnitude (`wTextDecimalByte`).
    fn battle_command_get_magnitude(&mut self) {
        let b = self.battle_random("BattleCommand_GetMagnitude");
        let t = self.e.move_effects.MagnitudePower;
        let mut p = t.addr;
        while self.rom(t.bank, p) < b {
            p += 3;
        }
        self.regs.d = self.rom(t.bank, p + 1);
        let n = self.rom(t.bank, p + 2);
        self.w(self.e.move_effects.wTextDecimalByte.addr, n);
    }

    /// `BattleCommand_Present`: STAB (a second time, as the game does), then 40, 80 or 120
    /// power, or a quarter of the target's max HP healed.
    fn battle_command_present(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkMode) != 0 {
            return self.unsupported("Present in a link battle");
        }
        call_command(self, "BattleCommand_Stab");
        if self.halted() {
            return;
        }
        if self.r(r.wTypeMatchup) == 0 || self.r(r.wAttackMissed) != 0 {
            return self.animate_failed_move();
        }
        let b = self.battle_random("BattleCommand_Present");
        let t = self.e.move_effects.PresentPower;
        let mut p = t.addr;
        let mut c: u8 = 0;
        loop {
            let a = self.rom(t.bank, p);
            p += 1;
            if a == 0xff {
                break;
            }
            if a >= b {
                self.w(r.wBattleAnimParam, c);
                self.animate_current_move_either_side();
                self.regs.d = self.rom(t.bank, p);
                return;
            }
            c += 1;
            p += 1;
        }
        // .heal_effect
        self.w(r.wBattleAnimParam, 3);
        self.animate_current_move();
        self.switch_turn();
        let full = if self.player_turn() { self.ai_check_player_max_hp() } else { self.ai_check_enemy_max_hp() };
        if self.halted() {
            return;
        }
        if full {
            self.switch_turn();
            if !self.check_battle_scene() {
                self.animate_failed_move();
            }
        } else {
            let bc = self.get_quarter_max_hp();
            self.switch_turn();
            self.restore_hp(bc);
            self.switch_turn();
            self.switch_turn();
            self.update_opponent_in_party();
        }
        self.end_move_effect();
    }

    /// `BattleCommand_HiddenPower`.
    fn battle_command_hidden_power(&mut self) {
        if self.r(self.e.ram.wAttackMissed) != 0 {
            return;
        }
        self.hidden_power_damage();
    }

    /// `HiddenPowerDamage`: the type and power from the user's DVs; the damage stats for the
    /// new type, keeping the power in d.
    pub(crate) fn hidden_power_damage(&mut self) {
        let r = &self.e.ram;
        let dvs = self.user(r.wBattleMonDVs, r.wEnemyMonDVs);
        let (atk_def, spd_spc) = (self.r(dvs), self.r(dvs + 1));
        let top = (atk_def.rotate_left(4) & 8) | ((atk_def & 8) >> 1) | ((spd_spc.rotate_left(4) & 8) >> 2) | ((spd_spc & 8) >> 3);
        let a = top.wrapping_mul(5).wrapping_add(spd_spc & 3);
        let power = (a >> 1).wrapping_add(31);
        let mut kind = ((atk_def & 3) | (((atk_def & 0x30) >> 4) << 2)) + 1;
        if kind >= BIRD {
            kind += 1;
            if kind >= UNUSED_TYPES {
                kind += UNUSED_TYPES_END - UNUSED_TYPES;
            }
        }
        self.set_var(BATTLE_VARS_MOVE_TYPE, kind);
        self.battle_command_damage_stats();
        self.regs.d = power;
    }

    /// `BattleCommand_TripleKick`: the damage times the kick number (`wBattleAnimParam` + 1).
    fn battle_command_triple_kick(&mut self) {
        let r = &self.e.ram;
        let mut b = self.r(r.wBattleAnimParam).wrapping_add(1);
        let de = self.r16(r.wCurDamage);
        self.regs.d = (de >> 8) as u8;
        self.regs.e = de as u8;
        loop {
            b = b.wrapping_sub(1);
            if b == 0 {
                break;
            }
            let sum = self.r16(r.wCurDamage) as u32 + de as u32;
            if sum > 0xffff {
                self.w16(r.wCurDamage, 0xffff);
                break;
            }
            self.w16(r.wCurDamage, sum as u16);
        }
        self.regs.b = b;
    }

    /// `BattleCommand_KickCounter`.
    fn battle_command_kick_counter(&mut self) {
        let at = self.e.ram.wBattleAnimParam;
        let v = self.r(at).wrapping_add(1);
        self.w(at, v);
    }

    /// `BattleCommand_FuryCutter`: double the damage per hit in a row, up to 16x.
    fn battle_command_fury_cutter(&mut self) {
        let r = &self.e.ram;
        let at = self.user(r.wPlayerFuryCutterCount, r.wEnemyFuryCutterCount);
        if self.r(r.wAttackMissed) != 0 {
            return self.reset_fury_cutter_count();
        }
        let n = self.r(at).wrapping_add(1);
        self.w(at, n);
        let mut b = if n >= 6 { 5 } else { n };
        loop {
            b = b.wrapping_sub(1);
            if b == 0 {
                return;
            }
            if double_damage(self) {
                return;
            }
        }
    }

    /// `BattleCommand_CheckCurl`: a Rollout in progress skips to `doturn`.
    fn battle_command_check_curl(&mut self) {
        let r = &self.e.ram;
        let de = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        if self.var(BATTLE_VARS_SUBSTATUS1) & (1 << SUBSTATUS_ROLLOUT) != 0 {
            return skip_to(self, "BattleCommand_DoTurn");
        }
        self.w(de, 0);
    }

    /// `BattleCommand_RolloutPower`: double the damage per turn rolled (one more after Defense
    /// Curl), five turns.
    fn battle_command_rollout_power(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_STATUS) & SLP_MASK != 0 {
            return;
        }
        let at = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        if self.r(at) == 0 {
            self.w(r.wSomeoneIsRampaging, 1);
        }
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        if self.r(r.wAttackMissed) != 0 {
            self.res(s1, 6);
            self.emit(crate::Event::Changed);
            return;
        }
        let n = self.r(at).wrapping_add(1);
        self.w(at, n);
        let mut b = n;
        if n >= 5 {
            self.res(s1, SUBSTATUS_ROLLOUT);
        } else {
            self.set(s1, SUBSTATUS_ROLLOUT);
        }
        self.emit(crate::Event::Changed);
        if self.var(BATTLE_VARS_SUBSTATUS2) & (1 << SUBSTATUS_CURLED) != 0 {
            b = b.wrapping_add(1);
        }
        loop {
            b = b.wrapping_sub(1);
            if b == 0 || double_damage(self) {
                return;
            }
        }
    }

    /// `BattleCommand_Counter` and `BattleCommand_MirrorCoat`: twice the damage of the
    /// opponent's last move, when it was physical (Counter) or special (Mirror Coat).
    fn counter_or_mirror_coat(&mut self, own_effect: u8, special: bool) {
        let r = &self.e.ram;
        self.w(r.wAttackMissed, 1);
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        if last == 0 {
            return;
        }
        let effect = self.get_move_effect(last);
        if self.halted() || effect == own_effect {
            return;
        }
        call_command(self, "BattleCommand_ResetTypeMatchup");
        if self.halted() || self.r(r.wTypeMatchup) == 0 {
            return;
        }
        // (ret z: nothing to counter when the user went first.)
        let opponent_first = self.check_opponent_went_first();
        if self.halted() || !opponent_first {
            return;
        }
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        let buf = self.e.move_effects.wStringBuffer1.addr;
        self.get_move_data(last.wrapping_sub(1), buf);
        if self.r(buf + MOVE_POWER as u16) == 0 {
            return;
        }
        if (self.r(buf + MOVE_TYPE as u16) >= SPECIAL) != special {
            return;
        }
        if self.r16(r.wCurDamage) == 0 {
            return;
        }
        double_damage(self);
        self.w(r.wAttackMissed, 0);
    }

    fn battle_command_counter(&mut self) {
        self.counter_or_mirror_coat(EFFECT_COUNTER, false);
    }

    fn battle_command_mirror_coat(&mut self) {
        self.counter_or_mirror_coat(EFFECT_MIRROR_COAT, true);
    }

    // --- self-destruct, belly drum, curse, substitute, pain split -----------------------------------

    /// `BattleCommand_Selfdestruct`: the user faints; its Leech Seed and the opponent's Destiny
    /// Bond end.
    fn battle_command_selfdestruct(&mut self) {
        let r = &self.e.ram;
        self.w(r.wNumHits, BATTLEANIM_PLAYER_DAMAGE);
        let st = self.var_addr(BATTLE_VARS_STATUS);
        let old = self.r16(st + 2);
        self.w(st, 0);
        self.w(st + 2, 0);
        self.w(st + 3, 0);
        self.w(r.wBattleAnimParam, 1);
        self.battle_command_lower_sub();
        self.load_move_anim();
        let s4 = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        self.res(s4, SUBSTATUS_LEECH_SEED);
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        self.res(s5, SUBSTATUS_DESTINY_BOND);
        let on_player = self.player_turn();
        self.damage_event(on_player, old);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_BellyDrum` (with the game's bug: Attack goes up before the HP check).
    fn battle_command_belly_drum(&mut self) {
        let r = &self.e.ram;
        self.battle_command_attack_up2();
        if self.halted() {
            return;
        }
        let bc = if self.r(r.wAttackMissed) == 0 { Some(self.get_half_max_hp()) } else { None };
        let enough = match bc {
            Some(bc) => self.check_user_has_enough_hp(bc),
            None => false,
        };
        if self.halted() {
            return;
        }
        let Some(bc) = bc.filter(|_| enough) else {
            self.animate_failed_move();
            return self.print_but_it_failed();
        };
        self.animate_current_move();
        self.subtract_hp_from_user(bc);
        if self.halted() {
            return;
        }
        self.update_user_in_party();
        for _ in 0..MAX_STAT_LEVEL - BASE_STAT_LEVEL - 1 {
            self.battle_command_attack_up2();
            if self.halted() {
                return;
            }
        }
    }

    /// `BattleCommand_Curse`: a Ghost puts a curse on the opponent for half its HP; others
    /// trade Speed for Attack and Defense.
    fn battle_command_curse(&mut self) {
        let r = &self.e.ram;
        let (types, levels) = if self.player_turn() {
            (r.wBattleMonType1, r.wPlayerStatLevels)
        } else {
            (r.wEnemyMonType1, r.wEnemyStatLevels)
        };
        let ghost = self.r(types) == GHOST || self.r(types + 1) == GHOST;
        if !ghost {
            if self.r(levels) >= MAX_STAT_LEVEL && self.r(levels + 1) >= MAX_STAT_LEVEL {
                // .cantraise
                self.animate_failed_move();
                return;
            }
            self.w(r.wBattleAnimParam, 1);
            self.animate_current_move();
            self.lower_stat(SPEED);
            self.switch_turn();
            self.battle_command_stat_down_message();
            self.reset_miss();
            self.switch_turn();
            self.battle_command_attack_up();
            self.battle_command_stat_up_message();
            self.reset_miss();
            self.battle_command_defense_up();
            self.battle_command_stat_up_message();
            return;
        }
        if self.check_hidden_opponent() || self.check_substitute_opp() {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        if self.bit(s1, SUBSTATUS_CURSE) {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.set(s1, SUBSTATUS_CURSE);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
        let bc = self.get_half_max_hp();
        if self.halted() {
            return;
        }
        self.subtract_hp_from_user(bc);
        self.update_user_in_party();
    }

    /// `BattleCommand_Substitute`: a quarter of the max HP into a substitute.
    fn battle_command_substitute(&mut self) {
        let r = &self.e.ram;
        self.battle_command_move_delay();
        let (max, sub_hp) = if self.player_turn() {
            (r.wBattleMonMaxHP, r.wPlayerSubstituteHP)
        } else {
            (r.wEnemyMonMaxHP, r.wEnemySubstituteHP)
        };
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) != 0 {
            // .already_has_sub
            if self.check_user_is_charging() {
                self.battle_command_raise_sub();
            }
            return;
        }
        // Only the low byte of max HP / 4 (srl a / rr b twice, then b).
        let quarter = (self.r16(max) >> 2) as u8;
        self.w(sub_hp, quarter);
        let hp_at = max - 2;
        let hp = self.r16(hp_at);
        let (lo, borrow) = (hp as u8).overflowing_sub(quarter);
        let (hi, borrow2) = ((hp >> 8) as u8).overflowing_sub(borrow as u8);
        let left = (hi as u16) << 8 | lo as u16;
        if borrow2 || left == 0 {
            // .too_weak_to_sub
            if self.check_user_is_charging() {
                self.battle_command_raise_sub();
            }
            return;
        }
        self.w16(hp_at, left);
        let s4 = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        self.set(s4, SUBSTATUS_SUBSTITUTE);
        let m = &self.e.move_effects;
        let (wrap, trapping) = if self.player_turn() {
            (r.wPlayerWrapCount, m.wPlayerTrappingMove.addr)
        } else {
            (r.wEnemyWrapCount, m.wEnemyTrappingMove.addr)
        };
        self.w(wrap, 0);
        self.w(trapping, 0);
        if self.check_battle_scene() {
            self.w(r.wNumHits, 0);
            self.w(r.wFXAnimID + 1, 0);
            self.w(r.wBattleAnimParam, 0);
            self.w(r.wFXAnimID, SUBSTITUTE);
        } else {
            self.battle_command_raise_sub_no_anim();
        }
        let on_player = self.player_turn();
        self.damage_event(on_player, hp - left);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_PainSplit`: both HPs become their average (at most the max).
    fn battle_command_pain_split(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 || self.check_substitute_opp() {
            return self.print_didnt_affect2();
        }
        self.animate_current_move();
        let (php, ehp) = (self.r16(r.wBattleMonHP), self.r16(r.wEnemyMonHP));
        // .PlayerShareHP
        let pmax = self.r16(r.wBattleMonMaxHP);
        self.w(r.wHPBuffer1, pmax as u8);
        self.w(r.wHPBuffer1 + 1, (pmax >> 8) as u8);
        self.w(r.wHPBuffer2, php as u8);
        self.w(r.wHPBuffer2 + 1, (php >> 8) as u8);
        let (lo, carry) = (ehp as u8).overflowing_add(php as u8);
        // adc into an 8-bit a (a carry out of the high byte is lost), then srl / rr.
        let hi = ((ehp >> 8) as u8).wrapping_add((php >> 8) as u8).wrapping_add(carry as u8);
        self.w(r.wCurDamage, hi >> 1);
        self.w(r.wCurDamage + 1, (lo >> 1) | ((hi & 1) << 7));
        self.share_hp(r.wBattleMonMaxHP);
        self.w(r.wWhichHPBar, 1);
        hp_event(self, true, php);
        let (ehp_now, emax) = (self.r16(r.wEnemyMonHP), self.r16(r.wEnemyMonMaxHP));
        self.w(r.wHPBuffer2 + 1, (ehp_now >> 8) as u8);
        self.w(r.wHPBuffer2, ehp_now as u8);
        self.w(r.wHPBuffer1 + 1, (emax >> 8) as u8);
        self.w(r.wHPBuffer1, emax as u8);
        self.share_hp(r.wEnemyMonMaxHP);
        self.w(r.wWhichHPBar, 0);
        self.reset_damage();
        hp_event(self, false, ehp);
    }

    /// `BattleCommand_PainSplit.EnemyShareHP`: the HP before `max` becomes `wCurDamage` or the
    /// max, whichever is less.
    fn share_hp(&mut self, max: u16) {
        let r = &self.e.ram;
        let avg = self.r16(r.wCurDamage);
        let m = self.r16(max);
        let v = if avg < m { avg } else { m };
        self.w16(max - 2, v);
        self.w(r.wHPBuffer3, v as u8);
        self.w(r.wHPBuffer3 + 1, (v >> 8) as u8);
    }

    // --- heal bell, psych up, leech seed, rapid spin, nightmare, perish song, attract ------------

    /// `BattleCommand_HealBell`: cure the user and its whole party.
    fn battle_command_heal_bell(&mut self) {
        let r = &self.e.ram;
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        self.res(s1, SUBSTATUS_NIGHTMARE);
        let base = if self.player_turn() { r.wPartyMon1Status } else { self.e.move_effects.wOTPartyMon1Status.addr };
        self.set_var(BATTLE_VARS_STATUS, 0);
        for i in 0..PARTY_LENGTH as u16 {
            self.w(base + i * PARTYMON_STRUCT_LENGTH as u16, 0);
        }
        self.emit(crate::Event::Changed);
        self.animate_current_move();
        if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
    }

    /// `BattleCommand_PsychUp`: copy the opponent's stat stages, failing when none is changed.
    fn battle_command_psych_up(&mut self) {
        let r = &self.e.ram;
        let (from, to) = if self.player_turn() {
            (r.wEnemyStatLevels, r.wPlayerStatLevels)
        } else {
            (r.wPlayerStatLevels, r.wEnemyStatLevels)
        };
        if (0..NUM_LEVEL_STATS as u16).all(|i| self.r(from + i) == BASE_STAT_LEVEL) {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.copy(from, to, NUM_LEVEL_STATS as u16);
        self.emit(crate::Event::Changed);
        if self.player_turn() { self.calc_player_stats() } else { self.calc_enemy_stats() }
        if self.halted() {
            return;
        }
        self.animate_current_move();
    }

    /// `BattleCommand_LeechSeed`.
    fn battle_command_leech_seed(&mut self) {
        let r = &self.e.ram;
        let evaded = self.r(r.wAttackMissed) != 0 || self.check_substitute_opp();
        if !evaded {
            let types = self.opp(r.wBattleMonType1, r.wEnemyMonType1);
            if self.r(types) == GRASS || self.r(types + 1) == GRASS {
                self.animate_failed_move();
                return self.print_doesnt_affect();
            }
            let s4 = self.var_addr(BATTLE_VARS_SUBSTATUS4_OPP);
            if !self.bit(s4, SUBSTATUS_LEECH_SEED) {
                self.set(s4, SUBSTATUS_LEECH_SEED);
                self.emit(crate::Event::Changed);
                return self.animate_current_move();
            }
        }
        // .evaded
        self.animate_failed_move();
    }

    /// `BattleCommand_ClearHazards` (Rapid Spin): Leech Seed, Spikes and a trap off the user.
    fn battle_command_clear_hazards(&mut self) {
        let r = &self.e.ram;
        let s4 = self.var_addr(BATTLE_VARS_SUBSTATUS4);
        self.res(s4, SUBSTATUS_LEECH_SEED);
        let (screens, wrap) = if self.player_turn() {
            (r.wPlayerScreens, r.wPlayerWrapCount)
        } else {
            (r.wEnemyScreens, r.wEnemyWrapCount)
        };
        self.res(screens, SCREENS_SPIKES);
        self.w(wrap, 0);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_Nightmare`.
    fn battle_command_nightmare(&mut self) {
        let ok = !self.check_hidden_opponent()
            && !self.check_substitute_opp()
            && self.var(BATTLE_VARS_STATUS_OPP) & SLP_MASK != 0
            && !self.bit(self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP), SUBSTATUS_NIGHTMARE);
        if !ok {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        self.set(s1, SUBSTATUS_NIGHTMARE);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_PerishSong`: both sides not already counting start at 4.
    fn battle_command_perish_song(&mut self) {
        let r = &self.e.ram;
        let (hl, de) = (r.wPlayerSubStatus1, r.wEnemySubStatus1);
        if self.bit(hl, SUBSTATUS_PERISH) && self.bit(de, SUBSTATUS_PERISH) {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        if !self.bit(hl, SUBSTATUS_PERISH) {
            self.set(hl, SUBSTATUS_PERISH);
            self.w(r.wPlayerPerishCount, 4);
        }
        if !self.bit(de, SUBSTATUS_PERISH) {
            self.set(de, SUBSTATUS_PERISH);
            self.w(r.wEnemyPerishCount, 4);
        }
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Attract`.
    fn battle_command_attract(&mut self) {
        if self.r(self.e.ram.wAttackMissed) != 0 {
            return self.fail_move();
        }
        let same = self.check_opposite_gender();
        if self.halted() {
            return;
        }
        if same || self.check_hidden_opponent() {
            return self.fail_move();
        }
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        if self.bit(s1, SUBSTATUS_IN_LOVE) {
            return self.fail_move();
        }
        self.set(s1, SUBSTATUS_IN_LOVE);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `CheckOppositeGender`: true (carry) when the two Pokémon out are the same gender or
    /// either is genderless (the player's from its party DVs, the enemy's from its battle DVs,
    /// or its backup ones while transformed).
    pub(crate) fn check_opposite_gender(&mut self) -> bool {
        let r = &self.e.ram;
        let m = &self.e.move_effects;
        let species = self.r(self.battle_party_attr(MON_SPECIES));
        self.w(r.wCurPartySpecies, species);
        let cur = self.r(r.wCurBattleMon);
        self.w(r.wCurPartyMon, cur);
        self.w(m.wMonType.addr, 0);
        let (genderless, a) = self.get_gender();
        if genderless || self.halted() {
            return true;
        }
        let b = (a != 0) as u8;
        let enemy = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wCurPartySpecies, enemy);
        let dvs = if self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED) { m.wEnemyBackupDVs.addr } else { r.wEnemyMonDVs };
        let (d0, d1) = (self.r(dvs), self.r(dvs + 1));
        self.w(m.wTempMonDVs.addr, d0);
        self.w(m.wTempMonDVs.addr + 1, d1);
        self.w(m.wMonType.addr, TEMPMON);
        let (genderless, a) = self.get_gender();
        if genderless || self.halted() {
            return true;
        }
        ((a != 0) as u8) ^ b == 0
    }

    // --- the move copiers: metronome, mirror move, sleep talk, mimic, sketch ------------------------

    /// `BattleCommand_Metronome`: a random move the user does not know, not in
    /// `MetronomeExcepts`, run in place of this one.
    fn battle_command_metronome(&mut self) {
        self.clear_last_move();
        if !self.check_user_is_charging() {
            lower_sub_keep_anim_param(self);
        }
        self.load_move_anim();
        let mv = loop {
            let a = self.battle_random("BattleCommand_Metronome");
            // (cp NUM_ATTACKS + 1 / jr nc.)
            if a > NUM_ATTACKS {
                continue;
            }
            if self.in_rom_array(self.e.move_effects.MetronomeExcepts, 1, a) {
                continue;
            }
            if self.check_user_move(a) {
                continue;
            }
            break a;
        };
        self.set_var(BATTLE_VARS_MOVE, mv);
        self.update_move_data();
        self.reset_turn();
    }

    /// `BattleCommand_MirrorMove`: the opponent's last move, unless the user knows it.
    fn battle_command_mirror_move(&mut self) {
        let r = &self.e.ram;
        self.clear_last_move();
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        if last == 0 || self.check_user_move(last) {
            self.animate_failed_move();
            return self.end_move_effect();
        }
        self.set_var(BATTLE_VARS_MOVE, last);
        self.w(r.wNamedObjectIndex, last);
        let de = self.var_addr(BATTLE_VARS_MOVE_ANIM);
        self.get_move_data(last.wrapping_sub(1), de);
        get_move_name(self);
        if !self.check_user_is_charging() {
            lower_sub_keep_anim_param(self);
        }
        self.battle_command_move_delay();
        self.reset_turn();
    }

    /// `BattleCommand_SleepTalk`: a random other move of the sleeping user (not Sleep Talk, the
    /// disabled move or a two-turn move).
    fn battle_command_sleep_talk(&mut self) {
        let r = &self.e.ram;
        self.clear_last_move();
        let ok = 'check: {
            if self.r(r.wAttackMissed) != 0 {
                break 'check false;
            }
            let (moves, d) = if self.player_turn() {
                (r.wBattleMonMoves, self.r(r.wDisabledMove))
            } else {
                (r.wEnemyMonMoves, self.r(r.wEnemyDisabledMove))
            };
            if self.var(BATTLE_VARS_STATUS) & SLP_MASK == 0 || self.r(moves + 1) == 0 {
                break 'check false;
            }
            // .safely_check_has_usable_move
            let usable = 'usable: {
                let b = d;
                let c = self.var(BATTLE_VARS_MOVE);
                for i in 0..NUM_MOVES as u16 {
                    let a = self.r(moves + i);
                    if a == 0 {
                        break 'usable false;
                    }
                    if a == c || a == b {
                        continue;
                    }
                    let two_turn = self.sleep_talk_two_turn_move(a);
                    if self.halted() {
                        return;
                    }
                    if !two_turn {
                        break 'usable true;
                    }
                }
                false
            };
            if !usable {
                break 'check false;
            }
            let e = loop {
                let c = self.battle_random("BattleCommand_SleepTalk") & 3;
                let a = self.r(moves + c as u16);
                if a == 0 || a == self.var(BATTLE_VARS_MOVE_ANIM) || a == d {
                    continue;
                }
                let two_turn = self.sleep_talk_two_turn_move(a);
                if self.halted() {
                    return;
                }
                if two_turn {
                    continue;
                }
                break a;
            };
            self.set_var(BATTLE_VARS_MOVE, e);
            true
        };
        if !ok {
            self.animate_failed_move();
            return self.try_print_but_it_failed();
        }
        if !self.check_user_is_charging() {
            lower_sub_keep_anim_param(self);
        }
        self.load_move_anim();
        self.update_move_data();
        self.reset_turn();
    }

    /// `BattleCommand_SleepTalk.check_two_turn_move`: true (z) for a charging move or Bide.
    fn sleep_talk_two_turn_move(&mut self, a: u8) -> bool {
        let e = self.get_move_effect(a);
        matches!(e, EFFECT_SKULL_BASH | EFFECT_RAZOR_WIND | EFFECT_SKY_ATTACK | EFFECT_SOLARBEAM | EFFECT_FLY | EFFECT_BIDE)
    }

    /// `BattleCommand_Mimic`: the opponent's last move replaces Mimic (5 PP) until the user
    /// leaves.
    fn battle_command_mimic(&mut self) {
        let r = &self.e.ram;
        self.clear_last_move();
        self.battle_command_move_delay();
        let moves = self.user(r.wBattleMonMoves, r.wEnemyMonMoves);
        let fail = self.r(r.wAttackMissed) != 0 || self.check_hidden_opponent() || {
            let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
            last == 0 || last == STRUGGLE || (0..NUM_MOVES as u16).any(|i| self.r(moves + i) == last)
        };
        if self.halted() {
            return;
        }
        if fail {
            return fail_mimic(self);
        }
        // .find_mimic: back from the last slot (past the start, as the game would, when Mimic
        // was called by another move).
        let mut p = moves + 3;
        loop {
            if p < 0xc000 {
                return self.unsupported("Mimic without Mimic in the moves (the scan runs out of work RAM)");
            }
            if self.r(p) == MIMIC {
                break;
            }
            p -= 1;
        }
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        self.w(p, last);
        self.w(r.wNamedObjectIndex, last);
        self.w(p + (r.wBattleMonPP - r.wBattleMonMoves), 5);
        get_move_name(self);
        self.animate_current_move();
    }

    /// `BattleCommand_Sketch`: the opponent's last move replaces Sketch for good.
    fn battle_command_sketch(&mut self) {
        let r = &self.e.ram;
        self.clear_last_move();
        if self.r(r.wLinkMode) != 0 {
            return self.unsupported("Sketch in a link battle");
        }
        if self.check_substitute_opp() || self.bit(self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP), SUBSTATUS_TRANSFORMED) {
            self.animate_failed_move();
            return self.print_didnt_affect();
        }
        let party_moves = self.user_party_attr(MON_MOVES);
        let moves = self.user(r.wBattleMonMoves, r.wEnemyMonMoves);
        let b = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        self.w(r.wNamedObjectIndex, b);
        if b == 0 || b == STRUGGLE || (0..NUM_MOVES as u16).any(|i| self.r(moves + i) == b) {
            self.animate_failed_move();
            return self.print_didnt_affect();
        }
        // .find_sketch: back from the last slot; c is the slot.
        let mut c: u8 = NUM_MOVES;
        let mut p = moves + 4;
        loop {
            c = c.wrapping_sub(1);
            p -= 1;
            if p < 0xc000 {
                return self.unsupported("Sketch without Sketch in the moves (the scan runs out of work RAM)");
            }
            if self.r(p) == SKETCH {
                break;
            }
        }
        self.w(p, b);
        let pp = self.move_attr(b, MOVE_PP);
        let pp_at = p + (r.wBattleMonPP - r.wBattleMonMoves);
        self.w(pp_at, pp);
        let m = &self.e.move_effects;
        if !self.player_turn() && self.r(r.wBattleMode) == WILD_BATTLE {
            self.w(m.wWildMonPP.addr + c as u16, pp);
            self.w(m.wWildMonMoves.addr + c as u16, b);
        } else {
            let at = party_moves + c as u16;
            self.w(at, b);
            self.w(at + (MON_PP - MON_MOVES) as u16, pp);
        }
        get_move_name(self);
        self.animate_current_move();
    }

    // --- disable, encore, spite, conversion, conversion2 -----------------------------------------

    /// `BattleCommand_Disable`: the opponent's last move, for 1-7 turns (+ 1).
    fn battle_command_disable(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.fail_move();
        }
        let (de, moves, pp) = if self.player_turn() {
            (r.wEnemyDisableCount, r.wEnemyMonMoves, r.wEnemyMonPP)
        } else {
            (r.wPlayerDisableCount, r.wBattleMonMoves, r.wBattleMonPP)
        };
        if self.r(de) != 0 {
            return self.fail_move();
        }
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        if last == 0 || last == STRUGGLE {
            return self.fail_move();
        }
        let Some(c) = scan_for_move(self, moves, last) else {
            return self.unsupported("Disable: the last move is not in the moves (the scan runs out of work RAM)");
        };
        // (`and a` on the whole PP byte: PP Ups count.)
        if self.r(pp.wrapping_add(c as u16)) == 0 {
            return self.fail_move();
        }
        let a = loop {
            let a = self.battle_random("BattleCommand_Disable") & 7;
            if a != 0 {
                break a;
            }
        };
        let count = (a + 1).wrapping_add(c.wrapping_add(1).rotate_left(4));
        self.w(de, count);
        self.animate_current_move();
        let at = if self.player_turn() { r.wDisabledMove + 1 } else { r.wDisabledMove };
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        self.w(at, last);
        self.w(r.wNamedObjectIndex, last);
        get_move_name(self);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_Encore`: the opponent repeats its last move for 3-6 turns; if it has not
    /// moved yet this turn, it uses that move now.
    fn battle_command_encore(&mut self) {
        let r = &self.e.ram;
        let (moves, de) = if self.player_turn() {
            (r.wEnemyMonMoves, r.wEnemyEncoreCount)
        } else {
            (r.wBattleMonMoves, r.wPlayerEncoreCount)
        };
        let b = self.var(BATTLE_VARS_LAST_MOVE_OPP);
        if matches!(b, 0 | STRUGGLE | ENCORE | MIRROR_MOVE) {
            return self.print_didnt_affect2();
        }
        let Some(i) = scan_for_move(self, moves, b) else {
            return self.unsupported("Encore: the last move is not in the moves (the scan runs out of work RAM)");
        };
        let pp_at = moves + i as u16 + (r.wBattleMonPP - r.wBattleMonMoves);
        if self.r(pp_at) & PP_MASK == 0 || self.r(r.wAttackMissed) != 0 {
            return self.print_didnt_affect2();
        }
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        if self.bit(s5, SUBSTATUS_ENCORED) {
            return self.print_didnt_affect2();
        }
        self.set(s5, SUBSTATUS_ENCORED);
        let n = (self.battle_random("BattleCommand_Encore") & 3) + 3;
        self.w(de, n);
        self.emit(crate::Event::Changed);
        let went_first = self.check_opponent_went_first();
        if self.halted() {
            return;
        }
        if !went_first {
            // The opponent moves after us: its move this turn becomes the encored one.
            let (last, list, num, cur, mstruct) = if self.player_turn() {
                (r.wLastEnemyMove, r.wEnemyMonMoves, r.wCurEnemyMoveNum, r.wCurEnemyMove, r.wEnemyMoveStruct)
            } else {
                (r.wLastPlayerMove, r.wBattleMonMoves, r.wCurMoveNum, r.wCurPlayerMove, r.wPlayerMoveStruct)
            };
            let b = self.r(last);
            match (0..NUM_MOVES).find(|&c| self.r(list + c as u16) == b) {
                Some(c) => {
                    self.w(num, c);
                    self.w(cur, b);
                    self.get_move_data(b.wrapping_sub(1), mstruct);
                }
                None => {
                    self.res(s5, SUBSTATUS_ENCORED);
                    self.w(de, 0);
                    return self.print_didnt_affect2();
                }
            }
        }
        self.animate_current_move();
    }

    /// `BattleCommand_Spite`: 2-5 PP off the opponent's last move.
    fn battle_command_spite(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.print_didnt_affect2();
        }
        let moves = self.opp(r.wBattleMonMoves, r.wEnemyMonMoves);
        let b = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        if b == 0 || b == STRUGGLE {
            return self.print_didnt_affect2();
        }
        let Some(c) = scan_for_move(self, moves, b) else {
            return self.unsupported("Spite: the last move is not in the moves (the scan runs out of work RAM)");
        };
        self.w(r.wNamedObjectIndex, b);
        let pp_at = moves + c as u16 + (r.wBattleMonPP - r.wBattleMonMoves);
        let pp = self.r(pp_at);
        if pp & PP_MASK == 0 {
            return self.print_didnt_affect2();
        }
        get_move_name(self);
        let mut d = (self.battle_random("BattleCommand_Spite") & 3) + 2;
        if pp & PP_MASK < d {
            d = pp & PP_MASK;
        }
        let e = pp - d;
        self.w(pp_at, e);
        if !self.bit(self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP), SUBSTATUS_TRANSFORMED) {
            let at = if self.player_turn() && self.r(r.wBattleMode) == WILD_BATTLE {
                self.e.move_effects.wWildMonPP.addr + c as u16
            } else {
                self.opponent_party_attr(MON_PP) + c as u16
            };
            self.w(at, e);
        }
        self.animate_current_move();
        self.w(self.e.move_effects.wTextDecimalByte.addr, d);
    }

    /// `BattleCommand_Conversion`: the user becomes the type of one of its moves, other than its
    /// own types and Curse's ???.
    fn battle_command_conversion(&mut self) {
        let r = &self.e.ram;
        let (moves, de) = if self.player_turn() {
            (r.wBattleMonMoves, r.wBattleMonType1)
        } else {
            (r.wEnemyMonMoves, r.wEnemyMonType1)
        };
        let buf = self.e.move_effects.wStringBuffer1.addr;
        let mut n: u16 = 0;
        while n < NUM_MOVES as u16 {
            let mv = self.r(moves + n);
            if mv == 0 {
                break;
            }
            let t = self.move_attr(mv, MOVE_TYPE);
            self.w(buf + n, t);
            n += 1;
        }
        for i in 0..3 {
            self.w(buf + n + i, 0xff);
        }
        let usable = |b: &Self, t: u8| t != CURSE_TYPE && t != b.r(de) && t != b.r(de + 1);
        let mut i = 0;
        loop {
            let t = self.r(buf + i);
            if t == 0xff {
                self.animate_failed_move();
                return self.print_but_it_failed();
            }
            if usable(self, t) {
                break;
            }
            i += 1;
        }
        let t = loop {
            let c = self.battle_random("BattleCommand_Conversion") & 3;
            let t = self.r(buf + c as u16);
            if t == 0xff || !usable(self, t) {
                continue;
            }
            break t;
        };
        self.w(de, t);
        self.w(de + 1, t);
        self.w(r.wNamedObjectIndex, t);
        self.emit(crate::Event::Changed);
        self.animate_current_move();
    }

    /// `BattleCommand_Conversion2`: the user becomes a random type that resists the
    /// opponent's last move.
    fn battle_command_conversion2(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAttackMissed) != 0 {
            return self.fail_move();
        }
        let types = self.user(r.wBattleMonType1, r.wEnemyMonType1);
        let last = self.var(BATTLE_VARS_LAST_COUNTER_MOVE_OPP);
        if last == 0 {
            return self.fail_move();
        }
        let d = self.move_attr(last, MOVE_TYPE);
        if d == CURSE_TYPE {
            return self.fail_move();
        }
        self.animate_current_move();
        self.switch_turn();
        loop {
            let a = self.battle_random("BattleCommand_Conversion2") & 31;
            if (UNUSED_TYPES..UNUSED_TYPES_END).contains(&a) || a >= TYPES_END {
                continue;
            }
            self.w(types, a);
            self.w(types + 1, a);
            // The opponent's move type (it is its turn now) is the last move's for the check.
            let mt = self.var_addr(BATTLE_VARS_MOVE_TYPE);
            let old = self.r(mt);
            self.w(mt, d);
            self.battle_check_type_matchup();
            self.w(mt, old);
            if self.r(r.wTypeMatchup) < EFFECTIVE {
                break;
            }
        }
        self.switch_turn();
        let t = self.r(types);
        self.w(r.wNamedObjectIndex, t);
        self.emit(crate::Event::Changed);
    }

    // --- future sight, bide ---------------------------------------------------------------------

    /// `BattleCommand_CheckFutureSight`: on the turn it lands, the stored damage skips to the
    /// `futuresight` command.
    fn battle_command_check_future_sight(&mut self) {
        let r = &self.e.ram;
        let (count, dmg) = if self.player_turn() {
            (r.wPlayerFutureSightCount, r.wPlayerFutureSightDamage)
        } else {
            (r.wEnemyFutureSightCount, r.wEnemyFutureSightDamage)
        };
        if self.r(count) != 1 {
            return;
        }
        self.w(count, 0);
        self.w(r.wCurDamage, self.r(dmg));
        self.w(r.wCurDamage + 1, self.r(dmg + 1));
        skip_to(self, "BattleCommand_FutureSight");
    }

    /// `BattleCommand_FutureSight`: store this turn's damage to land in two turns.
    fn battle_command_future_sight(&mut self) {
        let r = &self.e.ram;
        if !self.check_user_is_charging() {
            let b = self.var(BATTLE_VARS_MOVE_ANIM);
            self.set_var(BATTLE_VARS_LAST_COUNTER_MOVE, b);
            self.set_var(BATTLE_VARS_LAST_MOVE, b);
        }
        let (count, dmg) = if self.player_turn() {
            (r.wPlayerFutureSightCount, r.wPlayerFutureSightDamage)
        } else {
            (r.wEnemyFutureSightCount, r.wEnemyFutureSightDamage)
        };
        if self.r(count) != 0 {
            // .failed pops DoMove's return address (`pop bc`), so the game leaves DoMove
            // without reading the next command; run_script has no way to do that yet.
            return self.unsupported("Future Sight failing (it leaves DoMove early)");
        }
        self.w(count, 4);
        self.battle_command_lower_sub();
        self.battle_command_move_delay();
        self.battle_command_raise_sub();
        let cd = r.wCurDamage;
        self.w(dmg, self.r(cd));
        self.w(cd, 0);
        self.w(dmg + 1, self.r(cd + 1));
        self.w(cd + 1, 0);
        self.emit(crate::Event::Changed);
        self.end_move_effect();
    }

    /// `BattleCommand_StoreEnergy`: Bide's waiting turns; on the last, twice the damage taken.
    fn battle_command_store_energy(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_BIDE) == 0 {
            return;
        }
        let count = self.user(r.wPlayerRolloutCount, r.wEnemyRolloutCount);
        let n = self.r(count).wrapping_sub(1);
        self.w(count, n);
        if n != 0 {
            return self.end_move_effect();
        }
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.res(s3, SUBSTATUS_BIDE);
        self.emit(crate::Event::Changed);
        self.set_var(BATTLE_VARS_MOVE_POWER, 1);
        let (taken, charging) = if self.player_turn() {
            (r.wPlayerDamageTaken, r.wPlayerCharging)
        } else {
            (r.wEnemyDamageTaken, r.wEnemyCharging)
        };
        let v = self.r16(taken) as u32 * 2;
        let b = v as u8;
        let a = if v > 0xffff {
            self.w16(r.wCurDamage, 0xffff);
            0xff
        } else {
            self.w16(r.wCurDamage, v as u16);
            (v >> 8) as u8
        };
        if a | b == 0 {
            self.w(r.wAttackMissed, 1);
        }
        self.w16(taken, 0);
        self.w(charging, 0);
        self.set_var(BATTLE_VARS_MOVE_ANIM, BIDE);
        skip_to(self, "BattleCommand_UnleashEnergy");
    }

    /// `BattleCommand_UnleashEnergy`: Bide starts, for 2 or 3 turns.
    fn battle_command_unleash_energy(&mut self) {
        let r = &self.e.ram;
        let (taken, count) = if self.player_turn() {
            (r.wPlayerDamageTaken, r.wPlayerRolloutCount)
        } else {
            (r.wEnemyDamageTaken, r.wEnemyRolloutCount)
        };
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3);
        self.set(s3, SUBSTATUS_BIDE);
        self.w16(taken, 0);
        self.w(r.wPlayerMoveStructEffect, 0);
        self.w(r.wEnemyMoveStructEffect, 0);
        let n = (self.battle_random("BattleCommand_UnleashEnergy") & 1) + 2;
        self.w(count, n);
        self.regs.b = (count >> 8) as u8;
        self.regs.c = count as u8;
        self.emit(crate::Event::Changed);
        self.w(r.wBattleAnimParam, 1);
        self.animate_current_move();
        self.end_move_effect();
    }

    // --- teleport, thief, transform, baton pass, beat up -------------------------------------------

    /// `BattleCommand_Teleport`: always fails in a trainer battle.
    fn battle_command_teleport(&mut self) {
        let r = &self.e.ram;
        let kind = self.r(r.wBattleType);
        let blocked = matches!(kind, BATTLETYPE_SHINY | BATTLETYPE_TRAP | BATTLETYPE_CELEBI | BATTLETYPE_SUICUNE)
            || self.var(BATTLE_VARS_SUBSTATUS5_OPP) & (1 << SUBSTATUS_CANT_RUN) != 0
            || self.r(r.wBattleMode) != WILD_BATTLE;
        if blocked {
            self.animate_failed_move();
            return self.print_but_it_failed();
        }
        self.unsupported("Teleport in a wild battle");
    }

    /// `BattleCommand_Thief`: take the opponent's item when the user has none (not mail).
    fn battle_command_thief(&mut self) {
        let r = &self.e.ram;
        let player_party = self.battle_party_attr(MON_ITEM);
        let ot_party = self.ot_party_attr(MON_ITEM);
        let (user, user_party, opp, opp_party) = if self.player_turn() {
            (r.wBattleMonItem, player_party, r.wEnemyMonItem, ot_party)
        } else {
            (r.wEnemyMonItem, ot_party, r.wBattleMonItem, player_party)
        };
        if self.r(user) != 0 {
            return;
        }
        let item = self.r(opp);
        if item == 0 {
            return;
        }
        self.w(r.wNamedObjectIndex, item);
        if item_is_mail(self, item) || self.r(r.wEffectFailed) != 0 {
            return;
        }
        if self.player_turn() && self.r(r.wLinkMode) != 0 && self.r(r.wBattleMode) == WILD_BATTLE {
            return;
        }
        self.w(opp, 0);
        self.w(opp_party, 0);
        self.w(user, item);
        self.w(user_party, item);
        get_item_name(self);
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_Transform`.
    fn battle_command_transform(&mut self) {
        let r = &self.e.ram;
        let m = &self.e.move_effects;
        self.clear_last_move();
        if self.bit(self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP), SUBSTATUS_TRANSFORMED) || self.check_hidden_opponent() {
            return self.battle_effect_but_it_failed();
        }
        if self.halted() {
            return;
        }
        self.w(r.wNumHits, 0);
        self.w(r.wFXAnimID + 1, 0);
        self.w(r.wBattleAnimParam, 1);
        let has_sub = self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) != 0;
        if has_sub && !self.check_user_is_charging() {
            self.w(r.wFXAnimID, SUBSTITUTE);
        }
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5);
        self.set(s5, SUBSTATUS_TRANSFORMED);
        self.reset_actor_disable();
        let (src, dst) = if self.player_turn() {
            self.w(r.wCurMoveNum, 0);
            (r.wEnemyMonSpecies, r.wBattleMonSpecies)
        } else {
            (r.wBattleMonSpecies, r.wEnemyMonSpecies)
        };
        let base = r.wBattleMonSpecies;
        let (moves, dvs, pp) = (r.wBattleMonMoves - base, r.wBattleMonDVs - base, r.wBattleMonPP - base);
        let (stats, end) = (m.wBattleMonStats.addr - base, m.wBattleMonStructEnd.addr - base);
        self.w(dst, self.r(src));
        self.copy(src + moves, dst + moves, NUM_MOVES as u16);
        if !self.player_turn() {
            let (a, b) = (self.r(dst + dvs), self.r(dst + dvs + 1));
            self.w(m.wEnemyBackupDVs.addr, a);
            self.w(m.wEnemyBackupDVs.addr + 1, b);
        }
        self.copy(src + dvs, dst + dvs, 2);
        self.copy(src + stats, dst + stats, end - stats);
        for i in 0..NUM_MOVES as u16 {
            let mv = self.r(src + moves + i);
            let v = match mv {
                0 => 0,
                SKETCH => 1,
                _ => 5,
            };
            self.w(dst + pp + i, v);
        }
        self.w(r.wNamedObjectIndex, self.r(src));
        // BattleSideCopy: the opponent's stats and stat stages onto the user's.
        let (from_stats, to_stats, from_levels, to_levels) = if self.player_turn() {
            (r.wEnemyStats, r.wPlayerStats, r.wEnemyStatLevels, r.wPlayerStatLevels)
        } else {
            (r.wPlayerStats, r.wEnemyStats, r.wPlayerStatLevels, r.wEnemyStatLevels)
        };
        self.copy(from_stats, to_stats, 2 * 5);
        self.copy(from_levels, to_levels, 8);
        let minimized = self.r(self.user(r.wPlayerMinimized, r.wEnemyMinimized));
        if self.check_battle_scene() && minimized == 0 {
            self.load_move_anim();
        } else {
            self.battle_command_move_delay();
            self.battle_command_raise_sub_no_anim();
        }
        self.w(r.wNumHits, 0);
        self.w(r.wFXAnimID + 1, 0);
        self.w(r.wBattleAnimParam, 2);
        if has_sub {
            self.w(r.wFXAnimID, SUBSTITUTE);
        }
        self.emit(crate::Event::Changed);
    }

    /// `BattleCommand_BatonPass`: the enemy's (the player's needs its party menu).
    fn battle_command_baton_pass(&mut self) {
        let r = &self.e.ram;
        if self.player_turn() {
            if !self.check_any_other_alive_party_mons() {
                return self.failed_baton_pass();
            }
            return self.unsupported("the player's Baton Pass (the party menu)");
        }
        if self.r(r.wBattleMode) == WILD_BATTLE || !self.check_any_other_alive_enemy_mons() {
            return self.failed_baton_pass();
        }
        if self.r(r.wLinkMode) != 0 {
            return self.unsupported("Baton Pass in a link battle");
        }
        self.update_enemy_mon_in_party();
        self.animate_current_move();
        self.w(r.wEnemySwitchMonIndex, 0);
        self.enemy_switch_set_mode();
        if self.halted() {
            return;
        }
        self.reset_battle_participants();
        if self.halted() {
            return;
        }
        self.w(self.e.move_effects.wApplyStatLevelMultipliersToEnemy.addr, TRUE);
        self.apply_stat_level_multiplier_on_all_stats();
        if self.halted() {
            return;
        }
        self.spikes_damage();
        if self.halted() {
            return;
        }
        self.reset_baton_pass_status();
    }

    /// `FailedBatonPass`.
    fn failed_baton_pass(&mut self) {
        self.animate_failed_move();
        self.print_but_it_failed();
    }

    /// `ResetBatonPassStatus`: what Baton Pass does not pass on.
    fn reset_baton_pass_status(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_STATUS) & SLP_MASK == 0 {
            let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1);
            self.res(s1, SUBSTATUS_NIGHTMARE);
        }
        self.reset_actor_disable();
        self.res(r.wPlayerSubStatus1, SUBSTATUS_IN_LOVE);
        self.res(r.wEnemySubStatus1, SUBSTATUS_IN_LOVE);
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5);
        self.res(s5, SUBSTATUS_TRANSFORMED);
        self.res(s5, SUBSTATUS_ENCORED);
        self.set_var(BATTLE_VARS_LAST_MOVE, 0);
        self.w(r.wPlayerWrapCount, 0);
        self.w(r.wEnemyWrapCount, 0);
        self.emit(crate::Event::Changed);
    }

    /// `CheckAnyOtherAlivePartyMons`: true (nz) when another party Pokémon has HP.
    pub(crate) fn check_any_other_alive_party_mons(&mut self) -> bool {
        let r = &self.e.ram;
        let (count, cur) = (self.r(r.wPartyCount), self.r(r.wCurBattleMon));
        self.check_any_other_alive_mons(r.wPartyMon1HP, count, cur)
    }

    /// `CheckAnyOtherAliveEnemyMons`.
    pub(crate) fn check_any_other_alive_enemy_mons(&mut self) -> bool {
        let r = &self.e.ram;
        let (count, cur) = (self.r(r.wOTPartyCount), self.r(r.wCurOTMon));
        self.check_any_other_alive_mons(r.wOTPartyMon1HP, count, cur)
    }

    /// `CheckAnyOtherAliveMons`: HP at `hl` for `d` Pokémon, skipping `e`.
    fn check_any_other_alive_mons(&mut self, hl: u16, d: u8, e: u8) -> bool {
        let mut b: u8 = 0;
        let mut c: u8 = 0;
        let mut p = hl;
        while c != d {
            if c != e {
                b |= self.r(p) | self.r(p + 1);
            }
            p = p.wrapping_add(PARTYMON_STRUCT_LENGTH as u16);
            c = c.wrapping_add(1);
        }
        self.regs.b = b;
        self.regs.c = c;
        self.regs.d = d;
        self.regs.e = e;
        b != 0
    }

    /// `GetBeatupMonLocation`: attribute `a` of the Beat Up party member.
    fn get_beatup_mon_location(&self, a: u8) -> u16 {
        let r = &self.e.ram;
        let base = self.user(r.wPartyMon1Species, r.wOTPartyMon1Species);
        let cur = self.r(self.e.move_effects.wCurBeatUpPartyMon.addr);
        base + a as u16 + cur as u16 * PARTYMON_STRUCT_LENGTH as u16
    }

    /// `BattleCommand_BeatUp`: the next party member able to fight hits with its base Attack
    /// against the target's base Defense; a fainted or statused one skips the hit.
    fn battle_command_beat_up(&mut self) {
        let r = &self.e.ram;
        let m = &self.e.move_effects;
        let cur_at = m.wCurBeatUpPartyMon.addr;
        let hit_at = m.wBeatUpHitAtLeastOnce.addr;
        self.reset_damage();
        let player = self.player_turn();
        let (sub3, rollout, count) = if player {
            (r.wPlayerSubStatus3, r.wPlayerRolloutCount, r.wPartyCount)
        } else {
            (r.wEnemySubStatus3, r.wEnemyRolloutCount, r.wOTPartyCount)
        };
        if !self.bit(sub3, SUBSTATUS_IN_LOOP) {
            self.w(rollout, 0);
            self.w(cur_at, 0);
            self.w(hit_at, 0);
        } else {
            let v = self.r(count).wrapping_sub(self.r(rollout));
            self.w(cur_at, v);
        }
        let cur = self.r(cur_at);
        if !player {
            if self.r(r.wBattleMode) == WILD_BATTLE {
                // .wild: the enemy's own attack, once per hit.
                let s = self.r(r.wEnemyMonSpecies);
                self.w(r.wNamedObjectIndex, s);
                self.enemy_attack_damage();
                return;
            }
            if self.r(r.wLinkMode) != 0 || self.r(r.wInBattleTowerBattle) != 0 {
                return self.unsupported("Beat Up in a link or Battle Tower battle");
            }
            let s = self.r(r.wOTPartySpecies + cur as u16);
            self.w(r.wNamedObjectIndex, s);
        }
        let hp = self.get_beatup_mon_location(MON_HP);
        if self.r16(hp) == 0 {
            return skip_to(self, "BattleCommand_BuildOpponentRage");
        }
        let status_at = if player {
            // (The game compares wCurBattleMon with the low byte of the HP.)
            if self.r(r.wCurBattleMon) == self.r(hp + 1) { r.wBattleMonStatus } else { self.get_beatup_mon_location(MON_STATUS) }
        } else if self.r(r.wCurOTMon) == cur {
            r.wEnemyMonStatus
        } else {
            self.get_beatup_mon_location(MON_STATUS)
        };
        if self.r(status_at) != 0 {
            return skip_to(self, "BattleCommand_BuildOpponentRage");
        }
        self.w(hit_at, 1);
        let target = self.r(if player { r.wEnemyMonSpecies } else { r.wBattleMonSpecies });
        self.w(r.wCurSpecies, target);
        self.get_base_data();
        if self.halted() {
            return;
        }
        let c = self.r(m.wBaseDefense.addr);
        let s = self.r(self.get_beatup_mon_location(MON_SPECIES));
        self.w(r.wCurSpecies, s);
        self.get_base_data();
        if self.halted() {
            return;
        }
        let b = self.r(m.wBaseAttack.addr);
        let e = self.r(self.get_beatup_mon_location(MON_LEVEL));
        let d = self.r(self.user(r.wPlayerMoveStructPower, r.wEnemyMoveStructPower));
        self.regs.b = b;
        self.regs.c = c;
        self.regs.d = d;
        self.regs.e = e;
    }

    /// `BattleCommand_BeatUpFailText`.
    fn battle_command_beat_up_fail_text(&mut self) {
        if self.r(self.e.move_effects.wBeatUpHitAtLeastOnce.addr) != 0 {
            return;
        }
        self.print_but_it_failed();
    }

    // --- stubs of routines owned by other modules (removed at merge) ---------------------------

    /// `FailMove` (effect_commands.asm).
    pub(crate) fn fail_move(&mut self) {
        self.unsupported("FailMove");
    }

    /// `PrintButItFailed`.
    pub(crate) fn print_but_it_failed(&mut self) {
        self.unsupported("PrintButItFailed");
    }

    /// `TryPrintButItFailed`.
    pub(crate) fn try_print_but_it_failed(&mut self) {
        self.unsupported("TryPrintButItFailed");
    }

    /// `PrintDidntAffect`.
    pub(crate) fn print_didnt_affect(&mut self) {
        self.unsupported("PrintDidntAffect");
    }

    /// `PrintDidntAffect2`.
    pub(crate) fn print_didnt_affect2(&mut self) {
        self.unsupported("PrintDidntAffect2");
    }

    /// `PrintNothingHappened`.
    pub(crate) fn print_nothing_happened(&mut self) {
        self.unsupported("PrintNothingHappened");
    }

    /// `PrintDoesntAffect`.
    pub(crate) fn print_doesnt_affect(&mut self) {
        self.unsupported("PrintDoesntAffect");
    }

    /// `CheckHiddenOpponent`: true (nz) when the opponent is flying or underground.
    pub(crate) fn check_hidden_opponent(&mut self) -> bool {
        self.unsupported("CheckHiddenOpponent");
        false
    }

    /// `CheckOpponentWentFirst`: true (nz) when the opponent moved first this turn.
    pub(crate) fn check_opponent_went_first(&mut self) -> bool {
        self.unsupported("CheckOpponentWentFirst");
        false
    }

    /// `CalcPlayerStats`.
    pub(crate) fn calc_player_stats(&mut self) {
        self.unsupported("CalcPlayerStats");
    }

    /// `CalcEnemyStats`.
    pub(crate) fn calc_enemy_stats(&mut self) {
        self.unsupported("CalcEnemyStats");
    }

    /// `BattleCommand_AttackUp2`.
    pub(crate) fn battle_command_attack_up2(&mut self) {
        self.unsupported("BattleCommand_AttackUp2");
    }

    /// `BattleCommand_AttackUp`.
    pub(crate) fn battle_command_attack_up(&mut self) {
        self.unsupported("BattleCommand_AttackUp");
    }

    /// `BattleCommand_DefenseUp`.
    pub(crate) fn battle_command_defense_up(&mut self) {
        self.unsupported("BattleCommand_DefenseUp");
    }

    /// `BattleCommand_StatUpMessage`.
    pub(crate) fn battle_command_stat_up_message(&mut self) {
        self.unsupported("BattleCommand_StatUpMessage");
    }

    /// `BattleCommand_StatDownMessage`.
    pub(crate) fn battle_command_stat_down_message(&mut self) {
        self.unsupported("BattleCommand_StatDownMessage");
    }

    /// `LowerStat`: stat `a` (`ATTACK`, `SPEED`, ...) of the user down one stage.
    pub(crate) fn lower_stat(&mut self, _a: u8) {
        self.unsupported("LowerStat");
    }

    /// `ResetMiss`.
    pub(crate) fn reset_miss(&mut self) {
        self.unsupported("ResetMiss");
    }

    /// `GetMoveEffect` (core.asm): the effect of move `b`.
    pub(crate) fn get_move_effect(&mut self, _b: u8) -> u8 {
        self.unsupported("GetMoveEffect");
        0
    }

    /// `GetHalfMaxHP` (core.asm): bc.
    pub(crate) fn get_half_max_hp(&mut self) -> u16 {
        self.unsupported("GetHalfMaxHP");
        0
    }

    /// `GetQuarterMaxHP`: bc.
    pub(crate) fn get_quarter_max_hp(&mut self) -> u16 {
        self.unsupported("GetQuarterMaxHP");
        0
    }

    /// `CheckUserHasEnoughHP`: true (carry) when the user's HP is more than `bc`.
    pub(crate) fn check_user_has_enough_hp(&mut self, _bc: u16) -> bool {
        self.unsupported("CheckUserHasEnoughHP");
        false
    }

    /// `SubtractHPFromUser`.
    pub(crate) fn subtract_hp_from_user(&mut self, _bc: u16) {
        self.unsupported("SubtractHPFromUser");
    }

    /// `RestoreHP`: `bc` HP back to the opponent.
    pub(crate) fn restore_hp(&mut self, _bc: u16) {
        self.unsupported("RestoreHP");
    }

    /// `AICheckPlayerMaxHP` (ai/scoring.asm): true (carry) when the player's HP is full.
    pub(crate) fn ai_check_player_max_hp(&mut self) -> bool {
        self.unsupported("AICheckPlayerMaxHP");
        false
    }

    /// `AICheckEnemyMaxHP`.
    pub(crate) fn ai_check_enemy_max_hp(&mut self) -> bool {
        self.unsupported("AICheckEnemyMaxHP");
        false
    }

    /// `EnemySwitch_SetMode` (core.asm).
    pub(crate) fn enemy_switch_set_mode(&mut self) {
        self.unsupported("EnemySwitch_SetMode");
    }

    /// `ResetBattleParticipants`.
    pub(crate) fn reset_battle_participants(&mut self) {
        self.unsupported("ResetBattleParticipants");
    }

    /// `ApplyStatLevelMultiplierOnAllStats`.
    pub(crate) fn apply_stat_level_multiplier_on_all_stats(&mut self) {
        self.unsupported("ApplyStatLevelMultiplierOnAllStats");
    }

    /// `SpikesDamage`.
    pub(crate) fn spikes_damage(&mut self) {
        self.unsupported("SpikesDamage");
    }

    /// `GetBaseData` (home/pokemon.asm): species `wCurSpecies` into `wCurBaseData`.
    pub(crate) fn get_base_data(&mut self) {
        self.unsupported("GetBaseData");
    }

    /// `GetGender` (engine/pokemon/mon_stats.asm), of the `wMonType` Pokémon: (carry =
    /// genderless, a = 1 male / 0 female).
    pub(crate) fn get_gender(&mut self) -> (bool, u8) {
        self.unsupported("GetGender");
        (true, 0)
    }
}
