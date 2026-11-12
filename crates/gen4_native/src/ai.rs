//! Port of `src/battle/trainer_ai/trainer_ai.c` (Platinum), lines 1-4200. Each function is the C
//! function of the same name in snake case; the doc line names it and its C line.
//!
//! The AI script (`gTrainerAITable`) is `self.engine.rom.ai_script`; `battleCtx->aiScriptTemp` is
//! its base address and `battleCtx->aiScriptCursor` a word index into it (the C keeps an index,
//! and pushes that index, not a pointer, on `aiContext.scriptStackPointer[]`).
#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]

use crate::prelude::*;

// `enum CountAbilityMode` (battle/battle_lib.h); not in consts.rs.
const COUNT_ALL_BATTLERS_THEIR_SIDE: i32 = 2;
const COUNT_ALL_BATTLERS_EXCEPT_ME: i32 = 6;
const COUNT_ALIVE_BATTLERS: i32 = 8;

// `enum AIEvalStep`.
const AI_EVAL_STEP_INIT: u8 = 0;
const AI_EVAL_STEP_EVAL: u8 = 1;
const AI_EVAL_STEP_END: u8 = 2;

/// `sNoDamageCalcMoveEffects`.
const S_NO_DAMAGE_CALC_MOVE_EFFECTS: [i32; 14] = [
    BATTLE_EFFECT_HALVE_DEFENSE,
    BATTLE_EFFECT_RECOVER_DAMAGE_SLEEP,
    BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT,
    BATTLE_EFFECT_CHARGE_TURN_HIGH_CRIT_FLINCH,
    BATTLE_EFFECT_RECHARGE_AFTER,
    BATTLE_EFFECT_CHARGE_TURN_DEF_UP,
    BATTLE_EFFECT_SKIP_CHARGE_TURN_IN_SUN,
    BATTLE_EFFECT_SPIT_UP,
    BATTLE_EFFECT_HIT_LAST_WHIFF_IF_HIT,
    BATTLE_EFFECT_LOWER_OWN_ATK_AND_DEF,
    BATTLE_EFFECT_DECREASE_POWER_WITH_LESS_USER_HP,
    BATTLE_EFFECT_HIT_FIRST_IF_TARGET_ATTACKING,
    BATTLE_EFFECT_RECOIL_HALF,
    0xFFFF,
];

/// `sAltPowerMoveEffects`.
const S_ALT_POWER_MOVE_EFFECTS: [i32; 12] = [
    BATTLE_EFFECT_RANDOM_POWER_BASED_ON_IVS,
    BATTLE_EFFECT_POWER_BASED_ON_LOW_SPEED,
    BATTLE_EFFECT_NATURAL_GIFT,
    BATTLE_EFFECT_JUDGEMENT,
    BATTLE_EFFECT_40_DAMAGE_FLAT,
    BATTLE_EFFECT_LEVEL_DAMAGE_FLAT,
    BATTLE_EFFECT_RANDOM_DAMAGE_1_TO_150_LEVEL,
    BATTLE_EFFECT_POWER_BASED_ON_FRIENDSHIP,
    BATTLE_EFFECT_POWER_BASED_ON_LOW_FRIENDSHIP,
    BATTLE_EFFECT_20_DAMAGE_FLAT,
    BATTLE_EFFECT_INCREASE_POWER_WITH_WEIGHT,
    0xFFFF,
];

/// `sWeightToPower` (data/battle/weight_to_power.h).
const S_WEIGHT_TO_POWER: [[u16; 2]; 6] = [[100, 20], [250, 40], [500, 60], [1000, 80], [2000, 100], [0xFFFF, 0xFFFF]];

/// The index in `table` of `effect`, or of the 0xFFFF terminator (the C's search loops).
fn effect_index(table: &[i32], effect: i32) -> usize {
    let mut i = 0;
    while table[i] != 0xFFFF {
        if effect == table[i] {
            break;
        }
        i += 1;
    }
    i
}

/// Judgment's type from the held item effect (the switch in `TrainerAI_CalcDamage` and
/// `TrainerAI_MoveType`).
fn judgment_type(hold_effect: i32) -> i32 {
    match hold_effect {
        HOLD_EFFECT_ARCEUS_FIGHTING => TYPE_FIGHTING,
        HOLD_EFFECT_ARCEUS_FLYING => TYPE_FLYING,
        HOLD_EFFECT_ARCEUS_POISON => TYPE_POISON,
        HOLD_EFFECT_ARCEUS_GROUND => TYPE_GROUND,
        HOLD_EFFECT_ARCEUS_ROCK => TYPE_ROCK,
        HOLD_EFFECT_ARCEUS_BUG => TYPE_BUG,
        HOLD_EFFECT_ARCEUS_GHOST => TYPE_GHOST,
        HOLD_EFFECT_ARCEUS_STEEL => TYPE_STEEL,
        HOLD_EFFECT_ARCEUS_FIRE => TYPE_FIRE,
        HOLD_EFFECT_ARCEUS_WATER => TYPE_WATER,
        HOLD_EFFECT_ARCEUS_GRASS => TYPE_GRASS,
        HOLD_EFFECT_ARCEUS_ELECTRIC => TYPE_ELECTRIC,
        HOLD_EFFECT_ARCEUS_PSYCHIC => TYPE_PSYCHIC,
        HOLD_EFFECT_ARCEUS_ICE => TYPE_ICE,
        HOLD_EFFECT_ARCEUS_DRAGON => TYPE_DRAGON,
        HOLD_EFFECT_ARCEUS_DARK => TYPE_DARK,
        _ => TYPE_NORMAL,
    }
}

/// The damage multiplier `BattleSystem_ApplyTypeChart` gives a 40 base, as the AI reads it
/// (`AICmd_CalcMaxEffectiveness`, `AICmd_IfMoveEffectivenessEquals`).
fn ai_effectiveness(mut damage: u32, effectiveness: u32) -> u32 {
    if damage == u::TYPE_MULTI_STAB_DAMAGE * 2 {
        damage = u::TYPE_MULTI_DOUBLE_DAMAGE;
    } else if damage == u::TYPE_MULTI_STAB_DAMAGE * 4 {
        damage = u::TYPE_MULTI_QUADRUPLE_DAMAGE;
    } else if damage == u::TYPE_MULTI_STAB_DAMAGE / 2 {
        damage = u::TYPE_MULTI_HALF_DAMAGE;
    } else if damage == u::TYPE_MULTI_STAB_DAMAGE / 4 {
        damage = u::TYPE_MULTI_QUARTER_DAMAGE;
    }

    if effectiveness & u::MOVE_STATUS_IMMUNE != 0 {
        damage = u::TYPE_MULTI_IMMUNE;
    }
    damage
}

impl<'e> Battle<'e> {
    // --- Helpers (not C functions) ---------------------------------------------------------------

    /// `battleCtx->aiScriptTemp[idx]`.
    fn ai_word(&self, idx: u32) -> u32 {
        match self.engine.rom.ai_script.get(idx as usize) {
            Some(&w) => w,
            None => self.unsupported(format!("AI script read past its end (word {idx})")),
        }
    }

    /// `MOVE_DATA(move)` (`AI_CONTEXT.moveTable[move]`).
    fn ai_move_data(&self, mv: i32) -> MoveTable {
        match self.ctx.ai_context.move_table.get(mv as u32 as usize) {
            Some(&m) => m,
            None => self.unsupported(format!("AI move table read past its end (move {mv})")),
        }
    }

    /// A living party member that is not an egg (the AI's usual party check).
    fn ai_party_mon_alive(&self, battler: i32, slot: i32) -> bool {
        self.party_mon_get(battler, slot, MON_DATA_HP) != 0
            && self.party_mon_get(battler, slot, MON_DATA_SPECIES_OR_EGG) != u::SPECIES_NONE
            && self.party_mon_get(battler, slot, MON_DATA_SPECIES_OR_EGG) != u::SPECIES_EGG
    }

    /// `MON_HAS_TYPE(mon, type)`.
    fn ai_mon_has_type(&self, mon: i32, type_: i32) -> bool {
        self.battle_mon_get(mon, BATTLEMON_TYPE_1) == type_ || self.battle_mon_get(mon, BATTLEMON_TYPE_2) == type_
    }

    /// The IVs of an active battler (`BattleMon_Get(..., BATTLEMON_HP_IV + i, NULL)`).
    fn ai_battler_ivs(&self, battler: i32) -> [u8; 6] {
        let mut ivs = [0u8; 6];
        for i in 0..STAT_MAX {
            ivs[i as usize] = self.battle_mon_get(battler, BATTLEMON_HP_IV + i) as u8;
        }
        ivs
    }

    /// `Move_CalcVariableType(battleSys, battleCtx, mon, move)` on a party Pokémon.
    fn ai_party_move_type(&mut self, battler: i32, slot: i32, mv: i32) -> i32 {
        let mon = self.party_mon(battler, slot).clone();
        self.move_calc_variable_type(&mon, mv)
    }

    /// `BattleSystem_CalcEffectiveness` of a party Pokémon's move on an active battler.
    fn ai_party_move_effectiveness(&mut self, battler: i32, slot: i32, mv: i32, type_: i32, defender: i32) -> u32 {
        let mut effectiveness = 0u32;
        let ability = self.party_mon_get(battler, slot, MON_DATA_ABILITY) as i32;
        let def_ability = self.battler_ability(defender) as i32;
        let def_item_effect = self.battler_held_item_effect(defender);
        let t1 = self.battle_mon_get(defender, BATTLEMON_TYPE_1);
        let t2 = self.battle_mon_get(defender, BATTLEMON_TYPE_2);
        self.battle_system_calc_effectiveness(mv, type_, ability, def_ability, def_item_effect, t1, t2, &mut effectiveness);
        effectiveness
    }

    // --- trainer_ai.c --------------------------------------------------------------------------

    /// `TrainerAI_Init` (trainer_ai.c:211).
    pub fn trainer_ai_init(&mut self, battler: u8, init_score: u8) {
        let mut init_score = init_score;

        // explicit memset of everything before battlerMoves
        {
            let ai = &mut self.ctx.ai_context;
            ai.eval_step = 0;
            ai.move_slot = 0;
            ai.move_ = 0;
            ai.move_score = [0; 4];
            ai.calc_temp = 0;
            ai.thinking_mask = 0;
            ai.state_flags = 0;
            ai.thinking_bit_shift = 0;
            ai.padding0012 = 0;
            ai.padding0013 = 0;
            ai.padding0014 = 0;
            ai.move_damage_rolls = [0; 4];
        }

        for i in 0..LEARNED_MOVES_MAX as usize {
            if init_score & 1 != 0 {
                self.ctx.ai_context.move_score[i] = 100;
            } else {
                self.ctx.ai_context.move_score[i] = 0;
            }

            init_score >>= 1;
        }

        // pick damage rolls for moves and score invalid moves to 0
        let invalid_moves = self.battle_system_check_invalid_moves(battler as i32, 0, CHECK_INVALID_ALL) as u8;
        for i in 0..LEARNED_MOVES_MAX {
            if invalid_moves as u32 & flag_index(i) != 0 {
                self.ctx.ai_context.move_score[i as usize] = 0;
            }

            let r = self.rand_next("TrainerAI_Init");
            self.ctx.ai_context.move_damage_rolls[i as usize] = (100 - (r as i32 % 16)) as u8;
        }

        self.ctx.ai_context.script_stack_size = 0;

        // roaming Pokemon have special AI; otherwise, copy the AI behavior from the trainer data
        if self.bs.battle_type & u::BATTLE_TYPE_ROAMER != 0 {
            self.ctx.ai_context.thinking_mask = u::AI_FLAG_ROAMING_POKEMON;
        } else {
            self.ctx.ai_context.thinking_mask = self.bs.trainers[battler as usize].ai_mask;
        }

        // force double-battle strategies, if applicable
        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            self.ctx.ai_context.thinking_mask |= u::AI_FLAG_TAG_STRATEGY;
        }
    }

    /// `TrainerAI_Main` (trainer_ai.c:258).
    pub fn trainer_ai_main(&mut self, battler: u8) -> u8 {
        if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_CONTINUE == 0 {
            self.ctx.ai_context.attacker = battler;
            self.ctx.ai_context.defender = self.battle_system_random_opponent(battler as i32) as u8;

            let attacker = self.ctx.ai_context.attacker;
            self.trainer_ai_init(attacker, AI_INIT_SCORE_ALL_MOVES as u8);
        }

        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES == 0 {
            self.trainer_ai_main_singles()
        } else {
            self.trainer_ai_main_doubles()
        }
    }

    /// `TrainerAI_MainSingles` (trainer_ai.c:286).
    pub(crate) fn trainer_ai_main_singles(&mut self) -> u8 {
        let mut max_score_moves = [0u8; 4];
        let mut max_score_move_slots = [0u8; 4];
        let mut num_max_score_moves: u8;
        let mut action: u8 = AI_ENEMY_ATTACK_1 as u8;

        self.trainer_ai_record_last_move();

        while self.ctx.ai_context.thinking_mask != 0 {
            if self.ctx.ai_context.thinking_mask & u::AI_FLAG_BASIC != 0 {
                if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_CONTINUE == 0 {
                    self.ctx.ai_context.eval_step = AI_EVAL_STEP_INIT;
                }

                self.trainer_ai_eval_moves();
            }

            self.ctx.ai_context.thinking_mask >>= 1;
            self.ctx.ai_context.thinking_bit_shift = self.ctx.ai_context.thinking_bit_shift.wrapping_add(1);
            self.ctx.ai_context.move_slot = 0;
        }

        if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_ESCAPE != 0 {
            action = AI_ENEMY_ESCAPE as u8;
        } else if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_SAFARI != 0 {
            action = AI_ENEMY_SAFARI as u8;
        } else {
            // Get the move with the highest score; break ties randomly
            num_max_score_moves = 1;
            max_score_moves[0] = self.ctx.ai_context.move_score[0] as u8;
            max_score_move_slots[0] = AI_ENEMY_ATTACK_1 as u8;

            let attacker = self.ctx.ai_context.attacker as usize;
            for i in 1..LEARNED_MOVES_MAX as usize {
                if self.ctx.battle_mons[attacker].moves[i] != 0 {
                    let score = self.ctx.ai_context.move_score[i];
                    // u8 against s8, both promoted to int
                    if max_score_moves[0] as i32 == score as i32 {
                        max_score_moves[num_max_score_moves as usize] = score as u8;
                        max_score_move_slots[num_max_score_moves as usize] = i as u8;
                        num_max_score_moves += 1;
                    }

                    if (max_score_moves[0] as i32) < score as i32 {
                        num_max_score_moves = 1;
                        max_score_moves[0] = score as u8;
                        max_score_move_slots[0] = i as u8;
                    }
                }
            }

            let r = self.rand_next("TrainerAI_MainSingles");
            action = max_score_move_slots[(r as i32 % num_max_score_moves as i32) as usize];
        }

        let attacker = self.ctx.ai_context.attacker as usize;
        self.ctx.ai_context.selected_target[attacker] = self.ctx.ai_context.defender;
        action
    }

    /// `TrainerAI_MainDoubles` (trainer_ai.c:352).
    pub(crate) fn trainer_ai_main_doubles(&mut self) -> u8 {
        let mut max_score_for_battler = [0i16; MAX_BATTLERS as usize];
        let mut battler_temp = [0u8; MAX_BATTLERS as usize];
        let mut action_for_battler = [0i8; MAX_BATTLERS as usize];
        let mut max_score: i16;
        let mut battler_count: i32;

        for battler in 0..MAX_BATTLERS {
            if battler == self.ctx.ai_context.attacker as i32 || self.ctx.battle_mons[battler as usize].cur_hp == 0 {
                action_for_battler[battler as usize] = -1;
                max_score_for_battler[battler as usize] = -1;
                continue;
            }

            let attacker = self.ctx.ai_context.attacker;
            self.trainer_ai_init(attacker, 0xF);

            // Record the last moves of enemy battlers
            self.ctx.ai_context.defender = battler as u8;
            if (battler & 1) != (self.ctx.ai_context.attacker as i32 & 1) {
                self.trainer_ai_record_last_move();
            }

            self.ctx.ai_context.thinking_bit_shift = 0;
            self.ctx.ai_context.move_slot = 0;
            let mut thinking_mask = self.ctx.ai_context.thinking_mask as i32;

            // Evaluate moves according with the current battler as the target
            while thinking_mask != 0 {
                if thinking_mask & AI_FLAG_BASIC != 0 {
                    if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_CONTINUE == 0 {
                        self.ctx.ai_context.eval_step = AI_EVAL_STEP_INIT;
                    }

                    self.trainer_ai_eval_moves();
                }

                // int >>= 1: an arithmetic shift (a mask with bit 31 set never ends; the
                // game would hang there too)
                thinking_mask >>= 1;
                if thinking_mask == -1 {
                    self.unsupported("TrainerAI_MainDoubles: a thinking mask with bit 31 set never ends");
                }
                self.ctx.ai_context.thinking_bit_shift = self.ctx.ai_context.thinking_bit_shift.wrapping_add(1);
                self.ctx.ai_context.move_slot = 0;
            }

            if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_ESCAPE != 0 {
                // maxScoreForBattler[battler] is left uninitialised here
                self.unsupported("TrainerAI_MainDoubles: escape (an uninitialised max score)");
            } else if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_SAFARI != 0 {
                self.unsupported("TrainerAI_MainDoubles: safari (an uninitialised max score)");
            } else {
                let mut tmp_max_scores = [0u8; 4];
                let mut tmp_max_score_move_slots = [0u8; 4];
                let mut num_max_score_moves: i32;

                // Pick a random move from among the highest-scored moves on this target
                tmp_max_scores[0] = self.ctx.ai_context.move_score[0] as u8;
                tmp_max_score_move_slots[0] = 0;
                num_max_score_moves = 1;

                let attacker = self.ctx.ai_context.attacker as usize;
                for i in 1..LEARNED_MOVES_MAX as usize {
                    if self.ctx.battle_mons[attacker].moves[i] != 0 {
                        let score = self.ctx.ai_context.move_score[i];
                        // Same score as max: append to list of possible max-score moves
                        if tmp_max_scores[0] as i32 == score as i32 {
                            tmp_max_scores[num_max_score_moves as usize] = score as u8;
                            tmp_max_score_move_slots[num_max_score_moves as usize] = i as u8;
                            num_max_score_moves += 1;
                        }

                        // Higher score than max: set as new max score
                        if (tmp_max_scores[0] as i32) < score as i32 {
                            tmp_max_scores[0] = score as u8;
                            tmp_max_score_move_slots[0] = i as u8;
                            num_max_score_moves = 1;
                        }
                    }
                }

                let r = self.rand_next("TrainerAI_MainDoubles");
                action_for_battler[battler as usize] = tmp_max_score_move_slots[(r as i32 % num_max_score_moves) as usize] as i8;
                max_score_for_battler[battler as usize] = tmp_max_scores[0] as i16;

                // Score moves on an ally below 100 to -1 (basically, never use them)
                if battler == (self.ctx.ai_context.attacker as i32 ^ 2) {
                    if max_score_for_battler[battler as usize] < 100 {
                        max_score_for_battler[battler as usize] = -1;
                    }
                }
            }
        }

        // Get the highest overall score among all the possible targets
        max_score = max_score_for_battler[0];
        battler_temp[0] = 0;
        battler_count = 1;
        for battler in 1..MAX_BATTLERS as usize {
            if max_score == max_score_for_battler[battler] {
                battler_temp[battler_count as usize] = battler as u8;
                battler_count += 1;
            }

            if max_score < max_score_for_battler[battler] {
                max_score = max_score_for_battler[battler];
                battler_temp[0] = battler as u8;
                battler_count = 1;
            }
        }

        // Pick a random target from among the maximum-scored targets
        let attacker = self.ctx.ai_context.attacker as usize;
        let r = self.rand_next("TrainerAI_MainDoubles");
        self.ctx.ai_context.selected_target[attacker] = battler_temp[(r as i32 % battler_count) as usize];
        let move_slot = action_for_battler[self.ctx.ai_context.selected_target[attacker] as usize];
        let mv: u16 = if move_slot < 0 {
            // moves[-1]: the halfword before `moves` in BattleMon is spDefense
            self.ctx.battle_mons[attacker].sp_defense
        } else {
            self.ctx.battle_mons[attacker].moves[move_slot as usize]
        };

        // Override targets as needed
        if self.ai_move_data(mv as i32).range as i32 == RANGE_USER_OR_ALLY
            && self.battle_system_get_battler_side(self.ctx.ai_context.selected_target[attacker] as i32) == 0
        {
            self.ctx.ai_context.selected_target[attacker] = attacker as u8;
        }

        if mv as i32 == MOVE_CURSE && self.move_is_ghost_curse(mv, attacker as i32) == false {
            self.ctx.ai_context.selected_target[attacker] = attacker as u8;
        }

        move_slot as u8
    }

    /// `TrainerAI_EvalMoves` (trainer_ai.c:483).
    pub(crate) fn trainer_ai_eval_moves(&mut self) {
        while self.ctx.ai_context.eval_step != AI_EVAL_STEP_END {
            match self.ctx.ai_context.eval_step {
                AI_EVAL_STEP_INIT => {
                    self.ctx.ai_script_cursor = self.ai_word(self.ctx.ai_context.thinking_bit_shift as u32);

                    let attacker = self.ctx.ai_context.attacker as usize;
                    let slot = self.ctx.ai_context.move_slot as usize;
                    if self.ctx.battle_mons[attacker].pp_cur[slot] == 0 {
                        self.ctx.ai_context.move_ = MOVE_NONE as u16;
                    } else {
                        self.ctx.ai_context.move_ = self.ctx.battle_mons[attacker].moves[slot];
                    }

                    self.ctx.ai_context.eval_step += 1;
                }

                AI_EVAL_STEP_EVAL => {
                    if self.ctx.ai_context.move_ as i32 != MOVE_NONE {
                        let opcode = self.ai_word(self.ctx.ai_script_cursor);
                        let Some(&index) = self.engine.ai_commands.get(opcode as usize) else {
                            self.unsupported(format!("AI command {opcode} is not in the command table"));
                        };
                        if crate::script::COVERAGE_ON.load(std::sync::atomic::Ordering::Relaxed) {
                            crate::script::AI_COVERAGE[index as usize & 127].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        crate::ai_table::exec(self, index);
                    } else {
                        let slot = self.ctx.ai_context.move_slot as usize;
                        self.ctx.ai_context.move_score[slot] = 0;
                        self.ctx.ai_context.state_flags |= AI_STATUS_FLAG_DONE as u8;
                    }

                    if self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_DONE != 0 {
                        // If we haven't gone through all the moves, loop back to INIT state and evaluate the next move
                        self.ctx.ai_context.move_slot = self.ctx.ai_context.move_slot.wrapping_add(1);
                        if (self.ctx.ai_context.move_slot as i32) < LEARNED_MOVES_MAX
                            && self.ctx.ai_context.state_flags as i32 & AI_STATUS_FLAG_BREAK == 0
                        {
                            self.ctx.ai_context.eval_step = AI_EVAL_STEP_INIT;
                        } else {
                            self.ctx.ai_context.eval_step += 1;
                        }

                        self.ctx.ai_context.state_flags &= AI_STATUS_FLAG_DONE_OFF as u8;
                    }
                }

                AI_EVAL_STEP_END => {}
                s => self.unsupported(format!("TrainerAI_EvalMoves: eval step {s} (the game loops forever)")),
            }
        }
    }

    /// `AICmd_IfRandomLessThan` (trainer_ai.c:528).
    pub(crate) fn ai_cmd_if_random_less_than(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if (self.rand_next("AICmd_IfRandomLessThan") as i32 % 256) < val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfRandomGreaterThan` (trainer_ai.c:540).
    pub(crate) fn ai_cmd_if_random_greater_than(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if (self.rand_next("AICmd_IfRandomGreaterThan") as i32 % 256) > val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfRandomEqualTo` (trainer_ai.c:552).
    pub(crate) fn ai_cmd_if_random_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if (self.rand_next("AICmd_IfRandomEqualTo") as i32 % 256) == val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfRandomNotEqualTo` (trainer_ai.c:564).
    pub(crate) fn ai_cmd_if_random_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if (self.rand_next("AICmd_IfRandomNotEqualTo") as i32 % 256) != val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_AddToMoveScore` (trainer_ai.c:576).
    pub(crate) fn ai_cmd_add_to_move_score(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let slot = self.ctx.ai_context.move_slot as usize;
        let score = &mut self.ctx.ai_context.move_score[slot];
        *score = (*score as i32).wrapping_add(val) as i8;

        if *score < 0 {
            *score = 0;
        }
    }

    /// `battleMons[battler].curHP * 100 / maxHP` (int * 100 over a u32: an unsigned division).
    fn ai_hp_percent(&self, battler: u8) -> u32 {
        let mon = &self.ctx.battle_mons[battler as usize];
        if mon.max_hp == 0 {
            self.unsupported("AI HP percent of a battler with no max HP");
        }
        (mon.cur_hp.wrapping_mul(100) as u32) / mon.max_hp
    }

    /// `AICmd_IfHPPercentLessThan` (trainer_ai.c:588).
    pub(crate) fn ai_cmd_if_hp_percent_less_than(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let target_percent = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let hp_percent = self.ai_hp_percent(battler);

        if hp_percent < target_percent as u32 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfHPPercentGreaterThan` (trainer_ai.c:603).
    pub(crate) fn ai_cmd_if_hp_percent_greater_than(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let target_percent = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let hp_percent = self.ai_hp_percent(battler);

        if hp_percent > target_percent as u32 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfHPPercentEqualTo` (trainer_ai.c:618).
    pub(crate) fn ai_cmd_if_hp_percent_equal_to(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let target_percent = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let hp_percent = self.ai_hp_percent(battler);

        if hp_percent == target_percent as u32 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfHPPercentNotEqualTo` (trainer_ai.c:633).
    pub(crate) fn ai_cmd_if_hp_percent_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let target_percent = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let hp_percent = self.ai_hp_percent(battler);

        if hp_percent != target_percent as u32 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfStatus` (trainer_ai.c:648).
    pub(crate) fn ai_cmd_if_status(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].status & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfNotStatus` (trainer_ai.c:662).
    pub(crate) fn ai_cmd_if_not_status(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].status & mask == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfVolatileStatus` (trainer_ai.c:676).
    pub(crate) fn ai_cmd_if_volatile_status(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].status_volatile & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfNotVolatileStatus` (trainer_ai.c:690).
    pub(crate) fn ai_cmd_if_not_volatile_status(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].status_volatile & mask == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfMoveEffect` (trainer_ai.c:704).
    pub(crate) fn ai_cmd_if_move_effect(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].move_effects_mask & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfNotMoveEffect` (trainer_ai.c:718).
    pub(crate) fn ai_cmd_if_not_move_effect(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].move_effects_mask & mask == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfSideCondition` (trainer_ai.c:732).
    pub(crate) fn ai_cmd_if_side_condition(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let side = self.battle_system_get_battler_side(battler as i32);

        if self.ctx.side_conditions_mask[side as usize] & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfNotSideCondition` (trainer_ai.c:747).
    pub(crate) fn ai_cmd_if_not_side_condition(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let side = self.battle_system_get_battler_side(battler as i32);

        if self.ctx.side_conditions_mask[side as usize] & mask == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedLessThan` (trainer_ai.c:762).
    pub(crate) fn ai_cmd_if_loaded_less_than(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp < val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedGreaterThan` (trainer_ai.c:774).
    pub(crate) fn ai_cmd_if_loaded_greater_than(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp > val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedEqualTo` (trainer_ai.c:786).
    pub(crate) fn ai_cmd_if_loaded_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp == val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedNotEqualTo` (trainer_ai.c:798).
    pub(crate) fn ai_cmd_if_loaded_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp != val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedMask` (trainer_ai.c:810).
    pub(crate) fn ai_cmd_if_loaded_mask(&mut self) {
        self.ai_script_iter(1);

        let mask = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedNotMask` (trainer_ai.c:822).
    pub(crate) fn ai_cmd_if_loaded_not_mask(&mut self) {
        self.ai_script_iter(1);

        let mask = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.calc_temp & mask == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfMoveEqualTo` (trainer_ai.c:834).
    pub(crate) fn ai_cmd_if_move_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.move_ as i32 == val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfMoveNotEqualTo` (trainer_ai.c:846).
    pub(crate) fn ai_cmd_if_move_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ctx.ai_context.move_ as i32 != val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfLoadedInTable` (trainer_ai.c:858).
    pub(crate) fn ai_cmd_if_loaded_in_table(&mut self) {
        self.ai_script_iter(1);

        let mut ofs = self.ai_script_read();
        let jump = self.ai_script_read();

        loop {
            let val = self.ai_script_read_offset(ofs);
            if val as u32 == 0xFFFF_FFFF {
                break;
            }

            if self.ctx.ai_context.calc_temp == val {
                self.ai_script_iter(jump);
                break;
            }

            ofs = ofs.wrapping_add(1);
        }
    }

    /// `AICmd_IfLoadedNotInTable` (trainer_ai.c:876).
    pub(crate) fn ai_cmd_if_loaded_not_in_table(&mut self) {
        self.ai_script_iter(1);

        let mut ofs = self.ai_script_read();
        let jump = self.ai_script_read();

        loop {
            let val = self.ai_script_read_offset(ofs);
            if val as u32 == 0xFFFF_FFFF {
                break;
            }

            if self.ctx.ai_context.calc_temp == val {
                return;
            }

            ofs = ofs.wrapping_add(1);
        }

        self.ai_script_iter(jump);
    }

    /// Whether the AI's attacker has a move with power (the loop of
    /// `AICmd_IfAttackerHasDamagingMoves`).
    fn ai_attacker_damaging_move_index(&self) -> i32 {
        let attacker = self.ctx.ai_context.attacker as usize;
        let mut i = 0;
        while i < LEARNED_MOVES_MAX {
            let mv = self.ctx.battle_mons[attacker].moves[i as usize];
            if mv as i32 != MOVE_NONE && self.ai_move_data(mv as i32).power != 0 {
                break;
            }
            i += 1;
        }
        i
    }

    /// `AICmd_IfAttackerHasDamagingMoves` (trainer_ai.c:895).
    pub(crate) fn ai_cmd_if_attacker_has_damaging_moves(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();

        let i = self.ai_attacker_damaging_move_index();

        if i < LEARNED_MOVES_MAX {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfAttackerHasNoDamagingMoves` (trainer_ai.c:913).
    pub(crate) fn ai_cmd_if_attacker_has_no_damaging_moves(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();

        let i = self.ai_attacker_damaging_move_index();

        if i == LEARNED_MOVES_MAX {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_LoadTurnCount` (trainer_ai.c:931).
    pub(crate) fn ai_cmd_load_turn_count(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ctx.total_turns;
    }

    /// `AICmd_LoadTypeFrom` (trainer_ai.c:937).
    pub(crate) fn ai_cmd_load_type_from(&mut self) {
        self.ai_script_iter(1);

        let param = self.ai_script_read();
        let attacker = self.ctx.ai_context.attacker as i32;
        let defender = self.ctx.ai_context.defender as i32;

        match param {
            LOAD_ATTACKER_TYPE_1 => {
                self.ctx.ai_context.calc_temp = self.battle_mon_get(attacker, BATTLEMON_TYPE_1);
            }
            LOAD_DEFENDER_TYPE_1 => {
                self.ctx.ai_context.calc_temp = self.battle_mon_get(defender, BATTLEMON_TYPE_1);
            }
            LOAD_ATTACKER_TYPE_2 => {
                self.ctx.ai_context.calc_temp = self.battle_mon_get(attacker, BATTLEMON_TYPE_2);
            }
            LOAD_DEFENDER_TYPE_2 => {
                self.ctx.ai_context.calc_temp = self.battle_mon_get(defender, BATTLEMON_TYPE_2);
            }
            LOAD_MOVE_TYPE => {
                self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.move_ as i32).type_ as i32;
            }
            LOAD_ATTACKER_PARTNER_TYPE_1 => {
                let partner = self.battle_system_get_partner(attacker);
                self.ctx.ai_context.calc_temp = self.battle_mon_get(partner, BATTLEMON_TYPE_1);
            }
            LOAD_DEFENDER_PARTNER_TYPE_1 => {
                let partner = self.battle_system_get_partner(defender);
                self.ctx.ai_context.calc_temp = self.battle_mon_get(partner, BATTLEMON_TYPE_1);
            }
            LOAD_ATTACKER_PARTNER_TYPE_2 => {
                let partner = self.battle_system_get_partner(attacker);
                self.ctx.ai_context.calc_temp = self.battle_mon_get(partner, BATTLEMON_TYPE_2);
            }
            LOAD_DEFENDER_PARTNER_TYPE_2 => {
                // (sic) type 1
                let partner = self.battle_system_get_partner(defender);
                self.ctx.ai_context.calc_temp = self.battle_mon_get(partner, BATTLEMON_TYPE_1);
            }
            _ => {
                // GF_ASSERT(FALSE)
            }
        }
    }

    /// `AICmd_FlagBattlerIsType` (trainer_ai.c:991).
    pub(crate) fn ai_cmd_flag_battler_is_type(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let type_ = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ai_mon_has_type(battler as i32, type_) {
            self.ctx.ai_context.calc_temp = 1;
        } else {
            self.ctx.ai_context.calc_temp = 0;
        }
    }

    /// `AICmd_LoadMovePower` (trainer_ai.c:1006).
    pub(crate) fn ai_cmd_load_move_power(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.move_ as i32).power as i32;
    }

    /// Whether the AI's current move gets the AI's damage calculation (the test shared by
    /// `AICmd_FlagMoveDamageScore`, `AICmd_IfCurrentMoveKills` and friends).
    fn ai_current_move_calcs_damage(&self) -> bool {
        let data = self.ai_move_data(self.ctx.ai_context.move_ as i32);
        let no_calc_idx = effect_index(&S_NO_DAMAGE_CALC_MOVE_EFFECTS, data.effect as i32);
        let alt_power_idx = effect_index(&S_ALT_POWER_MOVE_EFFECTS, data.effect as i32);

        S_ALT_POWER_MOVE_EFFECTS[alt_power_idx] != 0xFFFF || (data.power > 1 && S_NO_DAMAGE_CALC_MOVE_EFFECTS[no_calc_idx] == 0xFFFF)
    }

    /// `TrainerAI_CalcAllDamage` with an active battler's own moves, item, IVs, ability and
    /// Embargo turns.
    fn ai_calc_all_damage_of_battler(&mut self, battler: i32, damage_vals: &mut [i32; 4], vary_damage: bool) -> i32 {
        let ivs = self.ai_battler_ivs(battler);
        let moves = self.ctx.battle_mons[battler as usize].moves;
        let held_item = self.ctx.battle_mons[battler as usize].held_item;
        let ability = self.battler_ability(battler) as i32;
        let embargo_turns = self.ctx.battle_mons[battler as usize].move_effects_data.embargo_turns() as i32;
        self.trainer_ai_calc_all_damage(battler, &moves, damage_vals, held_item, &ivs, ability, embargo_turns, vary_damage)
    }

    /// `AICmd_FlagMoveDamageScore` (trainer_ai.c:1012).
    pub(crate) fn ai_cmd_flag_move_damage_score(&mut self) {
        let mut move_damage = [0i32; 4];

        self.ai_script_iter(1);

        // BOOL varyDamage, compared with TRUE below
        let vary_damage = self.ai_script_read();

        if self.ai_current_move_calcs_damage() {
            let attacker = self.ctx.ai_context.attacker as i32;
            let ivs = self.ai_battler_ivs(attacker);
            let moves = self.ctx.battle_mons[attacker as usize].moves;
            let held_item = self.ctx.battle_mons[attacker as usize].held_item;
            let ability = self.battler_ability(attacker) as i32;
            let embargo_turns = self.ctx.battle_mons[attacker as usize].move_effects_data.embargo_turns() as i32;
            self.trainer_ai_calc_all_damage(attacker, &moves, &mut move_damage, held_item, &ivs, ability, embargo_turns, vary_damage == 1);

            let slot = self.ctx.ai_context.move_slot as usize;
            let mut i = 0;
            while i < LEARNED_MOVES_MAX as usize {
                if move_damage[i] > move_damage[slot] {
                    break;
                }
                i += 1;
            }

            if i == LEARNED_MOVES_MAX as usize {
                self.ctx.ai_context.calc_temp = AI_MOVE_IS_HIGHEST_DAMAGE;
            } else {
                self.ctx.ai_context.calc_temp = AI_NOT_HIGHEST_DAMAGE;
            }
        } else {
            self.ctx.ai_context.calc_temp = AI_NO_COMPARISON_MADE;
        }
    }

    /// `AICmd_LoadBattlerPreviousMove` (trainer_ai.c:1068).
    pub(crate) fn ai_cmd_load_battler_previous_move(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.ctx.move_prev_by_battler[battler as usize] as i32;
    }

    /// `AICmd_IfTempEqualTo` (trainer_ai.c:1078).
    pub(crate) fn ai_cmd_if_temp_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if val == self.ctx.ai_context.calc_temp {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfTempNotEqualTo` (trainer_ai.c:1090).
    pub(crate) fn ai_cmd_if_temp_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        if val != self.ctx.ai_context.calc_temp {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfSpeedCompareEqualTo` (trainer_ai.c:1102).
    pub(crate) fn ai_cmd_if_speed_compare_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        let (attacker, defender) = (self.ctx.ai_context.attacker as i32, self.ctx.ai_context.defender as i32);
        if self.battle_system_compare_battler_speed(attacker, defender, true) as i32 == val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfSpeedCompareNotEqualTo` (trainer_ai.c:1114).
    pub(crate) fn ai_cmd_if_speed_compare_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let val = self.ai_script_read();
        let jump = self.ai_script_read();

        let (attacker, defender) = (self.ctx.ai_context.attacker as i32, self.ctx.ai_context.defender as i32);
        if self.battle_system_compare_battler_speed(attacker, defender, true) as i32 != val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_CountAlivePartyBattlers` (trainer_ai.c:1126).
    pub(crate) fn ai_cmd_count_alive_party_battlers(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();

        self.ctx.ai_context.calc_temp = 0;

        let battler = self.ai_script_battler(in_battler as u8) as i32;
        let battler_slot: u8;
        let partner_slot: u8;

        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            battler_slot = self.ctx.selected_party_slot[battler as usize];
            partner_slot = self.ctx.selected_party_slot[self.battle_system_get_partner(battler) as usize];
        } else {
            battler_slot = self.ctx.selected_party_slot[battler as usize];
            partner_slot = battler_slot;
        }

        for i in 0..self.battle_system_get_party_count(battler) {
            if i != battler_slot as i32 && i != partner_slot as i32 && self.ai_party_mon_alive(battler, i) {
                self.ctx.ai_context.calc_temp += 1;
            }
        }
    }

    /// `AICmd_LoadCurrentMove` (trainer_ai.c:1158).
    pub(crate) fn ai_cmd_load_current_move(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ctx.ai_context.move_ as i32;
    }

    /// `AICmd_LoadCurrentMoveEffect` (trainer_ai.c:1164).
    pub(crate) fn ai_cmd_load_current_move_effect(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.move_ as i32).effect as i32;
    }

    /// `AICmd_LoadBattlerAbility` (trainer_ai.c:1170).
    pub(crate) fn ai_cmd_load_battler_ability(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let b = battler as usize;

        if self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_ABILITY_SUPPRESSED != 0 {
            self.ctx.ai_context.calc_temp = ABILITY_NONE;
        } else if self.ctx.ai_context.attacker != battler && in_battler != AI_BATTLER_ATTACKER_PARTNER {
            // If we already know an opponent's ability, load that ability
            if self.ctx.ai_context.battler_abilities[b] != 0 {
                self.ctx.ai_context.calc_temp = self.ctx.ai_context.battler_abilities[b] as i32;
            } else {
                // If the opponent has an ability that traps us, we should already know about it (because it self-announces)
                let ability = self.ctx.battle_mons[b].ability as i32;
                if ability == ABILITY_SHADOW_TAG || ability == ABILITY_MAGNET_PULL || ability == ABILITY_ARENA_TRAP {
                    self.ctx.ai_context.calc_temp = ability;
                } else {
                    // Try to guess the opponent's ability (flip a coin)
                    let species = self.ctx.battle_mons[b].species as i32;
                    let ability1 = self.species_data_get_species_value(species, SPECIES_DATA_ABILITY_1);
                    let ability2 = self.species_data_get_species_value(species, SPECIES_DATA_ABILITY_2);

                    if ability1 != 0 && ability2 != 0 {
                        if self.rand_next("AICmd_LoadBattlerAbility") & 1 != 0 {
                            self.ctx.ai_context.calc_temp = ability1;
                        } else {
                            self.ctx.ai_context.calc_temp = ability2;
                        }
                    } else if ability1 != 0 {
                        self.ctx.ai_context.calc_temp = ability1;
                    } else {
                        self.ctx.ai_context.calc_temp = ability2;
                    }
                }
            }
        } else {
            self.ctx.ai_context.calc_temp = self.ctx.battle_mons[b].ability as i32;
        }
    }

    /// `AICmd_CheckBattlerAbility` (trainer_ai.c:1212).
    pub(crate) fn ai_cmd_check_battler_ability(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let expected = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let b = battler as usize;
        let tmp_ability: i32;

        if self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_ABILITY_SUPPRESSED != 0 {
            tmp_ability = ABILITY_NONE;
        } else if in_battler == AI_BATTLER_DEFENDER || in_battler == AI_BATTLER_DEFENDER_PARTNER {
            // If we already know an opponent's ability, load that ability
            if self.ctx.ai_context.battler_abilities[b] != 0 {
                tmp_ability = self.ctx.ai_context.battler_abilities[b] as i32;
                self.ctx.ai_context.calc_temp = self.ctx.ai_context.battler_abilities[b] as i32;
            } else {
                // If the opponent has an ability that traps us, we should already know about it (because it self-announces)
                let ability = self.ctx.battle_mons[b].ability as i32;
                if ability == ABILITY_SHADOW_TAG || ability == ABILITY_MAGNET_PULL || ability == ABILITY_ARENA_TRAP {
                    tmp_ability = ability;
                } else {
                    // Try to guess the opponent's ability
                    let species = self.ctx.battle_mons[b].species as i32;
                    let ability1 = self.species_data_get_species_value(species, SPECIES_DATA_ABILITY_1);
                    let ability2 = self.species_data_get_species_value(species, SPECIES_DATA_ABILITY_2);

                    if ability1 != 0 && ability2 != 0 {
                        // If the opponent has two abilities, but neither are the expected one,
                        // prefer ability 1 for the final check
                        if ability1 != expected && ability2 != expected {
                            tmp_ability = ability1;
                        } else {
                            // Otherwise, pretend that we don't know about it
                            tmp_ability = ABILITY_NONE;
                        }
                    } else if ability1 != 0 {
                        tmp_ability = ability1;
                    } else {
                        tmp_ability = ability2;
                    }
                }
            }
        } else {
            tmp_ability = self.ctx.battle_mons[b].ability as i32;
        }

        if tmp_ability == ABILITY_NONE {
            self.ctx.ai_context.calc_temp = AI_UNKNOWN;
        } else if tmp_ability == expected {
            self.ctx.ai_context.calc_temp = AI_HAVE;
        } else {
            self.ctx.ai_context.calc_temp = AI_NOT_HAVE;
        }
    }

    /// `AICmd_CalcMaxEffectiveness` (trainer_ai.c:1268).
    pub(crate) fn ai_cmd_calc_max_effectiveness(&mut self) {
        self.ai_script_iter(1);

        self.ctx.ai_context.calc_temp = TYPE_MULTI_IMMUNE;

        let attacker = self.ctx.ai_context.attacker as i32;
        let defender = self.ctx.ai_context.defender as i32;
        for i in 0..LEARNED_MOVES_MAX as usize {
            let mut damage: u32 = u::TYPE_MULTI_BASE_DAMAGE;
            let mut effectiveness: u32 = 0;
            let mv = self.ctx.battle_mons[attacker as usize].moves[i];
            let move_type = self.trainer_ai_move_type(attacker, mv as i32);

            if mv != 0 {
                damage = self.battle_system_apply_type_chart(mv as i32, move_type, attacker, defender, damage as i32, &mut effectiveness) as u32;
                damage = ai_effectiveness(damage, effectiveness);

                // int against u32: an unsigned comparison
                if (self.ctx.ai_context.calc_temp as u32) < damage {
                    self.ctx.ai_context.calc_temp = damage as i32;
                }
            }
        }
    }

    /// `AICmd_IfMoveEffectivenessEquals` (trainer_ai.c:1311).
    pub(crate) fn ai_cmd_if_move_effectiveness_equals(&mut self) {
        self.ai_script_iter(1);

        let expected = self.ai_script_read();
        let jump = self.ai_script_read();
        let mut damage: u32 = u::TYPE_MULTI_BASE_DAMAGE;
        let mut effectiveness: u32 = 0;

        let attacker = self.ctx.ai_context.attacker as i32;
        let defender = self.ctx.ai_context.defender as i32;
        let mv = self.ctx.ai_context.move_ as i32;
        let move_type = self.trainer_ai_move_type(attacker, mv);
        damage = self.battle_system_apply_type_chart(mv, move_type, attacker, defender, damage as i32, &mut effectiveness) as u32;
        damage = ai_effectiveness(damage, effectiveness);

        if damage == expected as u32 {
            self.ai_script_iter(jump);
        }
    }

    /// The party loop of `AICmd_IfPartyMemberStatus` / `AICmd_IfPartyMemberNotStatus`: jump at
    /// the first bench member whose status `test` accepts.
    fn ai_if_party_member_status(&mut self, has: bool) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let status_mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as i32;

        let slot1: u8;
        let slot2: u8;
        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES != 0 {
            slot1 = self.ctx.selected_party_slot[battler as usize];
            slot2 = self.ctx.selected_party_slot[self.battle_system_get_partner(battler) as usize];
        } else {
            slot1 = self.ctx.selected_party_slot[battler as usize];
            slot2 = slot1;
        }

        for i in 0..self.battle_system_get_party_count(battler) {
            if i != slot1 as i32
                && i != slot2 as i32
                && self.ai_party_mon_alive(battler, i)
                && ((self.party_mon_get(battler, i, MON_DATA_STATUS) & status_mask != 0) == has)
            {
                self.ai_script_iter(jump);
                return;
            }
        }
    }

    /// `AICmd_IfPartyMemberStatus` (trainer_ai.c:1348).
    pub(crate) fn ai_cmd_if_party_member_status(&mut self) {
        self.ai_if_party_member_status(true);
    }

    /// `AICmd_IfPartyMemberNotStatus` (trainer_ai.c:1381).
    pub(crate) fn ai_cmd_if_party_member_not_status(&mut self) {
        self.ai_if_party_member_status(false);
    }

    /// `AICmd_LoadCurrentWeather` (trainer_ai.c:1414).
    pub(crate) fn ai_cmd_load_current_weather(&mut self) {
        self.ai_script_iter(1);

        self.ctx.ai_context.calc_temp = AI_WEATHER_CLEAR;
        let mask = self.ctx.field_conditions_mask;

        if mask & u::FIELD_CONDITION_RAINING != 0 {
            self.ctx.ai_context.calc_temp = AI_WEATHER_RAINING;
        }

        if mask & u::FIELD_CONDITION_SANDSTORM != 0 {
            self.ctx.ai_context.calc_temp = AI_WEATHER_SANDSTORM;
        }

        if mask & u::FIELD_CONDITION_SUNNY != 0 {
            self.ctx.ai_context.calc_temp = AI_WEATHER_SUNNY;
        }

        if mask & u::FIELD_CONDITION_HAILING != 0 {
            self.ctx.ai_context.calc_temp = AI_WEATHER_HAILING;
        }

        if mask & u::FIELD_CONDITION_DEEP_FOG != 0 {
            self.ctx.ai_context.calc_temp = AI_WEATHER_DEEP_FOG;
        }
    }

    /// `AICmd_IfCurrentMoveEffectEqualTo` (trainer_ai.c:1441).
    pub(crate) fn ai_cmd_if_current_move_effect_equal_to(&mut self) {
        self.ai_script_iter(1);

        let expected = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ai_move_data(self.ctx.ai_context.move_ as i32).effect as i32 == expected {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfCurrentMoveEffectNotEqualTo` (trainer_ai.c:1453).
    pub(crate) fn ai_cmd_if_current_move_effect_not_equal_to(&mut self) {
        self.ai_script_iter(1);

        let expected = self.ai_script_read();
        let jump = self.ai_script_read();

        if self.ai_move_data(self.ctx.ai_context.move_ as i32).effect as i32 != expected {
            self.ai_script_iter(jump);
        }
    }

    /// The operands of the `AICmd_IfStatStage*` commands: (the battler's stage, val, jump).
    fn ai_read_stat_stage(&mut self) -> (i32, i32, i32) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let stat = self.ai_script_read();
        let val = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        let Some(&stage) = self.ctx.battle_mons[battler as usize].stat_boosts.get(stat as u32 as usize) else {
            self.unsupported(format!("AI stat stage {stat} out of range"));
        };
        (stage as i32, val, jump)
    }

    /// `AICmd_IfStatStageLessThan` (trainer_ai.c:1465).
    pub(crate) fn ai_cmd_if_stat_stage_less_than(&mut self) {
        let (stage, val, jump) = self.ai_read_stat_stage();
        if stage < val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfStatStageGreaterThan` (trainer_ai.c:1480).
    pub(crate) fn ai_cmd_if_stat_stage_greater_than(&mut self) {
        let (stage, val, jump) = self.ai_read_stat_stage();
        if stage > val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfStatStageEqualTo` (trainer_ai.c:1495).
    pub(crate) fn ai_cmd_if_stat_stage_equal_to(&mut self) {
        let (stage, val, jump) = self.ai_read_stat_stage();
        if stage == val {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfStatStageNotEqualTo` (trainer_ai.c:1510).
    pub(crate) fn ai_cmd_if_stat_stage_not_equal_to(&mut self) {
        let (stage, val, jump) = self.ai_read_stat_stage();
        if stage != val {
            self.ai_script_iter(jump);
        }
    }

    /// The damage of the AI's current move as `AICmd_IfCurrentMoveKills` computes it, or `None`
    /// when the move gets no damage calculation; also returns the jump.
    fn ai_current_move_kill_damage(&mut self) -> (Option<u32>, i32) {
        self.ai_script_iter(1);

        let use_damage_roll = self.ai_script_read();
        let jump = self.ai_script_read();

        let roll: i32 = if use_damage_roll == 1 {
            self.ctx.ai_context.move_damage_rolls[self.ctx.ai_context.move_slot as usize] as i32
        } else {
            100
        };

        if self.ai_current_move_calcs_damage() {
            let attacker = self.ctx.ai_context.attacker as i32;
            let ivs = self.ai_battler_ivs(attacker);
            let mv = self.ctx.ai_context.move_;
            let held_item = self.ctx.battle_mons[attacker as usize].held_item;
            let ability = self.battler_ability(attacker) as i32;
            let embargo_turns = self.ctx.battle_mons[attacker as usize].move_effects_data.embargo_turns() as i32;
            let damage = self.trainer_ai_calc_damage(mv, held_item, &ivs, attacker, ability, embargo_turns, roll as u8) as u32;
            (Some(damage), jump)
        } else {
            (None, jump)
        }
    }

    /// `AICmd_IfCurrentMoveKills` (trainer_ai.c:1525).
    pub(crate) fn ai_cmd_if_current_move_kills(&mut self) {
        let (damage, jump) = self.ai_current_move_kill_damage();
        if let Some(damage) = damage {
            // int against u32: an unsigned comparison
            if self.ctx.battle_mons[self.ctx.ai_context.defender as usize].cur_hp as u32 <= damage {
                self.ai_script_iter(jump);
            }
        }
    }

    /// `AICmd_IfCurrentMoveDoesNotKill` (trainer_ai.c:1576).
    pub(crate) fn ai_cmd_if_current_move_does_not_kill(&mut self) {
        let (damage, jump) = self.ai_current_move_kill_damage();
        if let Some(damage) = damage {
            if self.ctx.battle_mons[self.ctx.ai_context.defender as usize].cur_hp as u32 > damage {
                self.ai_script_iter(jump);
            }
        }
    }

    /// The operands and search of `AICmd_IfMoveKnown` / `AICmd_IfMoveNotKnown`: (searched, found,
    /// jump); `searched` is false for an input battler the command ignores.
    fn ai_move_known(&mut self) -> (bool, bool, i32) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let mv = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;

        match in_battler {
            AI_BATTLER_ATTACKER => {
                let found = self.ctx.battle_mons[battler].moves.iter().any(|&m| m as i32 == mv);
                (true, found, jump)
            }
            AI_BATTLER_ATTACKER_PARTNER => {
                if self.ctx.battle_mons[battler].cur_hp == 0 {
                    return (false, false, jump);
                }
                let found = self.ctx.battle_mons[battler].moves.iter().any(|&m| m as i32 == mv);
                (true, found, jump)
            }
            AI_BATTLER_DEFENDER => {
                let found = self.ctx.ai_context.battler_moves[battler].iter().any(|&m| m as i32 == mv);
                (true, found, jump)
            }
            _ => (false, false, jump),
        }
    }

    /// `AICmd_IfMoveKnown` (trainer_ai.c:1627).
    pub(crate) fn ai_cmd_if_move_known(&mut self) {
        let (searched, found, jump) = self.ai_move_known();
        if searched && found {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfMoveNotKnown` (trainer_ai.c:1683).
    pub(crate) fn ai_cmd_if_move_not_known(&mut self) {
        let (searched, found, jump) = self.ai_move_known();
        if searched && !found {
            self.ai_script_iter(jump);
        }
    }

    /// The operands and search of `AICmd_IfMoveEffectKnown` / `AICmd_IfMoveEffectNotKnown`.
    fn ai_move_effect_known(&mut self) -> (bool, bool, i32) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let effect = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;

        let moves = match in_battler {
            AI_BATTLER_ATTACKER => self.ctx.battle_mons[battler].moves,
            AI_BATTLER_DEFENDER => self.ctx.ai_context.battler_moves[battler],
            _ => return (false, false, jump),
        };
        let mut found = false;
        for m in moves {
            if m != 0 && self.ai_move_data(m as i32).effect as i32 == effect {
                found = true;
                break;
            }
        }
        (true, found, jump)
    }

    /// `AICmd_IfMoveEffectKnown` (trainer_ai.c:1739).
    pub(crate) fn ai_cmd_if_move_effect_known(&mut self) {
        let (searched, found, jump) = self.ai_move_effect_known();
        if searched && found {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfMoveEffectNotKnown` (trainer_ai.c:1781).
    pub(crate) fn ai_cmd_if_move_effect_not_known(&mut self) {
        let (searched, found, jump) = self.ai_move_effect_known();
        if searched && !found {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfBattlerUnderEffect` (trainer_ai.c:1823).
    pub(crate) fn ai_cmd_if_battler_under_effect(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let check = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;
        let data = self.ctx.battle_mons[battler].move_effects_data;

        match check {
            CHECK_DISABLE => {
                if data.disabled_turns() != 0 {
                    self.ai_script_iter(jump);
                }
            }
            CHECK_ENCORE => {
                if data.encored_turns() != 0 {
                    self.ai_script_iter(jump);
                }
            }
            _ => {}
        }
    }

    /// `AICmd_IfCurrentMoveMatchesEffect` (trainer_ai.c:1850).
    pub(crate) fn ai_cmd_if_current_move_matches_effect(&mut self) {
        self.ai_script_iter(1);

        let check = self.ai_script_read();
        let jump = self.ai_script_read();
        let data = self.ctx.battle_mons[self.ctx.ai_context.attacker as usize].move_effects_data;
        let mv = self.ctx.ai_context.move_;

        match check {
            CHECK_DISABLE => {
                if data.disabled_move == mv {
                    self.ai_script_iter(jump);
                }
            }
            CHECK_ENCORE => {
                if data.encored_move == mv {
                    self.ai_script_iter(jump);
                }
            }
            _ => {}
        }
    }

    /// `AICmd_Escape` (trainer_ai.c:1875).
    pub(crate) fn ai_cmd_escape(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.state_flags |= (AI_STATUS_FLAG_DONE | AI_STATUS_FLAG_ESCAPE | AI_STATUS_FLAG_BREAK) as u8;
    }

    /// `AICmd_Dummy3E` (trainer_ai.c:1881).
    pub(crate) fn ai_cmd_dummy3_e(&mut self) {
        // Does not move the cursor: the game would run this command forever.
        self.unsupported("AICmd_Dummy3E (the game loops forever)");
    }

    /// `AICmd_Dummy3F` (trainer_ai.c:1886).
    pub(crate) fn ai_cmd_dummy3_f(&mut self) {
        self.unsupported("AICmd_Dummy3F (the game loops forever)");
    }

    /// `AICmd_LoadHeldItem` (trainer_ai.c:1891).
    pub(crate) fn ai_cmd_load_held_item(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.ctx.battle_mons[battler as usize].held_item as i32;
    }

    /// `AICmd_LoadHeldItemEffect` (trainer_ai.c:1901).
    pub(crate) fn ai_cmd_load_held_item_effect(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.ai_context.attacker != battler {
            let item = self.ctx.ai_context.battler_held_items[battler as usize];
            self.ctx.ai_context.calc_temp = self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT);
        } else {
            let item = self.ctx.battle_mons[battler as usize].held_item;
            self.ctx.ai_context.calc_temp = self.battle_system_get_item_data(item, ITEM_PARAM_HOLD_EFFECT);
        }
    }

    /// `AICmd_IfHeldItemEqualTo` (trainer_ai.c:1915).
    pub(crate) fn ai_cmd_if_held_item_equal_to(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let expected = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        let held_item: u16 = if (battler & 1) == (self.ctx.ai_context.attacker & 1) {
            self.ctx.battle_mons[battler as usize].held_item
        } else {
            self.ctx.ai_context.battler_held_items[battler as usize]
        };

        if held_item as i32 == expected {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfFieldConditionsMask` (trainer_ai.c:1936).
    pub(crate) fn ai_cmd_if_field_conditions_mask(&mut self) {
        self.ai_script_iter(1);

        let mask = self.ai_script_read() as u32;
        let jump = self.ai_script_read();

        if self.ctx.field_conditions_mask & mask != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_LoadSpikesLayers` (trainer_ai.c:1948).
    pub(crate) fn ai_cmd_load_spikes_layers(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let side_condition = self.ai_script_read() as u32;
        let battler = self.ai_script_battler(in_battler as u8);
        let side = self.battle_system_get_battler_side(battler as i32) as usize;

        if side_condition == u::SIDE_CONDITION_SPIKES {
            self.ctx.ai_context.calc_temp = self.ctx.side_conditions[side].spikes_layers() as i32;
        } else if side_condition == u::SIDE_CONDITION_TOXIC_SPIKES {
            self.ctx.ai_context.calc_temp = self.ctx.side_conditions[side].toxic_spikes_layers() as i32;
        }
    }

    /// `AICmd_IfAnyPartyMemberIsWounded` (trainer_ai.c:1968).
    pub(crate) fn ai_cmd_if_any_party_member_is_wounded(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as i32;

        for i in 0..self.battle_system_get_party_count(battler) {
            if i != self.ctx.selected_party_slot[battler as usize] as i32
                && self.party_mon_get(battler, i, MON_DATA_HP) != self.party_mon_get(battler, i, MON_DATA_MAX_HP)
            {
                self.ai_script_iter(jump);
                break;
            }
        }
    }

    /// `AICmd_IfAnyPartyMemberUsedPP` (trainer_ai.c:1987).
    pub(crate) fn ai_cmd_if_any_party_member_used_pp(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as i32;
        let mut move_slot: i32;

        for party_slot in 0..self.battle_system_get_party_count(battler) {
            if party_slot != self.ctx.selected_party_slot[battler as usize] as i32 {
                move_slot = 0;
                while move_slot < LEARNED_MOVES_MAX {
                    if self.party_mon_get(battler, party_slot, MON_DATA_MOVE1_PP + move_slot)
                        != self.party_mon_get(battler, party_slot, MON_DATA_MOVE1_MAX_PP + move_slot)
                    {
                        self.ai_script_iter(jump);
                        break;
                    }
                    move_slot += 1;
                }

                if move_slot != LEARNED_MOVES_MAX {
                    break;
                }
            }
        }
    }

    /// `AICmd_LoadFlingPower` (trainer_ai.c:2014).
    pub(crate) fn ai_cmd_load_fling_power(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.battler_item_fling_power(battler as i32);
    }

    /// `AICmd_LoadCurrentMovePP` (trainer_ai.c:2024).
    pub(crate) fn ai_cmd_load_current_move_pp(&mut self) {
        self.ai_script_iter(1);
        let attacker = self.ctx.ai_context.attacker as usize;
        self.ctx.ai_context.calc_temp = self.ctx.battle_mons[attacker].pp_cur[self.ctx.ai_context.move_slot as usize] as i32;
    }

    /// `AICmd_IfCanUseLastResort` (trainer_ai.c:2030).
    pub(crate) fn ai_cmd_if_can_use_last_resort(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);
        let num_known_moves = self.battler_count_moves(battler as i32);

        // the 3-bit field promotes to int
        if self.ctx.battle_mons[battler as usize].move_effects_data.last_resort_count() as i32 >= (num_known_moves - 1) && num_known_moves > 1 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_LoadCurrentMoveClass` (trainer_ai.c:2044).
    pub(crate) fn ai_cmd_load_current_move_class(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.move_ as i32).class as i32;
    }

    /// `AICmd_LoadDefenderLastUsedMoveClass` (trainer_ai.c:2050).
    pub(crate) fn ai_cmd_load_defender_last_used_move_class(&mut self) {
        self.ai_script_iter(1);
        let mv = self.ctx.move_prev_by_battler[self.ctx.ai_context.defender as usize];
        self.ctx.ai_context.calc_temp = self.ai_move_data(mv as i32).class as i32;
    }

    /// `AICmd_LoadBattlerSpeedRank` (trainer_ai.c:2056).
    pub(crate) fn ai_cmd_load_battler_speed_rank(&mut self) {
        let mut speed_order = [0i32; 4];

        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as i32;
        let max_battlers = self.battle_system_get_max_battlers();

        for i in 0..max_battlers {
            speed_order[i as usize] = i;
        }

        for i in 0..max_battlers - 1 {
            for j in i + 1..max_battlers {
                let cmp1 = speed_order[i as usize];
                let cmp2 = speed_order[j as usize];

                if self.battle_system_compare_battler_speed(cmp1, cmp2, true) != 0 {
                    speed_order[i as usize] = cmp2;
                    speed_order[j as usize] = cmp1;
                }
            }
        }

        for i in 0..max_battlers {
            if speed_order[i as usize] == battler {
                self.ctx.ai_context.calc_temp = i;
                break;
            }
        }
    }

    /// `AICmd_LoadBattlerTurnCount` (trainer_ai.c:2096).
    pub(crate) fn ai_cmd_load_battler_turn_count(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;

        self.ctx.ai_context.calc_temp = self.ctx.total_turns.wrapping_sub(self.ctx.battle_mons[battler].move_effects_data.fake_out_turn_number);
    }

    /// `AICmd_IfPartyMemberDealsMoreDamage` (trainer_ai.c:2106).
    pub(crate) fn ai_cmd_if_party_member_deals_more_damage(&mut self) {
        let mut all_damage_vals = [0i32; 4];
        let mut party_mon_moves = [0u16; 4];
        let mut ivs = [0u8; 6];

        self.ai_script_iter(1);

        let vary_damage = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ctx.ai_context.attacker as i32;

        let active_mon_damage = self.ai_calc_all_damage_of_battler(battler, &mut all_damage_vals, vary_damage == 1);

        for i in 0..self.battle_system_get_party_count(battler) {
            if i != self.ctx.selected_party_slot[battler as usize] as i32 {
                if self.ai_party_mon_alive(battler, i) {
                    for j in 0..LEARNED_MOVES_MAX {
                        party_mon_moves[j as usize] = self.party_mon_get(battler, i, MON_DATA_MOVE1 + j) as u16;
                    }

                    for j in 0..STAT_MAX {
                        ivs[j as usize] = self.party_mon_get(battler, i, MON_DATA_HP_IV + j) as u8;
                    }

                    let held_item = self.party_mon_get(battler, i, MON_DATA_HELD_ITEM) as u16;
                    let ability = self.party_mon_get(battler, i, MON_DATA_ABILITY) as i32;
                    let attacker = self.ctx.ai_context.attacker as i32;
                    let party_mon_damage =
                        self.trainer_ai_calc_all_damage(attacker, &party_mon_moves, &mut all_damage_vals, held_item, &ivs, ability, 0, vary_damage == 1);

                    if party_mon_damage > active_mon_damage {
                        self.ai_script_iter(jump);
                        break;
                    }
                }
            }
        }
    }

    /// `AICmd_IfHasSuperEffectiveMove` (trainer_ai.c:2176).
    pub(crate) fn ai_cmd_if_has_super_effective_move(&mut self) {
        self.ai_script_iter(1);

        let jump = self.ai_script_read();

        let attacker = self.ctx.ai_context.attacker as i32;
        if self.ai_has_super_effective_move(attacker, true) {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfBattlerDealsMoreDamage` (trainer_ai.c:2187).
    pub(crate) fn ai_cmd_if_battler_deals_more_damage(&mut self) {
        let mut damage_vals = [0i32; 4];

        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let vary_damage = self.ai_script_read();
        let jump = self.ai_script_read();

        let attacker = self.ctx.ai_context.attacker as i32;
        let ivs = self.ai_battler_ivs(attacker);
        let ai_damage = self.ai_calc_all_damage_of_battler(attacker, &mut damage_vals, vary_damage == 1);
        let battler = self.ai_script_battler(in_battler as u8) as i32;

        let roll: i32 = if vary_damage == 1 {
            self.ctx.ai_context.move_damage_rolls[self.ctx.ai_context.move_slot as usize] as i32
        } else {
            100
        };

        // (sic) the AI's attacker's IVs
        let mv = self.ctx.move_prev_by_battler[battler as usize];
        let held_item = self.ctx.battle_mons[battler as usize].held_item;
        let ability = self.battler_ability(battler) as i32;
        let embargo_turns = self.ctx.battle_mons[battler as usize].move_effects_data.embargo_turns() as i32;
        let battler_damage = self.trainer_ai_calc_damage(mv, held_item, &ivs, battler, ability, embargo_turns, roll as u8);

        if battler_damage > ai_damage {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_SumPositiveStatStages` (trainer_ai.c:2243).
    pub(crate) fn ai_cmd_sum_positive_stat_stages(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;

        self.ctx.ai_context.calc_temp = 0;

        for stat in BATTLE_STAT_HP..BATTLE_STAT_MAX {
            let boost = self.ctx.battle_mons[battler].stat_boosts[stat as usize] as i32;
            if boost > 6 {
                self.ctx.ai_context.calc_temp = self.ctx.ai_context.calc_temp.wrapping_add(boost - 6);
            }
        }
    }

    /// `AICmd_DiffStatStages` (trainer_ai.c:2259).
    pub(crate) fn ai_cmd_diff_stat_stages(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let stat = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;
        let attacker = self.ctx.ai_context.attacker as usize;

        let s = stat as u32 as usize;
        if s >= 8 {
            self.unsupported(format!("AI stat stage {stat} out of range"));
        }
        self.ctx.ai_context.calc_temp = self.ctx.battle_mons[battler].stat_boosts[s] as i32 - self.ctx.battle_mons[attacker].stat_boosts[s] as i32;
    }

    /// The operands of the `AICmd_IfBattlerHas*Stat` commands and the two stats: (aiStat,
    /// battlerStat, jump).
    fn ai_read_compare_stat(&mut self) -> (i32, i32, i32) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let stat = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as i32;

        let mut ai_stat = 0;
        let mut battler_stat = 0;
        self.trainer_ai_get_stats(battler, &mut ai_stat, &mut battler_stat, stat);
        (ai_stat, battler_stat, jump)
    }

    /// `AICmd_IfBattlerHasHigherStat` (trainer_ai.c:2270).
    pub(crate) fn ai_cmd_if_battler_has_higher_stat(&mut self) {
        let (ai_stat, battler_stat, jump) = self.ai_read_compare_stat();
        if ai_stat < battler_stat {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfBattlerHasLowerStat` (trainer_ai.c:2287).
    pub(crate) fn ai_cmd_if_battler_has_lower_stat(&mut self) {
        let (ai_stat, battler_stat, jump) = self.ai_read_compare_stat();
        if ai_stat > battler_stat {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfBattlerHasEqualStat` (trainer_ai.c:2304).
    pub(crate) fn ai_cmd_if_battler_has_equal_stat(&mut self) {
        let (ai_stat, battler_stat, jump) = self.ai_read_compare_stat();
        if ai_stat == battler_stat {
            self.ai_script_iter(jump);
        }
    }

    /// `TrainerAI_GetStats` (trainer_ai.c:2330).
    pub(crate) fn trainer_ai_get_stats(&mut self, battler: i32, buf1: &mut i32, buf2: &mut i32, stat: i32) {
        let a = &self.ctx.battle_mons[self.ctx.ai_context.attacker as usize];
        let b = &self.ctx.battle_mons[battler as usize];
        match stat {
            BATTLE_STAT_HP => {
                *buf1 = a.cur_hp;
                *buf2 = b.cur_hp;
            }
            BATTLE_STAT_ATTACK => {
                *buf1 = a.attack as i32;
                *buf2 = b.attack as i32;
            }
            BATTLE_STAT_DEFENSE => {
                *buf1 = a.defense as i32;
                *buf2 = b.defense as i32;
            }
            BATTLE_STAT_SP_ATTACK => {
                *buf1 = a.sp_attack as i32;
                *buf2 = b.sp_attack as i32;
            }
            BATTLE_STAT_SP_DEFENSE => {
                *buf1 = a.sp_defense as i32;
                *buf2 = b.sp_defense as i32;
            }
            BATTLE_STAT_SPEED => {
                *buf1 = a.speed as i32;
                *buf2 = b.speed as i32;
            }
            _ => {
                // GF_ASSERT(FALSE): the callers then compare uninitialised locals
                self.unsupported(format!("TrainerAI_GetStats: stat {stat} (uninitialised result)"));
            }
        }
    }

    /// `AICmd_CheckIfHighestDamageWithPartner` (trainer_ai.c:2369).
    pub(crate) fn ai_cmd_check_if_highest_damage_with_partner(&mut self) {
        let mut move_damage: i32 = 0;
        let mut damage_vals = [0i32; 4];

        self.ai_script_iter(1);
        let vary_damage = self.ai_script_read();

        if self.ai_current_move_calcs_damage() {
            let mut battler = self.ctx.ai_context.attacker as i32;

            for j in 0..MAX_BATTLERS_PER_SIDE {
                self.ai_calc_all_damage_of_battler(battler, &mut damage_vals, vary_damage == 1);

                // Update to the partner for the next iteration
                battler = self.battle_system_get_partner(self.ctx.ai_context.attacker as i32);

                if j == 0 {
                    move_damage = damage_vals[self.ctx.ai_context.move_slot as usize];
                }

                let mut i = 0;
                while i < LEARNED_MOVES_MAX as usize {
                    if damage_vals[i] > move_damage {
                        break;
                    }
                    i += 1;
                }

                if i == LEARNED_MOVES_MAX as usize {
                    self.ctx.ai_context.calc_temp = AI_MOVE_IS_HIGHEST_DAMAGE;
                } else {
                    self.ctx.ai_context.calc_temp = AI_NOT_HIGHEST_DAMAGE;
                    break;
                }
            }
        } else {
            self.ctx.ai_context.calc_temp = AI_NO_COMPARISON_MADE;
        }
    }

    /// `AICmd_IfBattlerFainted` (trainer_ai.c:2438).
    pub(crate) fn ai_cmd_if_battler_fainted(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();

        // GF_ASSERT(inBattler != AI_BATTLER_ATTACKER && inBattler != AI_BATTLER_DEFENDER)

        let battler = self.ai_script_battler(in_battler as u8) as i32;
        if self.ctx.battlers_switching_mask as u32 & flag_index(battler) != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfBattlerNotFainted` (trainer_ai.c:2454).
    pub(crate) fn ai_cmd_if_battler_not_fainted(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();

        let battler = self.ai_script_battler(in_battler as u8) as i32;
        if self.ctx.battlers_switching_mask as u32 & flag_index(battler) == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_LoadGender` (trainer_ai.c:2470).
    pub(crate) fn ai_cmd_load_gender(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.ctx.battle_mons[battler as usize].gender() as i32;
    }

    /// `AICmd_LoadIsFirstTurnInBattle` (trainer_ai.c:2480).
    pub(crate) fn ai_cmd_load_is_first_turn_in_battle(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].move_effects_data.fake_out_turn_number < self.ctx.total_turns {
            self.ctx.ai_context.calc_temp = 0;
        } else {
            self.ctx.ai_context.calc_temp = 1;
        }
    }

    /// `AICmd_LoadStockpileCount` (trainer_ai.c:2494).
    pub(crate) fn ai_cmd_load_stockpile_count(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.ctx.battle_mons[battler as usize].move_effects_data.stockpile_count() as i32;
    }

    /// `AICmd_LoadBattleType` (trainer_ai.c:2504).
    pub(crate) fn ai_cmd_load_battle_type(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.bs.battle_type as i32;
    }

    /// `AICmd_LoadRecycleItem` (trainer_ai.c:2510).
    pub(crate) fn ai_cmd_load_recycle_item(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.ctx.recycle_item[battler as usize] as i32;
    }

    /// `AICmd_LoadTypeOfLoadedMove` (trainer_ai.c:2520).
    pub(crate) fn ai_cmd_load_type_of_loaded_move(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.calc_temp).type_ as i32;
    }

    /// `AICmd_LoadPowerOfLoadedMove` (trainer_ai.c:2526).
    pub(crate) fn ai_cmd_load_power_of_loaded_move(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.calc_temp).power as i32;
    }

    /// `AICmd_LoadEffectOfLoadedMove` (trainer_ai.c:2532).
    pub(crate) fn ai_cmd_load_effect_of_loaded_move(&mut self) {
        self.ai_script_iter(1);
        self.ctx.ai_context.calc_temp = self.ai_move_data(self.ctx.ai_context.calc_temp).effect as i32;
    }

    /// `AICmd_LoadProtectChain` (trainer_ai.c:2538).
    pub(crate) fn ai_cmd_load_protect_chain(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8) as usize;

        let protect = self.ctx.move_protect[battler] as i32;
        if protect != MOVE_PROTECT && protect != MOVE_DETECT && protect != MOVE_ENDURE {
            self.ctx.ai_context.calc_temp = 0;
        } else {
            self.ctx.ai_context.calc_temp = self.ctx.battle_mons[battler].move_effects_data.protect_success_turns() as i32;
        }
    }

    /// `AICmd_PushAndGoTo` (trainer_ai.c:2554).
    pub(crate) fn ai_cmd_push_and_go_to(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();
        self.ai_script_push_cursor(jump);
    }

    /// `AICmd_GoTo` (trainer_ai.c:2561).
    pub(crate) fn ai_cmd_go_to(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();
        self.ai_script_iter(jump);
    }

    /// `AICmd_PopOrEnd` (trainer_ai.c:2568).
    pub(crate) fn ai_cmd_pop_or_end(&mut self) {
        self.ai_script_iter(1);

        if self.ai_script_pop_cursor() == true {
            return;
        }

        self.ctx.ai_context.state_flags |= AI_STATUS_FLAG_DONE as u8;
    }

    /// `AICmd_IfLevel` (trainer_ai.c:2579).
    pub(crate) fn ai_cmd_if_level(&mut self) {
        self.ai_script_iter(1);

        let op = self.ai_script_read();
        let jump = self.ai_script_read();
        let attacker_level = self.ctx.battle_mons[self.ctx.ai_context.attacker as usize].level;
        let defender_level = self.ctx.battle_mons[self.ctx.ai_context.defender as usize].level;

        match op {
            CHECK_HIGHER_THAN_TARGET => {
                if attacker_level > defender_level {
                    self.ai_script_iter(jump);
                }
            }
            CHECK_LOWER_THAN_TARGET => {
                if attacker_level < defender_level {
                    self.ai_script_iter(jump);
                }
            }
            CHECK_EQUAL_TO_TARGET => {
                if attacker_level == defender_level {
                    self.ai_script_iter(jump);
                }
            }
            _ => {}
        }
    }

    /// `AICmd_IfTargetIsTaunted` (trainer_ai.c:2610).
    pub(crate) fn ai_cmd_if_target_is_taunted(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();

        if self.ctx.battle_mons[self.ctx.ai_context.defender as usize].move_effects_data.taunted_turns() != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfTargetIsNotTaunted` (trainer_ai.c:2620).
    pub(crate) fn ai_cmd_if_target_is_not_taunted(&mut self) {
        self.ai_script_iter(1);
        let jump = self.ai_script_read();

        if self.ctx.battle_mons[self.ctx.ai_context.defender as usize].move_effects_data.taunted_turns() == 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfTargetIsPartner` (trainer_ai.c:2630).
    pub(crate) fn ai_cmd_if_target_is_partner(&mut self) {
        self.ai_script_iter(1);

        let jump = self.ai_script_read();

        if (self.ctx.ai_context.attacker & 1) == (self.ctx.ai_context.defender & 1) {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_IfActivatedFlashFire` (trainer_ai.c:2641).
    pub(crate) fn ai_cmd_if_activated_flash_fire(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let jump = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        if self.ctx.battle_mons[battler as usize].move_effects_data.flash_fire() != 0 {
            self.ai_script_iter(jump);
        }
    }

    /// `AICmd_LoadAbility` (trainer_ai.c:2654).
    pub(crate) fn ai_cmd_load_ability(&mut self) {
        self.ai_script_iter(1);

        let in_battler = self.ai_script_read();
        let battler = self.ai_script_battler(in_battler as u8);

        self.ctx.ai_context.calc_temp = self.battler_ability(battler as i32) as i32;
    }

    /// `AIScript_PushCursor` (trainer_ai.c:2671).
    pub(crate) fn ai_script_push_cursor(&mut self, offset: i32) {
        let size = self.ctx.ai_context.script_stack_size as usize;
        if size >= AI_MAX_STACK_SIZE as usize {
            // the write would land past scriptStackPointer[] (then GF_ASSERT)
            self.unsupported("AIScript_PushCursor: AI script stack overflow");
        }
        self.ctx.ai_context.script_stack_pointer[size] = self.ctx.ai_script_cursor;
        self.ctx.ai_context.script_stack_size += 1;
        self.ai_script_iter(offset);
    }

    /// `AIScript_PopCursor` (trainer_ai.c:2687).
    pub(crate) fn ai_script_pop_cursor(&mut self) -> bool {
        if self.ctx.ai_context.script_stack_size != 0 {
            self.ctx.ai_context.script_stack_size -= 1;
            let size = self.ctx.ai_context.script_stack_size as usize;
            self.ctx.ai_script_cursor = self.ctx.ai_context.script_stack_pointer[size];
            return true;
        }

        false
    }

    /// `TrainerAI_RecordLastMove` (trainer_ai.c:2705).
    pub(crate) fn trainer_ai_record_last_move(&mut self) {
        let defender = self.ctx.ai_context.defender as usize;
        let prev = self.ctx.move_prev_by_battler[defender];
        for i in 0..LEARNED_MOVES_MAX as usize {
            if self.ctx.ai_context.battler_moves[defender][i] == prev {
                break;
            }

            if self.ctx.ai_context.battler_moves[defender][i] as i32 == MOVE_NONE {
                self.ctx.ai_context.battler_moves[defender][i] = prev;
                break;
            }
        }
    }

    /// `AIScript_Read` (trainer_ai.c:2726).
    pub(crate) fn ai_script_read(&mut self) -> i32 {
        let word = self.ai_word(self.ctx.ai_script_cursor) as i32;
        self.ctx.ai_script_cursor = self.ctx.ai_script_cursor.wrapping_add(1);

        word
    }

    /// `AIScript_ReadOffset` (trainer_ai.c:2741).
    pub(crate) fn ai_script_read_offset(&mut self, ofs: i32) -> i32 {
        self.ai_word(self.ctx.ai_script_cursor.wrapping_add(ofs as u32)) as i32
    }

    /// `AIScript_Iter` (trainer_ai.c:2752).
    pub(crate) fn ai_script_iter(&mut self, i: i32) {
        self.ctx.ai_script_cursor = self.ctx.ai_script_cursor.wrapping_add(i as u32);
    }

    /// `AIScript_Battler` (trainer_ai.c:2765).
    pub(crate) fn ai_script_battler(&mut self, in_battler: u8) -> u8 {
        match in_battler as i32 {
            AI_BATTLER_ATTACKER => self.ctx.ai_context.attacker,
            AI_BATTLER_ATTACKER_PARTNER => self.ctx.ai_context.attacker ^ 2,
            AI_BATTLER_DEFENDER_PARTNER => self.ctx.ai_context.defender ^ 2,
            _ => self.ctx.ai_context.defender,
        }
    }

    /// `TrainerAI_CalcAllDamage` (trainer_ai.c:2799).
    pub(crate) fn trainer_ai_calc_all_damage(
        &mut self,
        attacker: i32,
        moves: &[u16; 4],
        damage_vals: &mut [i32; 4],
        held_item: u16,
        ivs: &[u8; 6],
        ability: i32,
        embargo_turns: i32,
        vary_damage: bool,
    ) -> i32 {
        let mut max_damage: i32 = 0;

        // Step 1: Compute the true damage of a given move.
        for i in 0..LEARNED_MOVES_MAX as usize {
            let data = self.ai_move_data(moves[i] as i32);
            let no_calc_idx = effect_index(&S_NO_DAMAGE_CALC_MOVE_EFFECTS, data.effect as i32);
            let alt_power_idx = effect_index(&S_ALT_POWER_MOVE_EFFECTS, data.effect as i32);

            if S_ALT_POWER_MOVE_EFFECTS[alt_power_idx] != 0xFFFF
                || (moves[i] as i32 != MOVE_NONE && S_NO_DAMAGE_CALC_MOVE_EFFECTS[no_calc_idx] == 0xFFFF && data.power > 1)
            {
                let damage_roll: u8 = if vary_damage == true { self.ctx.ai_context.move_damage_rolls[i] } else { 100 };

                damage_vals[i] = self.trainer_ai_calc_damage(moves[i], held_item, ivs, attacker, ability, embargo_turns, damage_roll);
            } else {
                damage_vals[i] = 0;
            }
        }

        // Step 2: Determine the maximum-damage of all moves.
        for i in 0..LEARNED_MOVES_MAX as usize {
            if max_damage < damage_vals[i] {
                max_damage = damage_vals[i];
            }
        }

        max_damage
    }

    /// `TrainerAI_CalcDamage` (trainer_ai.c:2868).
    pub(crate) fn trainer_ai_calc_damage(&mut self, move_: u16, held_item: u16, ivs: &[u8; 6], attacker: i32, ability: i32, embargo_turns: i32, variance: u8) -> i32 {
        let defender = self.ctx.ai_context.defender;
        let defending_side = self.battle_system_get_battler_side(defender as i32) as usize;
        let mut damage: i32 = 0;
        let mut power: i32 = 0;
        let mut type_: i32 = 0;
        let mut effectiveness_flags: u32 = 0;

        match move_ as i32 {
            MOVE_NATURAL_GIFT => {
                if ability != ABILITY_KLUTZ && embargo_turns == 0 {
                    power = self.battle_system_get_item_data(held_item, ITEM_PARAM_NATURAL_GIFT_POWER);

                    if power != 0 {
                        type_ = self.battle_system_get_item_data(held_item, ITEM_PARAM_NATURAL_GIFT_TYPE);
                    } else {
                        type_ = TYPE_NORMAL;
                    }
                }
            }

            MOVE_JUDGMENT => {
                if ability != ABILITY_KLUTZ && embargo_turns == 0 {
                    power = 0;
                    type_ = judgment_type(self.battle_system_get_item_data(held_item, ITEM_PARAM_HOLD_EFFECT));
                }
            }

            MOVE_HIDDEN_POWER => {
                let iv = |s: i32| ivs[s as usize] as i32;
                power = ((iv(STAT_HP) & 2) >> 1)
                    | (iv(STAT_ATTACK) & 2)
                    | ((iv(STAT_DEFENSE) & 2) << 1)
                    | ((iv(STAT_SPEED) & 2) << 2)
                    | ((iv(STAT_SPECIAL_ATTACK) & 2) << 3)
                    | ((iv(STAT_SPECIAL_DEFENSE) & 2) << 4);
                type_ = (iv(STAT_HP) & 1)
                    | ((iv(STAT_ATTACK) & 1) << 1)
                    | ((iv(STAT_DEFENSE) & 1) << 2)
                    | ((iv(STAT_SPEED) & 1) << 3)
                    | ((iv(STAT_SPECIAL_ATTACK) & 1) << 4)
                    | ((iv(STAT_SPECIAL_DEFENSE) & 1) << 5);

                power = power * 40 / 63 + 30;
                type_ = (type_ * 15 / 63) + 1;

                if type_ >= TYPE_MYSTERY {
                    type_ += 1;
                }
            }

            MOVE_GYRO_BALL => {
                // u32 arithmetic
                let def_speed = self.ctx.mon_speed_values[defender as usize];
                let att_speed = self.ctx.mon_speed_values[attacker as usize];
                if att_speed == 0 {
                    self.unsupported("TrainerAI_CalcDamage: Gyro Ball with an attacker speed of 0 (division by zero)");
                }
                power = 1u32.wrapping_add(25u32.wrapping_mul(def_speed) / att_speed) as i32;

                if power > 150 {
                    power = 150;
                }

                type_ = TYPE_NORMAL; // default to the base move type
            }

            MOVE_DRAGON_RAGE => {
                damage = 40;
            }

            MOVE_SEISMIC_TOSS | MOVE_NIGHT_SHADE => {
                damage = self.ctx.battle_mons[attacker as usize].level as i32;
            }

            MOVE_PSYWAVE => {
                let level = self.ctx.battle_mons[attacker as usize].level as i32;
                damage = level * (self.rand_next("TrainerAI_CalcDamage") as i32 % 11 + 5) / 10;
            }

            MOVE_RETURN => {
                power = self.ctx.battle_mons[attacker as usize].friendship as i32 * 10 / 25;
                type_ = TYPE_NORMAL;
            }

            MOVE_FRUSTRATION => {
                power = (255 - self.ctx.battle_mons[attacker as usize].friendship as i32) * 10 / 25;
                type_ = TYPE_NORMAL;
            }

            MOVE_MAGNITUDE => {
                // Simulate a Magnitude roll
                power = self.rand_next("TrainerAI_CalcDamage") as i32 % 100;

                power = if power < 5 {
                    10
                } else if power < 15 {
                    30
                } else if power < 35 {
                    50
                } else if power < 65 {
                    70
                } else if power < 85 {
                    90
                } else if power < 95 {
                    110
                } else {
                    150
                };

                type_ = TYPE_NORMAL;
            }

            MOVE_SONIC_BOOM => {
                damage = 20;
            }

            MOVE_LOW_KICK | MOVE_GRASS_KNOT => {
                let weight = self.ctx.battle_mons[defender as usize].weight;
                let mut i = 0;
                while S_WEIGHT_TO_POWER[i][0] != 0xFFFF {
                    if S_WEIGHT_TO_POWER[i][0] as i32 >= weight {
                        break;
                    }
                    i += 1;
                }

                if S_WEIGHT_TO_POWER[i][0] != 0xFFFF {
                    power = S_WEIGHT_TO_POWER[i][1] as i32;
                } else {
                    power = 120;
                }
                // type stays 0 (TYPE_NORMAL)
            }

            _ => {
                // Move has no special calculation logic; default to the basic calc
                power = 0;
                type_ = TYPE_NORMAL;
            }
        }

        if damage == 0 {
            let side_conditions = self.ctx.side_conditions_mask[defending_side];
            let field_conditions = self.ctx.field_conditions_mask;
            damage = self.battle_system_calc_move_damage(move_ as i32, side_conditions, field_conditions, power as u16, type_ as u8, attacker as u8, defender, 1);
        } else {
            self.ctx.battle_status_mask |= u::SYSCTL_IGNORE_TYPE_CHECKS;
        }

        damage = self.battle_system_apply_type_chart(move_ as i32, type_, attacker, defender as i32, damage, &mut effectiveness_flags);
        self.ctx.battle_status_mask &= !u::SYSCTL_IGNORE_TYPE_CHECKS;

        if effectiveness_flags & u::MOVE_STATUS_IMMUNE != 0 {
            damage = 0;
        } else {
            damage = self.battle_system_divide(damage.wrapping_mul(variance as i32), 100);
        }

        damage
    }

    /// `TrainerAI_MoveType` (trainer_ai.c:3127).
    pub(crate) fn trainer_ai_move_type(&mut self, battler: i32, move_: i32) -> i32 {
        let mut result: Option<i32> = None;

        match move_ {
            MOVE_NATURAL_GIFT => {
                result = Some(self.battler_natural_gift_type(battler));
            }

            MOVE_JUDGMENT => {
                result = Some(judgment_type(self.battler_held_item_effect(battler)));
            }

            MOVE_HIDDEN_POWER => {
                let m = &self.ctx.battle_mons[battler as usize];
                let mut r = (m.hp_iv() & 1)
                    | ((m.attack_iv() & 1) << 1)
                    | ((m.defense_iv() & 1) << 2)
                    | ((m.speed_iv() & 1) << 3)
                    | ((m.sp_attack_iv() & 1) << 4)
                    | ((m.sp_defense_iv() & 1) << 5);
                let mut r = (r as i32 * 15 / 63) + 1;

                if r >= TYPE_MYSTERY {
                    r += 1;
                }
                result = Some(r);
            }

            MOVE_WEATHER_BALL => {
                // NO_CLOUD_NINE
                if self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_CLOUD_NINE) == 0
                    && self.battle_system_count_ability(COUNT_ALIVE_BATTLERS, 0, ABILITY_AIR_LOCK) == 0
                    && self.ctx.field_conditions_mask & u::FIELD_CONDITION_WEATHER != 0
                {
                    let mask = self.ctx.field_conditions_mask;
                    if mask & u::FIELD_CONDITION_RAINING != 0 {
                        result = Some(TYPE_WATER);
                    }

                    if mask & u::FIELD_CONDITION_SANDSTORM != 0 {
                        result = Some(TYPE_ROCK);
                    }

                    if mask & u::FIELD_CONDITION_SUNNY != 0 {
                        result = Some(TYPE_FIRE);
                    }

                    if mask & u::FIELD_CONDITION_HAILING != 0 {
                        result = Some(TYPE_ICE);
                    }
                }
            }

            _ => {
                result = Some(TYPE_NORMAL);
            }
        }

        match result {
            Some(r) => r,
            // `result` is uninitialised: in the compiled code it is the caller's r5, which every
            // caller holds the BattleContext address in (the BattleSystem address in
            // AICmd_IfMoveEffectivenessEquals and AI_HasSuperEffectiveMove); its low byte would
            // be the move type, and the port does not know the heap address.
            None => self.unsupported("TrainerAI_MoveType: Weather Ball without weather (an uninitialised type)"),
        }
    }

    /// `AI_PerishSongKO` (trainer_ai.c:3263).
    pub(crate) fn ai_perish_song_ko(&mut self, battler: i32) -> bool {
        let b = battler as usize;
        if self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_PERISH_SONG != 0
            && self.ctx.battle_mons[b].move_effects_data.perish_song_turns() == 0
        {
            self.ctx.ai_switched_party_slot[b] = 6;
            return true;
        }

        false
    }

    /// `AI_CannotDamageWonderGuard` (trainer_ai.c:3286).
    pub(crate) fn ai_cannot_damage_wonder_guard(&mut self, battler: i32) -> bool {
        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
            return false;
        }

        let opp = battler ^ 1;
        if self.ctx.battle_mons[opp as usize].ability as i32 == ABILITY_WONDER_GUARD {
            // Check if we have a super-effective move against the opponent
            for i in 0..LEARNED_MOVES_MAX as usize {
                let mv = self.ctx.battle_mons[battler as usize].moves[i];
                let move_type = self.trainer_ai_move_type(battler, mv as i32);

                if mv != 0 {
                    let mut effectiveness = 0u32;
                    self.battle_system_apply_type_chart(mv as i32, move_type, battler, opp, 0, &mut effectiveness);

                    if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                        return false;
                    }
                }
            }

            // If we don't, check if any of our party members have a super-effective move
            for i in 0..self.battle_system_get_party_count(battler) {
                if self.ai_party_mon_alive(battler, i) && i != self.ctx.selected_party_slot[battler as usize] as i32 {
                    for j in 0..LEARNED_MOVES_MAX {
                        let mv = self.party_mon_get(battler, i, MON_DATA_MOVE1 + j) as u16;
                        let move_type = self.ai_party_move_type(battler, i, mv as i32);

                        if mv != 0 {
                            let effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, move_type, opp);

                            // If this party member has a super-effective move, switch 2/3 of the time
                            if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 && self.rand_next("AI_CannotDamageWonderGuard") % 3 < 2 {
                                self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                                return true;
                            }
                        }
                    }
                }
            }
        }

        false
    }

    /// The bench check of the AI's switching routines (`AI_OnlyIneffectiveMoves` and friends).
    fn ai_bench_mon(&self, battler: i32, i: i32, ai_slot1: u8, ai_slot2: u8) -> bool {
        self.ai_party_mon_alive(battler, i)
            && i != self.ctx.selected_party_slot[ai_slot1 as usize] as i32
            && i != self.ctx.selected_party_slot[ai_slot2 as usize] as i32
            && i != self.ctx.ai_switched_party_slot[ai_slot1 as usize] as i32
            && i != self.ctx.ai_switched_party_slot[ai_slot2 as usize] as i32
    }

    /// `aiSlot2` of the AI's switching routines.
    fn ai_slot2(&self, battler: i32) -> u8 {
        let battle_type = self.battle_system_get_battle_type();
        if battle_type & u::BATTLE_TYPE_TAG != 0 || battle_type & u::BATTLE_TYPE_2vs2 != 0 {
            battler as u8
        } else {
            self.battle_system_get_partner(battler) as u8
        }
    }

    /// `AI_OnlyIneffectiveMoves` (trainer_ai.c:3361).
    pub(crate) fn ai_only_ineffective_moves(&mut self, battler: i32) -> bool {
        // "Player" consts here refer to the AI's perspective.
        let defender1: u8 = BATTLER_PLAYER_1 as u8;
        let defender2: u8 = if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES != 0 {
            BATTLER_PLAYER_2 as u8
        } else {
            BATTLER_PLAYER_1 as u8
        };

        // Check all of this mon's attacking moves for immunities. If any of our moves can deal damage to
        // either of the opponents' battlers, do not switch.
        let mut num_moves = 0;
        for i in 0..LEARNED_MOVES_MAX as usize {
            let mv = self.ctx.battle_mons[battler as usize].moves[i];
            let type_ = self.trainer_ai_move_type(battler, mv as i32);

            if mv != 0 && self.ai_move_data(mv as i32).power != 0 {
                num_moves += 1;

                let mut effectiveness = 0u32;
                if self.ctx.battle_mons[defender1 as usize].cur_hp != 0 {
                    self.battle_system_apply_type_chart(mv as i32, type_, battler, defender1 as i32, 0, &mut effectiveness);
                }

                if effectiveness & u::MOVE_STATUS_INEFFECTIVE == 0 {
                    return false;
                }

                let mut effectiveness = 0u32;
                if self.ctx.battle_mons[defender2 as usize].cur_hp != 0 {
                    self.battle_system_apply_type_chart(mv as i32, type_, battler, defender2 as i32, 0, &mut effectiveness);
                }

                if effectiveness & u::MOVE_STATUS_INEFFECTIVE == 0 {
                    return false;
                }
            }
        }

        // If we have more than 1 attacking move, do not switch.
        if num_moves < 2 {
            return false;
        }

        let ai_slot1 = battler as u8;
        let ai_slot2 = self.ai_slot2(battler);

        let start = 0;
        let end = self.battle_system_get_party_count(battler);

        // Bench Pokemon with a damaging move super-effective against either of the player's
        // active Pokemon: switch to it 66% of the time.
        for i in start..end {
            if self.ai_bench_mon(battler, i, ai_slot1, ai_slot2) {
                for j in 0..LEARNED_MOVES_MAX {
                    let mv = self.party_mon_get(battler, i, MON_DATA_MOVE1 + j) as u16;
                    let type_ = self.ai_party_move_type(battler, i, mv as i32);

                    if mv != 0 && self.ai_move_data(mv as i32).power != 0 {
                        let mut effectiveness = 0u32;
                        if self.ctx.battle_mons[defender1 as usize].cur_hp != 0 {
                            effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, type_, defender1 as i32);
                        }

                        if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 && self.rand_next("AI_OnlyIneffectiveMoves") % 3 < 2 {
                            self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                            return true;
                        }

                        let mut effectiveness = 0u32;
                        if self.ctx.battle_mons[defender2 as usize].cur_hp != 0 {
                            effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, type_, defender2 as i32);
                        }

                        if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 && self.rand_next("AI_OnlyIneffectiveMoves") % 3 < 2 {
                            self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                            return true;
                        }
                    }
                }
            }
        }

        // Bench Pokemon with a damaging move normally effective against either of the player's
        // active Pokemon: switch to it 50% of the time.
        for i in start..end {
            if self.ai_bench_mon(battler, i, ai_slot1, ai_slot2) {
                for j in 0..LEARNED_MOVES_MAX {
                    let mv = self.party_mon_get(battler, i, MON_DATA_MOVE1 + j) as u16;
                    let type_ = self.ai_party_move_type(battler, i, mv as i32);

                    if mv != 0 && self.ai_move_data(mv as i32).power != 0 {
                        let mut effectiveness = 0u32;
                        if self.ctx.battle_mons[defender1 as usize].cur_hp != 0 {
                            effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, type_, defender1 as i32);
                        }

                        if effectiveness == 0 && self.rand_next("AI_OnlyIneffectiveMoves") % 2 == 0 {
                            self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                            return true;
                        }

                        let mut effectiveness = 0u32;
                        if self.ctx.battle_mons[defender2 as usize].cur_hp != 0 {
                            effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, type_, defender2 as i32);
                        }

                        if effectiveness == 0 && self.rand_next("AI_OnlyIneffectiveMoves") % 2 == 0 {
                            self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    /// One defender's check in `AI_HasSuperEffectiveMove`: true to return TRUE.
    fn ai_super_effective_on(&mut self, battler: i32, defender: u8, flag: bool) -> bool {
        if self.ctx.battlers_switching_mask as u32 & flag_index(defender as i32) == 0 {
            for i in 0..LEARNED_MOVES_MAX as usize {
                let mv = self.ctx.battle_mons[battler as usize].moves[i];
                let type_ = self.trainer_ai_move_type(battler, mv as i32);

                if mv != 0 {
                    let mut effectiveness = 0u32;
                    self.battle_system_apply_type_chart(mv as i32, type_, battler, defender as i32, 0, &mut effectiveness);

                    // If the defending mon is weak to our move, return TRUE 90-100% of the time.
                    if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0 {
                        if flag {
                            return true;
                        } else if self.rand_next("AI_HasSuperEffectiveMove") % 10 != 0 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// `AI_HasSuperEffectiveMove` (trainer_ai.c:3560).
    pub(crate) fn ai_has_super_effective_move(&mut self, battler: i32, flag: bool) -> bool {
        // Look at the slot directly across from us on the opposite side.
        let opposite_slot = self.battle_system_get_battler_type(battler) ^ 1;
        let mut defender = self.battle_system_get_battler_of_type(opposite_slot as i32) as u8;

        if self.ai_super_effective_on(battler, defender, flag) {
            return true;
        }

        // Check the defender's partner the same way as above.
        if self.battle_system_get_battle_type() & u::BATTLE_TYPE_DOUBLES == 0 {
            return false;
        }
        defender = self.battle_system_get_partner(defender as i32) as u8;

        if self.ai_super_effective_on(battler, defender, flag) {
            return true;
        }

        false
    }

    /// `AI_HasAbsorbAbilityInParty` (trainer_ai.c:3640).
    pub(crate) fn ai_has_absorb_ability_in_party(&mut self, battler: i32) -> bool {
        // If we have a super-effective move against either opponent, do not switch ~33% of the time.
        if self.ai_has_super_effective_move(battler, true) && self.rand_next("AI_HasAbsorbAbilityInParty") % 3 != 0 {
            return false;
        }

        let move_hit = self.ctx.move_hit[battler as usize];

        // If we have not been hit by a move by this battler, do not switch.
        if move_hit as i32 == MOVE_NONE {
            return false;
        }

        // If the last move that hit us does not deal damage, do not switch.
        if self.ai_move_data(move_hit as i32).power == 0 {
            return false;
        }

        let move_type = self.ai_move_data(move_hit as i32).type_ as i32;
        let check_ability: u8 = if move_type == TYPE_FIRE {
            ABILITY_FLASH_FIRE as u8
        } else if move_type == TYPE_WATER {
            ABILITY_WATER_ABSORB as u8
        } else if move_type == TYPE_ELECTRIC {
            ABILITY_VOLT_ABSORB as u8
        } else {
            return false; // (sic) ABILITY_NONE
        };

        // If our ability absorbs the type of the last move that hit us, do not switch.
        if self.battler_ability(battler) == check_ability {
            return false;
        }

        let ai_slot1 = battler as u8;
        let ai_slot2 = self.ai_slot2(battler);

        let start = 0;
        let end = self.battle_system_get_party_count(battler);

        // Check each Pokemon on the bench for one which has an ability that absorbs
        // the last move that was used.
        for i in start..end {
            if self.ai_bench_mon(battler, i, ai_slot1, ai_slot2) {
                let ability = self.party_mon_get(battler, i, MON_DATA_ABILITY) as u8;

                // Switch to a matching Pokemon 50% of the time.
                if check_ability == ability && self.rand_next("AI_HasAbsorbAbilityInParty") & 1 != 0 {
                    self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                    return true;
                }
            }
        }

        false
    }

    /// `AI_HasPartyMemberWithSuperEffectiveMove` (trainer_ai.c:3727).
    pub(crate) fn ai_has_party_member_with_super_effective_move(&mut self, battler: i32, check_effectiveness: u32, rand: u8) -> bool {
        let b = battler as usize;
        if self.ctx.move_hit[b] as i32 == MOVE_NONE || self.ctx.move_hit_battler[b] as i32 == BATTLER_NONE {
            return false;
        }

        // If the last move that hit us is a status move, do not switch.
        if self.ai_move_data(self.ctx.move_hit[b] as i32).power == 0 {
            return false;
        }

        let ai_slot1 = battler as u8;
        let ai_slot2 = self.ai_slot2(battler);

        let start = 0;
        let end = self.battle_system_get_party_count(battler);

        for i in start..end {
            if self.ai_bench_mon(battler, i, ai_slot1, ai_slot2) {
                let mut effectiveness = 0u32;
                let hit_battler = self.ctx.move_hit_battler[b] as i32;
                let move_hit = self.ctx.move_hit[b] as i32;
                let move_type = self.trainer_ai_move_type(hit_battler, move_hit);

                let attacker_ability = self.battler_ability(hit_battler) as i32;
                let mon_ability = self.party_mon_get(battler, i, MON_DATA_ABILITY) as i32;
                let mon_item = self.party_mon_get(battler, i, MON_DATA_HELD_ITEM) as u16;
                let mon_item_effect = self.battle_system_get_item_data(mon_item, ITEM_PARAM_HOLD_EFFECT);
                let t1 = self.party_mon_get(battler, i, MON_DATA_TYPE_1) as i32;
                let t2 = self.party_mon_get(battler, i, MON_DATA_TYPE_2) as i32;
                self.battle_system_calc_effectiveness(move_hit, move_type, attacker_ability, mon_ability, mon_item_effect, t1, t2, &mut effectiveness);

                if effectiveness & check_effectiveness != 0 {
                    for j in 0..LEARNED_MOVES_MAX {
                        let mv = self.party_mon_get(battler, i, MON_DATA_MOVE1 + j) as u16;
                        let move_type = self.ai_party_move_type(battler, i, mv as i32);

                        if mv != 0 {
                            let effectiveness = self.ai_party_move_effectiveness(battler, i, mv as i32, move_type, hit_battler);

                            if effectiveness & u::MOVE_STATUS_SUPER_EFFECTIVE != 0
                                && self.rand_next("AI_HasPartyMemberWithSuperEffectiveMove") as i32 % rand as i32 == 0
                            {
                                self.ctx.ai_switched_party_slot[b] = i as u8;
                                return true;
                            }
                        }
                    }
                }
            }
        }

        false
    }

    /// `AI_IsAsleepWithNaturalCure` (trainer_ai.c:3817).
    pub(crate) fn ai_is_asleep_with_natural_cure(&mut self, battler: i32) -> bool {
        let b = battler as usize;
        // Don't switch if we aren't asleep, don't have Natural Cure, or are below 50% HP.
        // (curHP < maxHP / 2: int against u32, an unsigned comparison)
        if self.ctx.battle_mons[b].status & u::MON_CONDITION_SLEEP == 0
            || self.battler_ability(battler) as i32 != ABILITY_NATURAL_CURE
            || (self.ctx.battle_mons[b].cur_hp as u32) < (self.ctx.battle_mons[b].max_hp / 2)
        {
            return false;
        }

        // Check for the move that last hit you; i.e., don't switch on your first turn.
        // Switch 50% of the time, and use post-KO switch logic.
        if self.ctx.move_hit[b] as i32 == MOVE_NONE && self.rand_next("AI_IsAsleepWithNaturalCure") & 1 != 0 {
            self.ctx.ai_switched_party_slot[b] = 6;
            return true;
        }

        // If the last move that hit you is a status move, switch 50% of the time, following
        // post-KO switch logic.
        if self.ai_move_data(self.ctx.move_hit[b] as i32).power == 0 && self.rand_next("AI_IsAsleepWithNaturalCure") & 1 != 0 {
            self.ctx.ai_switched_party_slot[b] = 6;
            return true;
        }

        // If we have a party member with an immunity to the last move that also has a super-effective
        // move, switch 50% of the time.
        if self.ai_has_party_member_with_super_effective_move(battler, u::MOVE_STATUS_INEFFECTIVE, 1) {
            return true;
        }

        // If we have a party member with a resistance to the last move that also has a super-effective
        // move, switch 50% of the time.
        if self.ai_has_party_member_with_super_effective_move(battler, u::MOVE_STATUS_NOT_VERY_EFFECTIVE, 1) {
            return true;
        }

        // Randomly switch 50% of the time, following post-KO switch logic.
        if self.rand_next("AI_IsAsleepWithNaturalCure") & 1 != 0 {
            self.ctx.ai_switched_party_slot[b] = 6;
            return true;
        }

        false
    }

    /// `AI_IsHeavilyStatBoosted` (trainer_ai.c:3872).
    pub(crate) fn ai_is_heavily_stat_boosted(&mut self, battler: i32) -> bool {
        let mut num_boosts: u8 = 0;

        for stat in BATTLE_STAT_HP..BATTLE_STAT_MAX {
            let boost = self.ctx.battle_mons[battler as usize].stat_boosts[stat as usize] as i32;
            if boost > 6 {
                num_boosts = num_boosts.wrapping_add((boost - 6) as u8);
            }
        }

        num_boosts >= 4
    }

    /// `TrainerAI_ShouldSwitch` (trainer_ai.c:3894).
    pub(crate) fn trainer_ai_should_switch(&mut self, battler: i32) -> bool {
        let b = battler as usize;

        // Don't try to make illegal switches
        if self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_TRAPPED != 0
            || self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_INGRAIN != 0
            || self.battle_system_count_ability(COUNT_ALL_BATTLERS_THEIR_SIDE, battler, ABILITY_SHADOW_TAG) != 0
            || self.battle_system_count_ability(COUNT_ALL_BATTLERS_THEIR_SIDE, battler, ABILITY_ARENA_TRAP) != 0
            || (self.battle_system_count_ability(COUNT_ALL_BATTLERS_EXCEPT_ME, battler, ABILITY_MAGNET_PULL) != 0
                && self.ai_mon_has_type(battler, TYPE_STEEL))
        {
            return false;
        }

        let mut alive_party_mons = 0;
        let ai_slot1 = battler as u8;
        let ai_slot2 = self.ai_slot2(battler);

        // Check for living party members (obviously, do not try to switch if there are none).
        let start = 0;
        let end = self.battle_system_get_party_count(battler);
        for i in start..end {
            if self.ai_bench_mon(battler, i, ai_slot1, ai_slot2) {
                alive_party_mons += 1;
            }
        }

        if alive_party_mons != 0 {
            if self.ai_perish_song_ko(battler) {
                return true;
            }

            if self.ai_cannot_damage_wonder_guard(battler) {
                return true;
            }

            if self.ai_only_ineffective_moves(battler) {
                return true;
            }

            if self.ai_has_absorb_ability_in_party(battler) {
                return true;
            }

            if self.ai_is_asleep_with_natural_cure(battler) {
                return true;
            }

            // Do not switch if we have a super-effective move.
            if self.ai_has_super_effective_move(battler, false) {
                return false;
            }

            // Never switch if the active battler has 4+ positive stat stages.
            if self.ai_is_heavily_stat_boosted(battler) {
                return false;
            }

            if self.ai_has_party_member_with_super_effective_move(battler, 0x8, 2) {
                return true;
            }

            if self.ai_has_party_member_with_super_effective_move(battler, 0x4, 3) {
                return true;
            }
        }

        false
    }

    /// `TrainerAI_PickCommand` (trainer_ai.c:3989).
    pub fn trainer_ai_pick_command(&mut self, battler: i32) -> i32 {
        let battle_type = self.battle_system_get_battle_type();

        if battle_type & u::BATTLE_TYPE_TRAINER != 0 || self.battle_system_get_battler_side(battler) as i32 == BATTLE_SIDE_PLAYER {
            if self.trainer_ai_should_switch(battler) {
                // If this is a switch which should use the post-KO switch logic, then do so.
                // If there is no valid battler, pick the first one in party order.
                if self.ctx.ai_switched_party_slot[battler as usize] == 6 {
                    let mut i = self.battle_ai_post_ko_switch_in(battler);
                    if i == 6 {
                        let battler1 = battler as u8;
                        let battler2: u8 = if battle_type & u::BATTLE_TYPE_TAG != 0 || battle_type & u::BATTLE_TYPE_2vs2 != 0 {
                            battler1
                        } else {
                            self.battle_system_get_partner(battler) as u8
                        };

                        let end = self.battle_system_get_party_count(battler);
                        i = 0;
                        while i < end {
                            if self.party_mon_get(battler, i, MON_DATA_HP) != 0
                                && i != self.ctx.selected_party_slot[battler1 as usize] as i32
                                && i != self.ctx.selected_party_slot[battler2 as usize] as i32
                                && i != self.ctx.ai_switched_party_slot[battler1 as usize] as i32
                                && i != self.ctx.ai_switched_party_slot[battler2 as usize] as i32
                            {
                                break;
                            }
                            i += 1;
                        }
                    }

                    self.ctx.ai_switched_party_slot[battler as usize] = i as u8;
                }

                return PLAYER_INPUT_PARTY;
            }

            // Check if the AI determines that it should use an item
            if self.trainer_ai_should_use_item(battler) {
                return PLAYER_INPUT_ITEM;
            }
        }

        PLAYER_INPUT_FIGHT
    }

    /// `TrainerAI_ShouldUseItem` (trainer_ai.c:4056).
    pub(crate) fn trainer_ai_should_use_item(&mut self, battler: i32) -> bool {
        let mut alive_mons: u8 = 0;
        let mut result = false;
        let b = battler as usize;
        let side = (battler >> 1) as usize;
        self.ctx.ai_context.used_item_condition[side] = 0;

        // Don't let the AI partners ever use items in battle against trainers.
        if (self.bs.battle_type & u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER) == u::BATTLE_TYPE_TRAINER_WITH_AI_PARTNER
            && self.battle_system_get_battler_type(battler) as i32 == BATTLER_TYPE_PLAYER_SIDE_SLOT_2
        {
            return result;
        }

        // Don't try to use items if it's illegal to do so.
        if self.ctx.battle_mons[b].move_effects_mask & u::MOVE_EFFECT_EMBARGO != 0 {
            return result;
        }

        // Party_GetCurrentCount(party)
        let count = self.battle_system_get_party(battler).count;
        for i in 0..count {
            if self.ai_party_mon_alive(battler, i) {
                alive_mons = alive_mons.wrapping_add(1);
            }
        }

        // HeartGold/SoulSilver (ov10_022206B0): the slot gate has no `+ 1`, and the first item
        // used ends the search.
        let hgss = self.engine.rom.game.hgss();
        let gate = if hgss { 0 } else { 1 };
        for i in 0..MAX_TRAINER_ITEMS {
            if i == 0 || alive_mons as i32 <= self.ctx.ai_context.trainer_item_counts[side] as i32 - i + gate {
                let item = self.ctx.ai_context.trainer_items[side][i as usize];

                if item as i32 == ITEM_NONE {
                    continue;
                }

                let cur_hp = self.ctx.battle_mons[b].cur_hp;
                let max_hp = self.ctx.battle_mons[b].max_hp;
                let status = self.ctx.battle_mons[b].status;

                if item as i32 == ITEM_FULL_RESTORE {
                    // int against u32: unsigned comparisons
                    if (cur_hp as u32) < (max_hp / 4) && cur_hp != 0 {
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_FULL_RESTORE as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HP_RESTORE) != 0 {
                    let hp_restore = self.battle_system_get_item_data(item, ITEM_PARAM_HP_RESTORED) as u8;

                    // Use an HP restore item if the battler is at less than 1/4 HP or if the full HP restore
                    // value of the item would be used.
                    if hp_restore != 0 {
                        if cur_hp != 0 && ((cur_hp as u32) < (max_hp / 4) || max_hp.wrapping_sub(cur_hp as u32) > hp_restore as u32) {
                            self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_HP as u8;
                            result = true;
                        }
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_SLEEP) != 0 {
                    if status & u::MON_CONDITION_SLEEP != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(5) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_POISON) != 0 {
                    if status & u::MON_CONDITION_POISON != 0 || status & u::MON_CONDITION_TOXIC != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(4) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_BURN) != 0 {
                    if status & u::MON_CONDITION_BURN != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(3) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_FREEZE) != 0 {
                    if status & u::MON_CONDITION_FREEZE != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(2) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_PARALYSIS) != 0 {
                    if status & u::MON_CONDITION_PARALYSIS != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(1) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                } else if self.battle_system_get_item_data(item, ITEM_PARAM_HEAL_CONFUSION) != 0 {
                    if self.ctx.battle_mons[b].status_volatile & u::VOLATILE_CONDITION_CONFUSION != 0 {
                        self.ctx.ai_context.used_item_condition[side] |= flag_index(0) as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_RECOVER_STATUS as u8;
                        result = true;
                    }
                    // Don't try to use any of these until after the first turn that a mon is in play.
                } else if self.ctx.battle_mons[b].move_effects_data.fake_out_turn_number.wrapping_sub(self.ctx.total_turns) >= 0 {
                    if self.battle_system_get_item_data(item, ITEM_PARAM_ATK_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_ATTACK as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_DEF_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_DEFENSE as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_SPATK_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_SP_ATTACK as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_SPDEF_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_SP_DEFENSE as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_SPEED_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_SPEED as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_ACC_STAGES) != 0 {
                        self.ctx.ai_context.used_item_condition[side] = BATTLE_STAT_ACCURACY as u8;
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_STAT_BOOSTER as u8;
                        result = true;
                    } else if self.battle_system_get_item_data(item, ITEM_PARAM_GUARD_SPEC) != 0
                        && self.ctx.side_conditions_mask[1] & u::SIDE_CONDITION_MIST == 0
                    {
                        self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_GUARD_SPEC as u8;
                        result = true;
                    }
                } else {
                    // Unrecognized item type
                    self.ctx.ai_context.used_item_type[side] = ITEM_AI_CATEGORY_MAX as u8;
                }

                // (sic) once TRUE, every later item that passes the count check is marked used too
                if result == true {
                    self.ctx.ai_context.used_item[side] = item;
                    self.ctx.ai_context.trainer_items[side][i as usize] = 0;
                    if hgss {
                        break;
                    }
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_tables() {
        assert_eq!(effect_index(&S_NO_DAMAGE_CALC_MOVE_EFFECTS, BATTLE_EFFECT_SPIT_UP), 7);
        assert_eq!(S_NO_DAMAGE_CALC_MOVE_EFFECTS[effect_index(&S_NO_DAMAGE_CALC_MOVE_EFFECTS, -5)], 0xFFFF);
        assert_eq!(S_ALT_POWER_MOVE_EFFECTS[effect_index(&S_ALT_POWER_MOVE_EFFECTS, BATTLE_EFFECT_NATURAL_GIFT)], BATTLE_EFFECT_NATURAL_GIFT);
    }

    #[test]
    fn effectiveness_buckets() {
        assert_eq!(ai_effectiveness(120, 0), u::TYPE_MULTI_DOUBLE_DAMAGE);
        assert_eq!(ai_effectiveness(240, 0), u::TYPE_MULTI_QUADRUPLE_DAMAGE);
        assert_eq!(ai_effectiveness(30, 0), u::TYPE_MULTI_HALF_DAMAGE);
        assert_eq!(ai_effectiveness(15, 0), u::TYPE_MULTI_QUARTER_DAMAGE);
        assert_eq!(ai_effectiveness(80, 0), 80);
        assert_eq!(ai_effectiveness(120, u::MOVE_STATUS_IMMUNE), u::TYPE_MULTI_IMMUNE);
        assert_eq!(judgment_type(HOLD_EFFECT_ARCEUS_STEEL), TYPE_STEEL);
        assert_eq!(judgment_type(0), TYPE_NORMAL);
    }
}
