//! `engine/battle/ai/scoring.asm`: `AI_Smart`'s per-effect handlers (`AI_Smart_*`).
//!
//! Each handler gets the address of the move's score (`hl` in the game, `at` here), with the
//! move's data in `wEnemyMoveStruct`. A handler is found by the name of the routine its
//! `AI_Smart_EffectHandlers` entry points at; routines that share an address (`AI_Smart_Heal`,
//! `AI_Smart_MorningSun`, ...) are all listed.
//!
//! The names given to `Random` are the routines the calls are in, as the `.sym` file names them:
//! for routines sharing an address that is the last of the names, or (after a local label) the
//! one the label belongs to.

use crate::Battle;
use crate::consts::*;
use crate::home::percent;

impl Battle<'_> {
    /// `AI_Smart`'s jump to the handler routine `name`.
    pub(crate) fn ai_smart_handler(&mut self, name: &str, at: u16) {
        match name {
            "AI_Smart_Sleep" => self.ai_smart_sleep(at),
            "AI_Smart_LeechHit" => self.ai_smart_leech_hit(at),
            "AI_Smart_LockOn" => self.ai_smart_lock_on(at),
            "AI_Smart_Selfdestruct" => self.ai_smart_selfdestruct(at),
            "AI_Smart_DreamEater" => self.ai_smart_dream_eater(at),
            "AI_Smart_EvasionUp" => self.ai_smart_evasion_up(at),
            "AI_Smart_AlwaysHit" => self.ai_smart_always_hit(at),
            "AI_Smart_MirrorMove" => self.ai_smart_mirror_move(at),
            "AI_Smart_AccuracyDown" => self.ai_smart_accuracy_down(at),
            "AI_Smart_ResetStats" => self.ai_smart_reset_stats(at),
            "AI_Smart_Bide" => self.ai_smart_bide(at),
            "AI_Smart_ForceSwitch" => self.ai_smart_force_switch(at),
            "AI_Smart_Heal" | "AI_Smart_MorningSun" | "AI_Smart_Synthesis" | "AI_Smart_Moonlight" => self.ai_smart_heal(at),
            "AI_Smart_Toxic" | "AI_Smart_LeechSeed" => self.ai_smart_toxic(at),
            "AI_Smart_LightScreen" | "AI_Smart_Reflect" => self.ai_smart_light_screen(at),
            "AI_Smart_Ohko" => self.ai_smart_ohko(at),
            "AI_Smart_TrapTarget" => self.ai_smart_trap_target(at),
            "AI_Smart_RazorWind" | "AI_Smart_Unused2B" => self.ai_smart_razor_wind(at),
            "AI_Smart_Confuse" => self.ai_smart_confuse(at),
            "AI_Smart_SpDefenseUp2" => self.ai_smart_sp_defense_up2(at),
            "AI_Smart_Fly" => self.ai_smart_fly(at),
            "AI_Smart_SuperFang" => self.ai_smart_super_fang(at),
            "AI_Smart_Paralyze" => self.ai_smart_paralyze(at),
            "AI_Smart_SpeedDownHit" => self.ai_smart_speed_down_hit(at),
            "AI_Smart_Substitute" => self.ai_smart_substitute(at),
            "AI_Smart_HyperBeam" => self.ai_smart_hyper_beam(at),
            "AI_Smart_Rage" => self.ai_smart_rage(at),
            "AI_Smart_Mimic" => self.ai_smart_mimic(at),
            "AI_Smart_Counter" => self.ai_smart_counter(at),
            "AI_Smart_Encore" => self.ai_smart_encore(at),
            "AI_Smart_PainSplit" => self.ai_smart_pain_split(at),
            "AI_Smart_Snore" | "AI_Smart_SleepTalk" => self.ai_smart_snore(at),
            "AI_Smart_DefrostOpponent" => self.ai_smart_defrost_opponent(at),
            "AI_Smart_Spite" => self.ai_smart_spite(at),
            "AI_Smart_DestinyBond" | "AI_Smart_Reversal" | "AI_Smart_SkullBash" => self.ai_smart_destiny_bond(at),
            "AI_Smart_HealBell" => self.ai_smart_heal_bell(at),
            "AI_Smart_PriorityHit" => self.ai_smart_priority_hit(at),
            "AI_Smart_Thief" => self.ai_smart_thief(at),
            "AI_Smart_Conversion2" => self.ai_smart_conversion2(at),
            "AI_Smart_Disable" => self.ai_smart_disable(at),
            "AI_Smart_MeanLook" => self.ai_smart_mean_look(at),
            "AI_Smart_Nightmare" => self.ai_smart_nightmare(at),
            "AI_Smart_FlameWheel" => self.ai_smart_flame_wheel(at),
            "AI_Smart_Curse" => self.ai_smart_curse(at),
            "AI_Smart_Protect" => self.ai_smart_protect(at),
            "AI_Smart_Foresight" => self.ai_smart_foresight(at),
            "AI_Smart_PerishSong" => self.ai_smart_perish_song(at),
            "AI_Smart_Sandstorm" => self.ai_smart_sandstorm(at),
            "AI_Smart_Endure" => self.ai_smart_endure(at),
            "AI_Smart_FuryCutter" => self.ai_smart_fury_cutter(at),
            "AI_Smart_Rollout" => self.ai_smart_rollout(at),
            "AI_Smart_Swagger" | "AI_Smart_Attract" => self.ai_smart_swagger(at),
            "AI_Smart_Safeguard" => self.ai_smart_safeguard(at),
            "AI_Smart_Magnitude" | "AI_Smart_Earthquake" => self.ai_smart_magnitude(at),
            "AI_Smart_BatonPass" => self.ai_smart_baton_pass(at),
            "AI_Smart_Pursuit" => self.ai_smart_pursuit(at),
            "AI_Smart_RapidSpin" => self.ai_smart_rapid_spin(at),
            "AI_Smart_HiddenPower" => self.ai_smart_hidden_power(at),
            "AI_Smart_RainDance" => self.ai_smart_rain_dance(at),
            "AI_Smart_SunnyDay" => self.ai_smart_sunny_day(at),
            "AI_Smart_BellyDrum" => self.ai_smart_belly_drum(at),
            "AI_Smart_PsychUp" => self.ai_smart_psych_up(at),
            "AI_Smart_MirrorCoat" => self.ai_smart_mirror_coat(at),
            "AI_Smart_Twister" | "AI_Smart_Gust" => self.ai_smart_twister(at),
            "AI_Smart_FutureSight" => self.ai_smart_future_sight(at),
            "AI_Smart_Stomp" => self.ai_smart_stomp(at),
            "AI_Smart_Solarbeam" => self.ai_smart_solarbeam(at),
            "AI_Smart_Thunder" => self.ai_smart_thunder(at),
            other => self.unsupported(format!("AI_Smart handler {other}")),
        }
    }

    /// The `.sym` name of the routine at `names[0]`'s address (the last of the names that
    /// share it), for `Random`.
    fn ai_alias(&self, names: &[&'static str]) -> &'static str {
        let e = self.e;
        let Some(s) = e.syms.get(names[0]) else { return names[0] };
        let at = e.syms.name_at(s.bank, s.addr).unwrap_or(names[0]);
        names.iter().copied().find(|n| *n == at).unwrap_or(names[0])
    }

    /// `AI_Smart_Sleep`: greatly encourage sleep moves half the time if the enemy has Dream
    /// Eater or Nightmare.
    fn ai_smart_sleep(&mut self, at: u16) {
        if !self.ai_has_move_effect(EFFECT_DREAM_EATER) && !self.ai_has_move_effect(EFFECT_NIGHTMARE) {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_LeechHit`: 60% discourage when not very effective; 80% encourage when
    /// super effective and the enemy is hurt.
    fn ai_smart_leech_hit(&mut self, at: u16) {
        let tm = self.ai_enemy_matchup();
        if tm < EFFECTIVE {
            if self.random("AI_Smart_LeechHit.discourage") < percent(39) + 1 {
                return;
            }
            return self.score_up(at, 1);
        }
        if tm == EFFECTIVE {
            return;
        }
        if self.ai_check_enemy_max_hp() {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_LockOn`.
    fn ai_smart_lock_on(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_LOCK_ON) {
            // .player_locked_on: encourage the inaccurate moves; dismiss Lock-On itself.
            for i in 0..NUM_MOVES as u16 {
                let a = self.r(r.wEnemyMonMoves + i);
                if a == 0 {
                    break;
                }
                self.ai_get_enemy_move(a);
                if self.enemy_move_acc() >= percent(71) - 1 {
                    continue;
                }
                self.score_down(r.wEnemyAIMoveScores + i, 2);
            }
            return self.ai_discourage_move(at);
        }

        enum Go {
            Discourage,
            DoNothing,
            MaybeEncourage,
        }
        let go = 'g: {
            if !self.ai_check_enemy_quarter_hp() {
                break 'g Go::Discourage;
            }
            if !self.ai_check_enemy_half_hp() && !self.ai_compare_speed() {
                break 'g Go::Discourage;
            }
            // .skip_speed_check
            let eva = self.r(r.wPlayerEvaLevel);
            if eva >= BASE_STAT_LEVEL + 3 {
                break 'g Go::MaybeEncourage;
            }
            if eva >= BASE_STAT_LEVEL + 1 {
                break 'g Go::DoNothing;
            }
            let acc = self.r(r.wEnemyAccLevel);
            if acc < BASE_STAT_LEVEL - 2 {
                break 'g Go::MaybeEncourage;
            }
            if acc < BASE_STAT_LEVEL {
                break 'g Go::DoNothing;
            }
            // Do nothing if one of the enemy's inaccurate moves is at least neutral against
            // the player; discourage otherwise.
            for i in 0..NUM_MOVES as u16 {
                let a = self.r(r.wEnemyMonMoves + i);
                if a == 0 {
                    break;
                }
                self.ai_get_enemy_move(a);
                if self.enemy_move_acc() >= percent(71) - 1 {
                    continue;
                }
                if self.ai_enemy_matchup() >= EFFECTIVE {
                    break 'g Go::DoNothing;
                }
            }
            Go::Discourage
        };
        match go {
            Go::DoNothing => {}
            Go::Discourage => self.score_up(at, 1),
            Go::MaybeEncourage => {
                if !self.ai_50_50() {
                    self.score_down(at, 2);
                }
            }
        }
    }

    /// `AI_Smart_Selfdestruct`: Selfdestruct, Explosion.
    fn ai_smart_selfdestruct(&mut self, at: u16) {
        let last = self.find_alive_enemy_mons().is_none();
        if self.halted() {
            return;
        }
        // The enemy's last Pokémon: greatly discourage unless it's the player's last too.
        if last && !self.ai_check_last_player_mon() {
            return self.score_up(at, 3);
        }
        // .notlastmon
        if self.ai_check_enemy_half_hp() {
            return self.score_up(at, 3);
        }
        if !self.ai_check_enemy_quarter_hp() {
            return;
        }
        if self.random("AI_Smart_Selfdestruct") < percent(8) {
            return;
        }
        self.score_up(at, 3);
    }

    /// `AI_Smart_DreamEater`: 90% greatly encourage.
    fn ai_smart_dream_eater(&mut self, at: u16) {
        if self.random("AI_Smart_DreamEater") < percent(10) {
            return;
        }
        self.score_down(at, 3);
    }

    /// `AI_Smart_EvasionUp`.
    fn ai_smart_evasion_up(&mut self, at: u16) {
        let r = &self.e.ram;
        const FROM: &str = "AI_Smart_EvasionUp";
        if self.r(r.wEnemyEvaLevel) >= MAX_STAT_LEVEL {
            return self.ai_discourage_move(at);
        }
        if self.ai_check_enemy_max_hp() {
            // Greatly encourage if the player is badly poisoned, 70% otherwise.
            if self.bit(r.wPlayerSubStatus5, SUBSTATUS_TOXIC) || self.random(FROM) < percent(70) {
                return self.score_down(at, 2);
            }
        } else {
            // .hp_mismatch_1
            let greatly_discourage = 'm: {
                if !self.ai_check_enemy_quarter_hp() {
                    break 'm true;
                }
                if self.random(FROM) < percent(4) {
                    return self.score_down(at, 2);
                }
                if self.ai_check_enemy_half_hp() {
                    if self.ai_80_20() {
                        return self.score_down(at, 2);
                    }
                    break 'm false;
                }
                // .hp_mismatch_3
                !self.ai_50_50()
            };
            if greatly_discourage {
                // .hp_mismatch_2
                self.score_up(at, 2);
            }
        }
        self.ai_smart_stat_tail(at, FROM);
    }

    /// `.not_encouraged` of `AI_Smart_EvasionUp` and `AI_Smart_AccuracyDown` (the same code in
    /// both; `from` names the routine for `Random`).
    fn ai_smart_stat_tail(&mut self, at: u16, from: &'static str) {
        let r = &self.e.ram;
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_TOXIC) {
            // .maybe_greatly_encourage
            if self.random(from) < percent(31) + 1 {
                return;
            }
            return self.score_down(at, 2);
        }
        if self.bit(r.wPlayerSubStatus4, SUBSTATUS_LEECH_SEED) {
            if self.ai_50_50() {
                return;
            }
            return self.score_down(at, 1);
        }
        // Discourage if the enemy's evasion is above the player's accuracy.
        if self.r(r.wPlayerAccLevel) < self.r(r.wEnemyEvaLevel) {
            return self.score_up(at, 1);
        }
        // Greatly encourage in the middle of the player's Fury Cutter or Rollout.
        if self.r(r.wPlayerFuryCutterCount) != 0 || self.bit(r.wPlayerSubStatus1, SUBSTATUS_ROLLOUT) {
            return self.score_down(at, 2);
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_AlwaysHit`: 80% greatly encourage when the enemy's accuracy or the player's
    /// evasion is 3 stages off.
    fn ai_smart_always_hit(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.r(r.wEnemyAccLevel) >= BASE_STAT_LEVEL - 2 && self.r(r.wPlayerEvaLevel) < BASE_STAT_LEVEL + 3 {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_MirrorMove`.
    fn ai_smart_mirror_move(&mut self, at: u16) {
        let r = &self.e.ram;
        let a = self.r(r.wLastPlayerCounterMove);
        if a == 0 {
            // Do nothing if the enemy is slower; dismiss if faster.
            if !self.ai_compare_speed() {
                return;
            }
            return self.ai_discourage_move(at);
        }
        if !self.in_rom_array(self.e.ai.UsefulMoves, 1, a) {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
        if !self.ai_compare_speed() {
            return;
        }
        if self.random("AI_Smart_MirrorMove.usedmove") < percent(10) {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_AccuracyDown`.
    fn ai_smart_accuracy_down(&mut self, at: u16) {
        let r = &self.e.ram;
        const FROM: &str = "AI_Smart_AccuracyDown";
        if self.ai_check_player_max_hp() && self.ai_check_enemy_half_hp() {
            if self.bit(r.wPlayerSubStatus5, SUBSTATUS_TOXIC) || self.random(FROM) < percent(70) {
                return self.score_down(at, 2);
            }
        } else {
            // .hp_mismatch_1
            let greatly_discourage = 'm: {
                if !self.ai_check_player_quarter_hp() {
                    break 'm true;
                }
                if self.random(FROM) < percent(4) {
                    return self.score_down(at, 2);
                }
                if self.ai_check_player_half_hp() {
                    if self.ai_80_20() {
                        return self.score_down(at, 2);
                    }
                    break 'm false;
                }
                // .hp_mismatch_3
                !self.ai_50_50()
            };
            if greatly_discourage {
                self.score_up(at, 2);
            }
        }
        self.ai_smart_stat_tail(at, FROM);
    }

    /// `AI_Smart_ResetStats`: 85% encourage if one of the enemy's stats is below -2 or one of
    /// the player's above +2 (the loops stop one stat short); discourage otherwise.
    fn ai_smart_reset_stats(&mut self, at: u16) {
        let r = &self.e.ram;
        let n = NUM_LEVEL_STATS as u16 - 1;
        let enemy_low = (0..n).any(|i| self.r(r.wEnemyAtkLevel + i) < BASE_STAT_LEVEL - 2);
        let player_high = enemy_low || (0..n).any(|i| self.r(r.wPlayerAtkLevel + i) >= BASE_STAT_LEVEL + 3);
        if !player_high {
            return self.score_up(at, 1);
        }
        if self.random("AI_Smart_ResetStats.encourage") < percent(16) {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Bide`: 90% discourage unless the enemy's HP is full.
    fn ai_smart_bide(&mut self, at: u16) {
        if self.ai_check_enemy_max_hp() {
            return;
        }
        if self.random("AI_Smart_Bide") < percent(10) {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_ForceSwitch`: Whirlwind, Roar. Discourage unless the player has shown a
    /// super-effective move.
    fn ai_smart_force_switch(&mut self, at: u16) {
        self.check_player_move_type_matchups();
        if self.halted() {
            return;
        }
        if self.r(self.e.ai.wEnemyAISwitchScore.addr) < BASE_AI_SWITCH_SCORE {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Heal` (and Morning Sun, Synthesis, Moonlight): 90% greatly encourage below
    /// 25% HP; discourage above 50%.
    fn ai_smart_heal(&mut self, at: u16) {
        if !self.ai_check_enemy_quarter_hp() {
            // (.encourage is a local label of the last of the four names.)
            if self.random("AI_Smart_Moonlight.encourage") < percent(10) {
                return;
            }
            return self.score_down(at, 2);
        }
        if !self.ai_check_enemy_half_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Toxic`, `AI_Smart_LeechSeed`: discourage when the player's HP is below 50%.
    fn ai_smart_toxic(&mut self, at: u16) {
        if self.ai_check_player_half_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_LightScreen`, `AI_Smart_Reflect`: over 90% discourage unless the enemy's HP
    /// is full.
    fn ai_smart_light_screen(&mut self, at: u16) {
        if self.ai_check_enemy_max_hp() {
            return;
        }
        let from = self.ai_alias(&["AI_Smart_LightScreen", "AI_Smart_Reflect"]);
        if self.random(from) < percent(8) {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Ohko`: dismiss if the player's level is higher; discourage when the player's
    /// HP is below 50%.
    fn ai_smart_ohko(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.r(r.wEnemyMonLevel) < self.r(r.wBattleMonLevel) {
            return self.ai_discourage_move(at);
        }
        if self.ai_check_player_half_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_TrapTarget`: Bind, Wrap, Fire Spin, Clamp.
    fn ai_smart_trap_target(&mut self, at: u16) {
        let r = &self.e.ram;
        let encourage = if self.r(r.wPlayerWrapCount) != 0 {
            false
        } else {
            self.bit(r.wPlayerSubStatus5, SUBSTATUS_TOXIC)
                || self.r(r.wPlayerSubStatus1)
                    & (1 << SUBSTATUS_IN_LOVE | 1 << SUBSTATUS_ROLLOUT | 1 << SUBSTATUS_IDENTIFIED | 1 << SUBSTATUS_NIGHTMARE)
                    != 0
                || self.r(r.wPlayerTurnsTaken) == 0
        };
        if encourage {
            if !self.ai_check_enemy_quarter_hp() {
                return;
            }
            if self.ai_50_50() {
                return;
            }
            return self.score_down(at, 2);
        }
        if self.ai_50_50() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_RazorWind` (and the unused effect $2B).
    fn ai_smart_razor_wind(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.bit(r.wEnemySubStatus1, SUBSTATUS_PERISH) && self.r(r.wEnemyPerishCount) < 3 {
            return self.score_up(at, 1);
        }
        // .no_perish_count: dismiss (+6) if the player has shown Protect.
        for i in 0..NUM_MOVES as u16 {
            let a = self.r(r.wPlayerUsedMoves + i);
            if a == 0 {
                break;
            }
            self.ai_get_enemy_move(a);
            if self.enemy_move_effect() == EFFECT_PROTECT {
                return self.score_up(at, 6);
            }
        }
        // .movesdone
        if !self.bit(r.wEnemySubStatus3, SUBSTATUS_CONFUSED) && self.ai_check_enemy_half_hp() {
            return;
        }
        // (.maybe_discourage is a local label of the last name.)
        if self.random("AI_Smart_Unused2B.maybe_discourage") < percent(79) - 1 {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Confuse`: 90% discourage when the player's HP is below 50%, and again below
    /// 25%.
    fn ai_smart_confuse(&mut self, at: u16) {
        if self.ai_check_player_half_hp() {
            return;
        }
        if self.random("AI_Smart_Confuse") >= percent(10) {
            self.score_up(at, 1);
        }
        if self.ai_check_player_quarter_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_SpDefenseUp2`: Amnesia and the like.
    fn ai_smart_sp_defense_up2(&mut self, at: u16) {
        let r = &self.e.ram;
        if !self.ai_check_enemy_half_hp() {
            return self.score_up(at, 1);
        }
        let a = self.r(r.wEnemySDefLevel);
        if a >= BASE_STAT_LEVEL + 4 {
            return self.score_up(at, 1);
        }
        if a >= BASE_STAT_LEVEL + 2 {
            return;
        }
        if self.r(r.wBattleMonType1) < SPECIAL && self.r(r.wBattleMonType2) < SPECIAL {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_Fly`: Fly, Dig. Greatly encourage if the player is in the air or underground
    /// and slower.
    fn ai_smart_fly(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) == 0 {
            return;
        }
        if !self.ai_compare_speed() {
            return;
        }
        self.score_down(at, 3);
    }

    /// `AI_Smart_SuperFang`: discourage when the player's HP is below 25%.
    fn ai_smart_super_fang(&mut self, at: u16) {
        if self.ai_check_player_quarter_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Paralyze`.
    fn ai_smart_paralyze(&mut self, at: u16) {
        if !self.ai_check_player_quarter_hp() {
            if self.ai_50_50() {
                return;
            }
            return self.score_up(at, 1);
        }
        if self.ai_compare_speed() {
            return;
        }
        if !self.ai_check_enemy_quarter_hp() {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_SpeedDownHit`: Icy Wind only.
    fn ai_smart_speed_down_hit(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.enemy_move_anim() != ICY_WIND {
            return;
        }
        if !self.ai_check_enemy_quarter_hp() {
            return;
        }
        if self.r(r.wPlayerTurnsTaken) != 0 {
            return;
        }
        if self.ai_compare_speed() {
            return;
        }
        if self.random("AI_Smart_SpeedDownHit") < percent(12) {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_Substitute`: dismiss when the enemy's HP is below 50%.
    fn ai_smart_substitute(&mut self, at: u16) {
        if self.ai_check_enemy_half_hp() {
            return;
        }
        self.ai_discourage_move(at);
    }

    /// `AI_Smart_HyperBeam`.
    fn ai_smart_hyper_beam(&mut self, at: u16) {
        if self.ai_check_enemy_half_hp() {
            // .discourage
            if self.random("AI_Smart_HyperBeam.discourage") < percent(16) {
                return;
            }
            self.score_up(at, 1);
            if self.ai_50_50() {
                return;
            }
            return self.score_up(at, 1);
        }
        if self.ai_check_enemy_quarter_hp() {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Rage`.
    fn ai_smart_rage(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.bit(r.wEnemySubStatus4, SUBSTATUS_RAGE) {
            if !self.ai_50_50() {
                self.score_down(at, 1);
            }
            // .skipencourage
            if self.r(r.wEnemyRageCounter) < 2 {
                return;
            }
            self.score_down(at, 1);
            if self.r(r.wEnemyRageCounter) < 3 {
                return;
            }
            return self.score_down(at, 1);
        }
        // .notbuilding
        if !self.ai_check_enemy_half_hp() {
            return self.score_up(at, 1);
        }
        if !self.ai_80_20() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Mimic`.
    fn ai_smart_mimic(&mut self, at: u16) {
        let r = &self.e.ram;
        let last = self.r(r.wLastPlayerCounterMove);
        if last == 0 {
            // .dismiss
            if self.ai_compare_speed() {
                return self.ai_discourage_move(at);
            }
            return self.score_up(at, 1);
        }
        if !self.ai_check_enemy_half_hp() {
            return self.score_up(at, 1);
        }
        self.ai_get_enemy_move(last);
        let tm = self.ai_enemy_matchup();
        if tm < EFFECTIVE {
            return self.score_up(at, 1);
        }
        if tm != EFFECTIVE && !self.ai_50_50() {
            self.score_down(at, 1);
        }
        // .skip_encourage
        let last = self.r(r.wLastPlayerCounterMove);
        if !self.in_rom_array(self.e.ai.UsefulMoves, 1, last) {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Counter` (`special` false) and `AI_Smart_MirrorCoat` (true): encourage when
    /// the player has shown moves of the kind they reflect.
    fn ai_smart_counter_kind(&mut self, at: u16, special: bool, from: &'static str) {
        let r = &self.e.ram;
        let mut b = 0u8;
        for i in 0..NUM_MOVES as u16 {
            let a = self.r(r.wPlayerUsedMoves + i);
            if a == 0 {
                continue;
            }
            self.ai_get_enemy_move(a);
            if self.enemy_move_power() == 0 {
                continue;
            }
            if (self.enemy_move_type() >= SPECIAL) != special {
                continue;
            }
            b += 1;
        }
        if b == 0 {
            return self.score_up(at, 1);
        }
        if b < 3 {
            let last = self.r(r.wLastPlayerCounterMove);
            if last == 0 {
                return;
            }
            self.ai_get_enemy_move(last);
            if self.enemy_move_power() == 0 {
                return;
            }
            if (self.enemy_move_type() >= SPECIAL) != special {
                return;
            }
        }
        // .encourage
        if self.random(from) < percent(39) + 1 {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Counter`.
    fn ai_smart_counter(&mut self, at: u16) {
        self.ai_smart_counter_kind(at, false, "AI_Smart_Counter.encourage");
    }

    /// `AI_Smart_MirrorCoat`.
    fn ai_smart_mirror_coat(&mut self, at: u16) {
        self.ai_smart_counter_kind(at, true, "AI_Smart_MirrorCoat.encourage");
    }

    /// `AI_Smart_Encore`.
    fn ai_smart_encore(&mut self, at: u16) {
        let e = self.e;
        let r = &e.ram;
        enum Go {
            Encourage,
            Discourage,
        }
        let go = 'g: {
            if !self.ai_compare_speed() {
                break 'g Go::Discourage;
            }
            let last = self.r(r.wLastPlayerMove);
            if last == 0 {
                return self.ai_discourage_move(at);
            }
            self.ai_get_enemy_move(last);
            let mut weak = self.enemy_move_power() == 0;
            if !weak {
                // predef CheckTypeMatchup against the enemy's own types (the move type is
                // the battle variable's, whoever's turn it is).
                let types = r.wEnemyMonType1;
                self.predef_enter(e.ai.CheckTypeMatchupPredef, types);
                self.check_type_matchup(types);
                self.predef_exit(types);
                let tm = self.r(r.wTypeMatchup);
                if tm >= EFFECTIVE {
                    weak = true;
                } else if tm != 0 {
                    return;
                } else {
                    break 'g Go::Encourage;
                }
            }
            debug_assert!(weak);
            // .weakmove
            let counter = self.r(r.wLastPlayerCounterMove);
            if !self.in_rom_array(e.ai.EncoreMoves, 1, counter) {
                break 'g Go::Discourage;
            }
            Go::Encourage
        };
        match go {
            Go::Encourage => {
                if self.random("AI_Smart_Encore.encourage") < percent(28) - 1 {
                    return;
                }
                self.score_down(at, 2);
            }
            Go::Discourage => self.score_up(at, 3),
        }
    }

    /// `AI_Smart_PainSplit`: discourage when the enemy's HP times 2 is above the player's HP.
    fn ai_smart_pain_split(&mut self, at: u16) {
        let r = &self.e.ram;
        let twice = self.r16(r.wEnemyMonHP) << 1;
        if self.r16(r.wBattleMonHP) >= twice {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Snore`, `AI_Smart_SleepTalk`: greatly encourage while the enemy is fast
    /// asleep; greatly discourage on its last turn of sleep.
    fn ai_smart_snore(&mut self, at: u16) {
        if self.r(self.e.ram.wEnemyMonStatus) & SLP_MASK == 1 {
            return self.score_up(at, 3);
        }
        self.score_down(at, 3);
    }

    /// `AI_Smart_DefrostOpponent`: greatly encourage while the enemy is frozen.
    fn ai_smart_defrost_opponent(&mut self, at: u16) {
        if self.r(self.e.ram.wEnemyMonStatus) & (1 << FRZ) == 0 {
            return;
        }
        self.score_down(at, 3);
    }

    /// `AI_Smart_Spite`.
    fn ai_smart_spite(&mut self, at: u16) {
        let r = &self.e.ram;
        let b = self.r(r.wLastPlayerCounterMove);
        if b == 0 {
            if self.ai_compare_speed() {
                return self.ai_discourage_move(at);
            }
            if self.ai_50_50() {
                return;
            }
            return self.score_up(at, 1);
        }
        // .usedmove: the PP the player has left of it.
        let Some(i) = (0..NUM_MOVES as u16).find(|&i| self.r(r.wBattleMonMoves + i) == b) else { return };
        let pp = self.r(r.wBattleMonPP + i);
        if pp < 6 {
            // .encourage
            if self.random("AI_Smart_Spite.encourage") < percent(39) + 1 {
                return;
            }
            return self.score_down(at, 2);
        }
        if pp < 15 && self.random("AI_Smart_Spite.foundmove") >= percent(39) + 1 {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_DestinyBond`, `AI_Smart_Reversal`, `AI_Smart_SkullBash`: discourage when the
    /// enemy's HP is above 25%.
    fn ai_smart_destiny_bond(&mut self, at: u16) {
        if !self.ai_check_enemy_quarter_hp() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_HealBell`.
    fn ai_smart_heal_bell(&mut self, at: u16) {
        let r = &self.e.ram;
        // The status of every enemy Pokémon with HP left, or'd together.
        let mut b = self.r(r.wOTPartyCount);
        let mut c = 0u8;
        let mut hp = r.wOTPartyMon1HP;
        loop {
            if self.r16(hp) != 0 {
                c |= self.r(hp.wrapping_sub(2));
            }
            hp = hp.wrapping_add(PARTYMON_STRUCT_LENGTH as u16);
            b = b.wrapping_sub(1);
            if b == 0 {
                break;
            }
        }
        let status = self.r(r.wEnemyMonStatus);
        if c == 0 {
            // .no_status
            if status != 0 {
                return;
            }
            return self.ai_discourage_move(at);
        }
        if status != 0 {
            self.score_down(at, 1);
        }
        if status & (1 << FRZ | SLP_MASK) == 0 {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_PriorityHit`: greatly encourage when the enemy is slower and the move would
    /// KO the player.
    fn ai_smart_priority_hit(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.ai_compare_speed() {
            return;
        }
        if self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) != 0 {
            return self.ai_discourage_move(at);
        }
        self.set_enemy_turn();
        let _ = self.enemy_attack_damage();
        self.battle_command_damage_calc();
        self.ai_battle_command("BattleCommand_Stab");
        if self.halted() {
            return;
        }
        if self.r16(r.wBattleMonHP) >= self.r16(r.wCurDamage) {
            return;
        }
        self.score_down(at, 3);
    }

    /// `AI_Smart_Thief`: only if it's the only move left (+$1e).
    fn ai_smart_thief(&mut self, at: u16) {
        self.score_up(at, 0x1e);
    }

    /// `AI_Smart_Conversion2` (with the game's bug: it only scores the move when the player
    /// has not used a move yet, against move 0's type).
    fn ai_smart_conversion2(&mut self, at: u16) {
        let r = &self.e.ram;
        let last = self.r(r.wLastPlayerMove);
        let discourage = 'd: {
            if last != 0 {
                break 'd true;
            }
            let t = self.move_attr(last, MOVE_TYPE);
            self.w(r.wPlayerMoveStructType, t);
            self.set_player_turn();
            self.battle_check_type_matchup();
            let tm = self.r(r.wTypeMatchup);
            if tm < EFFECTIVE {
                break 'd true;
            }
            if tm == EFFECTIVE {
                return;
            }
            if self.ai_50_50() {
                return;
            }
            return self.score_down(at, 1);
        };
        debug_assert!(discourage);
        if self.random("AI_Smart_Conversion2.discourage") < percent(10) {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Disable`.
    fn ai_smart_disable(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.ai_compare_speed() {
            let counter = self.r(r.wLastPlayerCounterMove);
            if self.in_rom_array(self.e.ai.UsefulMoves, 1, counter) {
                if self.random("AI_Smart_Disable") < percent(39) + 1 {
                    return;
                }
                return self.score_down(at, 1);
            }
            // .notencourage
            if self.enemy_move_power() != 0 {
                return;
            }
        }
        // .discourage
        if self.random("AI_Smart_Disable.discourage") < percent(8) {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_MeanLook` (with the game's bug: it checks the enemy's own Toxic).
    fn ai_smart_mean_look(&mut self, at: u16) {
        let e = self.e;
        let r = &e.ram;
        if !self.ai_check_enemy_half_hp() {
            return self.score_up(at, 1);
        }
        if self.ai_check_last_player_mon() {
            return self.ai_discourage_move(at);
        }
        let encourage = self.bit(r.wEnemySubStatus5, SUBSTATUS_TOXIC)
            || self.r(r.wPlayerSubStatus1)
                & (1 << SUBSTATUS_IN_LOVE | 1 << SUBSTATUS_ROLLOUT | 1 << SUBSTATUS_IDENTIFIED | 1 << SUBSTATUS_NIGHTMARE)
                != 0;
        if encourage {
            if self.ai_80_20() {
                return;
            }
            return self.score_down(at, 3);
        }
        self.check_player_move_type_matchups();
        if self.halted() {
            return;
        }
        if self.r(e.ai.wEnemyAISwitchScore.addr) >= BASE_AI_SWITCH_SCORE + 1 {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Nightmare`: 50% encourage.
    fn ai_smart_nightmare(&mut self, at: u16) {
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_FlameWheel`: use it while the enemy is frozen.
    fn ai_smart_flame_wheel(&mut self, at: u16) {
        if !self.bit(self.e.ram.wEnemyMonStatus, FRZ) {
            return;
        }
        self.score_down(at, 5);
    }

    /// `AI_Smart_Curse`.
    fn ai_smart_curse(&mut self, at: u16) {
        let r = &self.e.ram;
        // The tail of labels: .approve (+4), .greatly_encourage (+2), .encourage (+1) (which,
        // despite the names, all discourage).
        if self.r(r.wEnemyMonType1) != GHOST && self.r(r.wEnemyMonType2) != GHOST {
            if !self.ai_check_enemy_half_hp() {
                return self.score_up(at, 1);
            }
            let atk = self.r(r.wEnemyAtkLevel);
            if atk >= BASE_STAT_LEVEL + 4 {
                return self.score_up(at, 1);
            }
            if atk >= BASE_STAT_LEVEL + 2 {
                return;
            }
            let t1 = self.r(r.wBattleMonType1);
            if t1 == GHOST {
                return self.score_up(at, 2);
            }
            if t1 >= SPECIAL {
                return;
            }
            if self.r(r.wBattleMonType2) >= SPECIAL {
                return;
            }
            if self.ai_80_20() {
                return;
            }
            return self.score_down(at, 2);
        }

        // .ghost_curse
        if self.bit(r.wPlayerSubStatus1, SUBSTATUS_CURSE) {
            return self.ai_discourage_move(at);
        }
        let last_enemy = self.find_alive_enemy_mons().is_none();
        if self.halted() {
            return;
        }
        let maybe_greatly_encourage = 'm: {
            if last_enemy {
                if !self.ai_check_last_player_mon() {
                    return self.score_up(at, 4);
                }
            } else if self.ai_check_last_player_mon() {
                break 'm true;
            }
            // .ghost_continue
            if !self.ai_check_enemy_quarter_hp() {
                return self.score_up(at, 4);
            }
            if !self.ai_check_enemy_half_hp() {
                return self.score_up(at, 2);
            }
            if !self.ai_check_enemy_max_hp() {
                return;
            }
            if self.r(r.wPlayerTurnsTaken) != 0 {
                return;
            }
            true
        };
        debug_assert!(maybe_greatly_encourage);
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_Protect`.
    fn ai_smart_protect(&mut self, at: u16) {
        let r = &self.e.ram;
        let encourage = 'g: {
            if self.r(r.wEnemyProtectCount) != 0 {
                // .greatly_discourage
                self.score_up(at, 1);
                break 'g false;
            }
            if self.bit(r.wPlayerSubStatus5, SUBSTATUS_LOCK_ON) {
                break 'g false;
            }
            if self.r(r.wPlayerFuryCutterCount) >= 3 {
                break 'g true;
            }
            if self.bit(r.wPlayerSubStatus3, SUBSTATUS_CHARGED) {
                break 'g true;
            }
            if self.bit(r.wPlayerSubStatus5, SUBSTATUS_TOXIC) || self.bit(r.wPlayerSubStatus4, SUBSTATUS_LEECH_SEED) {
                break 'g true;
            }
            let s1 = self.r(r.wPlayerSubStatus1);
            if s1 & (1 << SUBSTATUS_CURSE) != 0 {
                break 'g true;
            }
            if s1 & (1 << SUBSTATUS_ROLLOUT) == 0 {
                break 'g false;
            }
            self.r(r.wPlayerRolloutCount) >= 3
        };
        if encourage {
            if self.ai_80_20() {
                return;
            }
            return self.score_down(at, 1);
        }
        // .discourage
        if self.random("AI_Smart_Protect.discourage") < percent(8) {
            return;
        }
        self.score_up(at, 2);
    }

    /// `AI_Smart_Foresight`.
    fn ai_smart_foresight(&mut self, at: u16) {
        let r = &self.e.ram;
        let encourage = self.r(r.wEnemyAccLevel) < BASE_STAT_LEVEL - 2
            || self.r(r.wPlayerEvaLevel) >= BASE_STAT_LEVEL + 3
            || self.r(r.wBattleMonType1) == GHOST
            || self.r(r.wBattleMonType2) == GHOST;
        if encourage {
            if self.random("AI_Smart_Foresight.encourage") < percent(39) + 1 {
                return;
            }
            return self.score_down(at, 2);
        }
        if self.random("AI_Smart_Foresight") < percent(8) {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_PerishSong`.
    fn ai_smart_perish_song(&mut self, at: u16) {
        let r = &self.e.ram;
        let last = self.find_alive_enemy_mons().is_none();
        if self.halted() {
            return;
        }
        if last {
            // .no
            return self.score_up(at, 5);
        }
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_CANT_RUN) {
            // .yes
            if self.ai_50_50() {
                return;
            }
            return self.score_down(at, 1);
        }
        self.check_player_move_type_matchups();
        if self.halted() {
            return;
        }
        if self.r(self.e.ai.wEnemyAISwitchScore.addr) < BASE_AI_SWITCH_SCORE {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Sandstorm`.
    fn ai_smart_sandstorm(&mut self, at: u16) {
        let e = self.e;
        let r = &e.ram;
        let immune = e.ai.SandstormImmuneTypes;
        if self.in_rom_array(immune, 1, self.r(r.wBattleMonType1)) || self.in_rom_array(immune, 1, self.r(r.wBattleMonType2)) {
            return self.score_up(at, 2);
        }
        if !self.ai_check_player_half_hp() {
            return self.score_up(at, 1);
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Endure`.
    fn ai_smart_endure(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.r(r.wEnemyProtectCount) != 0 || self.ai_check_enemy_max_hp() {
            return self.score_up(at, 2);
        }
        if self.ai_check_enemy_quarter_hp() {
            return self.score_up(at, 1);
        }
        if self.ai_has_move_effect(EFFECT_REVERSAL) {
            if self.ai_80_20() {
                return;
            }
            return self.score_down(at, 3);
        }
        // .no_reversal
        if !self.bit(r.wEnemySubStatus5, SUBSTATUS_LOCK_ON) {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_FuryCutter`: encourage by Fury Cutter's count, then `AI_Smart_Rollout`.
    fn ai_smart_fury_cutter(&mut self, at: u16) {
        let a = self.r(self.e.ram.wEnemyFuryCutterCount);
        if a != 0 {
            self.score_down(at, 1);
            if a >= 2 {
                self.score_down(at, 2);
                if a >= 3 {
                    self.score_down(at, 3);
                }
            }
        }
        self.ai_smart_rollout(at);
    }

    /// `AI_Smart_Rollout`: Rollout, Fury Cutter.
    fn ai_smart_rollout(&mut self, at: u16) {
        let r = &self.e.ram;
        let maybe_discourage = self.bit(r.wEnemySubStatus1, SUBSTATUS_IN_LOVE)
            || self.bit(r.wEnemySubStatus3, SUBSTATUS_CONFUSED)
            || self.bit(r.wEnemyMonStatus, PAR)
            || !self.ai_check_enemy_quarter_hp()
            || self.r(r.wEnemyAccLevel) < BASE_STAT_LEVEL
            || self.r(r.wPlayerEvaLevel) >= BASE_STAT_LEVEL + 1;
        if maybe_discourage {
            if self.ai_80_20() {
                return;
            }
            return self.score_up(at, 1);
        }
        if self.random("AI_Smart_Rollout") >= percent(79) - 1 {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_Swagger`, `AI_Smart_Attract`: 80% encourage on the player's Pokémon's first
    /// turn, 80% discourage otherwise.
    fn ai_smart_swagger(&mut self, at: u16) {
        if self.r(self.e.ram.wPlayerTurnsTaken) != 0 {
            if self.ai_80_20() {
                return;
            }
            return self.score_up(at, 1);
        }
        // .first_turn (a local label of the last name)
        if self.random("AI_Smart_Attract.first_turn") >= percent(79) - 1 {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Safeguard`: 80% discourage when the player's HP is below 50%.
    fn ai_smart_safeguard(&mut self, at: u16) {
        if self.ai_check_player_half_hp() {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Magnitude`, `AI_Smart_Earthquake` (`underground` true) and
    /// `AI_Smart_Twister`, `AI_Smart_Gust` (false: in the air): against the player's Dig or
    /// Fly.
    fn ai_smart_semi_invulnerable(&mut self, at: u16, counter: u8, bit: u8) {
        let r = &self.e.ram;
        if self.r(r.wLastPlayerCounterMove) != counter {
            return;
        }
        if self.bit(r.wPlayerSubStatus3, bit) {
            if !self.ai_compare_speed() {
                return;
            }
            return self.score_down(at, 2);
        }
        // Try to predict if the player will use it this turn: 50% encourage if the enemy is
        // slower.
        if self.ai_compare_speed() {
            return;
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    fn ai_smart_magnitude(&mut self, at: u16) {
        self.ai_smart_semi_invulnerable(at, DIG, SUBSTATUS_UNDERGROUND);
    }

    fn ai_smart_twister(&mut self, at: u16) {
        self.ai_smart_semi_invulnerable(at, FLY, SUBSTATUS_FLYING);
    }

    /// `AI_Smart_BatonPass`: discourage unless the player has shown a super-effective move.
    fn ai_smart_baton_pass(&mut self, at: u16) {
        self.check_player_move_type_matchups();
        if self.halted() {
            return;
        }
        if self.r(self.e.ai.wEnemyAISwitchScore.addr) < BASE_AI_SWITCH_SCORE {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_Pursuit`: 50% greatly encourage when the player's HP is below 25%, 80%
    /// discourage otherwise.
    fn ai_smart_pursuit(&mut self, at: u16) {
        if !self.ai_check_player_quarter_hp() {
            if self.ai_50_50() {
                return;
            }
            return self.score_down(at, 2);
        }
        if self.ai_80_20() {
            return;
        }
        self.score_up(at, 1);
    }

    /// `AI_Smart_RapidSpin`: 80% greatly encourage when the enemy is trapped, seeded or has
    /// spikes on its side.
    fn ai_smart_rapid_spin(&mut self, at: u16) {
        let r = &self.e.ram;
        let encourage = self.r(r.wEnemyWrapCount) != 0
            || self.bit(r.wEnemySubStatus4, SUBSTATUS_LEECH_SEED)
            || self.bit(r.wEnemyScreens, SCREENS_SPIKES);
        if !encourage {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_HiddenPower`.
    fn ai_smart_hidden_power(&mut self, at: u16) {
        let r = &self.e.ram;
        self.set_enemy_turn();
        // HiddenPowerDamage keeps the power in d.
        self.hidden_power_damage();
        let d = self.regs.d;
        if self.halted() {
            return;
        }
        self.battle_check_type_matchup();
        let tm = self.r(r.wTypeMatchup);
        if tm < EFFECTIVE || d < 50 {
            return self.score_up(at, 1);
        }
        if tm < EFFECTIVE + 1 && d < 70 {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_RainDance`.
    fn ai_smart_rain_dance(&mut self, at: u16) {
        self.ai_smart_weather(at, WATER, FIRE, self.e.ai.RainDanceMoves);
    }

    /// `AI_Smart_SunnyDay`.
    fn ai_smart_sunny_day(&mut self, at: u16) {
        self.ai_smart_weather(at, FIRE, WATER, self.e.ai.SunnyDayMoves);
    }

    /// The body of `AI_Smart_RainDance` and `AI_Smart_SunnyDay`: `bad` is the type the
    /// weather helps, `good` the one it hurts (each type checked against both in turn), then
    /// `AI_Smart_WeatherMove` with the move table.
    fn ai_smart_weather(&mut self, at: u16, bad: u8, good: u8, moves: crystal::Sym) {
        let r = &self.e.ram;
        for t in [r.wBattleMonType1, r.wBattleMonType2] {
            let a = self.r(t);
            if a == bad {
                return self.ai_bad_weather_type(at);
            }
            if a == good {
                return self.ai_good_weather_type(at);
            }
        }
        // AI_Smart_WeatherMove
        if !self.ai_has_move_in_array(moves) {
            return self.ai_bad_weather_type(at);
        }
        if !self.ai_check_player_half_hp() {
            return self.ai_bad_weather_type(at);
        }
        if self.ai_50_50() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AIBadWeatherType`: greatly discourage.
    fn ai_bad_weather_type(&mut self, at: u16) {
        self.score_up(at, 3);
    }

    /// `AIGoodWeatherType`: greatly encourage when the player's HP is above 50% and it's the
    /// first turn of either side's Pokémon.
    fn ai_good_weather_type(&mut self, at: u16) {
        let r = &self.e.ram;
        if !self.ai_check_player_half_hp() {
            return;
        }
        if self.r(r.wPlayerTurnsTaken) != 0 && self.r(r.wEnemyTurnsTaken) != 0 {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_BellyDrum`.
    fn ai_smart_belly_drum(&mut self, at: u16) {
        let r = &self.e.ram;
        if self.r(r.wEnemyAtkLevel) < BASE_STAT_LEVEL + 3 {
            if self.ai_check_enemy_max_hp() {
                return;
            }
            self.score_up(at, 1);
            if self.ai_check_enemy_half_hp() {
                return;
            }
        }
        self.score_up(at, 5);
    }

    /// `AI_Smart_PsychUp`.
    fn ai_smart_psych_up(&mut self, at: u16) {
        let r = &self.e.ram;
        // The sums of the stat levels' offsets from +0, from 100 (8-bit).
        let sum = |b: &Self, from: u16| {
            (0..NUM_LEVEL_STATS as u16).fold(100u8, |c, i| b.r(from + i).wrapping_sub(BASE_STAT_LEVEL).wrapping_add(c))
        };
        let c = sum(self, r.wEnemyAtkLevel);
        let d = sum(self, r.wPlayerAtkLevel);
        if c >= d {
            return self.score_up(at, 2);
        }
        if self.r(r.wPlayerAccLevel) < BASE_STAT_LEVEL - 1 {
            return;
        }
        if self.r(r.wEnemyEvaLevel) >= BASE_STAT_LEVEL + 1 {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_FutureSight`: greatly encourage when the enemy is faster and the player is
    /// in the air or underground.
    fn ai_smart_future_sight(&mut self, at: u16) {
        let r = &self.e.ram;
        if !self.ai_compare_speed() {
            return;
        }
        if self.r(r.wPlayerSubStatus3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) == 0 {
            return;
        }
        self.score_down(at, 2);
    }

    /// `AI_Smart_Stomp`: 80% encourage after the player used Minimize.
    fn ai_smart_stomp(&mut self, at: u16) {
        if self.r(self.e.ram.wPlayerMinimized) == 0 {
            return;
        }
        if self.ai_80_20() {
            return;
        }
        self.score_down(at, 1);
    }

    /// `AI_Smart_Solarbeam`: 80% greatly encourage in the sun, 90% greatly discourage in the
    /// rain.
    fn ai_smart_solarbeam(&mut self, at: u16) {
        let w = self.r(self.e.ram.wBattleWeather);
        if w == WEATHER_SUN {
            if self.ai_80_20() {
                return;
            }
            return self.score_down(at, 2);
        }
        if w != WEATHER_RAIN {
            return;
        }
        if self.random("AI_Smart_Solarbeam") < percent(10) {
            return;
        }
        self.score_up(at, 2);
    }

    /// `AI_Smart_Thunder`: 90% discourage in the sun.
    fn ai_smart_thunder(&mut self, at: u16) {
        if self.r(self.e.ram.wBattleWeather) != WEATHER_SUN {
            return;
        }
        if self.random("AI_Smart_Thunder") < percent(10) {
            return;
        }
        self.score_up(at, 1);
    }
}
