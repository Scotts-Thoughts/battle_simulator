//! `engine/battle/ai/scoring.asm`: the AI's scoring layers, but `AI_Smart`'s per-effect
//! handlers (in `smart.rs`), and their helpers.
//!
//! A layer walks the enemy's moves and their scores in `wEnemyAIMoveScores` (lower is better):
//! `hl` in the game, `at` here, is the address of the current move's score. Each move's data is
//! loaded into `wEnemyMoveStruct` (`AIGetEnemyMove`) as the game does it, since the helpers
//! (type matchups, the damage calculation) read it from there.
//!
//! Scores are bytes and wrap as the game's `inc [hl]` and `dec [hl]` do. The tables
//! (`StatusOnlyEffects`, `StallMoves`, ...) are read from the ROM.

#[path = "smart.rs"]
mod smart;

use crate::Battle;
use crate::consts::*;
use crate::home::percent;

impl Battle<'_> {
    // --- score helpers -------------------------------------------------------------------------

    /// `inc [hl]` `n` times.
    #[inline]
    pub(crate) fn score_up(&mut self, at: u16, n: u8) {
        let v = self.r(at).wrapping_add(n);
        self.w(at, v);
    }

    /// `dec [hl]` `n` times.
    #[inline]
    pub(crate) fn score_down(&mut self, at: u16, n: u8) {
        let v = self.r(at).wrapping_sub(n);
        self.w(at, v);
    }

    /// `AIDiscourageMove`: add 10 to the score.
    pub(crate) fn ai_discourage_move(&mut self, at: u16) {
        self.score_up(at, 10);
    }

    /// `AIGetEnemyMove`: the data of move `a` into `wEnemyMoveStruct`.
    pub(crate) fn ai_get_enemy_move(&mut self, a: u8) {
        let de = self.e.ram.wEnemyMoveStruct;
        self.get_move_data(a.wrapping_sub(1), de);
    }

    /// `wEnemyMoveStruct`'s effect, power, type, accuracy and animation.
    pub(crate) fn enemy_move_effect(&self) -> u8 {
        self.r(self.e.ram.wEnemyMoveStructEffect)
    }

    pub(crate) fn enemy_move_power(&self) -> u8 {
        self.r(self.e.ram.wEnemyMoveStructPower)
    }

    pub(crate) fn enemy_move_type(&self) -> u8 {
        self.r(self.e.ram.wEnemyMoveStructType)
    }

    pub(crate) fn enemy_move_acc(&self) -> u8 {
        self.r(self.e.ram.wEnemyMoveStructAccuracy)
    }

    pub(crate) fn enemy_move_anim(&self) -> u8 {
        self.r(self.e.ram.wEnemyMoveStructAnimation)
    }

    /// `AI_80_20`: true (carry) 20% of the time (`Random` < `20 percent - 1`).
    pub(crate) fn ai_80_20(&mut self) -> bool {
        self.random("AI_80_20") < percent(20) - 1
    }

    /// `AI_50_50`: true (carry) half the time (`Random` < `50 percent + 1`).
    pub(crate) fn ai_50_50(&mut self) -> bool {
        self.random("AI_50_50") < percent(50) + 1
    }

    /// `hBattleTurn` = 1, then `BattleCheckTypeMatchup` (the enemy's move against the player),
    /// leaving `wTypeMatchup`, which is returned.
    pub(crate) fn ai_enemy_matchup(&mut self) -> u8 {
        self.set_enemy_turn();
        self.battle_check_type_matchup();
        self.r(self.e.ram.wTypeMatchup)
    }

    /// `AICompareSpeed`: true (carry) when the enemy is faster than the player.
    pub(crate) fn ai_compare_speed(&self) -> bool {
        let r = &self.e.ram;
        self.r16(r.wBattleMonSpeed) < self.r16(r.wEnemyMonSpeed)
    }

    /// `AICheckPlayerMaxHP`: true (carry) when the player's HP is full.
    pub(crate) fn ai_check_player_max_hp(&self) -> bool {
        let r = &self.e.ram;
        self.r16(r.wBattleMonHP) == self.r16(r.wBattleMonMaxHP)
    }

    /// `AICheckEnemyMaxHP`: true (carry) when the enemy's HP is full.
    pub(crate) fn ai_check_enemy_max_hp(&self) -> bool {
        let r = &self.e.ram;
        self.r16(r.wEnemyMonHP) == self.r16(r.wEnemyMonMaxHP)
    }

    /// The HP checks: true (carry) when max HP < HP << `shift` (16 bits, the top bits lost as
    /// in the game's `sla c` / `rl b`), that is HP above half (1) or a quarter (2) of the max.
    fn ai_hp_above(&self, hp: u16, shift: u8) -> bool {
        let x = self.r16(hp) << shift;
        self.r16(hp + 2) < x
    }

    /// `AICheckPlayerHalfHP`: true (carry) when the player's HP is above 50%.
    pub(crate) fn ai_check_player_half_hp(&self) -> bool {
        self.ai_hp_above(self.e.ram.wBattleMonHP, 1)
    }

    /// `AICheckEnemyHalfHP`: true (carry) when the enemy's HP is above 50%.
    pub(crate) fn ai_check_enemy_half_hp(&self) -> bool {
        self.ai_hp_above(self.e.ram.wEnemyMonHP, 1)
    }

    /// `AICheckEnemyQuarterHP`: true (carry) when the enemy's HP is above 25%.
    pub(crate) fn ai_check_enemy_quarter_hp(&self) -> bool {
        self.ai_hp_above(self.e.ram.wEnemyMonHP, 2)
    }

    /// `AICheckPlayerQuarterHP`: true (carry) when the player's HP is above 25%.
    pub(crate) fn ai_check_player_quarter_hp(&self) -> bool {
        self.ai_hp_above(self.e.ram.wBattleMonHP, 2)
    }

    /// `AIHasMoveEffect`: true (carry) when one of the enemy's moves has effect `b` (loading
    /// each move up to it into `wEnemyMoveStruct`).
    pub(crate) fn ai_has_move_effect(&mut self, b: u8) -> bool {
        let moves = self.e.ram.wEnemyMonMoves;
        for i in 0..NUM_MOVES as u16 {
            let a = self.r(moves + i);
            if a == 0 {
                return false;
            }
            self.ai_get_enemy_move(a);
            if self.enemy_move_effect() == b {
                return true;
            }
        }
        false
    }

    /// `AIHasMoveInArray`: true (carry) when the enemy has one of the moves of ROM table `t`.
    pub(crate) fn ai_has_move_in_array(&self, t: crystal::Sym) -> bool {
        let moves = self.e.ram.wEnemyMonMoves;
        let mut p = t.addr;
        loop {
            let b = self.rom(t.bank, p);
            p += 1;
            if b == 0xff {
                return false;
            }
            if (0..NUM_MOVES as u16).any(|i| self.r(moves + i) == b) {
                return true;
            }
        }
    }

    /// `AICheckLastPlayerMon` (stp's `MOD_AI`: the AI sees only one Pokémon in the player's
    /// party): true (z) when the player has no other Pokémon left that it can see.
    pub(crate) fn ai_check_last_player_mon(&self) -> bool {
        let r = &self.e.ram;
        let b = 1u8; // ld a, 1 (instead of wPartyCount)
        let mut hp = r.wPartyMon1HP;
        for c in 0..b {
            if self.r(r.wCurBattleMon) != c && self.r16(hp) != 0 {
                return false;
            }
            hp = hp.wrapping_add(PARTYMON_STRUCT_LENGTH as u16);
        }
        true
    }

    /// Runs battle command routine `name` (one of `BattleCommandPointers`' entries) through the
    /// command table.
    pub(crate) fn ai_battle_command(&mut self, name: &str) {
        let e = self.e;
        match e.command_names.iter().position(|n| n == name).and_then(|i| e.commands[i]) {
            Some(f) => f(self),
            None => self.unsupported(name.to_string()),
        }
    }

    /// `AIDamageCalc`: the damage of the move in `wEnemyMoveStruct` against the player into
    /// `wCurDamage` (no critical hit, no damage roll).
    pub(crate) fn ai_damage_calc(&mut self) {
        self.set_enemy_turn();
        let effect = self.enemy_move_effect();
        if self.in_rom_array(self.e.ai.ConstantDamageEffects, 1, effect) {
            self.ai_battle_command("BattleCommand_ConstantDamage");
            return;
        }
        let _ = self.enemy_attack_damage();
        self.battle_command_damage_calc();
        self.ai_battle_command("BattleCommand_Stab");
    }

    // --- the layers ----------------------------------------------------------------------------

    /// `AI_Basic`: dismiss moves that would do nothing: effects already in place
    /// (`AI_Redundant`), and status-only moves when the player already has a status or is
    /// behind Safeguard.
    pub(crate) fn ai_basic(&mut self) {
        let e = self.e;
        let r = &e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let a = self.r(r.wEnemyMonMoves + i);
            if a == 0 {
                return;
            }
            self.ai_get_enemy_move(a);
            let c = self.enemy_move_effect();
            let discourage = if self.ai_redundant(c) {
                true
            } else if !self.in_rom_array(e.ai.StatusOnlyEffects, 1, self.enemy_move_effect()) {
                false
            } else {
                self.r(r.wBattleMonStatus) != 0 || self.bit(r.wPlayerScreens, SCREENS_SAFEGUARD)
            };
            if self.halted() {
                return;
            }
            if discourage {
                self.ai_discourage_move(at);
            }
        }
    }

    /// `AI_Setup`: stat-up moves on the enemy's first turn and stat-down moves on the player's
    /// first turn are greatly encouraged half the time; otherwise (almost 90%) greatly
    /// discouraged.
    pub(crate) fn ai_setup(&mut self) {
        let r = &self.e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            let a = self.enemy_move_effect();
            // The game's `cp EFFECT_ATTACK_DOWN - 1` lines are commented out: their `jr z` test
            // the flags of the `cp ... + 1` before them.
            let statup = if a < EFFECT_ATTACK_UP {
                continue;
            } else if a < EFFECT_EVASION_UP + 1 {
                true
            } else if a == EFFECT_EVASION_UP + 1 {
                continue;
            } else if a < EFFECT_EVASION_DOWN + 1 {
                false
            } else if a < EFFECT_ATTACK_UP_2 {
                continue;
            } else if a < EFFECT_EVASION_UP_2 + 1 {
                true
            } else if a == EFFECT_EVASION_UP_2 + 1 {
                continue;
            } else if a < EFFECT_EVASION_DOWN_2 + 1 {
                false
            } else {
                continue;
            };
            let turns = if statup { r.wEnemyTurnsTaken } else { r.wPlayerTurnsTaken };
            if self.r(turns) == 0 {
                // .encourage
                if !self.ai_50_50() {
                    self.score_down(at, 2);
                }
            } else {
                // .discourage
                if self.random("AI_Setup.discourage") >= percent(12) {
                    self.score_up(at, 2);
                }
            }
        }
    }

    /// `AI_Types`: dismiss moves the player is immune to, encourage super-effective damaging
    /// moves, and discourage not very effective ones when another damaging move has a
    /// different type.
    pub(crate) fn ai_types(&mut self) {
        let r = &self.e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            let tm = self.ai_enemy_matchup();
            if tm == 0 {
                self.ai_discourage_move(at);
            } else if tm == EFFECTIVE {
            } else if tm > EFFECTIVE {
                if self.enemy_move_power() != 0 {
                    self.score_down(at, 1);
                }
            } else {
                // .noteffective: look for a damaging move of another type (loading each
                // move into wEnemyMoveStruct as it goes).
                let d = self.enemy_move_type();
                let mut c = 0u8;
                for j in 0..NUM_MOVES as u16 {
                    let a = self.r(r.wEnemyMonMoves + j);
                    if a == 0 {
                        break;
                    }
                    self.ai_get_enemy_move(a);
                    if self.enemy_move_type() == d {
                        continue;
                    }
                    let p = self.enemy_move_power();
                    if p != 0 {
                        c = p;
                        break;
                    }
                }
                if c != 0 {
                    self.score_up(at, 1);
                }
            }
        }
    }

    /// `AI_Offensive`: greatly discourage moves with no power.
    pub(crate) fn ai_offensive(&mut self) {
        let r = &self.e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            if self.enemy_move_power() == 0 {
                self.score_up(at, 2);
            }
        }
    }

    /// `AI_Smart`: each move's effect handler from `AI_Smart_EffectHandlers` (in `smart.rs`).
    pub(crate) fn ai_smart(&mut self) {
        let e = self.e;
        let r = &e.ram;
        let table = e.ai.AI_Smart_EffectHandlers;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            // IsInArray over 3-byte entries (`dbw effect, handler`).
            let effect = self.enemy_move_effect();
            let mut p = table.addr;
            let handler = loop {
                let b = self.rom(table.bank, p);
                if b == 0xff {
                    break None;
                }
                if b == effect {
                    break Some(e.rom_word(table.bank, p + 1));
                }
                p += 3;
            };
            if let Some(ptr) = handler {
                let name = e.syms.name_at(table.bank, ptr).unwrap_or("?");
                self.ai_smart_handler(name, at);
                if self.halted() {
                    return;
                }
            }
        }
    }

    /// `AI_Opportunist`: discourage stall moves when the enemy's HP is low (below 25%, or half
    /// the time between 25% and 50%).
    pub(crate) fn ai_opportunist(&mut self) {
        let e = self.e;
        let r = &e.ram;
        if self.ai_check_enemy_half_hp() {
            return;
        }
        if self.ai_check_enemy_quarter_hp() && self.ai_50_50() {
            return;
        }
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            if self.in_rom_array(e.ai.StallMoves, 1, m) {
                self.score_up(at, 1);
            }
        }
    }

    /// `AI_Aggressive`: discourage every damaging move (power 2 or more, and not reckless) but
    /// the one that does the most damage.
    pub(crate) fn ai_aggressive(&mut self) {
        let e = self.e;
        let r = &e.ram;
        // The strongest move (1-based in c; 0 when no move has power).
        let mut best = 0u16;
        let mut c = 0u8;
        for b in 1..=NUM_MOVES {
            let a = self.r(r.wEnemyMonMoves + b as u16 - 1);
            if a == 0 {
                break;
            }
            self.ai_get_enemy_move(a);
            if self.enemy_move_power() == 0 {
                continue;
            }
            self.ai_damage_calc();
            if self.halted() {
                return;
            }
            let dmg = self.r16(r.wCurDamage);
            if dmg < best {
                continue;
            }
            best = dmg;
            c = b;
        }
        if c == 0 {
            return;
        }
        for b in 1..=NUM_MOVES {
            let at = r.wEnemyAIMoveScores + b as u16 - 1;
            let a = self.r(r.wEnemyMonMoves + b as u16 - 1);
            if b == c {
                continue;
            }
            // (An empty slot is loaded too: move 0's data is whatever precedes Moves.)
            self.ai_get_enemy_move(a);
            if self.enemy_move_power() < 2 {
                continue;
            }
            if self.in_rom_array(e.ai.RecklessMoves, 1, self.enemy_move_effect()) {
                continue;
            }
            self.score_up(at, 1);
        }
    }

    /// `AI_Cautious`: after the enemy's first turn, discourage moves with residual effects
    /// (90%; the first roll that fails ends the layer).
    pub(crate) fn ai_cautious(&mut self) {
        let e = self.e;
        let r = &e.ram;
        if self.r(r.wEnemyTurnsTaken) == 0 {
            return;
        }
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            if !self.in_rom_array(e.ai.ResidualMoves, 1, m) {
                continue;
            }
            if self.random("AI_Cautious") >= percent(90) + 1 {
                return;
            }
            self.score_up(at, 1);
        }
    }

    /// `AI_Status`: dismiss poison against Poison types, and status and damaging moves the
    /// player's types are immune to.
    pub(crate) fn ai_status(&mut self) {
        let r = &self.e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            let effect = self.enemy_move_effect();
            if effect == EFFECT_TOXIC || effect == EFFECT_POISON {
                // .poisonimmunity
                if self.r(r.wBattleMonType1) == POISON || self.r(r.wBattleMonType2) == POISON {
                    self.ai_discourage_move(at);
                    continue;
                }
            } else if effect != EFFECT_SLEEP && effect != EFFECT_PARALYZE && self.enemy_move_power() == 0 {
                continue;
            }
            // .typeimmunity
            if self.ai_enemy_matchup() == 0 {
                self.ai_discourage_move(at);
            }
        }
    }

    /// `AI_Risky`: greatly encourage a damaging move that would KO the player, but risky ones
    /// (Selfdestruct, OHKO) at full HP, and 80% of the time otherwise.
    pub(crate) fn ai_risky(&mut self) {
        let e = self.e;
        let r = &e.ram;
        for i in 0..NUM_MOVES as u16 {
            let at = r.wEnemyAIMoveScores + i;
            let m = self.r(r.wEnemyMonMoves + i);
            if m == 0 {
                return;
            }
            self.ai_get_enemy_move(m);
            if self.enemy_move_power() == 0 {
                continue;
            }
            if self.in_rom_array(e.ai.RiskyEffects, 1, self.enemy_move_effect()) {
                if self.ai_check_enemy_max_hp() {
                    continue;
                }
                if self.random("AI_Risky") < percent(79) - 1 {
                    continue;
                }
            }
            // .checkko
            self.ai_damage_calc();
            if self.halted() {
                return;
            }
            if self.r16(r.wBattleMonHP) < self.r16(r.wCurDamage) {
                self.score_down(at, 5);
            }
        }
    }
}

// --- stubs of routines owned by other modules (removed at merge) ---

impl Battle<'_> {
    /// `FindAliveEnemyMons` (`ai/switch.asm`): true (carry) when the enemy has no other
    /// Pokémon that can battle.
    pub(crate) fn find_alive_enemy_mons(&mut self) -> bool {
        self.unsupported("FindAliveEnemyMons");
        false
    }

    /// `CheckPlayerMoveTypeMatchups` (`ai/switch.asm`): scores the player's moves against the
    /// enemy into `wEnemyAISwitchScore`.
    pub(crate) fn check_player_move_type_matchups(&mut self) {
        self.unsupported("CheckPlayerMoveTypeMatchups");
    }

    /// `HiddenPowerDamage` (`hidden_power.asm`): Hidden Power's type into the user's move
    /// struct; returns its power (d).
    pub(crate) fn hidden_power_damage(&mut self) -> u8 {
        self.unsupported("HiddenPowerDamage");
        0
    }
}
