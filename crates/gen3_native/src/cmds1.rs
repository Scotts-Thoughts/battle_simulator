//! Ported from the decomp: `battle_script_commands.c`, lines 1–3600 (Emerald, the owner's v1.6.0
//! build). In this range the stp build and pret's differ only in names (`gTakenDmg` / `gBideDmg`,
//! `HITMARKER_IGNORE_SAFEGUARD` / `HITMARKER_STATUS_ABILITY_EFFECT`, ...), not in behaviour.
//!
//! FireRed (`self.firered()`): `Cmd_accuracycheck`, `Cmd_critcalc`, `SetMoveEffect`,
//! `Cmd_seteffectwithchance`, `Cmd_tryfaintmon`, `Cmd_cleareffectsonfaint`, `Cmd_getexp` and
//! `Cmd_checkteamslost` carry FireRed's differences inline; the other functions here are the same
//! in both games (`Cmd_attackanimation`'s multi-hit argument only matters to Emerald's emitter).

#![allow(clippy::all)]

use crate::consts::emerald as em;
use crate::consts::firered as fr;
use crate::prelude::*;

/// `gSaveBlock1Ptr->enigmaBerry.holdEffect`: `enigmaBerry` is at 0x31F8 of `struct SaveBlock1`
/// (the same struct in pret's and the stp build), `holdEffect` at 0x2E of `struct EnigmaBerry`
/// (`struct Berry2` is 0x1C bytes, then `itemEffect[18]`).
const SAVEBLOCK1_ENIGMA_BERRY_HOLD_EFFECT: u32 = 0x31F8 + 0x2E;
/// FireRed's: `enigmaBerry` is at 0x30EC of its `struct SaveBlock1` (the same `struct EnigmaBerry`).
const SAVEBLOCK1_ENIGMA_BERRY_HOLD_EFFECT_FR: u32 = 0x30EC + 0x2E;

impl<'e> Battle<'e> {
    // --- Helpers (macros of the C file and its headers) ------------------------------------------

    #[inline]
    fn atk(&self) -> u8 {
        self.get(self.battler_attacker())
    }

    #[inline]
    fn tgt(&self) -> u8 {
        self.get(self.battler_target())
    }

    #[inline]
    fn eff(&self) -> u8 {
        self.get(self.effect_battler())
    }

    #[inline]
    fn act(&self) -> u8 {
        self.get(self.active_battler())
    }

    #[inline]
    fn cur_move(&self) -> u16 {
        self.get(self.current_move())
    }

    #[inline]
    fn hm(&self) -> u32 {
        self.get(self.hit_marker())
    }

    #[inline]
    fn hm_or(&mut self, v: u32) {
        self.update(self.hit_marker(), |h| h | v)
    }

    #[inline]
    fn hm_clear(&mut self, v: u32) {
        self.update(self.hit_marker(), |h| h & !v)
    }

    #[inline]
    fn mrf(&self) -> u8 {
        self.get(self.move_result_flags())
    }

    #[inline]
    fn mrf_or(&mut self, v: u32) {
        self.update(self.move_result_flags(), |f| f | v as u8)
    }

    #[inline]
    fn mrf_clear(&mut self, v: u32) {
        self.update(self.move_result_flags(), |f| f & !(v as u8))
    }

    #[inline]
    fn bcomm(&self, i: u32) -> F<u8> {
        self.battle_communication(i as usize)
    }

    #[inline]
    fn dmg(&self) -> i32 {
        self.get(self.battle_move_damage())
    }

    #[inline]
    fn set_dmg(&mut self, v: i32) {
        self.set(self.battle_move_damage(), v)
    }

    #[inline]
    fn exec_flags(&self) -> u32 {
        self.get(self.battle_controller_exec_flags())
    }

    /// `gBitTable[i]` (ROM).
    fn c1_bit_table(&self, i: u32) -> u32 {
        let a = self.sym_addr("gBitTable");
        self.r32(a + i * 4)
    }

    /// `gBattlescriptCurrInstr = <script>`.
    fn goto_script(&mut self, name: &str) {
        let a = self.sym_addr(name);
        self.set_instr(a)
    }

    /// `BattleScriptPush(gBattlescriptCurrInstr + 1)`.
    fn push_next(&mut self) {
        let p = self.instr().wrapping_add(1);
        self.battle_script_push(p);
    }

    /// `IS_BATTLER_OF_TYPE(battler, type)`.
    fn c1_is_battler_of_type(&self, b: u8, t: u32) -> bool {
        let m = self.battle_mons(b as usize);
        self.get(m.type1()) as u32 == t || self.get(m.type2()) as u32 == t
    }

    /// `WEATHER_HAS_EFFECT` (`AbilityBattleEffects(ABILITYEFFECT_CHECK_ON_FIELD, ...)` writes
    /// `gLastUsedAbility`, so it is called as the C calls it).
    fn weather_has_effect(&mut self) -> bool {
        self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
            && self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0
    }

    /// `GET_MOVE_TYPE(move, type)`.
    fn get_move_type(&self, mv: u16) -> u8 {
        let d = self.get(self.battle_struct().dynamic_move_type());
        if d != 0 {
            d & DYNAMIC_TYPE_MASK as u8
        } else {
            self.get(self.battle_moves(mv as usize).type_())
        }
    }

    /// `DEFENDER_IS_PROTECTED`.
    fn defender_is_protected(&self) -> bool {
        self.get(self.protect_structs(self.tgt() as usize).protected()) != 0
            && self.get(self.battle_moves(self.cur_move() as usize).flags()) as u32 & FLAG_PROTECT_AFFECTED != 0
    }

    /// `GET_BATTLER_SIDE(battler)` (`GetBattlerPosition(battler) & BIT_SIDE`).
    fn get_battler_side_m(&mut self, b: u8) -> u8 {
        self.get_battler_position(b) & BIT_SIDE as u8
    }

    /// The hold effect and its parameter of battler `b`'s item (`gEnigmaBerries` for the Enigma
    /// Berry, else `ItemId_GetHoldEffect` and `ItemId_GetHoldEffectParam`).
    fn battler_hold_effect_and_param(&mut self, b: u8) -> (u8, u8) {
        let item = self.get(self.battle_mons(b as usize).item());
        if item as u32 == ITEM_ENIGMA_BERRY {
            let e = self.enigma_berries(b as usize);
            (self.get(e.hold_effect()), self.get(e.hold_effect_param()))
        } else {
            let he = self.item_id_get_hold_effect(item);
            let item = self.get(self.battle_mons(b as usize).item());
            let p = self.item_id_get_hold_effect_param(item);
            (he, p)
        }
    }

    /// `sStatusFlagsForMoveEffects[i]` (ROM).
    fn status_flags_for_move_effect(&self, i: u8) -> u32 {
        let a = self.sym_addr("sStatusFlagsForMoveEffects");
        self.r32(a + i as u32 * 4)
    }

    /// `sMoveEffectBS_Ptrs[i]` (ROM).
    fn move_effect_bs_ptr(&self, i: u8) -> u32 {
        let a = self.sym_addr("sMoveEffectBS_Ptrs");
        self.r32(a + i as u32 * 4)
    }

    /// `BattleScriptPush(gBattlescriptCurrInstr + 1); gBattlescriptCurrInstr =
    /// sMoveEffectBS_Ptrs[gBattleCommunication[MOVE_EFFECT_BYTE]];`
    fn push_next_and_goto_move_effect_script(&mut self) {
        self.push_next();
        let e = self.get(self.bcomm(MOVE_EFFECT_BYTE));
        let bs = self.move_effect_bs_ptr(e);
        self.set_instr(bs);
    }

    /// `bool8 BtlCtrl_OakOldMan_TestState2Flag(u8 mask)` (FireRed's
    /// battle_controller_oak_old_man.c): `gBattleStruct->simulatedInputState[2] & mask`.
    fn c1_oak_old_man_test_state2_flag(&self, mask: u8) -> bool {
        self.get(self.battle_struct().simulated_input_state(2)) & mask != 0
    }

    /// `static u8 AttacksThisTurn(u8 battlerId, u16 move)` (battle_script_commands.c:8149). The
    /// generated stubs have no method for it (its definition line carries a comment); this is a
    /// private copy for this file.
    fn cmds1_attacks_this_turn(&mut self, _battler_id: u8, mv: u16) -> u8 {
        let effect = |b: &Self| b.get(b.battle_moves(mv as usize).effect()) as u32;
        // first argument is unused
        if effect(self) == EFFECT_SOLAR_BEAM && self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0 {
            return 2;
        }
        let e = effect(self);
        if e == EFFECT_SKULL_BASH
            || e == EFFECT_RAZOR_WIND
            || e == EFFECT_SKY_ATTACK
            || e == EFFECT_SOLAR_BEAM
            || e == EFFECT_SEMI_INVULNERABLE
            || e == EFFECT_BIDE
        {
            if self.hm() & HITMARKER_CHARGING != 0 {
                return 1;
            }
        }
        2
    }

    // --- The commands ----------------------------------------------------------------------------

    /// `static void Cmd_attackcanceler(void)` (battle_script_commands.c:918)
    pub fn cmd_attackcanceler(&mut self) {
        let mut i: i32;

        if self.get(self.battle_outcome()) != 0 {
            self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
            return;
        }
        if self.get(self.battle_mons(self.atk() as usize).hp()) == 0 && self.hm() & HITMARKER_NO_ATTACKSTRING == 0 {
            self.hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
            self.goto_script("BattleScript_MoveEnd");
            return;
        }
        if self.atk_canceller_unable_to_use_move() != 0 {
            return;
        }
        let t = self.tgt();
        if self.ability_battle_effects(ABILITYEFFECT_MOVES_BLOCK as u8, t, 0, 0, 0) != 0 {
            return;
        }
        {
            let a = self.atk() as usize;
            let pos = self.get(self.curr_move_pos()) as usize;
            if self.get(self.battle_mons(a).pp(pos)) == 0
                && self.cur_move() as u32 != MOVE_STRUGGLE
                && self.hm() & (HITMARKER_ALLOW_NO_PP | HITMARKER_NO_ATTACKSTRING) == 0
                && self.get(self.battle_mons(a).status2()) & STATUS2_MULTIPLETURNS == 0
            {
                self.goto_script("BattleScript_NoPPForMove");
                self.mrf_or(MOVE_RESULT_MISSED);
                return;
            }
        }

        self.hm_clear(HITMARKER_ALLOW_NO_PP);

        if self.hm() & HITMARKER_OBEYS == 0 && self.get(self.battle_mons(self.atk() as usize).status2()) & STATUS2_MULTIPLETURNS == 0 {
            i = self.is_mon_disobedient() as i32; // why use the 'i' variable...?
            match i {
                0 => {}
                2 => {
                    self.hm_or(HITMARKER_OBEYS);
                    return;
                }
                _ => {
                    self.mrf_or(MOVE_RESULT_MISSED);
                    return;
                }
            }
        }

        self.hm_or(HITMARKER_OBEYS);

        if self.get(self.protect_structs(self.tgt() as usize).bounce_move()) != 0
            && self.get(self.battle_moves(self.cur_move() as usize).flags()) as u32 & FLAG_MAGIC_COAT_AFFECTED != 0
        {
            let (a, t) = (self.atk(), self.tgt());
            self.pressure_pp_lose(a, t, MOVE_MAGIC_COAT as u16);
            self.set(self.protect_structs(self.tgt() as usize).bounce_move(), 0);
            self.battle_script_push_cursor();
            self.goto_script("BattleScript_MagicCoatBounce");
            return;
        }

        i = 0;
        while i < self.get(self.battlers_count()) as i32 {
            let bt = self.get(self.battler_by_turn_order(i as usize));
            if self.get(self.protect_structs(bt as usize).steal_move()) != 0
                && self.get(self.battle_moves(self.cur_move() as usize).flags()) as u32 & FLAG_SNATCH_AFFECTED != 0
            {
                let a = self.atk();
                self.pressure_pp_lose(a, bt, MOVE_SNATCH as u16);
                let bt = self.get(self.battler_by_turn_order(i as usize));
                self.set(self.protect_structs(bt as usize).steal_move(), 0);
                let bt = self.get(self.battler_by_turn_order(i as usize));
                self.set(self.battle_scripting().battler(), bt);
                self.battle_script_push_cursor();
                self.goto_script("BattleScript_SnatchedMove");
                return;
            }
            i += 1;
        }

        if self.get(self.special_statuses(self.tgt() as usize).lightning_rod_redirected()) != 0 {
            self.set(self.special_statuses(self.tgt() as usize).lightning_rod_redirected(), 0);
            self.set(self.last_used_ability(), ABILITY_LIGHTNING_ROD as u8);
            self.battle_script_push_cursor();
            self.goto_script("BattleScript_TookAttack");
            let (t, ab) = (self.tgt(), self.get(self.last_used_ability()));
            self.record_ability_battle(t, ab);
        } else if self.defender_is_protected()
            && (self.cur_move() as u32 != MOVE_CURSE || self.c1_is_battler_of_type(self.atk(), TYPE_GHOST))
            && ({
                let m = self.cur_move();
                !self.is_two_turns_move(m)
            } || self.get(self.battle_mons(self.atk() as usize).status2()) & STATUS2_MULTIPLETURNS != 0)
        {
            let a = self.atk();
            self.cancel_multi_turn_moves(a);
            self.mrf_or(MOVE_RESULT_MISSED);
            let t = self.tgt() as usize;
            self.set(self.last_landed_moves(t), 0);
            self.set(self.last_hit_by_type(t), 0);
            self.set(self.bcomm(MISS_TYPE), B_MSG_PROTECTED as u8);
            self.adv(1);
        } else {
            self.adv(1);
        }
    }

    /// `static void JumpIfMoveFailed(u8 adder, u16 move)` (battle_script_commands.c:1012)
    pub fn jump_if_move_failed(&mut self, adder: u8, move_: u16) {
        let mut bs_ptr = self.instr().wrapping_add(adder as u32);
        if self.mrf() as u32 & MOVE_RESULT_NO_EFFECT != 0 {
            let t = self.tgt() as usize;
            self.set(self.last_landed_moves(t), 0);
            self.set(self.last_hit_by_type(t), 0);
            bs_ptr = self.iw(1);
        } else {
            self.try_set_destiny_bond_to_happen();
            let t = self.tgt();
            if self.ability_battle_effects(ABILITYEFFECT_ABSORBING as u8, t, 0, 0, move_) != 0 {
                return;
            }
        }
        self.set_instr(bs_ptr);
    }

    /// `static void Cmd_jumpifaffectedbyprotect(void)` (battle_script_commands.c:1030)
    pub fn cmd_jumpifaffectedbyprotect(&mut self) {
        if self.defender_is_protected() {
            self.mrf_or(MOVE_RESULT_MISSED);
            self.jump_if_move_failed(5, 0);
            self.set(self.bcomm(MISS_TYPE), B_MSG_PROTECTED as u8);
        } else {
            self.adv(5);
        }
    }

    /// `static bool8 JumpIfMoveAffectedByProtect(u16 move)` (battle_script_commands.c:1044)
    pub fn jump_if_move_affected_by_protect(&mut self, move_: u16) -> bool {
        let mut affected = false;
        if self.defender_is_protected() {
            self.mrf_or(MOVE_RESULT_MISSED);
            self.jump_if_move_failed(7, move_);
            self.set(self.bcomm(MISS_TYPE), B_MSG_PROTECTED as u8);
            affected = true;
        }
        affected
    }

    /// `static bool8 AccuracyCalcHelper(u16 move)` (battle_script_commands.c:1057)
    pub fn accuracy_calc_helper(&mut self, move_: u16) -> bool {
        let t = self.tgt() as usize;
        if self.get(self.statuses3(t)) & STATUS3_ALWAYS_HITS != 0 && self.get(self.disable_structs(t).battler_with_sure_hit()) == self.atk() {
            self.jump_if_move_failed(7, move_);
            return true;
        }

        if self.hm() & HITMARKER_IGNORE_ON_AIR == 0 && self.get(self.statuses3(self.tgt() as usize)) & STATUS3_ON_AIR != 0 {
            self.mrf_or(MOVE_RESULT_MISSED);
            self.jump_if_move_failed(7, move_);
            return true;
        }

        self.hm_clear(HITMARKER_IGNORE_ON_AIR);

        if self.hm() & HITMARKER_IGNORE_UNDERGROUND == 0 && self.get(self.statuses3(self.tgt() as usize)) & STATUS3_UNDERGROUND != 0 {
            self.mrf_or(MOVE_RESULT_MISSED);
            self.jump_if_move_failed(7, move_);
            return true;
        }

        self.hm_clear(HITMARKER_IGNORE_UNDERGROUND);

        if self.hm() & HITMARKER_IGNORE_UNDERWATER == 0 && self.get(self.statuses3(self.tgt() as usize)) & STATUS3_UNDERWATER != 0 {
            self.mrf_or(MOVE_RESULT_MISSED);
            self.jump_if_move_failed(7, move_);
            return true;
        }

        self.hm_clear(HITMARKER_IGNORE_UNDERWATER);

        let effect = |b: &Self| b.get(b.battle_moves(move_ as usize).effect()) as u32;
        if (self.weather_has_effect() && self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN != 0 && effect(self) == EFFECT_THUNDER)
            || (effect(self) == EFFECT_ALWAYS_HIT || effect(self) == EFFECT_VITAL_THROW)
        {
            self.jump_if_move_failed(7, move_);
            return true;
        }

        false
    }

    /// `static void Cmd_accuracycheck(void)` (battle_script_commands.c:1102)
    pub fn cmd_accuracycheck(&mut self) {
        let mut move_ = self.ih(5);

        if self.firered() {
            // FireRed: the first (rival) battle and the Pokédude battle skip the accuracy check.
            // `move` is the operand: `gBattleMoves[NO_ACC_CALC].power` reads past the table (ROM).
            let flags = self.get(self.battle_type_flags());
            let power = self.get(self.battle_moves(move_ as usize).power());
            let a = self.atk();
            // GetBattlerSide only reads memory: evaluated once.
            let player = self.get_battler_side(a) as u32 == B_SIDE_PLAYER;
            if (flags & BATTLE_TYPE_FIRST_BATTLE != 0 && !self.c1_oak_old_man_test_state2_flag(1) && power != 0 && player)
                || (flags & BATTLE_TYPE_FIRST_BATTLE != 0 && !self.c1_oak_old_man_test_state2_flag(2) && power == 0 && player)
                || flags & fr::BATTLE_TYPE_POKEDUDE != 0
            {
                self.jump_if_move_failed(7, move_);
                return;
            }
        }

        if move_ as u32 == NO_ACC_CALC || move_ as u32 == NO_ACC_CALC_CHECK_LOCK_ON {
            let t = self.tgt() as usize;
            if self.get(self.statuses3(t)) & STATUS3_ALWAYS_HITS != 0
                && move_ as u32 == NO_ACC_CALC_CHECK_LOCK_ON
                && self.get(self.disable_structs(t).battler_with_sure_hit()) == self.atk()
            {
                self.adv(7);
            } else if self.get(self.statuses3(t)) & (STATUS3_ON_AIR | STATUS3_UNDERGROUND | STATUS3_UNDERWATER) != 0 {
                let p = self.iw(1);
                self.set_instr(p);
            } else if !self.jump_if_move_affected_by_protect(0) {
                self.adv(7);
            }
        } else {
            let mut buff: i8;
            let mut calc: u16;

            if move_ as u32 == ACC_CURR_MOVE {
                move_ = self.cur_move();
            }

            let type_ = self.get_move_type(move_);

            if self.jump_if_move_affected_by_protect(move_) {
                return;
            }
            if self.accuracy_calc_helper(move_) {
                return;
            }

            let (a, t) = (self.atk() as usize, self.tgt() as usize);
            if self.get(self.battle_mons(t).status2()) & STATUS2_FORESIGHT != 0 {
                let acc = self.get(self.battle_mons(a).stat_stages(STAT_ACC as usize)) as u8;
                buff = acc as i8;
            } else {
                let acc = self.get(self.battle_mons(a).stat_stages(STAT_ACC as usize)) as u8;
                let ev = self.get(self.battle_mons(t).stat_stages(STAT_EVASION as usize)) as i32;
                buff = (acc as i32 + DEFAULT_STAT_STAGE as i32 - ev) as i8;
            }

            if (buff as i32) < MIN_STAT_STAGE as i32 {
                buff = MIN_STAT_STAGE as i8;
            }
            if buff as i32 > MAX_STAT_STAGE as i32 {
                buff = MAX_STAT_STAGE as i8;
            }

            let mut move_acc = self.get(self.battle_moves(move_ as usize).accuracy());
            // check Thunder on sunny weather
            if self.weather_has_effect()
                && self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0
                && self.get(self.battle_moves(move_ as usize).effect()) as u32 == EFFECT_THUNDER
            {
                move_acc = 50;
            }

            let ratios = self.sym_addr("sAccuracyStageRatios");
            // `struct StatFractions` is padded to 4 bytes (agbcc).
            let dividend = self.r8(ratios + buff as u8 as u32 * 4);
            let divisor = self.r8(ratios + buff as u8 as u32 * 4 + 1);
            calc = (dividend as i32 * move_acc as i32) as u16;
            if divisor == 0 {
                self.unsupported("division by zero in Cmd_accuracycheck");
            }
            calc /= divisor as u16;

            let (a, t) = (self.atk() as usize, self.tgt() as usize);
            if self.get(self.battle_mons(a).ability()) as u32 == ABILITY_COMPOUND_EYES {
                calc = ((calc as i32 * 130) / 100) as u16; // 1.3 compound eyes boost
            }
            if self.weather_has_effect()
                && self.get(self.battle_mons(t).ability()) as u32 == ABILITY_SAND_VEIL
                && self.get(self.battle_weather()) as u32 & B_WEATHER_SANDSTORM != 0
            {
                calc = ((calc as i32 * 80) / 100) as u16; // 1.2 sand veil loss
            }
            if self.get(self.battle_mons(a).ability()) as u32 == ABILITY_HUSTLE && (type_ as u32) < TYPE_MYSTERY {
                calc = ((calc as i32 * 80) / 100) as u16; // 1.2 hustle loss
            }

            let t = self.tgt();
            let (hold_effect, param) = self.battler_hold_effect_and_param(t);

            self.set(self.potential_item_effect_battler(), self.tgt());

            if hold_effect as u32 == HOLD_EFFECT_EVASION_UP {
                calc = ((calc as i32 * (100 - param as i32)) / 100) as u16;
            }

            // final calculation
            if self.trace { eprintln!("[native]   accuracy: move {move_} acc {move_acc} buff {buff} calc {calc} atk {} tgt {}", self.atk(), self.tgt()); }
            if (self.random("Cmd_accuracycheck") as i32 % 100 + 1) > calc as i32 {
                self.mrf_or(MOVE_RESULT_MISSED);
                let target = self.get(self.battle_moves(move_ as usize).target()) as u32;
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                    && (target == MOVE_TARGET_BOTH || target == MOVE_TARGET_FOES_AND_ALLY)
                {
                    self.set(self.bcomm(MISS_TYPE), B_MSG_AVOIDED_ATK as u8);
                } else {
                    self.set(self.bcomm(MISS_TYPE), B_MSG_MISSED as u8);
                }

                self.check_wonder_guard_and_levitate();
            }
            self.jump_if_move_failed(7, move_);
        }
    }

    /// `static void Cmd_attackstring(void)` (battle_script_commands.c:1194)
    pub fn cmd_attackstring(&mut self) {
        if self.exec_flags() != 0 {
            return;
        }

        if self.hm() & (HITMARKER_NO_ATTACKSTRING | HITMARKER_ATTACKSTRING_PRINTED) == 0 {
            let a = self.atk();
            self.prepare_string_battle(STRINGID_USEDMOVE as u16, a);
            self.hm_or(HITMARKER_ATTACKSTRING_PRINTED);
        }
        self.adv(1);
        self.set(self.bcomm(MSG_DISPLAY), 0);
    }

    /// `static void Cmd_ppreduce(void)` (battle_script_commands.c:1208)
    pub fn cmd_ppreduce(&mut self) {
        let mut pp_to_deduct: i32 = 1;

        if self.exec_flags() != 0 {
            return;
        }

        if self.get(self.special_statuses(self.atk() as usize).pp_not_affected_by_pressure()) == 0 {
            match self.get(self.battle_moves(self.cur_move() as usize).target()) as u32 {
                MOVE_TARGET_FOES_AND_ALLY => {
                    let a = self.atk();
                    pp_to_deduct += self.ability_battle_effects(ABILITYEFFECT_COUNT_ON_FIELD as u8, a, ABILITY_PRESSURE as u8, 0, 0) as i32;
                }
                MOVE_TARGET_BOTH | MOVE_TARGET_OPPONENTS_FIELD => {
                    let a = self.atk();
                    pp_to_deduct += self.ability_battle_effects(ABILITYEFFECT_COUNT_OTHER_SIDE as u8, a, ABILITY_PRESSURE as u8, 0, 0) as i32;
                }
                _ => {
                    if self.atk() != self.tgt() && self.get(self.battle_mons(self.tgt() as usize).ability()) as u32 == ABILITY_PRESSURE {
                        pp_to_deduct += 1;
                    }
                }
            }
        }

        let a = self.atk() as usize;
        let pos = self.get(self.curr_move_pos()) as usize;
        if self.hm() & (HITMARKER_NO_PPDEDUCT | HITMARKER_NO_ATTACKSTRING) == 0 && self.get(self.battle_mons(a).pp(pos)) != 0 {
            self.set(self.protect_structs(a).not_first_strike(), 1);

            let pp = self.get(self.battle_mons(a).pp(pos));
            if pp as i32 > pp_to_deduct {
                self.set(self.battle_mons(a).pp(pos), (pp as i32 - pp_to_deduct) as u8);
            } else {
                self.set(self.battle_mons(a).pp(pos), 0);
            }

            // MOVE_IS_PERMANENT(gBattlerAttacker, gCurrMovePos)
            if self.get(self.battle_mons(a).status2()) & STATUS2_TRANSFORMED == 0
                && self.get(self.disable_structs(a).mimicked_moves()) & self.c1_bit_table(pos as u32) == 0
            {
                self.set(self.active_battler(), a as u8);
                let p = self.battle_mons(a).pp(pos).addr;
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (REQUEST_PPMOVE1_BATTLE as usize + pos) as u8, 0, 1, p);
                self.mark_battler_for_controller_exec(a as u8);
            }
        }

        self.hm_clear(HITMARKER_NO_PPDEDUCT);
        self.adv(1);
    }

    /// `static void Cmd_critcalc(void)` (battle_script_commands.c:1256)
    pub fn cmd_critcalc(&mut self) {
        let a = self.atk() as usize;
        let item = self.get(self.battle_mons(a).item());

        let hold_effect = if item as u32 == ITEM_ENIGMA_BERRY {
            self.get(self.enigma_berries(a).hold_effect())
        } else {
            self.item_id_get_hold_effect(item)
        } as u32;

        self.set(self.potential_item_effect_battler(), self.atk());

        let a = self.atk() as usize;
        let effect = self.get(self.battle_moves(self.cur_move() as usize).effect()) as u32;
        let species = self.get(self.battle_mons(a).species()) as u32;
        let mut crit_chance: u16 = (2 * (self.get(self.battle_mons(a).status2()) & STATUS2_FOCUS_ENERGY != 0) as u32
            + (effect == EFFECT_HIGH_CRITICAL) as u32
            + (effect == EFFECT_SKY_ATTACK) as u32
            + (effect == EFFECT_BLAZE_KICK) as u32
            + (effect == EFFECT_POISON_TAIL) as u32
            + (hold_effect == HOLD_EFFECT_SCOPE_LENS) as u32
            + 2 * (hold_effect == HOLD_EFFECT_LUCKY_PUNCH && species == SPECIES_CHANSEY) as u32
            + 2 * (hold_effect == HOLD_EFFECT_STICK && species == SPECIES_FARFETCHD) as u32) as u16;

        // ARRAY_COUNT(sCriticalHitChance) is 5.
        if crit_chance >= 5 {
            crit_chance = 5 - 1;
        }

        let t = self.tgt() as usize;
        let t_ability = self.get(self.battle_mons(t).ability()) as u32;
        let roll = |b: &mut Self| {
            let r = b.random("Cmd_critcalc");
            let c = b.r16(b.sym_addr("sCriticalHitChance") + crit_chance as u32 * 2);
            if c == 0 {
                b.unsupported("division by zero in Cmd_critcalc");
            }
            r % c == 0
        };
        if self.firered() {
            // FireRed draws in the first battle and the Pokédude battle too, then needs
            // `(!FIRST_BATTLE || TestState2Flag(1)) && !POKEDUDE`.
            let crit = (t_ability != ABILITY_BATTLE_ARMOR && t_ability != ABILITY_SHELL_ARMOR)
                && self.get(self.statuses3(self.atk() as usize)) & STATUS3_CANT_SCORE_A_CRIT == 0
                && self.get(self.battle_type_flags()) & fr::BATTLE_TYPE_OLD_MAN_TUTORIAL == 0
                && roll(self)
                && (self.get(self.battle_type_flags()) & BATTLE_TYPE_FIRST_BATTLE == 0 || self.c1_oak_old_man_test_state2_flag(1))
                && self.get(self.battle_type_flags()) & fr::BATTLE_TYPE_POKEDUDE == 0;
            self.set(self.crit_multiplier(), if crit { 2 } else { 1 });
            self.adv(1);
            return;
        }
        let crit = (t_ability != ABILITY_BATTLE_ARMOR && t_ability != ABILITY_SHELL_ARMOR)
            && self.get(self.statuses3(self.atk() as usize)) & STATUS3_CANT_SCORE_A_CRIT == 0
            && self.get(self.battle_type_flags()) & (em::BATTLE_TYPE_WALLY_TUTORIAL | BATTLE_TYPE_FIRST_BATTLE) == 0
            && roll(self);
        self.set(self.crit_multiplier(), if crit { 2 } else { 1 });

        self.adv(1);
    }

    /// `static void Cmd_damagecalc(void)` (battle_script_commands.c:1293)
    pub fn cmd_damagecalc(&mut self) {
        let t = self.tgt();
        let side = self.get_battler_side_m(t);
        let side_status = self.get(self.side_statuses(side as usize));
        let (a, t) = (self.atk(), self.tgt());
        let d = self.calculate_base_damage(
            self.battle_mons(a as usize).addr,
            self.battle_mons(t as usize).addr,
            self.cur_move() as u32,
            side_status,
            self.get(self.dynamic_base_power()),
            self.get(self.battle_struct().dynamic_move_type()),
            a,
            t,
        );
        self.set_dmg(d);
        let d = self
            .dmg()
            .wrapping_mul(self.get(self.crit_multiplier()) as i32)
            .wrapping_mul(self.get(self.battle_scripting().dmg_multiplier()) as i32);
        self.set_dmg(d);

        let a = self.atk() as usize;
        if self.get(self.statuses3(a)) & STATUS3_CHARGED_UP != 0
            && self.get(self.battle_moves(self.cur_move() as usize).type_()) as u32 == TYPE_ELECTRIC
        {
            self.set_dmg(self.dmg().wrapping_mul(2));
        }
        if self.get(self.protect_structs(self.atk() as usize).helping_hand()) != 0 {
            self.set_dmg(self.dmg().wrapping_mul(15) / 10);
        }

        self.adv(1);
    }

    /// `void AI_CalcDmg(u8 attacker, u8 defender)` (battle_script_commands.c:1309)
    pub fn ai_calc_dmg(&mut self, attacker: u8, defender: u8) {
        let side = self.get_battler_side_m(defender);
        let side_status = self.get(self.side_statuses(side as usize));
        let d = self.calculate_base_damage(
            self.battle_mons(attacker as usize).addr,
            self.battle_mons(defender as usize).addr,
            self.cur_move() as u32,
            side_status,
            self.get(self.dynamic_base_power()),
            self.get(self.battle_struct().dynamic_move_type()),
            attacker,
            defender,
        );
        self.set_dmg(d);
        self.set(self.dynamic_base_power(), 0);
        let d = self
            .dmg()
            .wrapping_mul(self.get(self.crit_multiplier()) as i32)
            .wrapping_mul(self.get(self.battle_scripting().dmg_multiplier()) as i32);
        self.set_dmg(d);

        if self.get(self.statuses3(attacker as usize)) & STATUS3_CHARGED_UP != 0
            && self.get(self.battle_moves(self.cur_move() as usize).type_()) as u32 == TYPE_ELECTRIC
        {
            self.set_dmg(self.dmg().wrapping_mul(2));
        }
        if self.get(self.protect_structs(attacker as usize).helping_hand()) != 0 {
            self.set_dmg(self.dmg().wrapping_mul(15) / 10);
        }
    }

    /// `static void ModulateDmgByType(u8 multiplier)` (battle_script_commands.c:1324)
    pub fn modulate_dmg_by_type(&mut self, multiplier: u8) {
        self.set_dmg(self.dmg().wrapping_mul(multiplier as i32) / 10);
        if self.dmg() == 0 && multiplier != 0 {
            self.set_dmg(1);
        }

        match multiplier as u32 {
            TYPE_MUL_NO_EFFECT => {
                self.mrf_or(MOVE_RESULT_DOESNT_AFFECT_FOE);
                self.mrf_clear(MOVE_RESULT_NOT_VERY_EFFECTIVE);
                self.mrf_clear(MOVE_RESULT_SUPER_EFFECTIVE);
            }
            TYPE_MUL_NOT_EFFECTIVE => {
                if self.get(self.battle_moves(self.cur_move() as usize).power()) != 0 && self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                    if self.mrf() as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                        self.mrf_clear(MOVE_RESULT_SUPER_EFFECTIVE);
                    } else {
                        self.mrf_or(MOVE_RESULT_NOT_VERY_EFFECTIVE);
                    }
                }
            }
            TYPE_MUL_SUPER_EFFECTIVE => {
                if self.get(self.battle_moves(self.cur_move() as usize).power()) != 0 && self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                    if self.mrf() as u32 & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
                        self.mrf_clear(MOVE_RESULT_NOT_VERY_EFFECTIVE);
                    } else {
                        self.mrf_or(MOVE_RESULT_SUPER_EFFECTIVE);
                    }
                }
            }
            _ => {}
        }
    }

    /// `gTypeEffectiveness[i]` (`TYPE_EFFECT_ATK_TYPE(i)`, `TYPE_EFFECT_DEF_TYPE(i - 1)`,
    /// `TYPE_EFFECT_MULTIPLIER(i - 2)`).
    #[inline]
    fn type_eff(&self, i: i32) -> u8 {
        self.get(self.type_effectiveness(i as usize))
    }

    /// `static void Cmd_typecalc(void)` (battle_script_commands.c:1358)
    pub fn cmd_typecalc(&mut self) {
        let mut i: i32 = 0;

        if self.cur_move() as u32 == MOVE_STRUGGLE {
            self.adv(1);
            return;
        }

        let move_type = self.get_move_type(self.cur_move());

        // check stab
        if self.c1_is_battler_of_type(self.atk(), move_type as u32) {
            self.set_dmg(self.dmg().wrapping_mul(15));
            self.set_dmg(self.dmg() / 10);
        }

        let t = self.tgt() as usize;
        if self.get(self.battle_mons(t).ability()) as u32 == ABILITY_LEVITATE && move_type as u32 == TYPE_GROUND {
            self.set(self.last_used_ability(), self.get(self.battle_mons(t).ability()));
            self.mrf_or(MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE);
            self.set(self.last_landed_moves(t), 0);
            self.set(self.last_hit_by_type(t), 0);
            self.set(self.bcomm(MISS_TYPE), B_MSG_GROUND_MISS as u8);
            let ab = self.get(self.last_used_ability());
            self.record_ability_battle(t as u8, ab);
        } else {
            while self.type_eff(i) as u32 != TYPE_ENDTABLE {
                if self.type_eff(i) as u32 == TYPE_FORESIGHT {
                    if self.get(self.battle_mons(self.tgt() as usize).status2()) & STATUS2_FORESIGHT != 0 {
                        break;
                    }
                    i += 3;
                    continue;
                } else if self.type_eff(i) == move_type {
                    let t = self.tgt() as usize;
                    // check type1
                    if self.type_eff(i + 1) == self.get(self.battle_mons(t).type1()) {
                        self.modulate_dmg_by_type(self.type_eff(i + 2));
                    }
                    // check type2
                    let t = self.tgt() as usize;
                    if self.type_eff(i + 1) == self.get(self.battle_mons(t).type2())
                        && self.get(self.battle_mons(t).type1()) != self.get(self.battle_mons(t).type2())
                    {
                        self.modulate_dmg_by_type(self.type_eff(i + 2));
                    }
                }
                i += 3;
            }
        }

        let both = MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE;
        if self.get(self.battle_mons(self.tgt() as usize).ability()) as u32 == ABILITY_WONDER_GUARD
            && {
                let (a, m) = (self.atk(), self.cur_move());
                self.cmds1_attacks_this_turn(a, m) == 2
            }
            && (self.mrf() as u32 & MOVE_RESULT_SUPER_EFFECTIVE == 0 || self.mrf() as u32 & both == both)
            && self.get(self.battle_moves(self.cur_move() as usize).power()) != 0
        {
            self.set(self.last_used_ability(), ABILITY_WONDER_GUARD as u8);
            self.mrf_or(MOVE_RESULT_MISSED);
            let t = self.tgt() as usize;
            self.set(self.last_landed_moves(t), 0);
            self.set(self.last_hit_by_type(t), 0);
            self.set(self.bcomm(MISS_TYPE), B_MSG_AVOIDED_DMG as u8);
            let ab = self.get(self.last_used_ability());
            self.record_ability_battle(t as u8, ab);
        }
        if self.mrf() as u32 & MOVE_RESULT_DOESNT_AFFECT_FOE != 0 {
            self.set(self.protect_structs(self.atk() as usize).target_not_affected(), 1);
        }

        self.adv(1);
    }

    /// `static void CheckWonderGuardAndLevitate(void)` (battle_script_commands.c:1429)
    pub fn check_wonder_guard_and_levitate(&mut self) {
        let mut flags: u8 = 0;
        let mut i: i32 = 0;

        if self.cur_move() as u32 == MOVE_STRUGGLE || self.get(self.battle_moves(self.cur_move() as usize).power()) == 0 {
            return;
        }

        let move_type = self.get_move_type(self.cur_move());

        let t = self.tgt() as usize;
        if self.get(self.battle_mons(t).ability()) as u32 == ABILITY_LEVITATE && move_type as u32 == TYPE_GROUND {
            self.set(self.last_used_ability(), ABILITY_LEVITATE as u8);
            self.set(self.bcomm(MISS_TYPE), B_MSG_GROUND_MISS as u8);
            self.record_ability_battle(t as u8, ABILITY_LEVITATE as u8);
            return;
        }

        while self.type_eff(i) as u32 != TYPE_ENDTABLE {
            if self.type_eff(i) as u32 == TYPE_FORESIGHT {
                if self.get(self.battle_mons(self.tgt() as usize).status2()) & STATUS2_FORESIGHT != 0 {
                    break;
                }
                i += 3;
                continue;
            }
            if self.type_eff(i) == move_type {
                let t = self.tgt() as usize;
                let (t1, t2) = (self.get(self.battle_mons(t).type1()), self.get(self.battle_mons(t).type2()));
                let (def, mul) = (self.type_eff(i + 1), self.type_eff(i + 2) as u32);
                // check no effect
                if def == t1 && mul == TYPE_MUL_NO_EFFECT {
                    self.mrf_or(MOVE_RESULT_DOESNT_AFFECT_FOE);
                    self.set(self.protect_structs(self.atk() as usize).target_not_affected(), 1);
                }
                if def == t2 && t1 != t2 && mul == TYPE_MUL_NO_EFFECT {
                    self.mrf_or(MOVE_RESULT_DOESNT_AFFECT_FOE);
                    self.set(self.protect_structs(self.atk() as usize).target_not_affected(), 1);
                }

                // check super effective
                if def == t1 && mul == 20 {
                    flags |= 1;
                }
                if def == t2 && t1 != t2 && mul == TYPE_MUL_SUPER_EFFECTIVE {
                    flags |= 1;
                }

                // check not very effective
                if def == t1 && mul == 5 {
                    flags |= 2;
                }
                if def == t2 && t1 != t2 && mul == TYPE_MUL_NOT_EFFECTIVE {
                    flags |= 2;
                }
            }
            i += 3;
        }

        if self.get(self.battle_mons(self.tgt() as usize).ability()) as u32 == ABILITY_WONDER_GUARD && {
            let (a, m) = (self.atk(), self.cur_move());
            self.cmds1_attacks_this_turn(a, m) == 2
        } {
            if ((flags & 2) != 0 || (flags & 1) == 0) && self.get(self.battle_moves(self.cur_move() as usize).power()) != 0 {
                self.set(self.last_used_ability(), ABILITY_WONDER_GUARD as u8);
                self.set(self.bcomm(MISS_TYPE), B_MSG_AVOIDED_DMG as u8);
                let t = self.tgt();
                self.record_ability_battle(t, ABILITY_WONDER_GUARD as u8);
            }
        }
    }

    /// `static void ModulateDmgByType2(u8 multiplier, u16 move, u8 *flags)` (battle_script_commands.c:1505)
    pub fn modulate_dmg_by_type2(&mut self, multiplier: u8, move_: u16, flags: u32 /* u8 *flags (an address) */) {
        self.set_dmg(self.dmg().wrapping_mul(multiplier as i32) / 10);
        if self.dmg() == 0 && multiplier != 0 {
            self.set_dmg(1);
        }

        let f = |b: &Self| b.r8(flags) as u32;
        match multiplier as u32 {
            TYPE_MUL_NO_EFFECT => {
                self.w8(flags, (f(self) | MOVE_RESULT_DOESNT_AFFECT_FOE) as u8);
                self.w8(flags, (f(self) & !MOVE_RESULT_NOT_VERY_EFFECTIVE) as u8);
                self.w8(flags, (f(self) & !MOVE_RESULT_SUPER_EFFECTIVE) as u8);
            }
            TYPE_MUL_NOT_EFFECTIVE => {
                if self.get(self.battle_moves(move_ as usize).power()) != 0 && f(self) & MOVE_RESULT_NO_EFFECT == 0 {
                    if f(self) & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                        self.w8(flags, (f(self) & !MOVE_RESULT_SUPER_EFFECTIVE) as u8);
                    } else {
                        self.w8(flags, (f(self) | MOVE_RESULT_NOT_VERY_EFFECTIVE) as u8);
                    }
                }
            }
            TYPE_MUL_SUPER_EFFECTIVE => {
                if self.get(self.battle_moves(move_ as usize).power()) != 0 && f(self) & MOVE_RESULT_NO_EFFECT == 0 {
                    if f(self) & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
                        self.w8(flags, (f(self) & !MOVE_RESULT_NOT_VERY_EFFECTIVE) as u8);
                    } else {
                        self.w8(flags, (f(self) | MOVE_RESULT_SUPER_EFFECTIVE) as u8);
                    }
                }
            }
            _ => {}
        }
    }

    /// `u8 TypeCalc(u16 move, u8 attacker, u8 defender)` (battle_script_commands.c:1539)
    pub fn type_calc(&mut self, move_: u16, attacker: u8, defender: u8) -> u8 {
        let mut i: i32 = 0;
        let flags = self.tmp_u8(0);

        if move_ as u32 == MOVE_STRUGGLE {
            return 0;
        }

        let move_type = self.get(self.battle_moves(move_ as usize).type_());

        // check stab
        if self.c1_is_battler_of_type(attacker, move_type as u32) {
            self.set_dmg(self.dmg().wrapping_mul(15));
            self.set_dmg(self.dmg() / 10);
        }

        let d = defender as usize;
        if self.get(self.battle_mons(d).ability()) as u32 == ABILITY_LEVITATE && move_type as u32 == TYPE_GROUND {
            self.w8(flags, self.r8(flags) | (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE) as u8);
        } else {
            while self.type_eff(i) as u32 != TYPE_ENDTABLE {
                if self.type_eff(i) as u32 == TYPE_FORESIGHT {
                    if self.get(self.battle_mons(d).status2()) & STATUS2_FORESIGHT != 0 {
                        break;
                    }
                    i += 3;
                    continue;
                } else if self.type_eff(i) == move_type {
                    // check type1
                    if self.type_eff(i + 1) == self.get(self.battle_mons(d).type1()) {
                        self.modulate_dmg_by_type2(self.type_eff(i + 2), move_, flags);
                    }
                    // check type2
                    if self.type_eff(i + 1) == self.get(self.battle_mons(d).type2())
                        && self.get(self.battle_mons(d).type1()) != self.get(self.battle_mons(d).type2())
                    {
                        self.modulate_dmg_by_type2(self.type_eff(i + 2), move_, flags);
                    }
                }
                i += 3;
            }
        }

        let both = MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE;
        if self.get(self.battle_mons(d).ability()) as u32 == ABILITY_WONDER_GUARD
            && self.r8(flags) as u32 & MOVE_RESULT_MISSED == 0
            && self.cmds1_attacks_this_turn(attacker, move_) == 2
            && (self.r8(flags) as u32 & MOVE_RESULT_SUPER_EFFECTIVE == 0 || self.r8(flags) as u32 & both == both)
            && self.get(self.battle_moves(move_ as usize).power()) != 0
        {
            self.w8(flags, self.r8(flags) | MOVE_RESULT_MISSED as u8);
        }
        self.r8(flags)
    }

    /// `u8 AI_TypeCalc(u16 move, u16 targetSpecies, u8 targetAbility)` (battle_script_commands.c:1597)
    pub fn ai_type_calc(&mut self, move_: u16, target_species: u16, target_ability: u8) -> u8 {
        let mut i: i32 = 0;
        let flags = self.tmp_u8(0);
        let si = self.species_info(target_species as usize);
        let type1 = self.get(si.types(0));
        let type2 = self.get(si.types(1));

        if move_ as u32 == MOVE_STRUGGLE {
            return 0;
        }

        let move_type = self.get(self.battle_moves(move_ as usize).type_());

        if target_ability as u32 == ABILITY_LEVITATE && move_type as u32 == TYPE_GROUND {
            self.w8(flags, (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE) as u8);
        } else {
            while self.type_eff(i) as u32 != TYPE_ENDTABLE {
                if self.type_eff(i) as u32 == TYPE_FORESIGHT {
                    i += 3;
                    continue;
                }
                if self.type_eff(i) == move_type {
                    // check type1
                    if self.type_eff(i + 1) == type1 {
                        self.modulate_dmg_by_type2(self.type_eff(i + 2), move_, flags);
                    }
                    // check type2
                    if self.type_eff(i + 1) == type2 && type1 != type2 {
                        self.modulate_dmg_by_type2(self.type_eff(i + 2), move_, flags);
                    }
                }
                i += 3;
            }
        }
        let both = MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE;
        let f = self.r8(flags) as u32;
        if target_ability as u32 == ABILITY_WONDER_GUARD
            && (f & MOVE_RESULT_SUPER_EFFECTIVE == 0 || f & both == both)
            && self.get(self.battle_moves(move_ as usize).power()) != 0
        {
            self.w8(flags, (f | MOVE_RESULT_DOESNT_AFFECT_FOE) as u8);
        }
        self.r8(flags)
    }

    /// `ApplyRandomDmgMultiplier()` inlined into `caller` (its `Random()` is the caller's).
    fn apply_random_dmg_multiplier_in(&mut self, caller: &'static str) {
        let rand = self.random(caller);
        let rand_percent: u16 = 100 - (rand % 16);

        if self.dmg() != 0 {
            self.set_dmg(self.dmg().wrapping_mul(rand_percent as i32));
            self.set_dmg(self.dmg() / 100);
            if self.dmg() == 0 {
                self.set_dmg(1);
            }
        }
    }

    /// `static inline void ApplyRandomDmgMultiplier(void)` (battle_script_commands.c:1642). It is
    /// inlined into its callers, so its `Random()` is tagged with theirs; this one is
    /// `Unused_ApplyRandomDmgMultiplier`'s.
    pub fn apply_random_dmg_multiplier(&mut self) {
        self.apply_random_dmg_multiplier_in("Unused_ApplyRandomDmgMultiplier")
    }

    /// `static void UNUSED Unused_ApplyRandomDmgMultiplier(void)` (battle_script_commands.c:1656)
    pub fn unused_apply_random_dmg_multiplier(&mut self) {
        self.apply_random_dmg_multiplier();
    }

    /// The body of `Cmd_adjustnormaldamage` (`false_swipe`) and `Cmd_adjustnormaldamage2` (the
    /// same without the False Swipe check).
    fn adjust_normal_damage(&mut self, caller: &'static str, false_swipe: bool) {
        self.apply_random_dmg_multiplier_in(caller);

        let t = self.tgt();
        let (hold_effect, param) = self.battler_hold_effect_and_param(t);

        self.set(self.potential_item_effect_battler(), self.tgt());

        if hold_effect as u32 == HOLD_EFFECT_FOCUS_BAND && ((self.random(caller) % 100) as i32) < param as i32 {
            let t = self.tgt();
            self.record_item_effect_battle(t, hold_effect);
            self.set(self.special_statuses(self.tgt() as usize).focus_banded(), 1);
        }
        let t = self.tgt() as usize;
        if self.get(self.battle_mons(t).status2()) & STATUS2_SUBSTITUTE == 0
            && ((false_swipe && self.get(self.battle_moves(self.cur_move() as usize).effect()) as u32 == EFFECT_FALSE_SWIPE)
                || self.get(self.protect_structs(t).endured()) != 0
                || self.get(self.special_statuses(t).focus_banded()) != 0)
            && self.get(self.battle_mons(t).hp()) as i32 <= self.dmg()
        {
            self.set_dmg(self.get(self.battle_mons(t).hp()) as i32 - 1);
            if self.get(self.protect_structs(t).endured()) != 0 {
                self.mrf_or(MOVE_RESULT_FOE_ENDURED);
            } else if self.get(self.special_statuses(t).focus_banded()) != 0 {
                self.mrf_or(MOVE_RESULT_FOE_HUNG_ON);
                self.set(self.last_used_item(), self.get(self.battle_mons(t).item()));
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_adjustnormaldamage(void)` (battle_script_commands.c:1661)
    pub fn cmd_adjustnormaldamage(&mut self) {
        self.adjust_normal_damage("Cmd_adjustnormaldamage", true)
    }

    /// `static void Cmd_adjustnormaldamage2(void)` (battle_script_commands.c:1704)
    pub fn cmd_adjustnormaldamage2(&mut self) {
        self.adjust_normal_damage("Cmd_adjustnormaldamage2", false)
    }

    /// `static void Cmd_attackanimation(void)` (battle_script_commands.c:1746)
    pub fn cmd_attackanimation(&mut self) {
        if self.exec_flags() != 0 {
            return;
        }

        let cur = self.cur_move() as u32;
        if self.hm() & HITMARKER_NO_ANIMATIONS != 0 && (cur != MOVE_TRANSFORM && cur != MOVE_SUBSTITUTE) {
            self.push_next();
            self.goto_script("BattleScript_Pausex20");
            self.update(self.battle_scripting().anim_turn(), |v| v.wrapping_add(1));
            self.update(self.battle_scripting().anim_targets_hit(), |v| v.wrapping_add(1));
        } else {
            let target = self.get(self.battle_moves(cur as usize).target()) as u32;
            if (target & MOVE_TARGET_BOTH != 0 || target & MOVE_TARGET_FOES_AND_ALLY != 0 || target & MOVE_TARGET_DEPENDS != 0)
                && self.get(self.battle_scripting().anim_targets_hit()) != 0
            {
                self.adv(1);
                return;
            }
            if self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                let multihit: u8;

                self.set(self.active_battler(), self.atk());

                let t = self.tgt() as usize;
                let mhc = self.get(self.multi_hit_counter());
                if self.get(self.battle_mons(t).status2()) & STATUS2_SUBSTITUTE != 0 {
                    multihit = mhc;
                } else if mhc != 0 && mhc != 1 {
                    if self.get(self.battle_mons(t).hp()) as i32 <= self.dmg() {
                        multihit = 1;
                    } else {
                        multihit = mhc;
                    }
                } else {
                    multihit = mhc;
                }

                let a = self.atk();
                let bs = self.battle_scripting();
                self.btl_controller_emit_move_animation(
                    BUFFER_A as u8,
                    self.cur_move(),
                    self.get(bs.anim_turn()),
                    self.get(self.battle_move_power()),
                    self.dmg(),
                    self.get(self.battle_mons(a as usize).friendship()),
                    self.disable_structs(a as usize).addr,
                    multihit,
                );
                self.update(self.battle_scripting().anim_turn(), |v| v.wrapping_add(1));
                self.update(self.battle_scripting().anim_targets_hit(), |v| v.wrapping_add(1));
                let a = self.atk();
                self.mark_battler_for_controller_exec(a);
                self.adv(1);
            } else {
                self.push_next();
                self.goto_script("BattleScript_Pausex20");
            }
        }
    }

    /// `static void Cmd_waitanimation(void)` (battle_script_commands.c:1800)
    pub fn cmd_waitanimation(&mut self) {
        if self.exec_flags() == 0 {
            self.adv(1);
        }
    }

    /// `static void Cmd_healthbarupdate(void)` (battle_script_commands.c:1806)
    pub fn cmd_healthbarupdate(&mut self) {
        if self.exec_flags() != 0 {
            return;
        }

        if self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);
            let ab = b as usize;

            if self.get(self.battle_mons(ab).status2()) & STATUS2_SUBSTITUTE != 0
                && self.get(self.disable_structs(ab).substitute_hp()) != 0
                && self.hm() & HITMARKER_IGNORE_SUBSTITUTE == 0
            {
                self.prepare_string_battle(STRINGID_SUBSTITUTEDAMAGED as u16, b);
            } else {
                let curr_dmg: i32 = self.dmg();
                let max_possible_dmg_value: i32 = 10000; // not present in R/S, ensures that huge damage values don't change sign

                let health_value: i16 = if curr_dmg <= max_possible_dmg_value { curr_dmg as i16 } else { max_possible_dmg_value as i16 };

                self.btl_controller_emit_health_bar_update(BUFFER_A as u8, health_value as u16);
                let b = self.act();
                self.mark_battler_for_controller_exec(b);

                let b = self.act();
                if self.get_battler_side(b) as u32 == B_SIDE_PLAYER && self.dmg() > 0 {
                    self.set(self.battle_results().player_mon_was_damaged(), 1);
                }
            }
        }

        self.adv(2);
    }

    /// `static void Cmd_datahpupdate(void)` (battle_script_commands.c:1842)
    pub fn cmd_datahpupdate(&mut self) {
        let move_type: u32;

        if self.exec_flags() != 0 {
            return;
        }

        let dmt = self.get(self.battle_struct().dynamic_move_type());
        if dmt == 0 {
            move_type = self.get(self.battle_moves(self.cur_move() as usize).type_()) as u32;
        } else if dmt as u32 & F_DYNAMIC_TYPE_1 == 0 {
            move_type = dmt as u32 & DYNAMIC_TYPE_MASK;
        } else {
            move_type = self.get(self.battle_moves(self.cur_move() as usize).type_()) as u32;
        }

        if self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);
            let ab = b as usize;
            if self.get(self.battle_mons(ab).status2()) & STATUS2_SUBSTITUTE != 0
                && self.get(self.disable_structs(ab).substitute_hp()) != 0
                && self.hm() & HITMARKER_IGNORE_SUBSTITUTE == 0
            {
                let ds = self.disable_structs(ab);
                let ss = self.special_statuses(ab);
                if self.get(ds.substitute_hp()) as i32 >= self.dmg() {
                    if self.get(ss.dmg()) == 0 {
                        self.set(ss.dmg(), self.dmg());
                    }
                    self.set(ds.substitute_hp(), (self.get(ds.substitute_hp()) as i32).wrapping_sub(self.dmg()) as u8);
                    self.set(self.hp_dealt(), self.dmg());
                } else {
                    if self.get(ss.dmg()) == 0 {
                        self.set(ss.dmg(), self.get(ds.substitute_hp()) as i32);
                    }
                    self.set(self.hp_dealt(), self.get(ds.substitute_hp()) as i32);
                    self.set(ds.substitute_hp(), 0);
                }
                // check substitute fading
                if self.get(ds.substitute_hp()) == 0 {
                    self.adv(2);
                    self.battle_script_push_cursor();
                    self.goto_script("BattleScript_SubstituteFade");
                    return;
                }
            } else {
                self.hm_clear(HITMARKER_IGNORE_SUBSTITUTE);
                let m = self.battle_mons(ab);
                if self.dmg() < 0 {
                    // hp goes up
                    self.set(m.hp(), (self.get(m.hp()) as i32).wrapping_sub(self.dmg()) as u16);
                    if self.get(m.hp()) > self.get(m.max_hp()) {
                        self.set(m.hp(), self.get(m.max_hp()));
                    }
                } else {
                    // hp goes down
                    if self.hm() & HITMARKER_SKIP_DMG_TRACK != 0 {
                        self.hm_clear(HITMARKER_SKIP_DMG_TRACK);
                    } else {
                        self.set(self.taken_dmg(ab), self.get(self.taken_dmg(ab)).wrapping_add(self.dmg()));
                        if self.ib(1) as u32 == BS_TARGET {
                            self.set(self.taken_dmg_by_battler(ab), self.atk());
                        } else {
                            self.set(self.taken_dmg_by_battler(ab), self.tgt());
                        }
                    }

                    if self.get(m.hp()) as i32 > self.dmg() {
                        self.set(m.hp(), (self.get(m.hp()) as i32).wrapping_sub(self.dmg()) as u16);
                        self.set(self.hp_dealt(), self.dmg());
                    } else {
                        self.set(self.hp_dealt(), self.get(m.hp()) as i32);
                        self.set(m.hp(), 0);
                    }

                    let ss = self.special_statuses(ab);
                    let ps = self.protect_structs(ab);
                    if self.get(ss.dmg()) == 0 && self.hm() & HITMARKER_PASSIVE_DAMAGE == 0 {
                        self.set(ss.dmg(), self.get(self.hp_dealt()));
                    }

                    if move_type < TYPE_MYSTERY && self.hm() & HITMARKER_PASSIVE_DAMAGE == 0 && self.cur_move() as u32 != MOVE_PAIN_SPLIT {
                        let hd = self.get(self.hp_dealt());
                        self.set(ps.physical_dmg(), hd as u32);
                        self.set(ss.physical_dmg(), hd);
                        if self.ib(1) as u32 == BS_TARGET {
                            self.set(ps.physical_battler_id(), self.atk());
                            self.set(ss.physical_battler_id(), self.atk());
                        } else {
                            self.set(ps.physical_battler_id(), self.tgt());
                            self.set(ss.physical_battler_id(), self.tgt());
                        }
                    } else if !(move_type < TYPE_MYSTERY) && self.hm() & HITMARKER_PASSIVE_DAMAGE == 0 {
                        let hd = self.get(self.hp_dealt());
                        self.set(ps.special_dmg(), hd as u32);
                        self.set(ss.special_dmg(), hd);
                        if self.ib(1) as u32 == BS_TARGET {
                            self.set(ps.special_battler_id(), self.atk());
                            self.set(ss.special_battler_id(), self.atk());
                        } else {
                            self.set(ps.special_battler_id(), self.tgt());
                            self.set(ss.special_battler_id(), self.tgt());
                        }
                    }
                }
                self.hm_clear(HITMARKER_PASSIVE_DAMAGE);
                let p = self.battle_mons(self.act() as usize).hp().addr;
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HP_BATTLE as u8, 0, 2, p);
                let b = self.act();
                self.mark_battler_for_controller_exec(b);
            }
        } else {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);
            let ss = self.special_statuses(b as usize);
            if self.get(ss.dmg()) == 0 {
                self.set(ss.dmg(), 0xFFFF);
            }
        }
        self.adv(2);
    }

    /// `static void Cmd_critmessage(void)` (battle_script_commands.c:1968)
    pub fn cmd_critmessage(&mut self) {
        if self.exec_flags() == 0 {
            if self.get(self.crit_multiplier()) == 2 && self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                let a = self.atk();
                self.prepare_string_battle(STRINGID_CRITICALHIT as u16, a);
                self.set(self.bcomm(MSG_DISPLAY), 1);
            }
            self.adv(1);
        }
    }

    /// `BtlController_EmitPlaySE(BUFFER_A, se); MarkBattlerForControllerExec(gActiveBattler);`
    fn play_se_for_active(&mut self, se: u32) {
        self.btl_controller_emit_play_se(BUFFER_A as u8, se as u16);
        let b = self.act();
        self.mark_battler_for_controller_exec(b);
    }

    /// `static void Cmd_effectivenesssound(void)` (battle_script_commands.c:1981)
    pub fn cmd_effectivenesssound(&mut self) {
        if self.exec_flags() != 0 {
            return;
        }

        self.set(self.active_battler(), self.tgt());
        if self.mrf() as u32 & MOVE_RESULT_MISSED == 0 {
            match self.mrf() as u32 & (!MOVE_RESULT_MISSED as u8) as u32 {
                MOVE_RESULT_SUPER_EFFECTIVE => self.play_se_for_active(SE_SUPER_EFFECTIVE),
                MOVE_RESULT_NOT_VERY_EFFECTIVE => self.play_se_for_active(SE_NOT_EFFECTIVE),
                MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED => {
                    // no sound
                }
                _ => {
                    // MOVE_RESULT_FOE_ENDURED, MOVE_RESULT_ONE_HIT_KO, MOVE_RESULT_FOE_HUNG_ON, default
                    let f = self.mrf() as u32;
                    if f & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                        self.play_se_for_active(SE_SUPER_EFFECTIVE);
                    } else if f & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
                        self.play_se_for_active(SE_NOT_EFFECTIVE);
                    } else if f & (MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED) == 0 {
                        self.play_se_for_active(SE_EFFECTIVE);
                    }
                }
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_resultmessage(void)` (battle_script_commands.c:2028)
    pub fn cmd_resultmessage(&mut self) {
        let mut string_id: u32 = 0;

        if self.exec_flags() != 0 {
            return;
        }

        let f = self.mrf() as u32;
        if f & MOVE_RESULT_MISSED != 0
            && (f & MOVE_RESULT_DOESNT_AFFECT_FOE == 0 || self.get(self.bcomm(MISS_TYPE)) as u32 > B_MSG_AVOIDED_ATK)
        {
            let mt = self.get(self.bcomm(MISS_TYPE)) as u32;
            string_id = self.r16(self.sym_addr("gMissStringIds") + mt * 2) as u32;
            self.set(self.bcomm(MSG_DISPLAY), 1);
        } else {
            self.set(self.bcomm(MSG_DISPLAY), 1);
            match f & (!MOVE_RESULT_MISSED as u8) as u32 {
                MOVE_RESULT_SUPER_EFFECTIVE => string_id = STRINGID_SUPEREFFECTIVE,
                MOVE_RESULT_NOT_VERY_EFFECTIVE => string_id = STRINGID_NOTVERYEFFECTIVE,
                MOVE_RESULT_ONE_HIT_KO => string_id = STRINGID_ONEHITKO,
                MOVE_RESULT_FOE_ENDURED => string_id = STRINGID_PKMNENDUREDHIT,
                MOVE_RESULT_FAILED => string_id = STRINGID_BUTITFAILED,
                MOVE_RESULT_DOESNT_AFFECT_FOE => string_id = STRINGID_ITDOESNTAFFECT,
                MOVE_RESULT_FOE_HUNG_ON => {
                    let t = self.tgt();
                    self.set(self.last_used_item(), self.get(self.battle_mons(t as usize).item()));
                    self.set(self.potential_item_effect_battler(), t);
                    self.mrf_clear(MOVE_RESULT_FOE_ENDURED | MOVE_RESULT_FOE_HUNG_ON);
                    self.battle_script_push_cursor();
                    self.goto_script("BattleScript_FocusBandActivates");
                    return;
                }
                _ => {
                    let f = self.mrf() as u32;
                    if f & MOVE_RESULT_DOESNT_AFFECT_FOE != 0 {
                        string_id = STRINGID_ITDOESNTAFFECT;
                    } else if f & MOVE_RESULT_ONE_HIT_KO != 0 {
                        self.mrf_clear(MOVE_RESULT_ONE_HIT_KO);
                        self.mrf_clear(MOVE_RESULT_SUPER_EFFECTIVE);
                        self.mrf_clear(MOVE_RESULT_NOT_VERY_EFFECTIVE);
                        self.battle_script_push_cursor();
                        self.goto_script("BattleScript_OneHitKOMsg");
                        return;
                    } else if f & MOVE_RESULT_FOE_ENDURED != 0 {
                        self.mrf_clear(MOVE_RESULT_FOE_ENDURED | MOVE_RESULT_FOE_HUNG_ON);
                        self.battle_script_push_cursor();
                        self.goto_script("BattleScript_EnduredMsg");
                        return;
                    } else if f & MOVE_RESULT_FOE_HUNG_ON != 0 {
                        let t = self.tgt();
                        self.set(self.last_used_item(), self.get(self.battle_mons(t as usize).item()));
                        self.set(self.potential_item_effect_battler(), t);
                        self.mrf_clear(MOVE_RESULT_FOE_ENDURED | MOVE_RESULT_FOE_HUNG_ON);
                        self.battle_script_push_cursor();
                        self.goto_script("BattleScript_FocusBandActivates");
                        return;
                    } else if f & MOVE_RESULT_FAILED != 0 {
                        string_id = STRINGID_BUTITFAILED;
                    } else {
                        self.set(self.bcomm(MSG_DISPLAY), 0);
                    }
                }
            }
        }

        if string_id != 0 {
            let a = self.atk();
            self.prepare_string_battle(string_id as u16, a);
        }

        self.adv(1);
    }

    /// `static void Cmd_printstring(void)` (battle_script_commands.c:2117)
    pub fn cmd_printstring(&mut self) {
        if self.exec_flags() == 0 {
            let var = self.ih(1);
            let a = self.atk();
            self.prepare_string_battle(var, a);
            self.adv(3);
            self.set(self.bcomm(MSG_DISPLAY), 1);
        }
    }

    /// `static void Cmd_printselectionstring(void)` (battle_script_commands.c:2128)
    pub fn cmd_printselectionstring(&mut self) {
        self.set(self.active_battler(), self.atk());

        let s = self.ih(1);
        self.btl_controller_emit_print_selection_string(BUFFER_A as u8, s);
        let b = self.act();
        self.mark_battler_for_controller_exec(b);

        self.adv(3);
        self.set(self.bcomm(MSG_DISPLAY), 1);
    }

    /// `static void Cmd_waitmessage(void)` (battle_script_commands.c:2139)
    pub fn cmd_waitmessage(&mut self) {
        if self.exec_flags() == 0 {
            if self.get(self.bcomm(MSG_DISPLAY)) == 0 {
                self.adv(3);
            } else {
                let to_wait = self.ih(1);
                let c = self.get(self.pause_counter_battle()).wrapping_add(1);
                self.set(self.pause_counter_battle(), c);
                if c >= to_wait {
                    self.set(self.pause_counter_battle(), 0);
                    self.adv(3);
                    self.set(self.bcomm(MSG_DISPLAY), 0);
                }
            }
        }
    }

    /// `static void Cmd_printfromtable(void)` (battle_script_commands.c:2160)
    pub fn cmd_printfromtable(&mut self) {
        if self.exec_flags() == 0 {
            let ptr = self.iw(1).wrapping_add(self.get(self.bcomm(MULTISTRING_CHOOSER)) as u32 * 2);
            let s = self.r16(ptr);
            let a = self.atk();
            self.prepare_string_battle(s, a);

            self.adv(5);
            self.set(self.bcomm(MSG_DISPLAY), 1);
        }
    }

    /// `static void Cmd_printselectionstringfromtable(void)` (battle_script_commands.c:2174)
    pub fn cmd_printselectionstringfromtable(&mut self) {
        if self.exec_flags() == 0 {
            let ptr = self.iw(1).wrapping_add(self.get(self.bcomm(MULTISTRING_CHOOSER)) as u32 * 2);

            self.set(self.active_battler(), self.atk());
            let s = self.r16(ptr);
            self.btl_controller_emit_print_selection_string(BUFFER_A as u8, s);
            let b = self.act();
            self.mark_battler_for_controller_exec(b);

            self.adv(5);
            self.set(self.bcomm(MSG_DISPLAY), 1);
        }
    }

    /// `u8 GetBattlerTurnOrderNum(u8 battlerId)` (battle_script_commands.c:2190)
    pub fn get_battler_turn_order_num(&mut self, battler_id: u8) -> u8 {
        let mut i: i32 = 0;
        while i < self.get(self.battlers_count()) as i32 {
            if self.get(self.battler_by_turn_order(i as usize)) == battler_id {
                break;
            }
            i += 1;
        }
        i as u8
    }

    /// `void SetMoveEffect(bool8 primary, u8 certain)` (battle_script_commands.c:2214)
    pub fn set_move_effect(&mut self, primary: bool, certain: u8) {
        let mut status_changed = false;
        let mut affects_user: u8 = 0; // 0x40 otherwise
        let mut no_sun_can_freeze = true;
        let meb = self.bcomm(MOVE_EFFECT_BYTE);
        // `primary == TRUE || certain == MOVE_EFFECT_CERTAIN`
        let sure = primary || certain as u32 == MOVE_EFFECT_CERTAIN;
        // FireRed's `INCREMENT_RETURN` and plain `return` leave the move effect byte as it is.
        let is_fr = self.firered();

        macro_rules! increment_reset_return {
            () => {{
                self.adv(1);
                if !is_fr {
                    self.set(meb, 0);
                }
                return;
            }};
        }
        macro_rules! reset_return {
            () => {{
                if !is_fr {
                    self.set(meb, 0);
                }
                return;
            }};
        }

        if self.get(meb) as u32 & MOVE_EFFECT_AFFECTS_USER != 0 {
            self.set(self.effect_battler(), self.atk()); // battlerId that effects get applied on
            self.update(meb, |v| v & !(MOVE_EFFECT_AFFECTS_USER as u8));
            affects_user = MOVE_EFFECT_AFFECTS_USER as u8;
            self.set(self.battle_scripting().battler(), self.tgt()); // theoretically the attacker
        } else {
            self.set(self.effect_battler(), self.tgt());
            self.set(self.battle_scripting().battler(), self.atk());
        }

        // FireRed: in the Pokédude battle no effect but sleep lands on the opponent.
        if is_fr
            && self.get(self.battle_type_flags()) & fr::BATTLE_TYPE_POKEDUDE != 0
            && self.get(meb) != 1
            && {
                let e = self.eff();
                self.get_battler_side(e) as u32 == B_SIDE_OPPONENT
            }
        {
            increment_reset_return!();
        }

        if self.get(self.battle_mons(self.eff() as usize).ability()) as u32 == ABILITY_SHIELD_DUST
            && self.hm() & HITMARKER_IGNORE_SAFEGUARD == 0
            && !primary
            && self.get(meb) <= 9
        {
            increment_reset_return!();
        }

        if {
            let e = self.eff();
            let side = self.get_battler_side_m(e);
            self.get(self.side_statuses(side as usize)) as u32 & SIDE_STATUS_SAFEGUARD != 0
        } && self.hm() & HITMARKER_IGNORE_SAFEGUARD == 0
            && !primary
            && self.get(meb) <= 7
        {
            increment_reset_return!();
        }

        if self.get(self.battle_mons(self.eff() as usize).hp()) == 0
            && self.get(meb) as u32 != MOVE_EFFECT_PAYDAY
            && self.get(meb) as u32 != MOVE_EFFECT_STEAL_ITEM
        {
            increment_reset_return!();
        }

        if self.get(self.battle_mons(self.eff() as usize).status2()) & STATUS2_SUBSTITUTE != 0 && affects_user as u32 != MOVE_EFFECT_AFFECTS_USER {
            increment_reset_return!();
        }

        if self.get(meb) as u32 <= PRIMARY_STATUS_MOVE_EFFECT {
            let m = self.battle_mons(self.eff() as usize);
            let ability = |b: &Self| b.get(b.battle_mons(b.eff() as usize).ability()) as u32;
            match self.status_flags_for_move_effect(self.get(meb)) {
                STATUS1_SLEEP => 'c: {
                    // check active uproar
                    if ability(self) != ABILITY_SOUNDPROOF {
                        self.set(self.active_battler(), 0);
                        while self.act() < self.get(self.battlers_count())
                            && self.get(self.battle_mons(self.act() as usize).status2()) & STATUS2_UPROAR == 0
                        {
                            self.set(self.active_battler(), self.act().wrapping_add(1));
                        }
                    } else {
                        self.set(self.active_battler(), self.get(self.battlers_count()));
                    }

                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }
                    if self.act() != self.get(self.battlers_count()) {
                        break 'c;
                    }
                    if ability(self) == ABILITY_VITAL_SPIRIT {
                        break 'c;
                    }
                    if ability(self) == ABILITY_INSOMNIA {
                        break 'c;
                    }

                    let e = self.eff();
                    self.cancel_multi_turn_moves(e);
                    status_changed = true;
                }
                STATUS1_POISON => 'c: {
                    if ability(self) == ABILITY_IMMUNITY && sure {
                        self.set(self.last_used_ability(), ABILITY_IMMUNITY as u8);
                        let e = self.eff();
                        self.record_ability_battle(e, ABILITY_IMMUNITY as u8);

                        self.push_next();
                        self.goto_script("BattleScript_PSNPrevention");

                        self.ability_prevents_status_msg();
                        reset_return!();
                    }
                    if (self.c1_is_battler_of_type(self.eff(), TYPE_POISON) || self.c1_is_battler_of_type(self.eff(), TYPE_STEEL))
                        && self.hm() & HITMARKER_IGNORE_SAFEGUARD != 0
                        && sure
                    {
                        self.push_next();
                        self.goto_script("BattleScript_PSNPrevention");

                        self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_STATUS_HAD_NO_EFFECT as u8);
                        reset_return!();
                    }
                    if self.c1_is_battler_of_type(self.eff(), TYPE_POISON) {
                        break 'c;
                    }
                    if self.c1_is_battler_of_type(self.eff(), TYPE_STEEL) {
                        break 'c;
                    }
                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }
                    if ability(self) == ABILITY_IMMUNITY {
                        break 'c;
                    }

                    status_changed = true;
                }
                STATUS1_BURN => 'c: {
                    if ability(self) == ABILITY_WATER_VEIL && sure {
                        self.set(self.last_used_ability(), ABILITY_WATER_VEIL as u8);
                        let e = self.eff();
                        self.record_ability_battle(e, ABILITY_WATER_VEIL as u8);

                        self.push_next();
                        self.goto_script("BattleScript_BRNPrevention");
                        self.ability_prevents_status_msg();
                        reset_return!();
                    }
                    if self.c1_is_battler_of_type(self.eff(), TYPE_FIRE) && self.hm() & HITMARKER_IGNORE_SAFEGUARD != 0 && sure {
                        self.push_next();
                        self.goto_script("BattleScript_BRNPrevention");

                        self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_STATUS_HAD_NO_EFFECT as u8);
                        reset_return!();
                    }
                    if self.c1_is_battler_of_type(self.eff(), TYPE_FIRE) {
                        break 'c;
                    }
                    if ability(self) == ABILITY_WATER_VEIL {
                        break 'c;
                    }
                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }

                    status_changed = true;
                }
                STATUS1_FREEZE => 'c: {
                    if self.weather_has_effect() && self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0 {
                        no_sun_can_freeze = false;
                    }
                    if self.c1_is_battler_of_type(self.eff(), TYPE_ICE) {
                        break 'c;
                    }
                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }
                    if !no_sun_can_freeze {
                        break 'c;
                    }
                    if ability(self) == ABILITY_MAGMA_ARMOR {
                        break 'c;
                    }

                    let e = self.eff();
                    self.cancel_multi_turn_moves(e);
                    status_changed = true;
                }
                STATUS1_PARALYSIS => 'c: {
                    if ability(self) == ABILITY_LIMBER {
                        if sure {
                            self.set(self.last_used_ability(), ABILITY_LIMBER as u8);
                            let e = self.eff();
                            self.record_ability_battle(e, ABILITY_LIMBER as u8);

                            self.push_next();
                            self.goto_script("BattleScript_PRLZPrevention");

                            self.ability_prevents_status_msg();
                            reset_return!();
                        } else {
                            break 'c;
                        }
                    }
                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }

                    status_changed = true;
                }
                STATUS1_TOXIC_POISON => 'c: {
                    if ability(self) == ABILITY_IMMUNITY && sure {
                        self.set(self.last_used_ability(), ABILITY_IMMUNITY as u8);
                        let e = self.eff();
                        self.record_ability_battle(e, ABILITY_IMMUNITY as u8);

                        self.push_next();
                        self.goto_script("BattleScript_PSNPrevention");

                        self.ability_prevents_status_msg();
                        reset_return!();
                    }
                    if (self.c1_is_battler_of_type(self.eff(), TYPE_POISON) || self.c1_is_battler_of_type(self.eff(), TYPE_STEEL))
                        && self.hm() & HITMARKER_IGNORE_SAFEGUARD != 0
                        && sure
                    {
                        self.push_next();
                        self.goto_script("BattleScript_PSNPrevention");

                        self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_STATUS_HAD_NO_EFFECT as u8);
                        reset_return!();
                    }
                    if self.get(m.status1()) != 0 {
                        break 'c;
                    }
                    if !self.c1_is_battler_of_type(self.eff(), TYPE_POISON) && !self.c1_is_battler_of_type(self.eff(), TYPE_STEEL) {
                        if ability(self) == ABILITY_IMMUNITY {
                            break 'c;
                        }

                        // It's redundant, because at this point we know the status1 value is 0.
                        self.update(m.status1(), |s| s & !STATUS1_TOXIC_POISON);
                        self.update(m.status1(), |s| s & !STATUS1_POISON);
                        status_changed = true;
                        break 'c;
                    } else {
                        self.mrf_or(MOVE_RESULT_DOESNT_AFFECT_FOE);
                    }
                }
                _ => {}
            }
            if status_changed {
                self.push_next();

                let m = self.battle_mons(self.eff() as usize);
                if self.status_flags_for_move_effect(self.get(meb)) == STATUS1_SLEEP {
                    let r = self.random("SetMoveEffect");
                    let turns = ((r & 3) + 2) as u32; // STATUS1_SLEEP_TURN: 2-5 turns
                    self.update(m.status1(), |s| s | turns);
                } else {
                    let fl = self.status_flags_for_move_effect(self.get(meb));
                    self.update(m.status1(), |s| s | fl);
                }

                let bs = self.move_effect_bs_ptr(self.get(meb));
                self.set_instr(bs);

                self.set(self.active_battler(), self.eff());
                let p = self.battle_mons(self.eff() as usize).status1().addr;
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, p);
                let b = self.act();
                self.mark_battler_for_controller_exec(b);

                if self.hm() & HITMARKER_IGNORE_SAFEGUARD != 0 {
                    self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_STATUSED_BY_ABILITY as u8);
                    self.hm_clear(HITMARKER_IGNORE_SAFEGUARD);
                } else {
                    self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_STATUSED as u8);
                }

                // for synchronize
                let v = self.get(meb) as u32;
                if v == MOVE_EFFECT_POISON || v == MOVE_EFFECT_TOXIC || v == MOVE_EFFECT_PARALYSIS || v == MOVE_EFFECT_BURN {
                    self.set(self.battle_struct().synchronize_move_effect(), v as u8);
                    self.hm_or(HITMARKER_SYNCHRONISE_EFFECT);
                }
                return;
            } else {
                if !is_fr {
                    self.set(meb, 0);
                }
                self.adv(1);
                return;
            }
        } else {
            let fl = self.status_flags_for_move_effect(self.get(meb));
            if self.get(self.battle_mons(self.eff() as usize).status2()) & fl != 0 {
                self.adv(1);
            } else {
                let eb = |b: &Self| b.battle_mons(b.eff() as usize);
                match self.get(meb) as u32 {
                    MOVE_EFFECT_CONFUSION => {
                        let m = eb(self);
                        if self.get(m.ability()) as u32 == ABILITY_OWN_TEMPO || self.get(m.status2()) & STATUS2_CONFUSION != 0 {
                            self.adv(1);
                        } else {
                            let r = self.random("SetMoveEffect");
                            let turns = (r % 4 + 2) as u32; // STATUS2_CONFUSION_TURN: 2-5 turns
                            self.update(m.status2(), |s| s | turns);

                            self.push_next_and_goto_move_effect_script();
                        }
                    }
                    MOVE_EFFECT_FLINCH => {
                        let m = eb(self);
                        if self.get(m.ability()) as u32 == ABILITY_INNER_FOCUS {
                            if sure {
                                self.set(self.last_used_ability(), ABILITY_INNER_FOCUS as u8);
                                let e = self.eff();
                                self.record_ability_battle(e, ABILITY_INNER_FOCUS as u8);
                                self.goto_script("BattleScript_FlinchPrevention");
                            } else {
                                self.adv(1);
                            }
                        } else {
                            let e = self.eff();
                            if self.get_battler_turn_order_num(e) > self.get(self.current_turn_action_number()) {
                                let fl = self.status_flags_for_move_effect(self.get(meb));
                                let m = eb(self);
                                self.update(m.status2(), |s| s | fl);
                            }
                            self.adv(1);
                        }
                    }
                    MOVE_EFFECT_UPROAR => {
                        let m = eb(self);
                        if self.get(m.status2()) & STATUS2_UPROAR == 0 {
                            self.update(m.status2(), |s| s | STATUS2_MULTIPLETURNS);
                            self.set(self.locked_moves(self.eff() as usize), self.cur_move());
                            let r = self.random("SetMoveEffect");
                            let turns = (((r & 3) + 2) as u32) << 4; // STATUS2_UPROAR_TURN: 2-5 turns
                            self.update(m.status2(), |s| s | turns);

                            self.push_next_and_goto_move_effect_script();
                        } else {
                            self.adv(1);
                        }
                    }
                    MOVE_EFFECT_PAYDAY => {
                        let a = self.atk();
                        if self.get_battler_side_m(a) as u32 == B_SIDE_PLAYER {
                            let payday = self.get(self.payday_money());
                            let lvl = self.get(self.battle_mons(self.atk() as usize).level()) as i32;
                            self.set(self.payday_money(), (payday as i32 + lvl * 5) as u16);
                            if payday > self.get(self.payday_money()) {
                                self.set(self.payday_money(), 0xFFFF);
                            }
                        }
                        self.push_next_and_goto_move_effect_script();
                    }
                    MOVE_EFFECT_TRI_ATTACK => {
                        if self.get(eb(self).status1()) != 0 {
                            self.adv(1);
                        } else {
                            let r = self.random("SetMoveEffect");
                            self.set(meb, (r % 3 + 3) as u8);
                            self.set_move_effect(false, 0);
                        }
                    }
                    MOVE_EFFECT_CHARGING => {
                        let m = eb(self);
                        self.update(m.status2(), |s| s | STATUS2_MULTIPLETURNS);
                        self.set(self.locked_moves(self.eff() as usize), self.cur_move());
                        self.set(self.protect_structs(self.eff() as usize).charging_turn(), 1);
                        self.adv(1);
                    }
                    MOVE_EFFECT_WRAP => {
                        let m = eb(self);
                        if self.get(m.status2()) & STATUS2_WRAPPED != 0 {
                            self.adv(1);
                        } else {
                            let r = self.random("SetMoveEffect");
                            let turns = (((r & 3) + 3) as u32) << 13; // STATUS2_WRAPPED_TURN: 3-6 turns
                            self.update(m.status2(), |s| s | turns);

                            let e = self.eff() as usize;
                            let cm = self.cur_move();
                            self.set(self.battle_struct().wrapped_move(e * 2), cm as u8);
                            self.set(self.battle_struct().wrapped_move(e * 2 + 1), (cm >> 8) as u8);
                            self.set(self.battle_struct().wrapped_by(e), self.atk());

                            self.push_next_and_goto_move_effect_script();

                            let ms = self.bcomm(MULTISTRING_CHOOSER);
                            let trapping = self.sym_addr("gTrappingMoves");
                            self.set(ms, 0);
                            loop {
                                if self.get(ms) as u32 >= NUM_TRAPPING_MOVES - 1 {
                                    break;
                                }
                                if self.r16(trapping + self.get(ms) as u32 * 2) == self.cur_move() {
                                    break;
                                }
                                self.update(ms, |v| v.wrapping_add(1));
                            }
                        }
                    }
                    MOVE_EFFECT_RECOIL_25 => {
                        // 25% recoil
                        self.set_dmg(self.get(self.hp_dealt()) / 4);
                        if self.dmg() == 0 {
                            self.set_dmg(1);
                        }

                        self.push_next_and_goto_move_effect_script();
                    }
                    MOVE_EFFECT_ATK_PLUS_1 | MOVE_EFFECT_DEF_PLUS_1 | MOVE_EFFECT_SPD_PLUS_1 | MOVE_EFFECT_SP_ATK_PLUS_1
                    | MOVE_EFFECT_SP_DEF_PLUS_1 | MOVE_EFFECT_ACC_PLUS_1 | MOVE_EFFECT_EVS_PLUS_1 => {
                        // SET_STAT_BUFF_VALUE(1)
                        self.stat_effect(0x10, MOVE_EFFECT_ATK_PLUS_1, affects_user, "BattleScript_StatUp");
                    }
                    MOVE_EFFECT_ATK_MINUS_1 | MOVE_EFFECT_DEF_MINUS_1 | MOVE_EFFECT_SPD_MINUS_1 | MOVE_EFFECT_SP_ATK_MINUS_1
                    | MOVE_EFFECT_SP_DEF_MINUS_1 | MOVE_EFFECT_ACC_MINUS_1 | MOVE_EFFECT_EVS_MINUS_1 => {
                        // SET_STAT_BUFF_VALUE(1) | STAT_BUFF_NEGATIVE
                        self.stat_effect(0x10 | STAT_BUFF_NEGATIVE as u8, MOVE_EFFECT_ATK_MINUS_1, affects_user, "BattleScript_StatDown");
                    }
                    MOVE_EFFECT_ATK_PLUS_2 | MOVE_EFFECT_DEF_PLUS_2 | MOVE_EFFECT_SPD_PLUS_2 | MOVE_EFFECT_SP_ATK_PLUS_2
                    | MOVE_EFFECT_SP_DEF_PLUS_2 | MOVE_EFFECT_ACC_PLUS_2 | MOVE_EFFECT_EVS_PLUS_2 => {
                        // SET_STAT_BUFF_VALUE(2)
                        self.stat_effect(0x20, MOVE_EFFECT_ATK_PLUS_2, affects_user, "BattleScript_StatUp");
                    }
                    MOVE_EFFECT_ATK_MINUS_2 | MOVE_EFFECT_DEF_MINUS_2 | MOVE_EFFECT_SPD_MINUS_2 | MOVE_EFFECT_SP_ATK_MINUS_2
                    | MOVE_EFFECT_SP_DEF_MINUS_2 | MOVE_EFFECT_ACC_MINUS_2 | MOVE_EFFECT_EVS_MINUS_2 => {
                        // SET_STAT_BUFF_VALUE(2) | STAT_BUFF_NEGATIVE
                        self.stat_effect(0x20 | STAT_BUFF_NEGATIVE as u8, MOVE_EFFECT_ATK_MINUS_2, affects_user, "BattleScript_StatDown");
                    }
                    MOVE_EFFECT_RECHARGE => {
                        let m = eb(self);
                        self.update(m.status2(), |s| s | STATUS2_RECHARGE);
                        self.set(self.disable_structs(self.eff() as usize).recharge_timer(), 2);
                        self.set(self.locked_moves(self.eff() as usize), self.cur_move());
                        self.adv(1);
                    }
                    MOVE_EFFECT_RAGE => {
                        let m = self.battle_mons(self.atk() as usize);
                        self.update(m.status2(), |s| s | STATUS2_RAGE);
                        self.adv(1);
                    }
                    MOVE_EFFECT_STEAL_ITEM => 'c: {
                        let skip = if is_fr { fr::BATTLE_TYPE_TRAINER_TOWER } else { em::BATTLE_TYPE_TRAINER_HILL };
                        if self.get(self.battle_type_flags()) & skip != 0 {
                            self.adv(1);
                            break 'c;
                        }

                        let a = self.atk();
                        let side = self.get_battler_side(a);
                        // FireRed: `!(flags & (EREADER_TRAINER | BATTLE_TOWER | LINK)) &&
                        // gTrainerBattleOpponent_A != TRAINER_SECRET_BASE`.
                        let not_excluded = |b: &Self| {
                            if is_fr {
                                b.get(b.battle_type_flags()) & (BATTLE_TYPE_EREADER_TRAINER | BATTLE_TYPE_BATTLE_TOWER | BATTLE_TYPE_LINK) == 0
                                    && b.get(b.trainer_battle_opponent_a()) as u32 != TRAINER_SECRET_BASE
                            } else {
                                let excluded = BATTLE_TYPE_EREADER_TRAINER
                                    | em::BATTLE_TYPE_FRONTIER
                                    | BATTLE_TYPE_LINK
                                    | em::BATTLE_TYPE_RECORDED_LINK
                                    | em::BATTLE_TYPE_SECRET_BASE;
                                b.get(b.battle_type_flags()) & excluded == 0
                            }
                        };
                        let a = self.atk();
                        if self.get_battler_side(a) as u32 == B_SIDE_OPPONENT && not_excluded(self) {
                            self.adv(1);
                        } else if not_excluded(self)
                            && (self.get(self.wish_future_knock().knocked_off_mons(side as usize)) as u32
                                & self.c1_bit_table(self.get(self.battler_party_indexes(self.atk() as usize)) as u32))
                                != 0
                        {
                            self.adv(1);
                        } else if {
                            let t = self.battle_mons(self.tgt() as usize);
                            self.get(t.item()) != 0 && self.get(t.ability()) as u32 == ABILITY_STICKY_HOLD
                        } {
                            if is_fr {
                                // No push: the script ends `goto BattleScript_MoveEnd`.
                                self.goto_script("BattleScript_StickyHoldActivates");
                            } else {
                                self.battle_script_push_cursor();
                                self.goto_script("BattleScript_NoItemSteal");
                            }

                            let t = self.tgt();
                            self.set(self.last_used_ability(), self.get(self.battle_mons(t as usize).ability()));
                            let ab = self.get(self.last_used_ability());
                            self.record_ability_battle(t, ab);
                        } else if {
                            let ti = self.get(self.battle_mons(self.tgt() as usize).item()) as u32;
                            self.get(self.battle_mons(self.atk() as usize).item()) as u32 != ITEM_NONE
                                || ti == ITEM_ENIGMA_BERRY
                                || is_item_mail(ti)
                                || ti == ITEM_NONE
                        } {
                            self.adv(1);
                        } else {
                            // gLastUsedItem = *changedItem = gBattleMons[gBattlerTarget].item;
                            let ti = self.get(self.battle_mons(self.tgt() as usize).item());
                            self.set(self.battle_struct().changed_items(self.atk() as usize), ti);
                            self.set(self.last_used_item(), ti);
                            self.set(self.battle_mons(self.tgt() as usize).item(), ITEM_NONE as u16);

                            self.set(self.active_battler(), self.atk());
                            let p = self.last_used_item().addr;
                            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, p);
                            let a = self.atk();
                            self.mark_battler_for_controller_exec(a);

                            self.set(self.active_battler(), self.tgt());
                            let p = self.battle_mons(self.tgt() as usize).item().addr;
                            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, p);
                            let t = self.tgt();
                            self.mark_battler_for_controller_exec(t);

                            self.push_next();
                            self.goto_script("BattleScript_ItemSteal");

                            let cm = self.battle_struct().choiced_move(self.tgt() as usize).addr;
                            self.w8(cm, 0);
                            self.w8(cm + 1, 0);
                        }
                    }
                    MOVE_EFFECT_PREVENT_ESCAPE => {
                        let t = self.tgt() as usize;
                        self.update(self.battle_mons(t).status2(), |s| s | STATUS2_ESCAPE_PREVENTION);
                        self.set(self.disable_structs(t).battler_preventing_escape(), self.atk());
                        self.adv(1);
                    }
                    MOVE_EFFECT_NIGHTMARE => {
                        let t = self.tgt() as usize;
                        self.update(self.battle_mons(t).status2(), |s| s | STATUS2_NIGHTMARE);
                        self.adv(1);
                    }
                    MOVE_EFFECT_ALL_STATS_UP => {
                        self.push_next();
                        self.goto_script("BattleScript_AllStatsUp");
                    }
                    MOVE_EFFECT_RAPIDSPIN => {
                        self.push_next();
                        self.goto_script("BattleScript_RapidSpinAway");
                    }
                    MOVE_EFFECT_REMOVE_PARALYSIS => {
                        // Smelling salts
                        let t = self.tgt() as usize;
                        if self.get(self.battle_mons(t).status1()) & STATUS1_PARALYSIS == 0 {
                            self.adv(1);
                        } else {
                            self.update(self.battle_mons(t).status1(), |s| s & !STATUS1_PARALYSIS);

                            self.set(self.active_battler(), self.tgt());
                            let p = self.battle_mons(self.act() as usize).status1().addr;
                            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, p);
                            let b = self.act();
                            self.mark_battler_for_controller_exec(b);

                            self.push_next();
                            self.goto_script("BattleScript_TargetPRLZHeal");
                        }
                    }
                    MOVE_EFFECT_ATK_DEF_DOWN => {
                        // SuperPower
                        self.push_next();
                        self.goto_script("BattleScript_AtkDefDown");
                    }
                    MOVE_EFFECT_RECOIL_33 => {
                        // Double Edge
                        self.set_dmg(self.get(self.hp_dealt()) / 3);
                        if self.dmg() == 0 {
                            self.set_dmg(1);
                        }

                        self.push_next_and_goto_move_effect_script();
                    }
                    MOVE_EFFECT_THRASH => {
                        let m = eb(self);
                        if self.get(m.status2()) & STATUS2_LOCK_CONFUSE != 0 {
                            self.adv(1);
                        } else {
                            self.update(m.status2(), |s| s | STATUS2_MULTIPLETURNS);
                            self.set(self.locked_moves(self.eff() as usize), self.cur_move());
                            let r = self.random("SetMoveEffect");
                            let turns = (((r & 1) + 2) as u32) << 10; // STATUS2_LOCK_CONFUSE_TURN: thrash for 2-3 turns
                            self.update(m.status2(), |s| s | turns);
                        }
                    }
                    MOVE_EFFECT_KNOCK_OFF => 'c: {
                        let m = eb(self);
                        if self.get(m.ability()) as u32 == ABILITY_STICKY_HOLD {
                            if self.get(m.item()) as u32 == ITEM_NONE {
                                self.adv(1);
                            } else {
                                self.set(self.last_used_ability(), ABILITY_STICKY_HOLD as u8);
                                self.goto_script("BattleScript_StickyHoldActivates");
                                let e = self.eff();
                                self.record_ability_battle(e, ABILITY_STICKY_HOLD as u8);
                            }
                            break 'c;
                        }
                        if self.get(m.item()) != 0 {
                            let e = self.eff();
                            let side = self.get_battler_side(e);

                            self.set(self.last_used_item(), self.get(m.item()));
                            self.set(m.item(), ITEM_NONE as u16);
                            let bit = self.c1_bit_table(self.get(self.battler_party_indexes(self.eff() as usize)) as u32);
                            self.update(self.wish_future_knock().knocked_off_mons(side as usize), |k| (k as u32 | bit) as u8);

                            self.push_next();
                            self.goto_script("BattleScript_KnockedOff");

                            let cm = self.battle_struct().choiced_move(self.eff() as usize).addr;
                            self.w8(cm, 0);
                            self.w8(cm + 1, 0);
                        } else {
                            self.adv(1);
                        }
                    }
                    MOVE_EFFECT_SP_ATK_TWO_DOWN => {
                        // Overheat
                        self.push_next();
                        self.goto_script("BattleScript_SAtkDown2");
                    }
                    _ => {}
                }
            }
        }

        if !is_fr {
            self.set(meb, 0);
        }
    }

    /// The `gBattleCommunication[MULTISTRING_CHOOSER]` choice the status-preventing abilities share
    /// in `SetMoveEffect`.
    fn ability_prevents_status_msg(&mut self) {
        if self.hm() & HITMARKER_IGNORE_SAFEGUARD != 0 {
            self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_ABILITY_PREVENTS_ABILITY_STATUS as u8);
            self.hm_clear(HITMARKER_IGNORE_SAFEGUARD);
        } else {
            self.set(self.bcomm(MULTISTRING_CHOOSER), B_MSG_ABILITY_PREVENTS_MOVE_STATUS as u8);
        }
    }

    /// The stat-change cases of `SetMoveEffect` (`ChangeStatBuffs(value, effect - first + 1,
    /// affectsUser, 0)`, then the stat-up or stat-down script).
    fn stat_effect(&mut self, value: u8, first: u32, affects_user: u8, script: &str) {
        let meb = self.bcomm(MOVE_EFFECT_BYTE);
        let stat = (self.get(meb) as u32).wrapping_sub(first).wrapping_add(1) as u8;
        if self.change_stat_buffs(value as i8, stat, affects_user, 0) != 0 {
            self.adv(1);
        } else {
            let v = self.get(meb) & !((MOVE_EFFECT_AFFECTS_USER | MOVE_EFFECT_CERTAIN) as u8);
            self.set(self.battle_scripting().anim_arg1(), v);
            self.set(self.battle_scripting().anim_arg2(), 0);
            self.push_next();
            self.goto_script(script);
        }
    }

    /// `static void Cmd_seteffectwithchance(void)` (battle_script_commands.c:2884)
    pub fn cmd_seteffectwithchance(&mut self) {
        let percent_chance: u32;
        let meb = self.bcomm(MOVE_EFFECT_BYTE);

        let chance = self.get(self.battle_moves(self.cur_move() as usize).secondary_effect_chance()) as u32;
        if self.get(self.battle_mons(self.atk() as usize).ability()) as u32 == ABILITY_SERENE_GRACE {
            percent_chance = chance * 2;
        } else {
            percent_chance = chance;
        }

        if self.get(meb) as u32 & MOVE_EFFECT_CERTAIN != 0 && self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0 {
            self.update(meb, |v| v & !(MOVE_EFFECT_CERTAIN as u8));
            self.set_move_effect(false, MOVE_EFFECT_CERTAIN as u8);
        } else if {
            let roll = (self.random("Cmd_seteffectwithchance") % 100) as u32;
            // FireRed: `Random() % 100 <= percentChance`.
            if self.firered() { roll <= percent_chance } else { roll < percent_chance }
        } && self.get(meb) != 0
            && self.mrf() as u32 & MOVE_RESULT_NO_EFFECT == 0
        {
            if percent_chance >= 100 {
                self.set_move_effect(false, MOVE_EFFECT_CERTAIN as u8);
            } else {
                self.set_move_effect(false, 0);
            }
        } else {
            self.adv(1);
        }

        self.set(meb, 0);
        self.set(self.battle_scripting().multihit_move_effect(), 0);
    }

    /// `static void Cmd_seteffectprimary(void)` (battle_script_commands.c:2917)
    pub fn cmd_seteffectprimary(&mut self) {
        self.set_move_effect(true, 0);
    }

    /// `static void Cmd_seteffectsecondary(void)` (battle_script_commands.c:2922)
    pub fn cmd_seteffectsecondary(&mut self) {
        self.set_move_effect(false, 0);
    }

    /// `static void Cmd_clearstatusfromeffect(void)` (battle_script_commands.c:2927)
    pub fn cmd_clearstatusfromeffect(&mut self) {
        let b = self.get_battler_for_battle_script(self.ib(1));
        self.set(self.active_battler(), b);
        let meb = self.bcomm(MOVE_EFFECT_BYTE);

        let fl = self.status_flags_for_move_effect(self.get(meb));
        let m = self.battle_mons(self.act() as usize);
        if self.get(meb) as u32 <= PRIMARY_STATUS_MOVE_EFFECT {
            self.update(m.status1(), |s| s & !fl);
        } else {
            self.update(m.status2(), |s| s & !fl);
        }

        self.set(meb, 0);
        self.adv(2);
        self.set(self.battle_scripting().multihit_move_effect(), 0);
    }

    /// `static void Cmd_tryfaintmon(void)` (battle_script_commands.c:2941)
    pub fn cmd_tryfaintmon(&mut self) {
        let bs_ptr: u32;

        if self.ib(2) != 0 {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);
            // HITMARKER_FAINTED(gActiveBattler)
            if self.hm() & (self.c1_bit_table(self.act() as u32) << 28) != 0 {
                bs_ptr = self.iw(3);

                self.battle_script_pop();
                self.set_instr(bs_ptr);
                let b = self.act();
                let side = self.get_battler_side(b);
                self.update(self.side_statuses(side as usize), |s| s & !(SIDE_STATUS_SPIKES_DAMAGED as u16));
            } else {
                self.adv(7);
            }
        } else {
            let battler_id: u8;

            if self.ib(1) as u32 == BS_ATTACKER {
                self.set(self.active_battler(), self.atk());
                battler_id = self.tgt();
                bs_ptr = self.sym_addr("BattleScript_FaintAttacker");
            } else {
                self.set(self.active_battler(), self.tgt());
                battler_id = self.atk();
                bs_ptr = self.sym_addr("BattleScript_FaintTarget");
            }
            let ab = self.act();
            if self.get(self.absent_battler_flags()) as u32 & self.c1_bit_table(ab as u32) == 0 && self.get(self.battle_mons(ab as usize).hp()) == 0 {
                let f = self.c1_bit_table(ab as u32) << 28;
                self.hm_or(f);
                let p = self.instr().wrapping_add(7);
                self.battle_script_push(p);
                self.set_instr(bs_ptr);
                let ab = self.act();
                if self.get_battler_side(ab) as u32 == B_SIDE_PLAYER {
                    self.hm_or(HITMARKER_PLAYER_FAINTED);
                    let br = self.battle_results();
                    if self.get(br.player_faint_counter()) < 255 {
                        self.update(br.player_faint_counter(), |c| c + 1);
                    }
                    let ab = self.act();
                    self.adjust_friendship_on_battle_faint(ab);
                } else {
                    let br = self.battle_results();
                    if self.get(br.opponent_faint_counter()) < 255 {
                        self.update(br.opponent_faint_counter(), |c| c + 1);
                    }
                    let idx = self.get(self.battler_party_indexes(self.act() as usize)) as usize;
                    let mon = self.enemy_party(idx).addr;
                    let sp = self.get_mon_data(mon, MON_DATA_SPECIES);
                    self.set(self.battle_results().last_opponent_species(), sp as u16);
                    if self.firered() {
                        // *(u8 *)(&gBattleStruct->lastAttackerToFaintOpponent) = gBattlerAttacker;
                        let a = self.atk();
                        self.set(self.battle_struct().last_attacker_to_faint_opponent(), a);
                    }
                }
                if self.hm() & HITMARKER_DESTINYBOND != 0 && self.get(self.battle_mons(self.atk() as usize).hp()) != 0 {
                    self.hm_clear(HITMARKER_DESTINYBOND);
                    let p = self.instr();
                    self.battle_script_push(p);
                    self.set_dmg(self.get(self.battle_mons(battler_id as usize).hp()) as i32);
                    self.goto_script("BattleScript_DestinyBondTakesLife");
                }
                if self.get(self.statuses3(self.tgt() as usize)) & STATUS3_GRUDGE != 0
                    && self.hm() & HITMARKER_GRUDGE == 0
                    && {
                        let (a, t) = (self.atk(), self.tgt());
                        self.get_battler_side(a) != self.get_battler_side(t)
                    }
                    && self.get(self.battle_mons(self.atk() as usize).hp()) != 0
                    && self.cur_move() as u32 != MOVE_STRUGGLE
                {
                    let a = self.atk() as usize;
                    let move_index = self.get(self.battle_struct().chosen_move_positions(a)) as usize;

                    self.set(self.battle_mons(a).pp(move_index), 0);
                    let p = self.instr();
                    self.battle_script_push(p);
                    self.goto_script("BattleScript_GrudgeTakesPp");
                    self.set(self.active_battler(), self.atk());
                    let p = self.battle_mons(self.act() as usize).pp(move_index).addr;
                    self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (move_index as u32 + REQUEST_PPMOVE1_BATTLE) as u8, 0, 1, p);
                    let b = self.act();
                    self.mark_battler_for_controller_exec(b);

                    // PREPARE_MOVE_BUFFER(gBattleTextBuff1, ...): text buffer, dropped
                }
            } else {
                self.adv(7);
            }
        }
    }

    /// `static void Cmd_dofaintanimation(void)` (battle_script_commands.c:3028)
    pub fn cmd_dofaintanimation(&mut self) {
        if self.exec_flags() == 0 {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);
            self.btl_controller_emit_faint_animation(BUFFER_A as u8);
            let b = self.act();
            self.mark_battler_for_controller_exec(b);
            self.adv(2);
        }
    }

    /// `static void Cmd_cleareffectsonfaint(void)` (battle_script_commands.c:3039)
    pub fn cmd_cleareffectsonfaint(&mut self) {
        if self.exec_flags() == 0 {
            let b = self.get_battler_for_battle_script(self.ib(1));
            self.set(self.active_battler(), b);

            // FireRed has no Battle Arena (its bit 18 is BATTLE_TYPE_LEGENDARY_FRLG): always cleared.
            if self.firered() || self.get(self.battle_type_flags()) & em::BATTLE_TYPE_ARENA == 0 || self.get(self.battle_mons(b as usize).hp()) == 0 {
                self.set(self.battle_mons(b as usize).status1(), 0);
                let p = self.battle_mons(self.act() as usize).status1().addr;
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, p);
                let b = self.act();
                self.mark_battler_for_controller_exec(b);
            }

            self.faint_clear_set_data(); // Effects like attractions, trapping, etc.
            self.adv(2);
        }
    }

    /// `static void Cmd_jumpifstatus(void)` (battle_script_commands.c:3057)
    pub fn cmd_jumpifstatus(&mut self) {
        let b = self.get_battler_for_battle_script(self.ib(1)) as usize;
        let flags = self.iw(2);
        let jump_ptr = self.iw(6);

        if self.get(self.battle_mons(b).status1()) & flags != 0 && self.get(self.battle_mons(b).hp()) != 0 {
            self.set_instr(jump_ptr);
        } else {
            self.adv(10);
        }
    }

    /// `static void Cmd_jumpifstatus2(void)` (battle_script_commands.c:3069)
    pub fn cmd_jumpifstatus2(&mut self) {
        let b = self.get_battler_for_battle_script(self.ib(1)) as usize;
        let flags = self.iw(2);
        let jump_ptr = self.iw(6);

        if self.get(self.battle_mons(b).status2()) & flags != 0 && self.get(self.battle_mons(b).hp()) != 0 {
            self.set_instr(jump_ptr);
        } else {
            self.adv(10);
        }
    }

    /// `static void Cmd_jumpifability(void)` (battle_script_commands.c:3081)
    pub fn cmd_jumpifability(&mut self) {
        let battler_id: u8;
        let ability = self.ib(2);
        let jump_ptr = self.iw(3);

        let which = self.ib(1) as u32;
        if which == BS_ATTACKER_SIDE || which == BS_NOT_ATTACKER_SIDE {
            let case = if which == BS_ATTACKER_SIDE { ABILITYEFFECT_CHECK_BATTLER_SIDE } else { ABILITYEFFECT_CHECK_OTHER_SIDE };
            let a = self.atk();
            battler_id = self.ability_battle_effects(case as u8, a, ability, 0, 0);
            if battler_id != 0 {
                self.set(self.last_used_ability(), ability);
                self.set_instr(jump_ptr);
                let ab = self.get(self.last_used_ability());
                self.record_ability_battle(battler_id.wrapping_sub(1), ab);
                self.set(self.battle_scripting().battler_with_ability(), battler_id.wrapping_sub(1));
            } else {
                self.adv(7);
            }
        } else {
            battler_id = self.get_battler_for_battle_script(self.ib(1));
            if self.get(self.battle_mons(battler_id as usize).ability()) == ability {
                self.set(self.last_used_ability(), ability);
                self.set_instr(jump_ptr);
                let ab = self.get(self.last_used_ability());
                self.record_ability_battle(battler_id, ab);
                self.set(self.battle_scripting().battler_with_ability(), battler_id);
            } else {
                self.adv(7);
            }
        }
    }

    /// `static void Cmd_jumpifsideaffecting(void)` (battle_script_commands.c:3128)
    pub fn cmd_jumpifsideaffecting(&mut self) {
        let side: u8 = if self.ib(1) as u32 == BS_ATTACKER {
            let a = self.atk();
            self.get_battler_side_m(a)
        } else {
            let t = self.tgt();
            self.get_battler_side_m(t)
        };

        let flags = self.ih(2);
        let jump_ptr = self.iw(4);

        if self.get(self.side_statuses(side as usize)) & flags != 0 {
            self.set_instr(jump_ptr);
        } else {
            self.adv(8);
        }
    }

    /// `static void Cmd_jumpifstat(void)` (battle_script_commands.c:3148)
    pub fn cmd_jumpifstat(&mut self) {
        let mut ret: u8 = 0;
        let b = self.get_battler_for_battle_script(self.ib(1)) as usize;
        let value = self.get(self.battle_mons(b).stat_stages(self.ib(3) as usize)) as u8;
        let x = self.ib(4);

        match self.ib(2) as u32 {
            CMP_EQUAL => {
                if value == x {
                    ret += 1;
                }
            }
            CMP_NOT_EQUAL => {
                if value != x {
                    ret += 1;
                }
            }
            CMP_GREATER_THAN => {
                if value > x {
                    ret += 1;
                }
            }
            CMP_LESS_THAN => {
                if value < x {
                    ret += 1;
                }
            }
            CMP_COMMON_BITS => {
                if value & x != 0 {
                    ret += 1;
                }
            }
            CMP_NO_COMMON_BITS => {
                if value & x == 0 {
                    ret += 1;
                }
            }
            _ => {}
        }

        if ret != 0 {
            let p = self.iw(5);
            self.set_instr(p);
        } else {
            self.adv(9);
        }
    }

    /// `static void Cmd_jumpifstatus3condition(void)` (battle_script_commands.c:3188)
    pub fn cmd_jumpifstatus3condition(&mut self) {
        let b = self.get_battler_for_battle_script(self.ib(1));
        self.set(self.active_battler(), b);
        let status = self.iw(2);
        let jump_ptr = self.iw(7);

        let has = self.get(self.statuses3(self.act() as usize)) & status != 0;
        if self.ib(6) != 0 {
            if has {
                self.adv(11);
            } else {
                self.set_instr(jump_ptr);
            }
        } else if has {
            self.set_instr(jump_ptr);
        } else {
            self.adv(11);
        }
    }

    /// `static void Cmd_jumpiftype(void)` (battle_script_commands.c:3213)
    pub fn cmd_jumpiftype(&mut self) {
        let b = self.get_battler_for_battle_script(self.ib(1));
        let type_ = self.ib(2);
        let jump_ptr = self.iw(3);

        if self.c1_is_battler_of_type(b, type_ as u32) {
            self.set_instr(jump_ptr);
        } else {
            self.adv(7);
        }
    }

    /// The hold effect of a party mon's item (`gSaveBlock1Ptr->enigmaBerry.holdEffect` for the
    /// Enigma Berry, else `ItemId_GetHoldEffect`), as `Cmd_getexp` reads it.
    fn party_item_hold_effect(&mut self, item: u16) -> u8 {
        if item as u32 == ITEM_ENIGMA_BERRY {
            let sb1 = self.get(self.save_block1_ptr());
            let off = if self.firered() { SAVEBLOCK1_ENIGMA_BERRY_HOLD_EFFECT_FR } else { SAVEBLOCK1_ENIGMA_BERRY_HOLD_EFFECT };
            self.r8(sb1 + off)
        } else {
            self.item_id_get_hold_effect(item)
        }
    }

    /// `&gPlayerParty[gBattleStruct->expGetterMonId]`.
    fn exp_getter_mon(&self) -> u32 {
        let i = self.get(self.battle_struct().exp_getter_mon_id()) as usize;
        self.player_party(i).addr
    }

    /// `static void Cmd_getexp(void)` (battle_script_commands.c:3225)
    pub fn cmd_getexp(&mut self) {
        let mut item: u16;
        let mut i: i32; // also used as stringId
        let mut hold_effect: u8;
        let sent_in: i32;
        let mut via_exp_share: i32 = 0;
        let bst = self.battle_struct();
        let exp = bst.exp_value();

        let f = self.get_battler_for_battle_script(self.ib(1));
        self.set(self.battler_fainted(), f);
        sent_in = self.get(self.sent_pokes_to_opponent(((f & 2) >> 1) as usize)) as i32;

        let state = self.battle_scripting().getexp_state();
        let getter = |b: &Self| b.get(b.battle_struct().exp_getter_mon_id()) as usize;

        let mut s = self.get(state);
        if s == 0 {
            // check if should receive exp at all
            let f = self.get(self.battler_fainted());
            let no_exp = if self.firered() {
                BATTLE_TYPE_LINK | fr::BATTLE_TYPE_TRAINER_TOWER | BATTLE_TYPE_BATTLE_TOWER | BATTLE_TYPE_SAFARI | BATTLE_TYPE_EREADER_TRAINER
            } else {
                BATTLE_TYPE_LINK
                    | em::BATTLE_TYPE_RECORDED_LINK
                    | em::BATTLE_TYPE_TRAINER_HILL
                    | em::BATTLE_TYPE_FRONTIER
                    | BATTLE_TYPE_SAFARI
                    | BATTLE_TYPE_BATTLE_TOWER
                    | BATTLE_TYPE_EREADER_TRAINER
            };
            if self.get_battler_side(f) as u32 != B_SIDE_OPPONENT || self.get(self.battle_type_flags()) & no_exp != 0 {
                self.set(state, 6); // goto last case
            } else {
                self.update(state, |v| v.wrapping_add(1));
                let bit = self.c1_bit_table(self.get(self.battler_party_indexes(self.get(self.battler_fainted()) as usize)) as u32);
                self.update(bst.given_exp_mons(), |g| (g as u32 | bit) as u8);
            }
            return;
        }
        if s == 1 {
            // calculate experience points to redistribute
            let mut via_sent_in: i32 = 0;
            i = 0;
            while i < PARTY_SIZE as i32 {
                let mon = self.player_party(i as usize).addr;
                if self.get_mon_data(mon, MON_DATA_SPECIES) == SPECIES_NONE || self.get_mon_data(mon, MON_DATA_HP) == 0 {
                    i += 1;
                    continue;
                }
                if self.c1_bit_table(i as u32) as i32 & sent_in != 0 {
                    via_sent_in += 1;
                }

                item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
                hold_effect = self.party_item_hold_effect(item);

                if hold_effect as u32 == HOLD_EFFECT_EXP_SHARE {
                    via_exp_share += 1;
                }
                i += 1;
            }

            let fb = self.get(self.battler_fainted()) as usize;
            let sp = self.get(self.battle_mons(fb).species()) as usize;
            let calculated_exp: u16 =
                (self.get(self.species_info(sp).exp_yield()) as i32 * self.get(self.battle_mons(fb).level()) as i32 / 7) as u16;

            // SAFE_DIV is a plain division in this (non-UBFIX) build: libgcc's `__divsi3`, which
            // on a zero divisor calls `__div0` (a bare return) and gives 0 (both games, every
            // revision: `push {lr}; bl __div0; movs r0, #0; pop {pc}`). The divisor is 0 when the
            // knockout also felled every Pokémon that was sent in (Take Down recoil, Selfdestruct).
            let div = |x: i32, y: i32| if y == 0 { 0 } else { x / y };
            if via_exp_share != 0 {
                // at least one mon is getting exp via exp share
                self.set(exp, div((calculated_exp / 2) as i32, via_sent_in) as u16);
                if self.get(exp) == 0 {
                    self.set(exp, 1);
                }

                self.set(self.exp_share_exp(), ((calculated_exp / 2) as i32 / via_exp_share) as u16);
                if self.get(self.exp_share_exp()) == 0 {
                    self.set(self.exp_share_exp(), 1);
                }
            } else {
                self.set(exp, div(calculated_exp as i32, via_sent_in) as u16);
                if self.get(exp) == 0 {
                    self.set(exp, 1);
                }
                self.set(self.exp_share_exp(), 0);
            }

            self.update(state, |v| v.wrapping_add(1));
            self.set(bst.exp_getter_mon_id(), 0);
            self.set(bst.sent_in_pokes(), sent_in as u8);
            s = 2; // fall through
        }
        match s {
            2 => {
                // set exp value to the poke in expgetter_id and print message
                if self.exec_flags() == 0 {
                    let mon = self.exp_getter_mon();
                    item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
                    hold_effect = self.party_item_hold_effect(item);

                    if hold_effect as u32 != HOLD_EFFECT_EXP_SHARE && self.get(bst.sent_in_pokes()) & 1 == 0 {
                        self.update(bst.sent_in_pokes(), |v| v >> 1);
                        self.set(state, 5);
                        self.set_dmg(0); // used for exp
                    } else if {
                        let mon = self.exp_getter_mon();
                        self.get_mon_data(mon, MON_DATA_LEVEL) == MAX_LEVEL
                    } {
                        self.update(bst.sent_in_pokes(), |v| v >> 1);
                        self.set(state, 5);
                        self.set_dmg(0); // used for exp
                    } else {
                        // music change in wild battle after fainting a poke
                        // FireRed: `!(gBattleTypeFlags & (BATTLE_TYPE_TRAINER | BATTLE_TYPE_POKEDUDE))`.
                        let no_song = if self.firered() { BATTLE_TYPE_TRAINER | fr::BATTLE_TYPE_POKEDUDE } else { BATTLE_TYPE_TRAINER };
                        if self.get(self.battle_type_flags()) & no_song == 0
                            && self.get(self.battle_mons(0).hp()) != 0
                            && self.get(bst.wild_victory_song()) == 0
                        {
                            self.battle_stop_low_hp_sound();
                            let song = if self.firered() { fr::MUS_VICTORY_WILD } else { em::MUS_VICTORY_WILD };
                            self.play_bgm(song as u16);
                            self.update(bst.wild_victory_song(), |v| v.wrapping_add(1));
                        }

                        let mon = self.exp_getter_mon();
                        if self.get_mon_data(mon, MON_DATA_HP) != 0 {
                            if self.get(bst.sent_in_pokes()) & 1 != 0 {
                                self.set_dmg(self.get(exp) as i32);
                            } else {
                                self.set_dmg(0);
                            }

                            if hold_effect as u32 == HOLD_EFFECT_EXP_SHARE {
                                self.set_dmg(self.dmg().wrapping_add(self.get(self.exp_share_exp()) as i32));
                            }
                            if hold_effect as u32 == HOLD_EFFECT_LUCKY_EGG {
                                self.set_dmg(self.dmg().wrapping_mul(150) / 100);
                            }
                            if self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER != 0 {
                                self.set_dmg(self.dmg().wrapping_mul(150) / 100);
                            }

                            let mon = self.exp_getter_mon();
                            if self.firered() {
                                // `IsTradedMon(..) && !(gBattleTypeFlags & BATTLE_TYPE_POKEDUDE)`
                                if self.is_traded_mon(mon) && self.get(self.battle_type_flags()) & fr::BATTLE_TYPE_POKEDUDE == 0 {
                                    self.set_dmg(self.dmg().wrapping_mul(150) / 100);
                                    i = STRINGID_ABOOSTED as i32;
                                } else {
                                    i = STRINGID_EMPTYSTRING4 as i32;
                                }
                            } else if self.is_traded_mon(mon) {
                                // check if the pokemon doesn't belong to the player
                                if self.get(self.battle_type_flags()) & em::BATTLE_TYPE_INGAME_PARTNER != 0 && getter(self) >= 3 {
                                    i = STRINGID_EMPTYSTRING4 as i32;
                                } else {
                                    self.set_dmg(self.dmg().wrapping_mul(150) / 100);
                                    i = STRINGID_ABOOSTED as i32;
                                }
                            } else {
                                i = STRINGID_EMPTYSTRING4 as i32;
                            }
                            let _ = i; // the text buffer it fills is dropped

                            // get exp getter battlerId
                            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                                if self.get(self.battler_party_indexes(2)) as usize == getter(self)
                                    && self.get(self.absent_battler_flags()) as u32 & self.c1_bit_table(2) == 0
                                {
                                    self.set(bst.exp_getter_battler_id(), 2);
                                } else if self.get(self.absent_battler_flags()) as u32 & self.c1_bit_table(0) == 0 {
                                    self.set(bst.exp_getter_battler_id(), 0);
                                } else {
                                    self.set(bst.exp_getter_battler_id(), 2);
                                }
                            } else {
                                self.set(bst.exp_getter_battler_id(), 0);
                            }

                            // PREPARE_MON_NICK_WITH_PREFIX_BUFFER, PREPARE_STRING_BUFFER,
                            // PREPARE_WORD_NUMBER_BUFFER: text buffers, dropped

                            let gb = self.get(bst.exp_getter_battler_id());
                            self.prepare_string_battle(STRINGID_PKMNGAINEDEXP as u16, gb);
                            let mon = self.exp_getter_mon();
                            let sp = self.get(self.battle_mons(self.get(self.battler_fainted()) as usize).species());
                            self.mon_gain_e_vs(mon, sp);
                        }
                        self.update(bst.sent_in_pokes(), |v| v >> 1);
                        self.update(state, |v| v.wrapping_add(1));
                    }
                }
            }
            3 => {
                // Set stats and give exp
                if self.exec_flags() == 0 {
                    let gb = self.get(bst.exp_getter_battler_id()) as usize;
                    self.set(self.battle_buffer_b(gb, 0), 0);
                    let mon = self.exp_getter_mon();
                    if self.get_mon_data(mon, MON_DATA_HP) != 0 && {
                        let mon = self.exp_getter_mon();
                        self.get_mon_data(mon, MON_DATA_LEVEL) != MAX_LEVEL
                    } {
                        for (stat, field) in [
                            (STAT_HP, MON_DATA_MAX_HP),
                            (STAT_ATK, MON_DATA_ATK),
                            (STAT_DEF, MON_DATA_DEF),
                            (STAT_SPEED, MON_DATA_SPEED),
                            (STAT_SPATK, MON_DATA_SPATK),
                            (STAT_SPDEF, MON_DATA_SPDEF),
                        ] {
                            let mon = self.exp_getter_mon();
                            let v = self.get_mon_data(mon, field) as u16;
                            let before = self.deref::<StatsArray>(self.battle_resources().before_lvl_up());
                            self.set(before.stats(stat as usize), v);
                        }

                        self.set(self.active_battler(), self.get(bst.exp_getter_battler_id()));
                        let id = self.get(bst.exp_getter_mon_id());
                        self.btl_controller_emit_exp_update(BUFFER_A as u8, id, self.dmg() as u16);
                        let b = self.act();
                        self.mark_battler_for_controller_exec(b);
                    }
                    self.update(state, |v| v.wrapping_add(1));
                }
            }
            4 => {
                // lvl up if necessary
                if self.exec_flags() == 0 {
                    self.set(self.active_battler(), self.get(bst.exp_getter_battler_id()));
                    let ab = self.act() as usize;
                    if self.get(self.battle_buffer_b(ab, 0)) as u32 == CONTROLLER_TWORETURNVALUES
                        && self.get(self.battle_buffer_b(ab, 1)) as u32 == RET_VALUE_LEVELED_UP
                    {
                        if self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER != 0
                            && self.get(self.battler_party_indexes(ab)) as usize == getter(self)
                        {
                            let mon = self.player_party(self.get(self.battler_party_indexes(ab)) as usize).addr;
                            self.handle_low_hp_music_change(mon, ab as u8);
                        }

                        // PREPARE_MON_NICK_WITH_PREFIX_BUFFER: text buffer, dropped.
                        // PREPARE_BYTE_NUMBER_BUFFER(gBattleTextBuff2, 3, GetMonData(.., MON_DATA_LEVEL)):
                        // the buffer is dropped; the GetMonData call is kept.
                        let mon = self.exp_getter_mon();
                        let _ = self.get_mon_data(mon, MON_DATA_LEVEL);

                        self.battle_script_push_cursor();
                        let bit = self.c1_bit_table(getter(self) as u32);
                        self.update(self.leveled_up_in_battle(), |v| (v as u32 | bit) as u8);
                        self.goto_script("BattleScript_LevelUp");
                        let ab = self.act() as usize;
                        let d = self.get(self.battle_buffer_b(ab, 2)) as i32 | ((self.get(self.battle_buffer_b(ab, 3)) as i32) << 8);
                        self.set_dmg(d);
                        let mon = self.exp_getter_mon();
                        self.adjust_friendship(mon, FRIENDSHIP_EVENT_GROW_LEVEL as u8);

                        // update battle mon structure after level up
                        if self.get(self.battler_party_indexes(0)) as usize == getter(self) && self.get(self.battle_mons(0).hp()) != 0 {
                            self.update_battle_mon_after_level_up(0, false);
                        }

                        if self.get(self.battler_party_indexes(2)) as usize == getter(self)
                            && self.get(self.battle_mons(2).hp()) != 0
                            && self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                        {
                            self.update_battle_mon_after_level_up(2, true);
                        }
                        self.set(state, 5);
                    } else {
                        self.set_dmg(0);
                        self.set(state, 5);
                    }
                }
            }
            5 => {
                // looper increment
                if self.dmg() != 0 {
                    // there is exp to give, goto case 3 that gives exp
                    self.set(state, 3);
                } else {
                    self.update(bst.exp_getter_mon_id(), |v| v.wrapping_add(1));
                    if (self.get(bst.exp_getter_mon_id()) as u32) < PARTY_SIZE {
                        self.set(state, 2); // loop again
                    } else {
                        self.set(state, 6); // we're done
                    }
                }
            }
            6 => {
                // increment instruction
                if self.exec_flags() == 0 {
                    // not sure why gf clears the item and ability here
                    let fb = self.get(self.battler_fainted()) as usize;
                    self.set(self.battle_mons(fb).item(), ITEM_NONE as u16);
                    self.set(self.battle_mons(fb).ability(), ABILITY_NONE as u8);
                    self.adv(2);
                }
            }
            _ => {}
        }
    }

    /// The battle mon update of `Cmd_getexp`'s level-up case, for `gBattleMons[0]` (`doubles`
    /// false) or `gBattleMons[2]` (`doubles` true: the C writes Speed twice and leaves Special
    /// Defense out, the non-`BUGFIX` build).
    fn update_battle_mon_after_level_up(&mut self, b: usize, doubles: bool) {
        let m = self.battle_mons(b);
        let gmd = |s: &mut Self, field: u32| {
            let mon = s.exp_getter_mon();
            s.get_mon_data(mon, field)
        };
        let v = gmd(self, MON_DATA_LEVEL) as u8;
        self.set(m.level(), v);
        let v = gmd(self, MON_DATA_HP) as u16;
        self.set(m.hp(), v);
        let v = gmd(self, MON_DATA_MAX_HP) as u16;
        self.set(m.max_hp(), v);
        let v = gmd(self, MON_DATA_ATK) as u16;
        self.set(m.attack(), v);
        let v = gmd(self, MON_DATA_DEF) as u16;
        self.set(m.defense(), v);
        if !doubles {
            // Speed is duplicated, likely due to a copy-paste error.
            let v = gmd(self, MON_DATA_SPEED) as u16;
            self.set(m.speed(), v);
            let v = gmd(self, MON_DATA_SPEED) as u16;
            self.set(m.speed(), v);
            let v = gmd(self, MON_DATA_SPATK) as u16;
            self.set(m.sp_attack(), v);
            let v = gmd(self, MON_DATA_SPDEF) as u16;
            self.set(m.sp_defense(), v);
        } else {
            let v = gmd(self, MON_DATA_SPEED) as u16;
            self.set(m.speed(), v);
            // Speed is duplicated again, but Special Defense is missing.
            let v = gmd(self, MON_DATA_SPEED) as u16;
            self.set(m.speed(), v);
            let v = gmd(self, MON_DATA_SPATK) as u16;
            self.set(m.sp_attack(), v);
        }
    }

    /// `static void Cmd_checkteamslost(void)` (battle_script_commands.c:3507)
    pub fn cmd_checkteamslost(&mut self) {
        // FireRed has no in-game partner, Battle Arena or recorded battles.
        let is_em = self.emerald();
        let mut hp_count: u16 = 0;
        let mut i: i32;

        if self.exec_flags() != 0 {
            return;
        }

        let btf = |b: &Self| b.get(b.battle_type_flags());
        // Get total HP for the player's party to determine if the player has lost
        if is_em
            && btf(self) & em::BATTLE_TYPE_INGAME_PARTNER != 0
            && self.get(self.var::<u16>("gPartnerTrainerId")) as u32 == em::TRAINER_STEVEN_PARTNER
        {
            // In multi battle with Steven, skip his Pokémon
            i = 0;
            while i < MULTI_PARTY_SIZE as i32 {
                let mon = self.player_party(i as usize).addr;
                if self.get_mon_data(mon, MON_DATA_SPECIES) != 0 && self.get_mon_data(mon, MON_DATA_IS_EGG) == 0 {
                    hp_count = hp_count.wrapping_add(self.get_mon_data(mon, MON_DATA_HP) as u16);
                }
                i += 1;
            }
        } else {
            i = 0;
            while i < PARTY_SIZE as i32 {
                let mon = self.player_party(i as usize).addr;
                if self.get_mon_data(mon, MON_DATA_SPECIES) != 0
                    && self.get_mon_data(mon, MON_DATA_IS_EGG) == 0
                    && (!is_em
                        || btf(self) & em::BATTLE_TYPE_ARENA == 0
                        || self.get(self.battle_struct().arena_lost_player_mons()) as u32 & self.c1_bit_table(i as u32) == 0)
                {
                    hp_count = hp_count.wrapping_add(self.get_mon_data(mon, MON_DATA_HP) as u16);
                }
                i += 1;
            }
        }
        if hp_count == 0 {
            self.update(self.battle_outcome(), |o| o | B_OUTCOME_LOST as u8);
        }
        hp_count = 0;

        // Get total HP for the enemy's party to determine if the player has won
        i = 0;
        while i < PARTY_SIZE as i32 {
            let mon = self.enemy_party(i as usize).addr;
            if self.get_mon_data(mon, MON_DATA_SPECIES) != 0
                && self.get_mon_data(mon, MON_DATA_IS_EGG) == 0
                && (!is_em
                        || btf(self) & em::BATTLE_TYPE_ARENA == 0
                    || self.get(self.battle_struct().arena_lost_opponent_mons()) as u32 & self.c1_bit_table(i as u32) == 0)
            {
                hp_count = hp_count.wrapping_add(self.get_mon_data(mon, MON_DATA_HP) as u16);
            }
            i += 1;
        }
        if hp_count == 0 {
            self.update(self.battle_outcome(), |o| o | B_OUTCOME_WON as u8);
        }

        // For link battles that haven't ended, count number of empty battler spots
        // In link multi battles, jump to pointer if more than 1 spot empty
        // In non-multi battles, jump to pointer if 1 spot is missing on both sides
        if self.get(self.battle_outcome()) == 0 && btf(self) & (BATTLE_TYPE_LINK | if is_em { em::BATTLE_TYPE_RECORDED_LINK } else { 0 }) != 0 {
            let mut empty_player_spots: i32 = 0;
            let mut empty_opponent_spots: i32;

            i = 0;
            while i < self.get(self.battlers_count()) as i32 {
                // HITMARKER_FAINTED2(i)
                if self.hm() & ((1u32 << 28) << i) != 0 && self.get(self.special_statuses(i as usize).fainted_has_replacement()) == 0 {
                    empty_player_spots += 1;
                }
                i += 2;
            }

            empty_opponent_spots = 0;
            i = 1;
            while i < self.get(self.battlers_count()) as i32 {
                if self.hm() & ((1u32 << 28) << i) != 0 && self.get(self.special_statuses(i as usize).fainted_has_replacement()) == 0 {
                    empty_opponent_spots += 1;
                }
                i += 2;
            }

            let jump = if btf(self) & BATTLE_TYPE_MULTI != 0 {
                empty_opponent_spots + empty_player_spots > 1
            } else {
                empty_opponent_spots != 0 && empty_player_spots != 0
            };
            if jump {
                let p = self.iw(1);
                self.set_instr(p);
            } else {
                self.adv(5);
            }
        } else {
            self.adv(5);
        }
    }

    /// `static void MoveValuesCleanUp(void)` (battle_script_commands.c:3594)
    pub fn move_values_clean_up(&mut self) {
        self.set(self.move_result_flags(), 0);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        self.set(self.crit_multiplier(), 1);
        self.set(self.bcomm(MOVE_EFFECT_BYTE), 0);
        self.set(self.bcomm(MISS_TYPE), 0);
        self.hm_clear(HITMARKER_DESTINYBOND);
        self.hm_clear(HITMARKER_SYNCHRONISE_EFFECT);
    }
}

/// `IS_ITEM_MAIL(itemId)`.
fn is_item_mail(item: u32) -> bool {
    item == ITEM_ORANGE_MAIL
        || item == ITEM_HARBOR_MAIL
        || item == ITEM_GLITTER_MAIL
        || item == ITEM_MECH_MAIL
        || item == ITEM_WOOD_MAIL
        || item == ITEM_WAVE_MAIL
        || item == ITEM_BEAD_MAIL
        || item == ITEM_SHADOW_MAIL
        || item == ITEM_TROPIC_MAIL
        || item == ITEM_DREAM_MAIL
        || item == ITEM_FAB_MAIL
        || item == ITEM_RETRO_MAIL
}
