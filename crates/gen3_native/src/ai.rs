//! The trainer AI: `battle_ai_script_commands.c` (the AI script interpreter, its setup, the move
//! choice, every AI script command and the AI's battle history), ported from the decomp.
//!
//! The AI scripts are read from ROM (`gBattleAI_ScriptsTable`); `gAIScriptPtr` and `sBattler_AI`
//! are read and written in memory by symbol. stp's file has no behaviour change from pret's
//! (`BUGFIX` and `UBFIX` are not defined in either build).
//!
//! FireRed: the script pointer is the static `sAIScriptPtr`, and the AI user is `gBattlerAttacker`
//! (FireRed has no `sBattler_AI`; `BattleAI_SetupAIData` writes `gBattlerAttacker`). Its battle
//! history is per side (`usedMoves[2][8]`, `abilities[2]`, `itemEffects[2]`), never cleared on a
//! switch or a faint. FireRed's AI runs only for the enemy side (`OpponentHandleChooseMove`).

#![allow(clippy::all)]

use crate::consts::emerald as em;
use crate::consts::firered as fr;
use crate::prelude::*;

const AI_ACTION_DONE: u8 = 1 << 0;
const AI_ACTION_FLEE: u8 = 1 << 1;
const AI_ACTION_WATCH: u8 = 1 << 2;
const AI_ACTION_DO_NOT_ATTACK: u8 = 1 << 3;

// AI states.
const AI_STATE_SETTING_UP: u8 = 0;
const AI_STATE_PROCESSING: u8 = 1;
const AI_STATE_FINISHED_PROCESSING: u8 = 2;
const AI_STATE_DO_NOT_PROCESS: u8 = 3;

const IGNORED_MOVES_END: u16 = 0xFFFF;

const AI_FILE: &str = "battle_ai_script_commands.o";

impl<'e> Battle<'e> {
    // --- Helpers (this file's globals and macros) ------------------------------------------------

    /// The address of the AI script pointer: `gAIScriptPtr` (Emerald), the static `sAIScriptPtr`
    /// (FireRed).
    #[inline]
    fn ai_ptr_addr(&self) -> u32 {
        if self.firered() { self.sym_addr_in("sAIScriptPtr", AI_FILE) } else { self.sym_addr("gAIScriptPtr") }
    }

    /// `gAIScriptPtr` (FireRed: `sAIScriptPtr`).
    #[inline]
    pub(crate) fn ai_ptr(&self) -> u32 {
        self.r32(self.ai_ptr_addr())
    }

    #[inline]
    pub(crate) fn set_ai_ptr(&mut self, a: u32) {
        let g = self.ai_ptr_addr();
        self.w32(g, a)
    }

    /// `gAIScriptPtr += n`.
    #[inline]
    fn ai_adv(&mut self, n: u32) {
        let a = self.ai_ptr();
        self.set_ai_ptr(a.wrapping_add(n))
    }

    /// `gAIScriptPtr[i]`.
    #[inline]
    fn ai_b(&self, i: u32) -> u8 {
        self.r8(self.ai_ptr().wrapping_add(i))
    }

    /// `T1_READ_16(gAIScriptPtr + i)`.
    #[inline]
    fn ai_h(&self, i: u32) -> u16 {
        let a = self.ai_ptr().wrapping_add(i);
        u16::from_le_bytes([self.r8(a), self.r8(a + 1)])
    }

    /// `T1_READ_32` / `T1_READ_PTR(gAIScriptPtr + i)`.
    #[inline]
    fn ai_w(&self, i: u32) -> u32 {
        let a = self.ai_ptr().wrapping_add(i);
        u32::from_le_bytes([self.r8(a), self.r8(a + 1), self.r8(a + 2), self.r8(a + 3)])
    }

    /// `gAIScriptPtr = T1_READ_PTR(gAIScriptPtr + i)`.
    #[inline]
    fn ai_jump(&mut self, i: u32) {
        let a = self.ai_w(i);
        self.set_ai_ptr(a)
    }

    /// `cond ? (gAIScriptPtr = T1_READ_PTR(gAIScriptPtr + at)) : (gAIScriptPtr += len)`.
    #[inline]
    fn ai_branch(&mut self, cond: bool, at: u32, len: u32) {
        if cond {
            self.ai_jump(at)
        } else {
            self.ai_adv(len)
        }
    }

    /// `sBattler_AI` (Emerald); FireRed keeps the AI user in `gBattlerAttacker`.
    fn battler_ai_loc(&self) -> F<u8> {
        if self.firered() {
            return self.battler_attacker();
        }
        F::new(self.sym_addr_in("sBattler_AI", AI_FILE))
    }

    /// `sBattler_AI` (FireRed: `gBattlerAttacker`).
    #[inline]
    pub(crate) fn battler_ai(&self) -> u8 {
        self.get(self.battler_ai_loc())
    }

    /// `AI_THINKING_STRUCT` (`gBattleResources->ai`).
    #[inline]
    pub(crate) fn ai_ts(&self) -> AI_ThinkingStruct {
        self.deref::<AI_ThinkingStruct>(self.battle_resources().ai())
    }

    /// `BATTLE_HISTORY` (`gBattleResources->battleHistory`).
    #[inline]
    pub(crate) fn ai_history(&self) -> BattleHistory {
        self.deref::<BattleHistory>(self.battle_resources().battle_history())
    }

    /// `gBattleResources->AI_ScriptsStack`.
    #[inline]
    fn ai_stack(&self) -> BattleScriptsStack {
        self.deref::<BattleScriptsStack>(self.battle_resources().ai_scripts_stack())
    }

    /// `gBitTable[i]`.
    #[inline]
    pub(crate) fn bit_table(&self, i: u32) -> u32 {
        self.r32(self.sym_addr("gBitTable").wrapping_add(4 * i))
    }

    /// `gAIScriptPtr[1] == AI_USER ? sBattler_AI : gBattlerTarget`.
    #[inline]
    fn ai_user_or_target(&self) -> u8 {
        if self.ai_b(1) as u32 == AI_USER {
            self.battler_ai()
        } else {
            self.get(self.battler_target())
        }
    }

    /// `IS_BATTLER_OF_TYPE(battler, type)`.
    #[inline]
    pub(crate) fn is_battler_of_type(&self, battler: u8, ty: u8) -> bool {
        let m = self.battle_mons(battler as usize);
        self.get(m.type1()) == ty || self.get(m.type2()) == ty
    }

    /// The value of a Thumb `ldrh` from `addr` as the GBA's CPU loads it: an odd address loads
    /// the halfword at `addr & ~1` rotated right by 8 in the 32-bit register (what mGBA does).
    /// `Cmd_if_has_move` reads `*(u16 *)(gAIScriptPtr + 2)` this way and compares the register
    /// with the zero-extended move without masking.
    fn ldrh_register(&self, addr: u32) -> u32 {
        if addr & 1 == 0 {
            self.r16(addr) as u32
        } else {
            (self.r16(addr & !1) as u32).rotate_right(8)
        }
    }

    /// `100 * gBattleMons[battler].hp / gBattleMons[battler].maxHP` as `u32`.
    fn ai_hp_percent(&self, battler: u8, what: &str) -> u32 {
        let m = self.battle_mons(battler as usize);
        let hp = self.get(m.hp()) as i32;
        let max = self.get(m.max_hp()) as i32;
        if max == 0 {
            self.unsupported(format!("division by zero in {what}"));
        }
        (100 * hp / max) as u32
    }

    /// `&party[i]` with `party = GetBattlerSide(battler) == B_SIDE_PLAYER ? gPlayerParty :
    /// gEnemyParty`.
    pub(crate) fn party_mon_addr(&self, player: bool, i: usize) -> u32 {
        if player {
            self.player_party(i).addr
        } else {
            self.enemy_party(i).addr
        }
    }

    // --- Setup and the move choice ---------------------------------------------------------------

    /// `void BattleAI_HandleItemUseBeforeAISetup(u8 defaultScoreMoves)` (battle_ai_script_commands.c:283;
    /// FireRed's has no parameter: FR battle_ai_script_commands.c:262)
    pub fn battle_ai_handle_item_use_before_ai_setup(&mut self, default_score_moves: u8) {
        let data = self.get(self.battle_resources().battle_history());
        let n = BattleHistory::sizeof(self.l);
        for i in 0..n {
            self.w8(data + i, 0);
        }

        // Items are allowed to use in ONLY trainer battles.
        let flags = self.get(self.battle_type_flags());
        let allowed = if self.firered() {
            (flags & BATTLE_TYPE_TRAINER) != 0
                && self.get(self.trainer_battle_opponent_a()) as u32 != TRAINER_SECRET_BASE
                && (flags & (fr::BATTLE_TYPE_TRAINER_TOWER | BATTLE_TYPE_EREADER_TRAINER | BATTLE_TYPE_BATTLE_TOWER | BATTLE_TYPE_SAFARI | BATTLE_TYPE_LINK)) == 0
        } else {
            (flags & BATTLE_TYPE_TRAINER) != 0
            && (flags
                & (BATTLE_TYPE_LINK
                    | BATTLE_TYPE_SAFARI
                    | BATTLE_TYPE_BATTLE_TOWER
                    | BATTLE_TYPE_EREADER_TRAINER
                    | em::BATTLE_TYPE_SECRET_BASE
                    | em::BATTLE_TYPE_FRONTIER
                    | em::BATTLE_TYPE_INGAME_PARTNER
                    | em::BATTLE_TYPE_RECORDED_LINK))
                == 0
        };
        if allowed {
            for i in 0..MAX_TRAINER_ITEMS as usize {
                let opp = self.get(self.trainer_battle_opponent_a()) as usize;
                let item = self.get(self.trainers(opp).items(i));
                if item as u32 != ITEM_NONE {
                    let h = self.ai_history();
                    let no = self.get(h.items_no()) as usize;
                    self.set(h.trainer_items(no), item);
                    self.update(h.items_no(), |x| x.wrapping_add(1));
                }
            }
        }

        self.battle_ai_setup_ai_data(default_score_moves);
    }

    /// `void BattleAI_SetupAIData(u8 defaultScoreMoves)` (battle_ai_script_commands.c:312). FireRed's
    /// (no parameter, FR :289) is [`Battle::fr_battle_ai_setup_ai_data`]; `defaultScoreMoves` is
    /// ignored there.
    pub fn battle_ai_setup_ai_data(&mut self, default_score_moves: u8) {
        if self.firered() {
            return self.fr_battle_ai_setup_ai_data();
        }
        let mut default_score_moves = default_score_moves;
        let data = self.get(self.battle_resources().ai());

        // Clear AI data.
        let n = AI_ThinkingStruct::sizeof(self.l);
        for i in 0..n {
            self.w8(data + i, 0);
        }

        // Conditional score reset, unlike Ruby.
        for i in 0..MAX_MON_MOVES as usize {
            let ts = self.ai_ts();
            if default_score_moves & 1 != 0 {
                self.set(ts.score(i), 100);
            } else {
                self.set(ts.score(i), 0);
            }
            default_score_moves >>= 1;
        }

        let active = self.get(self.active_battler());
        let move_limitations = self.check_move_limitations(active, 0, MOVE_LIMITATIONS_ALL as u8);

        // Ignore moves that aren't possible to use.
        for i in 0..MAX_MON_MOVES as usize {
            let ts = self.ai_ts();
            if self.bit_table(i as u32) & move_limitations as u32 != 0 {
                self.set(ts.score(i), 0);
            }
            let r = self.random("BattleAI_SetupAIData");
            self.set(ts.simulated_rng(i), (100 - (r % 16) as i32) as u8);
        }

        let st = self.ai_stack();
        self.set(st.size(), 0);
        let active = self.get(self.active_battler());
        let loc = self.battler_ai_loc();
        self.set(loc, active);

        let flags = self.get(self.battle_type_flags());
        // Decide a random target battlerId in doubles.
        if flags & BATTLE_TYPE_DOUBLE != 0 {
            let r = self.random("BattleAI_SetupAIData");
            let side = self.get_battler_side(active);
            let t = ((r as u32 & BIT_FLANK) + (side as u32 ^ BIT_SIDE)) as u8;
            self.set(self.battler_target(), t);
            if self.get(self.absent_battler_flags()) as u32 & self.bit_table(t as u32) != 0 {
                self.update(self.battler_target(), |x| x ^ BIT_FLANK as u8);
            }
        }
        // There's only one choice in single battles.
        else {
            let ai = self.battler_ai();
            self.set(self.battler_target(), ai ^ BIT_SIDE as u8);
        }

        // Choose proper trainer ai scripts.
        let ai_flags = if flags & em::BATTLE_TYPE_RECORDED != 0 {
            self.get_ai_scripts_in_recorded_battle()
        } else if flags & BATTLE_TYPE_SAFARI != 0 {
            AI_SCRIPT_SAFARI
        } else if flags & BATTLE_TYPE_ROAMER != 0 {
            AI_SCRIPT_ROAMING
        } else if flags & BATTLE_TYPE_FIRST_BATTLE != 0 {
            AI_SCRIPT_FIRST_BATTLE
        } else if flags & em::BATTLE_TYPE_FACTORY != 0 {
            self.get_ai_scripts_in_battle_factory()
        } else if flags & (em::BATTLE_TYPE_FRONTIER | BATTLE_TYPE_EREADER_TRAINER | em::BATTLE_TYPE_TRAINER_HILL | em::BATTLE_TYPE_SECRET_BASE) != 0 {
            AI_SCRIPT_CHECK_BAD_MOVE | em::AI_SCRIPT_CHECK_VIABILITY | em::AI_SCRIPT_TRY_TO_FAINT
        } else if flags & em::BATTLE_TYPE_TWO_OPPONENTS != 0 {
            let a = self.get(self.trainer_battle_opponent_a()) as usize;
            let b = self.get(self.var::<u16>("gTrainerBattleOpponent_B")) as usize;
            self.get(self.trainers(a).ai_flags()) | self.get(self.trainers(b).ai_flags())
        } else {
            let a = self.get(self.trainer_battle_opponent_a()) as usize;
            self.get(self.trainers(a).ai_flags())
        };
        let ts = self.ai_ts();
        self.set(ts.ai_flags(), ai_flags);

        if flags & BATTLE_TYPE_DOUBLE != 0 {
            self.update(ts.ai_flags(), |x| x | AI_SCRIPT_DOUBLE_BATTLE); // act smart in doubles and don't attack your partner
        }
    }

    /// `void BattleAI_SetupAIData(void)` (FireRed battle_ai_script_commands.c:289)
    fn fr_battle_ai_setup_ai_data(&mut self) {
        let data = self.get(self.battle_resources().ai());

        // Clear AI data.
        let n = AI_ThinkingStruct::sizeof(self.l);
        for i in 0..n {
            self.w8(data + i, 0);
        }

        for i in 0..MAX_MON_MOVES as usize {
            let ts = self.ai_ts();
            self.set(ts.score(i), 100);
        }

        let active = self.get(self.active_battler());
        let move_limitations = self.check_move_limitations(active, 0, 0xFF);

        // Ignore moves that aren't possible to use.
        for i in 0..MAX_MON_MOVES as usize {
            let ts = self.ai_ts();
            if self.bit_table(i as u32) & move_limitations as u32 != 0 {
                self.set(ts.score(i), 0);
            }
            let r = self.random("BattleAI_SetupAIData");
            self.set(ts.simulated_rng(i), (100 - (r % 16) as i32) as u8);
        }

        let st = self.ai_stack();
        self.set(st.size(), 0);
        let active = self.get(self.active_battler());
        self.set(self.battler_attacker(), active);

        let flags = self.get(self.battle_type_flags());
        // Decide a random target battlerId in doubles.
        if flags & BATTLE_TYPE_DOUBLE != 0 {
            let r = self.random("BattleAI_SetupAIData");
            let t = (r as u32 & BIT_FLANK) as u8;
            self.set(self.battler_target(), t);
            if self.get(self.absent_battler_flags()) as u32 & self.bit_table(t as u32) != 0 {
                self.update(self.battler_target(), |x| x ^ BIT_FLANK as u8);
            }
        }
        // There's only one choice in single battles.
        else {
            let a = self.get(self.battler_attacker());
            self.set(self.battler_target(), a ^ BIT_SIDE as u8);
        }

        // Choose proper trainer ai scripts.
        let ts = self.ai_ts();
        if flags & BATTLE_TYPE_SAFARI != 0 {
            self.set(ts.ai_flags(), AI_SCRIPT_SAFARI);
            return;
        } else if flags & BATTLE_TYPE_ROAMER != 0 {
            self.set(ts.ai_flags(), AI_SCRIPT_ROAMING);
            return;
        } else if flags & (fr::BATTLE_TYPE_TRAINER_TOWER | BATTLE_TYPE_EREADER_TRAINER | BATTLE_TYPE_BATTLE_TOWER) == 0
            && self.get(self.trainer_battle_opponent_a()) as u32 != TRAINER_SECRET_BASE
        {
            if flags & fr::BATTLE_TYPE_WILD_SCRIPTED != 0 {
                self.set(ts.ai_flags(), AI_SCRIPT_CHECK_BAD_MOVE);
                return;
            } else if flags & fr::BATTLE_TYPE_LEGENDARY_FRLG != 0 {
                self.set(ts.ai_flags(), AI_SCRIPT_CHECK_BAD_MOVE | fr::AI_SCRIPT_TRY_TO_FAINT | fr::AI_SCRIPT_CHECK_VIABILITY);
                return;
            }
        } else {
            self.set(ts.ai_flags(), AI_SCRIPT_CHECK_BAD_MOVE | fr::AI_SCRIPT_TRY_TO_FAINT | fr::AI_SCRIPT_CHECK_VIABILITY);
            return;
        }
        let a = self.get(self.trainer_battle_opponent_a()) as usize;
        let f = self.get(self.trainers(a).ai_flags());
        self.set(ts.ai_flags(), f);
    }

    /// `u8 BattleAI_ChooseMoveOrAction(void)` (battle_ai_script_commands.c:382). FireRed's (FR :363)
    /// is [`Battle::fr_battle_ai_choose_move_or_action`].
    pub fn battle_ai_choose_move_or_action(&mut self) -> u8 {
        if self.firered() {
            return self.fr_battle_ai_choose_move_or_action();
        }
        let saved_current_move = self.get(self.current_move());
        let ret = if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
            self.choose_move_or_action_singles()
        } else {
            self.choose_move_or_action_doubles()
        };
        self.set(self.current_move(), saved_current_move);
        ret
    }

    /// `u8 BattleAI_ChooseMoveOrAction(void)` (FireRed battle_ai_script_commands.c:363): one body for
    /// singles and doubles; `gCurrentMove` is not saved and restored; the tie-break does not skip
    /// empty move slots and tests `<` before `==` (a new best score is entered twice).
    fn fr_battle_ai_choose_move_or_action(&mut self) -> u8 {
        let mut current_move_array = [0u8; 4];
        let mut considered_move_array = [0u8; 4];

        self.record_last_used_move_by_target();
        loop {
            let ts = self.ai_ts();
            if self.get(ts.ai_flags()) == 0 {
                break;
            }
            if self.get(ts.ai_flags()) & 1 != 0 {
                self.set(ts.ai_state(), AI_STATE_SETTING_UP);
                self.battle_ai_do_ai_processing();
            }
            let ts = self.ai_ts();
            self.update(ts.ai_flags(), |x| x >> 1);
            self.update(ts.ai_logic_id(), |x| x.wrapping_add(1));
            self.set(ts.moveset_index(), 0);
        }

        // special flee or watch cases for safari.
        let ts = self.ai_ts();
        if self.get(ts.ai_action()) & AI_ACTION_FLEE != 0 {
            return AI_CHOICE_FLEE as u8;
        }
        if self.get(ts.ai_action()) & AI_ACTION_WATCH != 0 {
            return AI_CHOICE_WATCH as u8;
        }

        let mut num_of_best_moves: u8 = 1;
        current_move_array[0] = self.get(ts.score(0)) as u8;
        considered_move_array[0] = 0;

        for i in 1..MAX_MON_MOVES as usize {
            if (current_move_array[0] as i32) < self.get(ts.score(i)) as i32 {
                num_of_best_moves = 1;
                current_move_array[0] = self.get(ts.score(i)) as u8;
                considered_move_array[0] = i as u8;
            }
            if current_move_array[0] as i32 == self.get(ts.score(i)) as i32 {
                current_move_array[num_of_best_moves as usize] = self.get(ts.score(i)) as u8;
                considered_move_array[num_of_best_moves as usize] = i as u8;
                num_of_best_moves += 1;
            }
        }

        let r = self.random("BattleAI_ChooseMoveOrAction");
        considered_move_array[(r as i32 % num_of_best_moves as i32) as usize] // break any ties that exist.
    }

    /// `static u8 ChooseMoveOrAction_Singles(void)` (battle_ai_script_commands.c:396)
    pub fn choose_move_or_action_singles(&mut self) -> u8 {
        let mut current_move_array = [0u8; 4];
        let mut considered_move_array = [0u8; 4];

        self.record_last_used_move_by_target();

        loop {
            let ts = self.ai_ts();
            if self.get(ts.ai_flags()) == 0 {
                break;
            }
            if self.get(ts.ai_flags()) & 1 != 0 {
                self.set(ts.ai_state(), AI_STATE_SETTING_UP);
                self.battle_ai_do_ai_processing();
            }
            let ts = self.ai_ts();
            self.update(ts.ai_flags(), |x| x >> 1);
            self.update(ts.ai_logic_id(), |x| x.wrapping_add(1));
            self.set(ts.moveset_index(), 0);
        }

        // Check special AI actions.
        let ts = self.ai_ts();
        if self.get(ts.ai_action()) & AI_ACTION_FLEE != 0 {
            return AI_CHOICE_FLEE as u8;
        }
        if self.get(ts.ai_action()) & AI_ACTION_WATCH != 0 {
            return AI_CHOICE_WATCH as u8;
        }

        let mut num_of_best_moves: u8 = 1;
        current_move_array[0] = self.get(ts.score(0)) as u8;
        considered_move_array[0] = 0;

        let ai = self.battler_ai() as usize;
        for i in 1..MAX_MON_MOVES as usize {
            if self.get(self.battle_mons(ai).moves(i)) as u32 != MOVE_NONE {
                let s = self.get(ts.score(i));
                // In ruby, the order of these if statements is reversed.
                if current_move_array[0] as i32 == s as i32 {
                    current_move_array[num_of_best_moves as usize] = s as u8;
                    considered_move_array[num_of_best_moves as usize] = i as u8;
                    num_of_best_moves += 1;
                }
                if (current_move_array[0] as i32) < s as i32 {
                    num_of_best_moves = 1;
                    current_move_array[0] = s as u8;
                    considered_move_array[0] = i as u8;
                }
            }
        }
        let r = self.random("ChooseMoveOrAction_Singles");
        considered_move_array[(r as i32 % num_of_best_moves as i32) as usize]
    }

    /// `static u8 ChooseMoveOrAction_Doubles(void)` (battle_ai_script_commands.c:448)
    pub fn choose_move_or_action_doubles(&mut self) -> u8 {
        let mut best_move_points_for_target = [0i16; 4];
        let mut most_viable_targets_array = [0i8; 4];
        let mut action_or_move_index = [0u8; 4];
        let mut most_viable_moves_scores = [0u8; 4];
        let mut most_viable_moves_indices = [0u8; 4];

        for i in 0..MAX_BATTLERS_COUNT as usize {
            if i == self.battler_ai() as usize || self.get(self.battle_mons(i).hp()) == 0 {
                action_or_move_index[i] = 0xFF;
                best_move_points_for_target[i] = -1;
            } else {
                if self.get(self.battle_type_flags()) & em::BATTLE_TYPE_PALACE != 0 {
                    let pf = self.get(self.battle_struct().palace_flags());
                    self.battle_ai_setup_ai_data(pf >> MAX_BATTLERS_COUNT);
                } else {
                    self.battle_ai_setup_ai_data(em::ALL_MOVES_MASK as u8);
                }

                self.set(self.battler_target(), i as u8);

                if (i as u32 & BIT_SIDE) != (self.battler_ai() as u32 & BIT_SIDE) {
                    self.record_last_used_move_by_target();
                }

                let ts = self.ai_ts();
                self.set(ts.ai_logic_id(), 0);
                self.set(ts.moveset_index(), 0);
                let mut scripts_to_run = self.get(ts.ai_flags()) as i32;
                while scripts_to_run != 0 {
                    if scripts_to_run & 1 != 0 {
                        let ts = self.ai_ts();
                        self.set(ts.ai_state(), AI_STATE_SETTING_UP);
                        self.battle_ai_do_ai_processing();
                    }
                    // An s32: arithmetic shift (with bit 31 set it never ends; the game hangs).
                    scripts_to_run >>= 1;
                    if scripts_to_run == -1 {
                        self.unsupported("ChooseMoveOrAction_Doubles: aiFlags with bit 31 never ends");
                    }
                    let ts = self.ai_ts();
                    self.update(ts.ai_logic_id(), |x| x.wrapping_add(1));
                    self.set(ts.moveset_index(), 0);
                }

                let ts = self.ai_ts();
                if self.get(ts.ai_action()) & AI_ACTION_FLEE != 0 {
                    action_or_move_index[i] = AI_CHOICE_FLEE as u8;
                } else if self.get(ts.ai_action()) & AI_ACTION_WATCH != 0 {
                    action_or_move_index[i] = AI_CHOICE_WATCH as u8;
                } else {
                    most_viable_moves_scores[0] = self.get(ts.score(0)) as u8;
                    most_viable_moves_indices[0] = 0;
                    let mut most_viable_moves_no: i32 = 1;
                    let ai = self.battler_ai() as usize;
                    for j in 1..MAX_MON_MOVES as usize {
                        if self.get(self.battle_mons(ai).moves(j)) != 0 {
                            let s = self.get(ts.score(j));
                            if most_viable_moves_scores[0] as i32 == s as i32 {
                                most_viable_moves_scores[most_viable_moves_no as usize] = s as u8;
                                most_viable_moves_indices[most_viable_moves_no as usize] = j as u8;
                                most_viable_moves_no += 1;
                            }
                            if (most_viable_moves_scores[0] as i32) < s as i32 {
                                most_viable_moves_scores[0] = s as u8;
                                most_viable_moves_indices[0] = j as u8;
                                most_viable_moves_no = 1;
                            }
                        }
                    }
                    let r = self.random("ChooseMoveOrAction_Doubles");
                    action_or_move_index[i] = most_viable_moves_indices[(r as i32 % most_viable_moves_no) as usize];
                    best_move_points_for_target[i] = most_viable_moves_scores[0] as i16;

                    // Don't use a move against ally if it has less than 100 points.
                    if i as u8 == self.battler_ai() ^ BIT_FLANK as u8 && best_move_points_for_target[i] < 100 {
                        best_move_points_for_target[i] = -1;
                    }
                }
            }
        }

        let mut most_move_points = best_move_points_for_target[0];
        most_viable_targets_array[0] = 0;
        let mut most_viable_targets_no: i32 = 1;

        for i in 1..MAX_BATTLERS_COUNT as usize {
            if most_move_points == best_move_points_for_target[i] {
                most_viable_targets_array[most_viable_targets_no as usize] = i as i8;
                most_viable_targets_no += 1;
            }
            if most_move_points < best_move_points_for_target[i] {
                most_move_points = best_move_points_for_target[i];
                most_viable_targets_array[0] = i as i8;
                most_viable_targets_no = 1;
            }
        }

        let r = self.random("ChooseMoveOrAction_Doubles");
        let t = most_viable_targets_array[(r as i32 % most_viable_targets_no) as usize] as u8;
        self.set(self.battler_target(), t);
        action_or_move_index[t as usize]
    }

    /// `static void BattleAI_DoAIProcessing(void)` (battle_ai_script_commands.c:572)
    pub fn battle_ai_do_ai_processing(&mut self) {
        loop {
            let ts = self.ai_ts();
            let state = self.get(ts.ai_state());
            if state == AI_STATE_FINISHED_PROCESSING {
                break;
            }
            match state {
                AI_STATE_DO_NOT_PROCESS => {
                    // `break` in the switch: the while loop never ends.
                    self.unsupported("BattleAI_DoAIProcessing: aiState AIState_DoNotProcess never ends");
                }
                AI_STATE_SETTING_UP => {
                    let id = self.get(ts.ai_logic_id()) as u32;
                    let p = self.r32(self.sym_addr("gBattleAI_ScriptsTable") + 4 * id); // set AI ptr to logic ID.
                    self.set_ai_ptr(p);
                    let ai = self.battler_ai() as usize;
                    let idx = self.get(ts.moveset_index()) as usize;
                    if self.get(self.battle_mons(ai).pp(idx)) == 0 {
                        self.set(ts.move_considered(), 0);
                    } else {
                        let m = self.get(self.battle_mons(ai).moves(idx));
                        self.set(ts.move_considered(), m);
                    }
                    self.update(ts.ai_state(), |x| x.wrapping_add(1));
                }
                AI_STATE_PROCESSING => {
                    if self.get(ts.move_considered()) != 0 {
                        let p = self.ai_ptr();
                        self.exec_ai_cmd(p); // Run AI command.
                    } else {
                        let idx = self.get(ts.moveset_index()) as usize;
                        self.set(ts.score(idx), 0);
                        self.update(ts.ai_action(), |x| x | AI_ACTION_DONE);
                    }
                    let ts = self.ai_ts();
                    if self.get(ts.ai_action()) & AI_ACTION_DONE != 0 {
                        self.update(ts.moveset_index(), |x| x.wrapping_add(1));

                        if (self.get(ts.moveset_index()) as u32) < MAX_MON_MOVES && self.get(ts.ai_action()) & AI_ACTION_DO_NOT_ATTACK == 0 {
                            self.set(ts.ai_state(), AI_STATE_SETTING_UP);
                        } else {
                            self.update(ts.ai_state(), |x| x.wrapping_add(1));
                        }

                        self.update(ts.ai_action(), |x| x & !AI_ACTION_DONE);
                    }
                }
                _ => self.unsupported(format!("BattleAI_DoAIProcessing: aiState {state} never ends")),
            }
        }
    }

    // --- The battle history ----------------------------------------------------------------------

    /// `static void RecordLastUsedMoveByTarget(void)` (battle_ai_script_commands.c:618). FireRed
    /// (FR :458): 8 slots per side, the first empty one takes `gLastMoves[gBattlerTarget]`, with no
    /// duplicate check.
    pub fn record_last_used_move_by_target(&mut self) {
        if self.firered() {
            let t = self.get(self.battler_target()) as usize;
            let h = self.ai_history();
            for i in 0..8 {
                if self.get(h.used_moves_firered(t >> 1, i)) == 0 {
                    let last = self.get(self.last_moves(t));
                    self.set(h.used_moves_firered(t >> 1, i), last);
                    return;
                }
            }
            return;
        }
        let t = self.get(self.battler_target()) as usize;
        let h = self.ai_history();
        for i in 0..MAX_MON_MOVES as usize {
            let last = self.get(self.last_moves(t));
            if self.get(h.used_moves(t).moves(i)) == last {
                break;
            }
            if self.get(h.used_moves(t).moves(i)) as u32 == MOVE_NONE {
                self.set(h.used_moves(t).moves(i), last);
                break;
            }
        }
    }

    /// `void ClearBattlerMoveHistory(u8 battlerId)` (battle_ai_script_commands.c:635). FireRed's is
    /// a static that is never called (FR :473): the AI's memory survives switches and faints, so a
    /// call from the shared switch-in and faint code does nothing in FireRed.
    pub fn clear_battler_move_history(&mut self, battler_id: u8) {
        if self.firered() {
            return;
        }
        let h = self.ai_history();
        for i in 0..MAX_MON_MOVES as usize {
            self.set(h.used_moves(battler_id as usize).moves(i), MOVE_NONE as u16);
        }
    }

    /// `GET_BATTLER_SIDE(battler)` (`GetBattlerPosition(battler) & BIT_SIDE`): FireRed's index into
    /// the history's per-side arrays.
    fn ai_history_side(&mut self, battler: u8) -> usize {
        (self.get_battler_position(battler) as u32 & BIT_SIDE) as usize
    }

    /// `void RecordAbilityBattle(u8 battlerId, u8 abilityId)` (battle_ai_script_commands.c:643).
    /// FireRed (FR :481): only the player's side is recorded, by side.
    pub fn record_ability_battle(&mut self, battler_id: u8, ability_id: u8) {
        if self.firered() {
            if self.get_battler_side(battler_id) == 0 {
                let side = self.ai_history_side(battler_id);
                let h = self.ai_history();
                self.set(h.abilities(side), ability_id);
            }
            return;
        }
        let h = self.ai_history();
        self.set(h.abilities(battler_id as usize), ability_id);
    }

    /// `void ClearBattlerAbilityHistory(u8 battlerId)` (battle_ai_script_commands.c:648). Not in
    /// FireRed (the history is never cleared): a call from the shared switch-in and faint code does
    /// nothing there.
    pub fn clear_battler_ability_history(&mut self, battler_id: u8) {
        if self.firered() {
            return;
        }
        let h = self.ai_history();
        self.set(h.abilities(battler_id as usize), ABILITY_NONE as u8);
    }

    /// `void RecordItemEffectBattle(u8 battlerId, u8 itemEffect)` (battle_ai_script_commands.c:653).
    /// FireRed (FR :487): only the player's side is recorded, by side.
    pub fn record_item_effect_battle(&mut self, battler_id: u8, item_effect: u8) {
        if self.firered() {
            if self.get_battler_side(battler_id) == 0 {
                let side = self.ai_history_side(battler_id);
                let h = self.ai_history();
                self.set(h.item_effects(side), item_effect);
            }
            return;
        }
        let h = self.ai_history();
        self.set(h.item_effects(battler_id as usize), item_effect);
    }

    /// `void ClearBattlerItemEffectHistory(u8 battlerId)` (battle_ai_script_commands.c:658). Unused;
    /// not in FireRed.
    pub fn clear_battler_item_effect_history(&mut self, battler_id: u8) {
        if self.firered() {
            self.unsupported("ClearBattlerItemEffectHistory is not in FireRed");
        }
        let h = self.ai_history();
        self.set(h.item_effects(battler_id as usize), 0);
    }

    // --- The AI script commands ------------------------------------------------------------------

    /// `static void Cmd_if_random_less_than(void)` (battle_ai_script_commands.c:663)
    pub fn cmd_if_random_less_than(&mut self) {
        let random = self.random("Cmd_if_random_less_than");
        let c = (random % 256) < self.ai_b(1) as u16;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_random_greater_than(void)` (battle_ai_script_commands.c:673)
    pub fn cmd_if_random_greater_than(&mut self) {
        let random = self.random("Cmd_if_random_greater_than");
        let c = (random % 256) > self.ai_b(1) as u16;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_random_equal(void)` (battle_ai_script_commands.c:683)
    pub fn cmd_if_random_equal(&mut self) {
        let random = self.random("Cmd_if_random_equal");
        let c = (random % 256) == self.ai_b(1) as u16;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_random_not_equal(void)` (battle_ai_script_commands.c:693)
    pub fn cmd_if_random_not_equal(&mut self) {
        let random = self.random("Cmd_if_random_not_equal");
        let c = (random % 256) != self.ai_b(1) as u16;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_score(void)` (battle_ai_script_commands.c:703)
    pub fn cmd_score(&mut self) {
        let ts = self.ai_ts();
        let idx = self.get(ts.moveset_index()) as usize;
        let add = self.ai_b(1) as i32;
        // Add the result to the array of the move consider's score.
        self.update(ts.score(idx), |s| (s as i32 + add) as i8);

        // If the score is negative, flatten it to 0.
        if self.get(ts.score(idx)) < 0 {
            self.set(ts.score(idx), 0);
        }

        self.ai_adv(2); // AI return.
    }

    /// `static void Cmd_if_hp_less_than(void)` (battle_ai_script_commands.c:713)
    pub fn cmd_if_hp_less_than(&mut self) {
        let b = self.ai_user_or_target();
        let c = self.ai_hp_percent(b, "Cmd_if_hp_less_than") < self.ai_b(2) as u32;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_hp_more_than(void)` (battle_ai_script_commands.c:728)
    pub fn cmd_if_hp_more_than(&mut self) {
        let b = self.ai_user_or_target();
        let c = self.ai_hp_percent(b, "Cmd_if_hp_more_than") > self.ai_b(2) as u32;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_hp_equal(void)` (battle_ai_script_commands.c:743)
    pub fn cmd_if_hp_equal(&mut self) {
        let b = self.ai_user_or_target();
        let c = self.ai_hp_percent(b, "Cmd_if_hp_equal") == self.ai_b(2) as u32;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_hp_not_equal(void)` (battle_ai_script_commands.c:758)
    pub fn cmd_if_hp_not_equal(&mut self) {
        let b = self.ai_user_or_target();
        let c = self.ai_hp_percent(b, "Cmd_if_hp_not_equal") != self.ai_b(2) as u32;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_status(void)` (battle_ai_script_commands.c:773)
    pub fn cmd_if_status(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.battle_mons(b).status1()) & status != 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_not_status(void)` (battle_ai_script_commands.c:791)
    pub fn cmd_if_not_status(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.battle_mons(b).status1()) & status == 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_status2(void)` (battle_ai_script_commands.c:809)
    pub fn cmd_if_status2(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.battle_mons(b).status2()) & status != 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_not_status2(void)` (battle_ai_script_commands.c:827)
    pub fn cmd_if_not_status2(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.battle_mons(b).status2()) & status == 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_status3(void)` (battle_ai_script_commands.c:845)
    pub fn cmd_if_status3(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.statuses3(b)) & status != 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_not_status3(void)` (battle_ai_script_commands.c:863)
    pub fn cmd_if_not_status3(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let status = self.ai_w(2);
        let c = self.get(self.statuses3(b)) & status == 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_side_affecting(void)` (battle_ai_script_commands.c:881)
    pub fn cmd_if_side_affecting(&mut self) {
        let b = self.ai_user_or_target();
        let side = (self.get_battler_position(b) as u32 & BIT_SIDE) as usize;
        let status = self.ai_w(2);
        let c = self.get(self.side_statuses(side)) as u32 & status != 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_not_side_affecting(void)` (battle_ai_script_commands.c:900)
    pub fn cmd_if_not_side_affecting(&mut self) {
        let b = self.ai_user_or_target();
        let side = (self.get_battler_position(b) as u32 & BIT_SIDE) as usize;
        let status = self.ai_w(2);
        let c = self.get(self.side_statuses(side)) as u32 & status == 0;
        self.ai_branch(c, 6, 10);
    }

    /// `static void Cmd_if_less_than(void)` (battle_ai_script_commands.c:919)
    pub fn cmd_if_less_than(&mut self) {
        let c = self.get(self.ai_ts().func_result()) < self.ai_b(1) as u32;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_more_than(void)` (battle_ai_script_commands.c:927)
    pub fn cmd_if_more_than(&mut self) {
        let c = self.get(self.ai_ts().func_result()) > self.ai_b(1) as u32;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_equal(void)` (battle_ai_script_commands.c:935)
    pub fn cmd_if_equal(&mut self) {
        let c = self.get(self.ai_ts().func_result()) == self.ai_b(1) as u32;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_not_equal(void)` (battle_ai_script_commands.c:943)
    pub fn cmd_if_not_equal(&mut self) {
        let c = self.get(self.ai_ts().func_result()) != self.ai_b(1) as u32;
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_less_than_ptr(void)` (battle_ai_script_commands.c:951)
    pub fn cmd_if_less_than_ptr(&mut self) {
        let value = self.ai_w(1);
        let c = self.get(self.ai_ts().func_result()) < self.r8(value) as u32;
        self.ai_branch(c, 5, 9);
    }

    /// `static void Cmd_if_more_than_ptr(void)` (battle_ai_script_commands.c:961)
    pub fn cmd_if_more_than_ptr(&mut self) {
        let value = self.ai_w(1);
        let c = self.get(self.ai_ts().func_result()) > self.r8(value) as u32;
        self.ai_branch(c, 5, 9);
    }

    /// `static void Cmd_if_equal_ptr(void)` (battle_ai_script_commands.c:971)
    pub fn cmd_if_equal_ptr(&mut self) {
        let value = self.ai_w(1);
        let c = self.get(self.ai_ts().func_result()) == self.r8(value) as u32;
        self.ai_branch(c, 5, 9);
    }

    /// `static void Cmd_if_not_equal_ptr(void)` (battle_ai_script_commands.c:981)
    pub fn cmd_if_not_equal_ptr(&mut self) {
        let value = self.ai_w(1);
        let c = self.get(self.ai_ts().func_result()) != self.r8(value) as u32;
        self.ai_branch(c, 5, 9);
    }

    /// `static void Cmd_if_move(void)` (battle_ai_script_commands.c:991)
    pub fn cmd_if_move(&mut self) {
        let mv = self.ai_h(1);
        let c = self.get(self.ai_ts().move_considered()) == mv;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_not_move(void)` (battle_ai_script_commands.c:1001)
    pub fn cmd_if_not_move(&mut self) {
        let mv = self.ai_h(1);
        let c = self.get(self.ai_ts().move_considered()) != mv;
        self.ai_branch(c, 3, 7);
    }

    /// `static void Cmd_if_in_bytes(void)` (battle_ai_script_commands.c:1011)
    pub fn cmd_if_in_bytes(&mut self) {
        let mut ptr = self.ai_w(1);
        let fr = self.get(self.ai_ts().func_result());
        while self.r8(ptr) != 0xFF {
            if fr == self.r8(ptr) as u32 {
                self.ai_jump(5);
                return;
            }
            ptr = ptr.wrapping_add(1);
        }
        self.ai_adv(9);
    }

    /// `static void Cmd_if_not_in_bytes(void)` (battle_ai_script_commands.c:1027)
    pub fn cmd_if_not_in_bytes(&mut self) {
        let mut ptr = self.ai_w(1);
        let fr = self.get(self.ai_ts().func_result());
        while self.r8(ptr) != 0xFF {
            if fr == self.r8(ptr) as u32 {
                self.ai_adv(9);
                return;
            }
            ptr = ptr.wrapping_add(1);
        }
        self.ai_jump(5);
    }

    /// `static void Cmd_if_in_hwords(void)` (battle_ai_script_commands.c:1043)
    pub fn cmd_if_in_hwords(&mut self) {
        let mut ptr = self.ai_w(1);
        let fr = self.get(self.ai_ts().func_result());
        while self.ldrh_register(ptr) != 0xFFFF {
            if fr == self.ldrh_register(ptr) {
                self.ai_jump(5);
                return;
            }
            ptr = ptr.wrapping_add(2);
        }
        self.ai_adv(9);
    }

    /// `static void Cmd_if_not_in_hwords(void)` (battle_ai_script_commands.c:1059)
    pub fn cmd_if_not_in_hwords(&mut self) {
        let mut ptr = self.ai_w(1);
        let fr = self.get(self.ai_ts().func_result());
        while self.ldrh_register(ptr) != 0xFFFF {
            if fr == self.ldrh_register(ptr) {
                self.ai_adv(9);
                return;
            }
            ptr = ptr.wrapping_add(2);
        }
        self.ai_jump(5);
    }

    /// Whether `sBattler_AI` has a move with power (the loop of `Cmd_if_user_has_attacking_move`).
    fn ai_user_has_attacking_move(&self) -> bool {
        let ai = self.battler_ai() as usize;
        let mut i = 0;
        while i < MAX_MON_MOVES as usize {
            let m = self.get(self.battle_mons(ai).moves(i));
            if m != 0 && self.get(self.battle_moves(m as usize).power()) != 0 {
                break;
            }
            i += 1;
        }
        i != MAX_MON_MOVES as usize
    }

    /// `static void Cmd_if_user_has_attacking_move(void)` (battle_ai_script_commands.c:1075)
    pub fn cmd_if_user_has_attacking_move(&mut self) {
        if !self.ai_user_has_attacking_move() {
            self.ai_adv(5);
        } else {
            self.ai_jump(1);
        }
    }

    /// `static void Cmd_if_user_has_no_attacking_moves(void)` (battle_ai_script_commands.c:1092)
    pub fn cmd_if_user_has_no_attacking_moves(&mut self) {
        if self.ai_user_has_attacking_move() {
            self.ai_adv(5);
        } else {
            self.ai_jump(1);
        }
    }

    /// `static void Cmd_get_turn_count(void)` (battle_ai_script_commands.c:1109)
    pub fn cmd_get_turn_count(&mut self) {
        let t = self.get(self.battle_results().battle_turn_counter());
        self.set(self.ai_ts().func_result(), t as u32);
        self.ai_adv(1);
    }

    /// `static void Cmd_get_type(void)` (battle_ai_script_commands.c:1115)
    pub fn cmd_get_type(&mut self) {
        let type_var = self.ai_b(1) as u32;
        let ts = self.ai_ts();
        let ai = self.battler_ai() as usize;
        let t = self.get(self.battler_target()) as usize;

        match type_var {
            AI_TYPE1_USER => {
                // AI user primary type
                let v = self.get(self.battle_mons(ai).type1());
                self.set(ts.func_result(), v as u32);
            }
            AI_TYPE1_TARGET => {
                // target primary type
                let v = self.get(self.battle_mons(t).type1());
                self.set(ts.func_result(), v as u32);
            }
            AI_TYPE2_USER => {
                // AI user secondary type
                let v = self.get(self.battle_mons(ai).type2());
                self.set(ts.func_result(), v as u32);
            }
            AI_TYPE2_TARGET => {
                // target secondary type
                let v = self.get(self.battle_mons(t).type2());
                self.set(ts.func_result(), v as u32);
            }
            AI_TYPE_MOVE => {
                // type of move being pointed to
                let m = self.get(ts.move_considered()) as usize;
                let v = self.get(self.battle_moves(m).type_());
                self.set(ts.func_result(), v as u32);
            }
            _ => {}
        }
        self.ai_adv(2);
    }

    /// `static u8 BattleAI_GetWantedBattler(u8 wantedBattler)` (battle_ai_script_commands.c:1140)
    pub fn battle_ai_get_wanted_battler(&mut self, wanted_battler: u8) -> u8 {
        match wanted_battler as u32 {
            AI_USER => self.battler_ai(),
            AI_USER_PARTNER => self.battler_ai() ^ BIT_FLANK as u8,
            AI_TARGET_PARTNER => self.get(self.battler_target()) ^ BIT_FLANK as u8,
            // AI_TARGET, default
            _ => self.get(self.battler_target()),
        }
    }

    /// `static void Cmd_is_of_type(void)` (battle_ai_script_commands.c:1156)
    pub fn cmd_is_of_type(&mut self) {
        let w = self.ai_b(1);
        let battler_id = self.battle_ai_get_wanted_battler(w);

        let ty = self.ai_b(2);
        let ts = self.ai_ts();
        if self.is_battler_of_type(battler_id, ty) {
            self.set(ts.func_result(), 1);
        } else {
            self.set(ts.func_result(), 0);
        }

        self.ai_adv(3);
    }

    /// `static void Cmd_get_considered_move_power(void)` (battle_ai_script_commands.c:1168)
    pub fn cmd_get_considered_move_power(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.move_considered()) as usize;
        let p = self.get(self.battle_moves(m).power());
        self.set(ts.func_result(), p as u32);
        self.ai_adv(1);
    }

    /// `sIgnoredPowerfulMoveEffects[i]` (FireRed: `sDiscouragedPowerfulMoveEffects[i]`, the same
    /// list).
    fn ignored_powerful_move_effect(&self, i: u32) -> u16 {
        let name = if self.firered() { "sDiscouragedPowerfulMoveEffects" } else { "sIgnoredPowerfulMoveEffects" };
        self.r16(self.sym_addr_in(name, AI_FILE) + 2 * i)
    }

    /// `for (i = 0; sIgnoredPowerfulMoveEffects[i] != IGNORED_MOVES_END; i++) if (effect == ...)
    /// break;`, then `sIgnoredPowerfulMoveEffects[i] == IGNORED_MOVES_END`.
    fn effect_not_ignored(&self, effect: u8) -> bool {
        let mut i = 0;
        while self.ignored_powerful_move_effect(i) != IGNORED_MOVES_END {
            if effect as u16 == self.ignored_powerful_move_effect(i) {
                break;
            }
            i += 1;
        }
        self.ignored_powerful_move_effect(i) == IGNORED_MOVES_END
    }

    /// `static void Cmd_get_how_powerful_move_is(void)` (battle_ai_script_commands.c:1174)
    pub fn cmd_get_how_powerful_move_is(&mut self) {
        let mut move_dmgs = [0i32; 4];
        let ts = self.ai_ts();
        let considered = self.get(ts.move_considered()) as usize;
        let eff = self.get(self.battle_moves(considered).effect());
        let not_ignored = self.effect_not_ignored(eff);

        if self.get(self.battle_moves(considered).power()) > 1 && not_ignored {
            self.set(self.dynamic_base_power(), 0);
            self.set(self.battle_struct().dynamic_move_type(), 0);
            self.set(self.battle_scripting().dmg_multiplier(), 1);
            self.set(self.move_result_flags(), 0);
            self.set(self.crit_multiplier(), 1);

            // Considered move has power and is not in sIgnoredPowerfulMoveEffects
            // Check all other moves and calculate their power
            for checked_move in 0..MAX_MON_MOVES as usize {
                let ai = self.battler_ai();
                let m = self.get(self.battle_mons(ai as usize).moves(checked_move));
                let eff = self.get(self.battle_moves(m as usize).effect());
                let not_ignored = self.effect_not_ignored(eff);

                if m as u32 != MOVE_NONE && not_ignored && self.get(self.battle_moves(m as usize).power()) > 1 {
                    self.set(self.current_move(), m);
                    let t = self.get(self.battler_target());
                    self.ai_calc_dmg(ai, t);
                    let cm = self.get(self.current_move());
                    let ai = self.battler_ai();
                    let t = self.get(self.battler_target());
                    self.type_calc(cm, ai, t);
                    let rng = self.get(self.ai_ts().simulated_rng(checked_move)) as i32;
                    move_dmgs[checked_move] = self.get(self.battle_move_damage()).wrapping_mul(rng) / 100;
                    if move_dmgs[checked_move] == 0 {
                        move_dmgs[checked_move] = 1;
                    }
                } else {
                    move_dmgs[checked_move] = 0;
                }
            }

            // Is the considered move the most powerful move available?
            let ts = self.ai_ts();
            let idx = self.get(ts.moveset_index()) as usize;
            if idx >= 4 {
                self.unsupported("Cmd_get_how_powerful_move_is: movesetIndex out of moveDmgs");
            }
            let mut checked_move = 0;
            while checked_move < MAX_MON_MOVES as usize {
                if move_dmgs[checked_move] > move_dmgs[idx] {
                    break;
                }
                checked_move += 1;
            }

            if checked_move == MAX_MON_MOVES as usize {
                self.set(ts.func_result(), MOVE_MOST_POWERFUL);
            } else {
                self.set(ts.func_result(), MOVE_NOT_MOST_POWERFUL);
            }
        } else {
            // Move has a power of 0/1, or is in the group sIgnoredPowerfulMoveEffects
            // (FireRed: MOVE_POWER_DISCOURAGED).
            let v = if self.firered() { fr::MOVE_POWER_DISCOURAGED } else { em::MOVE_POWER_OTHER };
            self.set(ts.func_result(), v);
        }

        self.ai_adv(1);
    }

    /// `static void Cmd_get_last_used_battler_move(void)` (battle_ai_script_commands.c:1242)
    pub fn cmd_get_last_used_battler_move(&mut self) {
        let b = if self.ai_b(1) as u32 == AI_USER { self.battler_ai() } else { self.get(self.battler_target()) };
        let m = self.get(self.last_moves(b as usize));
        self.set(self.ai_ts().func_result(), m as u32);
        self.ai_adv(2);
    }

    /// `static void Cmd_if_equal_(void)` (battle_ai_script_commands.c:1252). Not in the generated
    /// registry (its C line has a trailing comment); `registry.rs` needs
    /// `("Cmd_if_equal_", Some("battle_ai_script_commands.o"), |b| b.cmd_if_equal_())`.
    pub fn cmd_if_equal_(&mut self) {
        // Same as if_equal.
        let c = self.ai_b(1) as u32 == self.get(self.ai_ts().func_result());
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_not_equal_(void)` (battle_ai_script_commands.c:1260). Not in the
    /// generated registry, as [`Battle::cmd_if_equal_`].
    pub fn cmd_if_not_equal_(&mut self) {
        // Same as if_not_equal.
        let c = self.ai_b(1) as u32 != self.get(self.ai_ts().func_result());
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_user_goes(void)` (battle_ai_script_commands.c:1268); FireRed's
    /// `Cmd_if_would_go_first` (FR :1056) is the same.
    pub fn cmd_if_user_goes(&mut self) {
        let ai = self.battler_ai();
        let t = self.get(self.battler_target());
        let c = self.get_who_strikes_first(ai, t, true) == self.ai_b(1);
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_user_doesnt_go(void)` (battle_ai_script_commands.c:1276); FireRed's
    /// `Cmd_if_would_not_go_first` (FR :1064) is the same.
    pub fn cmd_if_user_doesnt_go(&mut self) {
        let ai = self.battler_ai();
        let t = self.get(self.battler_target());
        let c = self.get_who_strikes_first(ai, t, true) != self.ai_b(1);
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_nop_2A(void)` (battle_ai_script_commands.c:1284)
    pub fn cmd_nop_2_a(&mut self) {}

    /// `static void Cmd_nop_2B(void)` (battle_ai_script_commands.c:1288)
    pub fn cmd_nop_2_b(&mut self) {}

    /// `static void Cmd_count_usable_party_mons(void)` (battle_ai_script_commands.c:1292); FireRed's
    /// `Cmd_count_alive_pokemon` (FR :1080) is the same.
    pub fn cmd_count_usable_party_mons(&mut self) {
        let ts = self.ai_ts();
        self.set(ts.func_result(), 0);

        let battler_id = self.ai_user_or_target();

        let player = self.get_battler_side(battler_id) as u32 == B_SIDE_PLAYER;

        let (on_field1, on_field2): (u8, u8);
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            on_field1 = self.get(self.battler_party_indexes(battler_id as usize)) as u8;
            let position = self.get_battler_position(battler_id) as u32 ^ BIT_FLANK;
            let b2 = self.get_battler_at_position(position as u8);
            on_field2 = self.get(self.battler_party_indexes(b2 as usize)) as u8;
        } else {
            // In singles there's only one battlerId by side.
            on_field1 = self.get(self.battler_party_indexes(battler_id as usize)) as u8;
            on_field2 = self.get(self.battler_party_indexes(battler_id as usize)) as u8;
        }

        let egg = self.e.species_egg as u32;
        for i in 0..PARTY_SIZE as usize {
            let mon = self.party_mon_addr(player, i);
            if i != on_field1 as usize
                && i != on_field2 as usize
                && self.get_mon_data(mon, MON_DATA_HP) != 0
                && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
                && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != egg
            {
                self.update(ts.func_result(), |x| x.wrapping_add(1));
            }
        }

        self.ai_adv(2);
    }

    /// `static void Cmd_get_considered_move(void)` (battle_ai_script_commands.c:1338)
    pub fn cmd_get_considered_move(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.move_considered());
        self.set(ts.func_result(), m as u32);
        self.ai_adv(1);
    }

    /// `static void Cmd_get_considered_move_effect(void)` (battle_ai_script_commands.c:1344)
    pub fn cmd_get_considered_move_effect(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.move_considered()) as usize;
        let e = self.get(self.battle_moves(m).effect());
        self.set(ts.func_result(), e as u32);
        self.ai_adv(1);
    }

    /// `static void Cmd_get_ability(void)` (battle_ai_script_commands.c:1350). FireRed (FR :1138):
    /// the history is used for a player-side battler (`GetBattlerSide(b) == AI_TARGET`), at index
    /// `GET_BATTLER_SIDE(b)`; the guess is `Random() % 2` (the same bit as `& 1`).
    pub fn cmd_get_ability(&mut self) {
        let b = self.ai_user_or_target();
        let bi = b as usize;
        let ts = self.ai_ts();

        let (use_history, hi) = if self.firered() {
            let s = self.get_battler_side(b) as u32 == AI_TARGET;
            (s, self.ai_history_side(b))
        } else {
            (self.get(self.active_battler()) != b, bi)
        };
        if use_history {
            let h = self.ai_history();
            if self.get(h.abilities(hi)) != 0 {
                let a = self.get(h.abilities(hi));
                self.set(ts.func_result(), a as u32);
                self.ai_adv(2);
                return;
            }

            // abilities that prevent fleeing.
            let ab = self.get(self.battle_mons(bi).ability()) as u32;
            if ab == ABILITY_SHADOW_TAG || ab == ABILITY_MAGNET_PULL || ab == ABILITY_ARENA_TRAP {
                self.set(ts.func_result(), ab);
                self.ai_adv(2);
                return;
            }

            let species = self.get(self.battle_mons(bi).species()) as usize;
            let si = self.species_info(species);
            if self.get(si.abilities(0)) as u32 != ABILITY_NONE {
                if self.get(si.abilities(1)) as u32 != ABILITY_NONE {
                    // AI has no knowledge of opponent, so it guesses which ability.
                    if self.random("Cmd_get_ability") & 1 != 0 {
                        let a = self.get(si.abilities(0));
                        self.set(ts.func_result(), a as u32);
                    } else {
                        let a = self.get(si.abilities(1));
                        self.set(ts.func_result(), a as u32);
                    }
                } else {
                    let a = self.get(si.abilities(0)); // It's definitely ability 1.
                    self.set(ts.func_result(), a as u32);
                }
            } else {
                let a = self.get(si.abilities(1)); // AI can't actually reach this part since no pokemon has ability 2 and no ability 1.
                self.set(ts.func_result(), a as u32);
            }
        } else {
            // The AI knows its own ability.
            let a = self.get(self.battle_mons(bi).ability());
            self.set(ts.func_result(), a as u32);
        }

        self.ai_adv(2);
    }

    /// `static void Cmd_check_ability(void)` (battle_ai_script_commands.c:1407)
    pub fn cmd_check_ability(&mut self) {
        let w = self.ai_b(1);
        let battler_id = self.battle_ai_get_wanted_battler(w) as usize;
        let mut ability = self.ai_b(2) as u32;
        let ts = self.ai_ts();

        if w as u32 == AI_TARGET || w as u32 == AI_TARGET_PARTNER {
            let h = self.ai_history();
            let mon_ab = self.get(self.battle_mons(battler_id).ability()) as u32;
            let species = self.get(self.battle_mons(battler_id).species()) as usize;
            let si = self.species_info(species);
            if self.get(h.abilities(battler_id)) as u32 != ABILITY_NONE {
                ability = self.get(h.abilities(battler_id)) as u32;
                self.set(ts.func_result(), ability);
            }
            // Abilities that prevent fleeing.
            else if mon_ab == ABILITY_SHADOW_TAG || mon_ab == ABILITY_MAGNET_PULL || mon_ab == ABILITY_ARENA_TRAP {
                ability = mon_ab;
            } else if self.get(si.abilities(0)) as u32 != ABILITY_NONE {
                if self.get(si.abilities(1)) as u32 != ABILITY_NONE {
                    let ability_dummy_variable = ability as u8; // Needed to match.
                    if self.get(si.abilities(0)) != ability_dummy_variable && self.get(si.abilities(1)) != ability_dummy_variable {
                        ability = self.get(si.abilities(0)) as u32;
                    } else {
                        ability = ABILITY_NONE;
                    }
                } else {
                    ability = self.get(si.abilities(0)) as u32;
                }
            } else {
                ability = self.get(si.abilities(1)) as u32; // AI can't actually reach this part since no pokemon has ability 2 and no ability 1.
            }
        } else {
            // The AI knows its own or partner's ability.
            ability = self.get(self.battle_mons(battler_id).ability()) as u32;
        }

        if ability == 0 {
            self.set(ts.func_result(), 2); // Unable to answer.
        } else if ability == self.ai_b(2) as u32 {
            self.set(ts.func_result(), 1); // Pokemon has the ability we wanted to check.
        } else {
            self.set(ts.func_result(), 0); // Pokemon doesn't have the ability we wanted to check.
        }

        self.ai_adv(3);
    }

    /// The effectiveness scale of `Cmd_get_highest_type_effectiveness` and
    /// `Cmd_if_type_effectiveness`, on `gBattleMoveDamage`.
    fn ai_scale_type_effectiveness(&mut self) {
        let d = self.battle_move_damage();
        if self.get(d) == 120 {
            // Super effective STAB.
            self.set(d, AI_EFFECTIVENESS_x2 as i32);
        }
        if self.get(d) == 240 {
            self.set(d, AI_EFFECTIVENESS_x4 as i32);
        }
        if self.get(d) == 30 {
            // Not very effective STAB.
            self.set(d, AI_EFFECTIVENESS_x0_5 as i32);
        }
        if self.get(d) == 15 {
            self.set(d, AI_EFFECTIVENESS_x0_25 as i32);
        }

        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_DOESNT_AFFECT_FOE != 0 {
            self.set(d, AI_EFFECTIVENESS_x0 as i32);
        }
    }

    /// `static void Cmd_get_highest_type_effectiveness(void)` (battle_ai_script_commands.c:1467)
    pub fn cmd_get_highest_type_effectiveness(&mut self) {
        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        self.set(self.move_result_flags(), 0);
        self.set(self.crit_multiplier(), 1);
        let ts = self.ai_ts();
        self.set(ts.func_result(), 0);

        for i in 0..MAX_MON_MOVES as usize {
            self.set(self.battle_move_damage(), 40);
            let ai = self.battler_ai();
            let m = self.get(self.battle_mons(ai as usize).moves(i));
            self.set(self.current_move(), m);

            if self.get(self.current_move()) as u32 != MOVE_NONE {
                let cm = self.get(self.current_move());
                let t = self.get(self.battler_target());
                self.type_calc(cm, ai, t);

                self.ai_scale_type_effectiveness();

                let d = self.get(self.battle_move_damage());
                let ts = self.ai_ts();
                // u32 < s32: an unsigned comparison.
                if self.get(ts.func_result()) < d as u32 {
                    self.set(ts.func_result(), d as u32);
                }
            }
        }

        self.ai_adv(1);
    }

    /// `static void Cmd_if_type_effectiveness(void)` (battle_ai_script_commands.c:1509)
    pub fn cmd_if_type_effectiveness(&mut self) {
        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        self.set(self.move_result_flags(), 0);
        self.set(self.crit_multiplier(), 1);

        self.set(self.battle_move_damage(), AI_EFFECTIVENESS_x1 as i32);
        let m = self.get(self.ai_ts().move_considered());
        self.set(self.current_move(), m);

        let cm = self.get(self.current_move());
        let ai = self.battler_ai();
        let t = self.get(self.battler_target());
        self.type_calc(cm, ai, t);

        self.ai_scale_type_effectiveness();

        // Store gBattleMoveDamage in a u8 variable because gAIScriptPtr[1] is a u8.
        let damage_var = self.get(self.battle_move_damage()) as u8;

        let c = damage_var == self.ai_b(1);
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_nop_32(void)` (battle_ai_script_commands.c:1545)
    pub fn cmd_nop_32(&mut self) {}

    /// `static void Cmd_nop_33(void)` (battle_ai_script_commands.c:1549)
    pub fn cmd_nop_33(&mut self) {}

    /// `static void Cmd_if_status_in_party(void)` (battle_ai_script_commands.c:1553). FireRed
    /// (FR :1284) picks the party by the argument: 1 is `gEnemyParty`, anything else `gPlayerParty`.
    pub fn cmd_if_status_in_party(&mut self) {
        let player = if self.firered() {
            self.ai_b(1) != 1
        } else {
            let battler_id = match self.ai_b(1) as u32 {
                AI_USER => self.battler_ai(),
                _ => self.get(self.battler_target()),
            };

            self.get_battler_side(battler_id) as u32 == B_SIDE_PLAYER
        };

        let status_to_compare_to = self.ai_w(2);

        let egg = self.e.species_egg;
        for i in 0..PARTY_SIZE as usize {
            let mon = self.party_mon_addr(player, i);
            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let hp = self.get_mon_data(mon, MON_DATA_HP) as u16;
            let status = self.get_mon_data(mon, MON_DATA_STATUS);

            if species as u32 != SPECIES_NONE && species != egg && hp != 0 && status == status_to_compare_to {
                self.ai_jump(6);
                return;
            }
        }

        self.ai_adv(10);
    }

    /// `static void Cmd_if_status_not_in_party(void)` (battle_ai_script_commands.c:1590). FireRed
    /// (FR :1337) picks the party by the argument, as [`Battle::cmd_if_status_in_party`].
    pub fn cmd_if_status_not_in_party(&mut self) {
        let player = if self.firered() {
            self.ai_b(1) != 1
        } else {
            let battler_id = match self.ai_b(1) {
                1 => self.battler_ai(),
                _ => self.get(self.battler_target()),
            };

            self.get_battler_side(battler_id) as u32 == B_SIDE_PLAYER
        };

        let status_to_compare_to = self.ai_w(2);

        let egg = self.e.species_egg;
        for i in 0..PARTY_SIZE as usize {
            let mon = self.party_mon_addr(player, i);
            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let hp = self.get_mon_data(mon, MON_DATA_HP) as u16;
            let status = self.get_mon_data(mon, MON_DATA_STATUS);

            if species as u32 != SPECIES_NONE && species != egg && hp != 0 && status == status_to_compare_to {
                // No return without UBFIX: the loop goes on, and the jump below reads from the
                // advanced pointer.
                self.ai_adv(10);
            }
        }

        self.ai_jump(6);
    }

    /// `static void Cmd_get_weather(void)` (battle_ai_script_commands.c:1629)
    pub fn cmd_get_weather(&mut self) {
        let w = self.get(self.battle_weather()) as u32;
        let ts = self.ai_ts();
        if w & B_WEATHER_RAIN != 0 {
            self.set(ts.func_result(), AI_WEATHER_RAIN);
        }
        if w & B_WEATHER_SANDSTORM != 0 {
            self.set(ts.func_result(), AI_WEATHER_SANDSTORM);
        }
        if w & B_WEATHER_SUN != 0 {
            self.set(ts.func_result(), AI_WEATHER_SUN);
        }
        if w & B_WEATHER_HAIL != 0 {
            self.set(ts.func_result(), AI_WEATHER_HAIL);
        }

        self.ai_adv(1);
    }

    /// `static void Cmd_if_effect(void)` (battle_ai_script_commands.c:1643)
    pub fn cmd_if_effect(&mut self) {
        let m = self.get(self.ai_ts().move_considered()) as usize;
        let c = self.get(self.battle_moves(m).effect()) == self.ai_b(1);
        self.ai_branch(c, 2, 6);
    }

    /// `static void Cmd_if_not_effect(void)` (battle_ai_script_commands.c:1651)
    pub fn cmd_if_not_effect(&mut self) {
        let m = self.get(self.ai_ts().move_considered()) as usize;
        let c = self.get(self.battle_moves(m).effect()) != self.ai_b(1);
        self.ai_branch(c, 2, 6);
    }

    /// `gBattleMons[battler].statStages[gAIScriptPtr[2]]` and `gAIScriptPtr[3]`, as `int`.
    fn ai_stat_stage_and_level(&self) -> (i32, i32) {
        let b = self.ai_user_or_target() as usize;
        let s = self.get(self.battle_mons(b).stat_stages(self.ai_b(2) as usize)) as i32;
        (s, self.ai_b(3) as i32)
    }

    /// `static void Cmd_if_stat_level_less_than(void)` (battle_ai_script_commands.c:1659)
    pub fn cmd_if_stat_level_less_than(&mut self) {
        let (s, l) = self.ai_stat_stage_and_level();
        self.ai_branch(s < l, 4, 8);
    }

    /// `static void Cmd_if_stat_level_more_than(void)` (battle_ai_script_commands.c:1674)
    pub fn cmd_if_stat_level_more_than(&mut self) {
        let (s, l) = self.ai_stat_stage_and_level();
        self.ai_branch(s > l, 4, 8);
    }

    /// `static void Cmd_if_stat_level_equal(void)` (battle_ai_script_commands.c:1689)
    pub fn cmd_if_stat_level_equal(&mut self) {
        let (s, l) = self.ai_stat_stage_and_level();
        self.ai_branch(s == l, 4, 8);
    }

    /// `static void Cmd_if_stat_level_not_equal(void)` (battle_ai_script_commands.c:1704)
    pub fn cmd_if_stat_level_not_equal(&mut self) {
        let (s, l) = self.ai_stat_stage_and_level();
        self.ai_branch(s != l, 4, 8);
    }

    /// The damage calculation of `Cmd_if_can_faint` and `Cmd_if_cant_faint`, up to the
    /// `simulatedRNG` scaling.
    fn ai_faint_damage(&mut self) {
        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        self.set(self.move_result_flags(), 0);
        self.set(self.crit_multiplier(), 1);
        let m = self.get(self.ai_ts().move_considered());
        self.set(self.current_move(), m);
        let ai = self.battler_ai();
        let t = self.get(self.battler_target());
        self.ai_calc_dmg(ai, t);
        let cm = self.get(self.current_move());
        let ai = self.battler_ai();
        let t = self.get(self.battler_target());
        self.type_calc(cm, ai, t);

        let ts = self.ai_ts();
        let idx = self.get(ts.moveset_index()) as usize;
        let rng = self.get(ts.simulated_rng(idx)) as i32;
        let d = self.get(self.battle_move_damage());
        self.set(self.battle_move_damage(), d.wrapping_mul(rng) / 100);
    }

    /// `static void Cmd_if_can_faint(void)` (battle_ai_script_commands.c:1719)
    pub fn cmd_if_can_faint(&mut self) {
        let m = self.get(self.ai_ts().move_considered()) as usize;
        if self.get(self.battle_moves(m).power()) < 2 {
            self.ai_adv(5);
            return;
        }

        self.ai_faint_damage();

        // Moves always do at least 1 damage.
        if self.get(self.battle_move_damage()) == 0 {
            self.set(self.battle_move_damage(), 1);
        }

        let t = self.get(self.battler_target()) as usize;
        let c = (self.get(self.battle_mons(t).hp()) as i32) <= self.get(self.battle_move_damage());
        if c {
            self.ai_jump(1);
        } else {
            self.ai_adv(5);
        }
    }

    /// `static void Cmd_if_cant_faint(void)` (battle_ai_script_commands.c:1748)
    pub fn cmd_if_cant_faint(&mut self) {
        let m = self.get(self.ai_ts().move_considered()) as usize;
        if self.get(self.battle_moves(m).power()) < 2 {
            self.ai_adv(5);
            return;
        }

        self.ai_faint_damage();

        let t = self.get(self.battler_target()) as usize;
        let c = (self.get(self.battle_mons(t).hp()) as i32) > self.get(self.battle_move_damage());
        if c {
            self.ai_jump(1);
        } else {
            self.ai_adv(5);
        }
    }

    /// FireRed's target case of `Cmd_if_has_move` / `Cmd_if_doesnt_have_move`: whether
    /// `BATTLE_HISTORY->usedMoves[gBattlerTarget >> 1][0..8]` holds `mv` (`i != 8`).
    fn fr_history_has_move(&self, mv: u32) -> bool {
        let t = self.get(self.battler_target()) as usize;
        let h = self.ai_history();
        let mut i = 0;
        while i < 8 {
            if self.get(h.used_moves_firered(t >> 1, i)) as u32 == mv {
                break;
            }
            i += 1;
        }
        i != 8
    }

    /// Whether the AI user has `mv` (the `AI_USER` loop of `Cmd_if_has_move`, `i != MAX_MON_MOVES`).
    fn ai_user_has_move(&self, mv: u32) -> bool {
        let ai = self.battler_ai() as usize;
        let mut i = 0;
        while i < MAX_MON_MOVES as usize {
            if self.get(self.battle_mons(ai).moves(i)) as u32 == mv {
                break;
            }
            i += 1;
        }
        i != MAX_MON_MOVES as usize
    }

    /// `static void Cmd_if_has_move(void)` (battle_ai_script_commands.c:1779). FireRed (FR :1531):
    /// `AI_USER_PARTNER` is `AI_USER`; the target's moves are the side's 8 history slots.
    pub fn cmd_if_has_move(&mut self) {
        // `*movePtr` with `movePtr = (u16 *)(gAIScriptPtr + 2)`: an ldrh, unaligned when the
        // command is at an odd address.
        let move_ptr = self.ai_ptr().wrapping_add(2);
        let mv = self.ldrh_register(move_ptr);

        if self.firered() {
            match self.ai_b(1) as u32 {
                AI_USER | AI_USER_PARTNER => {
                    let c = self.ai_user_has_move(mv);
                    self.ai_branch(c, 4, 8);
                }
                AI_TARGET | AI_TARGET_PARTNER => {
                    let c = self.fr_history_has_move(mv);
                    self.ai_branch(c, 4, 8);
                }
                _ => {}
            }
            return;
        }

        match self.ai_b(1) as u32 {
            AI_USER => {
                let ai = self.battler_ai() as usize;
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    if self.get(self.battle_mons(ai).moves(i)) as u32 == mv {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i != MAX_MON_MOVES as usize, 4, 8);
            }
            AI_USER_PARTNER => {
                let p = (self.battler_ai() ^ BIT_FLANK as u8) as usize;
                if self.get(self.battle_mons(p).hp()) == 0 {
                    self.ai_adv(8);
                    return;
                }
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    if self.get(self.battle_mons(p).moves(i)) as u32 == mv {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i != MAX_MON_MOVES as usize, 4, 8);
            }
            AI_TARGET | AI_TARGET_PARTNER => {
                let t = self.get(self.battler_target()) as usize;
                let h = self.ai_history();
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    if self.get(h.used_moves(t).moves(i)) as u32 == mv {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i != MAX_MON_MOVES as usize, 4, 8);
            }
            _ => {}
        }
    }

    /// `static void Cmd_if_doesnt_have_move(void)` (battle_ai_script_commands.c:1831). FireRed
    /// (FR :1565): the target's moves are the side's 8 history slots.
    pub fn cmd_if_doesnt_have_move(&mut self) {
        let move_ptr = self.ai_ptr().wrapping_add(2);
        let mv = self.ldrh_register(move_ptr);

        if self.firered() {
            match self.ai_b(1) as u32 {
                AI_USER | AI_USER_PARTNER => {
                    let c = !self.ai_user_has_move(mv);
                    self.ai_branch(c, 4, 8);
                }
                AI_TARGET | AI_TARGET_PARTNER => {
                    let c = !self.fr_history_has_move(mv);
                    self.ai_branch(c, 4, 8);
                }
                _ => {}
            }
            return;
        }

        match self.ai_b(1) as u32 {
            AI_USER | AI_USER_PARTNER => {
                // UB: no separate check for user partner.
                let ai = self.battler_ai() as usize;
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    if self.get(self.battle_mons(ai).moves(i)) as u32 == mv {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i == MAX_MON_MOVES as usize, 4, 8);
            }
            AI_TARGET | AI_TARGET_PARTNER => {
                let t = self.get(self.battler_target()) as usize;
                let h = self.ai_history();
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    if self.get(h.used_moves(t).moves(i)) as u32 == mv {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i == MAX_MON_MOVES as usize, 4, 8);
            }
            _ => {}
        }
    }

    /// `static void Cmd_if_has_move_with_effect(void)` (battle_ai_script_commands.c:1865)
    pub fn cmd_if_has_move_with_effect(&mut self) {
        let eff = self.ai_b(2);
        match self.ai_b(1) as u32 {
            AI_USER | AI_USER_PARTNER => {
                let ai = self.battler_ai() as usize;
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    let m = self.get(self.battle_mons(ai).moves(i));
                    if m != 0 && self.get(self.battle_moves(m as usize).effect()) == eff {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i != MAX_MON_MOVES as usize, 3, 7);
            }
            AI_TARGET | AI_TARGET_PARTNER if self.firered() => {
                // FireRed (FR :1599): the loop over the side's 8 history slots (it reads
                // `gBattleMons[gBattlerAttacker].moves[0..8]`, past the moves, with no effect)
                // decides nothing: the command always jumps.
                self.ai_jump(3);
            }
            AI_TARGET | AI_TARGET_PARTNER => {
                let ai = self.battler_ai() as usize;
                let t = self.get(self.battler_target()) as usize;
                let h = self.ai_history();
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    // BUG: checks sBattler_AI instead of gBattlerTarget.
                    let used = self.get(h.used_moves(t).moves(i));
                    if self.get(self.battle_mons(ai).moves(i)) != 0 && self.get(self.battle_moves(used as usize).effect()) == eff {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i != MAX_MON_MOVES as usize, 3, 7);
            }
            _ => {}
        }
    }

    /// `static void Cmd_if_doesnt_have_move_with_effect(void)` (battle_ai_script_commands.c:1904)
    pub fn cmd_if_doesnt_have_move_with_effect(&mut self) {
        let eff = self.ai_b(2);
        match self.ai_b(1) as u32 {
            AI_USER | AI_USER_PARTNER => {
                let ai = self.battler_ai() as usize;
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    let m = self.get(self.battle_mons(ai).moves(i));
                    if m != 0 && self.get(self.battle_moves(m as usize).effect()) == eff {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i == MAX_MON_MOVES as usize, 3, 7);
            }
            AI_TARGET | AI_TARGET_PARTNER if self.firered() => {
                // FireRed (FR :1628): the loop over the side's 8 history slots decides nothing:
                // the command always goes on.
                self.ai_adv(7);
            }
            AI_TARGET | AI_TARGET_PARTNER => {
                let t = self.get(self.battler_target()) as usize;
                let h = self.ai_history();
                let mut i = 0;
                while i < MAX_MON_MOVES as usize {
                    let used = self.get(h.used_moves(t).moves(i));
                    if used != 0 && self.get(self.battle_moves(used as usize).effect()) == eff {
                        break;
                    }
                    i += 1;
                }
                self.ai_branch(i == MAX_MON_MOVES as usize, 3, 7);
            }
            _ => {}
        }
    }

    /// `static void Cmd_if_any_move_disabled_or_encored(void)` (battle_ai_script_commands.c:1937)
    pub fn cmd_if_any_move_disabled_or_encored(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let ds = self.disable_structs(b);

        if self.ai_b(2) == 0 {
            let c = self.get(ds.disabled_move()) as u32 != MOVE_NONE;
            self.ai_branch(c, 3, 7);
        } else if self.ai_b(2) != 1 {
            self.ai_adv(7);
        } else {
            let c = self.get(ds.encored_move()) as u32 != MOVE_NONE;
            self.ai_branch(c, 3, 7);
        }
    }

    /// `static void Cmd_if_curr_move_disabled_or_encored(void)` (battle_ai_script_commands.c:1966)
    pub fn cmd_if_curr_move_disabled_or_encored(&mut self) {
        let a = self.get(self.active_battler()) as usize;
        let ds = self.disable_structs(a);
        let considered = self.get(self.ai_ts().move_considered());
        match self.ai_b(1) {
            0 => {
                let c = self.get(ds.disabled_move()) == considered;
                self.ai_branch(c, 2, 6);
            }
            1 => {
                let c = self.get(ds.encored_move()) == considered;
                self.ai_branch(c, 2, 6);
            }
            _ => self.ai_adv(6),
        }
    }

    /// `static void Cmd_flee(void)` (battle_ai_script_commands.c:1988)
    pub fn cmd_flee(&mut self) {
        let ts = self.ai_ts();
        self.update(ts.ai_action(), |x| x | (AI_ACTION_DONE | AI_ACTION_FLEE | AI_ACTION_DO_NOT_ATTACK));
    }

    /// `static void Cmd_if_random_safari_flee(void)` (battle_ai_script_commands.c:1993). FireRed
    /// (FR :1713) scales the escape factor by the rock and bait counters.
    pub fn cmd_if_random_safari_flee(&mut self) {
        let safari_flee_rate = if self.firered() {
            // FireRed's `safariRockThrowCounter` and `safariBaitThrowCounter` are at the offsets
            // of Emerald's `safariGoNearCounter` and `safariPkblThrowCounter`.
            let bs = self.battle_struct();
            let factor = self.get(bs.safari_escape_factor());
            let mut rate: u8;
            if self.get(bs.safari_go_near_counter()) != 0 {
                rate = (factor as u32 * 2) as u8;
                if rate > 20 {
                    rate = 20;
                }
            } else if self.get(bs.safari_pkbl_throw_counter()) != 0 {
                rate = factor / 4;
                if rate == 0 {
                    rate = 1;
                }
            } else {
                rate = factor;
            }
            (rate as u32 * 5) as u8
        } else {
            (self.get(self.battle_struct().safari_escape_factor()) as u32 * 5) as u8 // Safari flee rate, from 0-20.
        };

        let r = self.random("Cmd_if_random_safari_flee");
        if ((r % 100) as u8) < safari_flee_rate {
            self.ai_jump(1);
        } else {
            self.ai_adv(5);
        }
    }

    /// `static void Cmd_watch(void)` (battle_ai_script_commands.c:2003)
    pub fn cmd_watch(&mut self) {
        let ts = self.ai_ts();
        self.update(ts.ai_action(), |x| x | (AI_ACTION_DONE | AI_ACTION_WATCH | AI_ACTION_DO_NOT_ATTACK));
    }

    /// `static void Cmd_get_hold_effect(void)` (battle_ai_script_commands.c:2008). FireRed (FR :1743):
    /// a player-side battler's is the recorded hold effect itself (`itemEffects[side]`).
    pub fn cmd_get_hold_effect(&mut self) {
        let b = self.ai_user_or_target();

        if self.firered() {
            let r = if self.get_battler_side(b) as u32 == B_SIDE_PLAYER {
                let side = self.ai_history_side(b);
                self.get(self.ai_history().item_effects(side)) as u32
            } else {
                let it = self.get(self.battle_mons(b as usize).item());
                self.item_id_get_hold_effect(it) as u32
            };
            self.set(self.ai_ts().func_result(), r);
            self.ai_adv(2);
            return;
        }

        let r = if self.get(self.active_battler()) != b {
            let it = self.get(self.ai_history().item_effects(b as usize));
            self.item_id_get_hold_effect(it as u16)
        } else {
            let it = self.get(self.battle_mons(b as usize).item());
            self.item_id_get_hold_effect(it)
        };
        self.set(self.ai_ts().func_result(), r as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_if_holds_item(void)` (battle_ai_script_commands.c:2025)
    pub fn cmd_if_holds_item(&mut self) {
        let w = self.ai_b(1);
        let battler_id = self.battle_ai_get_wanted_battler(w);

        let item: u16 = if (battler_id as u32 & BIT_SIDE) == (self.battler_ai() as u32 & BIT_SIDE) {
            self.get(self.battle_mons(battler_id as usize).item())
        } else {
            self.get(self.ai_history().item_effects(battler_id as usize)) as u16
        };

        let item_hi = self.ai_b(2);
        let item_lo = self.ai_b(3);

        let c = (item_lo | item_hi) as u16 == item;
        self.ai_branch(c, 4, 8);
    }

    /// `static void Cmd_get_gender(void)` (battle_ai_script_commands.c:2052)
    pub fn cmd_get_gender(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let species = self.get(self.battle_mons(b).species());
        let pers = self.get(self.battle_mons(b).personality());
        let g = self.get_gender_from_species_and_personality(species, pers);
        self.set(self.ai_ts().func_result(), g as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_is_first_turn_for(void)` (battle_ai_script_commands.c:2066)
    pub fn cmd_is_first_turn_for(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let v = self.get(self.disable_structs(b).is_first_turn());
        self.set(self.ai_ts().func_result(), v as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_get_stockpile_count(void)` (battle_ai_script_commands.c:2080)
    pub fn cmd_get_stockpile_count(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let v = self.get(self.disable_structs(b).stockpile_counter());
        self.set(self.ai_ts().func_result(), v as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_is_double_battle(void)` (battle_ai_script_commands.c:2094)
    pub fn cmd_is_double_battle(&mut self) {
        let v = self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE;
        self.set(self.ai_ts().func_result(), v);

        self.ai_adv(1);
    }

    /// `static void Cmd_get_used_held_item(void)` (battle_ai_script_commands.c:2101)
    pub fn cmd_get_used_held_item(&mut self) {
        let b = self.ai_user_or_target() as usize;
        // `*(u8 *)&gBattleStruct->usedHeldItems[battlerId]`: the low byte.
        let a = self.battle_struct().used_held_items(b).addr;
        let v = self.r8(a);
        self.set(self.ai_ts().func_result(), v as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_get_move_type_from_result(void)` (battle_ai_script_commands.c:2115)
    pub fn cmd_get_move_type_from_result(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.func_result()) as usize;
        let v = self.get(self.battle_moves(m).type_());
        self.set(ts.func_result(), v as u32);

        self.ai_adv(1);
    }

    /// `static void Cmd_get_move_power_from_result(void)` (battle_ai_script_commands.c:2122)
    pub fn cmd_get_move_power_from_result(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.func_result()) as usize;
        let v = self.get(self.battle_moves(m).power());
        self.set(ts.func_result(), v as u32);

        self.ai_adv(1);
    }

    /// `static void Cmd_get_move_effect_from_result(void)` (battle_ai_script_commands.c:2129)
    pub fn cmd_get_move_effect_from_result(&mut self) {
        let ts = self.ai_ts();
        let m = self.get(ts.func_result()) as usize;
        let v = self.get(self.battle_moves(m).effect());
        self.set(ts.func_result(), v as u32);

        self.ai_adv(1);
    }

    /// `static void Cmd_get_protect_count(void)` (battle_ai_script_commands.c:2136)
    pub fn cmd_get_protect_count(&mut self) {
        let b = self.ai_user_or_target() as usize;
        let v = self.get(self.disable_structs(b).protect_uses());
        self.set(self.ai_ts().func_result(), v as u32);

        self.ai_adv(2);
    }

    /// `static void Cmd_nop_52(void)` (battle_ai_script_commands.c:2150)
    pub fn cmd_nop_52(&mut self) {}

    /// `static void Cmd_nop_53(void)` (battle_ai_script_commands.c:2154)
    pub fn cmd_nop_53(&mut self) {}

    /// `static void Cmd_nop_54(void)` (battle_ai_script_commands.c:2158)
    pub fn cmd_nop_54(&mut self) {}

    /// `static void Cmd_nop_55(void)` (battle_ai_script_commands.c:2162)
    pub fn cmd_nop_55(&mut self) {}

    /// `static void Cmd_nop_56(void)` (battle_ai_script_commands.c:2166)
    pub fn cmd_nop_56(&mut self) {}

    /// `static void Cmd_nop_57(void)` (battle_ai_script_commands.c:2170)
    pub fn cmd_nop_57(&mut self) {}

    /// `static void Cmd_call(void)` (battle_ai_script_commands.c:2174)
    pub fn ai_cmd_call(&mut self) {
        let ret = self.ai_ptr().wrapping_add(5);
        self.ai_stack_push_var(ret);
        self.ai_jump(1);
    }

    /// `static void Cmd_goto(void)` (battle_ai_script_commands.c:2180)
    pub fn ai_cmd_goto(&mut self) {
        self.ai_jump(1);
    }

    /// `static void Cmd_end(void)` (battle_ai_script_commands.c:2185)
    pub fn ai_cmd_end(&mut self) {
        if !self.ai_stack_pop() {
            let ts = self.ai_ts();
            self.update(ts.ai_action(), |x| x | AI_ACTION_DONE);
        }
    }

    /// `static void Cmd_if_level_cond(void)` (battle_ai_script_commands.c:2191); FireRed's
    /// `Cmd_if_level_compare` (FR :1902) is the same.
    pub fn cmd_if_level_cond(&mut self) {
        let ai = self.battler_ai() as usize;
        let t = self.get(self.battler_target()) as usize;
        let la = self.get(self.battle_mons(ai).level());
        let lt = self.get(self.battle_mons(t).level());
        match self.ai_b(1) {
            0 => self.ai_branch(la > lt, 2, 6),  // greater than
            1 => self.ai_branch(la < lt, 2, 6),  // less than
            2 => self.ai_branch(la == lt, 2, 6), // equal
            _ => {}
        }
    }

    /// `static void Cmd_if_target_taunted(void)` (battle_ai_script_commands.c:2216)
    pub fn cmd_if_target_taunted(&mut self) {
        let t = self.get(self.battler_target()) as usize;
        let c = self.get(self.disable_structs(t).taunt_timer()) != 0;
        self.ai_branch(c, 1, 5);
    }

    /// `static void Cmd_if_target_not_taunted(void)` (battle_ai_script_commands.c:2224)
    pub fn cmd_if_target_not_taunted(&mut self) {
        let t = self.get(self.battler_target()) as usize;
        let c = self.get(self.disable_structs(t).taunt_timer()) == 0;
        self.ai_branch(c, 1, 5);
    }

    /// `static void Cmd_if_target_is_ally(void)` (battle_ai_script_commands.c:2232)
    pub fn cmd_if_target_is_ally(&mut self) {
        let c = (self.battler_ai() as u32 & BIT_SIDE) == (self.get(self.battler_target()) as u32 & BIT_SIDE);
        self.ai_branch(c, 1, 5);
    }

    /// `static void Cmd_if_flash_fired(void)` (battle_ai_script_commands.c:2240)
    pub fn cmd_if_flash_fired(&mut self) {
        let w = self.ai_b(1);
        let battler_id = self.battle_ai_get_wanted_battler(w) as usize;

        let flags = self.deref::<ResourceFlags>(self.battle_resources().flags());
        let c = self.get(flags.flags(battler_id)) & RESOURCE_FLAG_FLASH_FIRE != 0;
        self.ai_branch(c, 2, 6);
    }

    /// `static void AIStackPushVar(const u8 *var)` (battle_ai_script_commands.c:2250)
    pub fn ai_stack_push_var(&mut self, var: u32 /* u8 *var (an address) */) {
        let st = self.ai_stack();
        let size = self.get(st.size());
        self.set(st.size(), size.wrapping_add(1));
        self.set(st.ptr(size as usize), var);
    }

    /// `static void UNUSED AIStackPushVar_cursor(void)` (battle_ai_script_commands.c:2255)
    pub fn ai_stack_push_var_cursor(&mut self) {
        let p = self.ai_ptr();
        self.ai_stack_push_var(p);
    }

    /// `static bool8 AIStackPop(void)` (battle_ai_script_commands.c:2260)
    pub fn ai_stack_pop(&mut self) -> bool {
        let st = self.ai_stack();
        if self.get(st.size()) != 0 {
            self.update(st.size(), |x| x.wrapping_sub(1));
            let size = self.get(st.size());
            let p = self.get(st.ptr(size as usize));
            self.set_ai_ptr(p);
            true
        } else {
            false
        }
    }
}
