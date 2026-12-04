//! Ported from the decomp: `battle_script_commands.c`, the functions whose definitions start
//! between lines 3601 and 7100 (Emerald, stp build; see each function's C name). Where the stp
//! build and pret's differ, both are here, switched on `self.e.stp`. FireRed's differences
//! (`self.firered()`) are inline, from its `battle_script_commands.c`.

#![allow(unused_imports, clippy::all)]

use crate::prelude::*;
// The values the games disagree on: `emerald::X` / `firered::X` (from the prelude), picked by game.

impl<'e> Battle<'e> {
    // --- Helpers for this file (the C macros) ---------------------------------------------------

    /// `gBitTable[i]` (util.c: `1 << i` for the 32 entries; past them, what the ROM holds there).
    fn c2_bit(&self, i: u32) -> u32 {
        if i < 32 { 1u32 << i } else { self.r32(self.sym_addr("gBitTable") + 4 * i) }
    }

    /// `HITMARKER_FAINTED(battler)`: `gBitTable[battler] << 28`.
    fn c2_fainted(&self, battler: u32) -> u32 {
        self.c2_bit(battler) << 28
    }

    /// `GET_MOVE_TYPE(move, typeArg)`.
    fn c2_move_type(&self, mv: u16) -> u8 {
        let d = self.get(self.battle_struct().dynamic_move_type());
        if d != 0 { d & (DYNAMIC_TYPE_MASK as u8) } else { self.get(self.battle_moves(mv as usize).type_()) }
    }

    /// `TARGET_TURN_DAMAGED`.
    fn c2_target_turn_damaged(&self) -> bool {
        let t = self.get(self.battler_target()) as usize;
        self.get(self.special_statuses(t).physical_dmg()) != 0 || self.get(self.special_statuses(t).special_dmg()) != 0
    }

    /// `IS_BATTLER_OF_TYPE(battlerId, type)`.
    fn c2_is_of_type(&self, battler: u8, ty: u32) -> bool {
        let m = self.battle_mons(battler as usize);
        self.get(m.type1()) as u32 == ty || self.get(m.type2()) as u32 == ty
    }

    /// `GET_BATTLER_SIDE(battler)`: `GetBattlerPosition(battler) & BIT_SIDE`.
    fn c2_side(&mut self, battler: u8) -> u8 {
        self.get_battler_position(battler) & BIT_SIDE as u8
    }

    /// `*ptr` for a `const u16 *` operand of `playanimation` (the scripts pass `NULL` when the
    /// animation takes no argument, e.g. `BattleScript_SubstituteFade`, and the game then reads
    /// the BIOS's open bus). The native memory has no BIOS: such a read gives 0. The value only
    /// reaches `gBattleBufferA` and the animation data's `animArg` (display state, masked by the
    /// check); the one animation whose argument is battle state, the Castform change, always
    /// passes a real pointer.
    fn c2_read_arg16(&self, ptr: u32, _what: &str) -> u16 {
        if ptr < 0x0200_0000 {
            return 0;
        }
        self.r16(ptr)
    }

    /// `gBattleScriptsForMoveEffects[effect]`.
    fn c2_move_effect_script(&self, effect: u8) -> u32 {
        self.r32(self.sym_addr("gBattleScriptsForMoveEffects") + 4 * effect as u32)
    }

    /// `AttacksThisTurn(battlerId, move)` (battle_script_commands.c:8149; it has no stub, so it is
    /// ported here for `Cmd_typecalc2`): 1 on a charging turn, otherwise 2.
    fn c2_attacks_this_turn(&self, _battler: u8, mv: u16) -> u8 {
        let effect = self.get(self.battle_moves(mv as usize).effect()) as u32;
        if effect == EFFECT_SOLAR_BEAM && (self.get(self.battle_weather()) as u32 & B_WEATHER_SUN) != 0 {
            return 2;
        }
        if effect == EFFECT_SKULL_BASH
            || effect == EFFECT_RAZOR_WIND
            || effect == EFFECT_SKY_ATTACK
            || effect == EFFECT_SOLAR_BEAM
            || effect == EFFECT_SEMI_INVULNERABLE
            || effect == EFFECT_BIDE
        {
            if self.get(self.hit_marker()) & HITMARKER_CHARGING != 0 {
                return 1;
            }
        }
        2
    }

    /// `gBattleMons[gActiveBattler]`'s address.
    fn c2_mon_addr(&self, battler: u8) -> u32 {
        self.battle_mons(battler as usize).addr
    }

    // --- The commands ---------------------------------------------------------------------------

    /// `static void Cmd_movevaluescleanup(void)` (battle_script_commands.c:3605)
    pub fn cmd_movevaluescleanup(&mut self) {
        self.move_values_clean_up();
        self.adv(1);
    }

    /// `static void Cmd_setmultihit(void)` (battle_script_commands.c:3611)
    pub fn cmd_setmultihit(&mut self) {
        let v = self.ib(1);
        self.set(self.multi_hit_counter(), v);
        self.adv(2);
    }

    /// `static void Cmd_decrementmultihit(void)` (battle_script_commands.c:3617)
    pub fn cmd_decrementmultihit(&mut self) {
        let c = self.get(self.multi_hit_counter()).wrapping_sub(1);
        self.set(self.multi_hit_counter(), c);
        if c == 0 {
            self.adv(5);
        } else {
            let p = self.iw(1);
            self.set_instr(p);
        }
    }

    /// `static void Cmd_goto(void)` (battle_script_commands.c:3625)
    pub fn cmd_cmd_goto(&mut self) {
        let p = self.iw(1);
        self.set_instr(p);
    }

    /// The comparison of `Cmd_jumpifbyte` / `jumpifhalfword` / `jumpifword`.
    fn c2_cmp(case_id: u8, a: u32, value: u32) -> bool {
        match case_id as u32 {
            CMP_EQUAL => a == value,
            CMP_NOT_EQUAL => a != value,
            CMP_GREATER_THAN => a > value,
            CMP_LESS_THAN => a < value,
            CMP_COMMON_BITS => a & value != 0,
            CMP_NO_COMMON_BITS => a & value == 0,
            _ => false,
        }
    }

    /// `static void Cmd_jumpifbyte(void)` (battle_script_commands.c:3630)
    pub fn cmd_jumpifbyte(&mut self) {
        let case_id = self.ib(1);
        let mem_byte = self.iw(2);
        let value = self.ib(6);
        let jump_ptr = self.iw(7);
        self.adv(11);
        let a = self.r8(mem_byte);
        if Self::c2_cmp(case_id, a as u32, value as u32) {
            self.set_instr(jump_ptr);
        }
    }

    /// `static void Cmd_jumpifhalfword(void)` (battle_script_commands.c:3668)
    pub fn cmd_jumpifhalfword(&mut self) {
        let case_id = self.ib(1);
        let mem_hword = self.iw(2);
        let value = self.ih(6);
        let jump_ptr = self.iw(8);
        self.adv(12);
        let a = self.r16(mem_hword);
        if Self::c2_cmp(case_id, a as u32, value as u32) {
            self.set_instr(jump_ptr);
        }
    }

    /// `static void Cmd_jumpifword(void)` (battle_script_commands.c:3706)
    pub fn cmd_jumpifword(&mut self) {
        let case_id = self.ib(1);
        let mem_word = self.iw(2);
        let value = self.iw(6);
        let jump_ptr = self.iw(10);
        self.adv(14);
        let a = self.r32(mem_word);
        if Self::c2_cmp(case_id, a, value) {
            self.set_instr(jump_ptr);
        }
    }

    /// `static void Cmd_jumpifarrayequal(void)` (battle_script_commands.c:3744)
    pub fn cmd_jumpifarrayequal(&mut self) {
        let mut mem1 = self.iw(1);
        let mut mem2 = self.iw(5);
        let size = self.ib(9) as u32;
        let jump_ptr = self.iw(10);
        let mut i: u8 = 0;
        while (i as u32) < size {
            if self.r8(mem1) != self.r8(mem2) {
                self.adv(14);
                break;
            }
            mem1 += 1;
            mem2 += 1;
            i = i.wrapping_add(1);
        }
        if i as u32 == size {
            self.set_instr(jump_ptr);
        }
    }

    /// `static void Cmd_jumpifarraynotequal(void)` (battle_script_commands.c:3766)
    pub fn cmd_jumpifarraynotequal(&mut self) {
        let mut equal_bytes: u8 = 0;
        let mut mem1 = self.iw(1);
        let mut mem2 = self.iw(5);
        let size = self.ib(9) as u32;
        let jump_ptr = self.iw(10);
        let mut i: u8 = 0;
        while (i as u32) < size {
            if self.r8(mem1) == self.r8(mem2) {
                equal_bytes = equal_bytes.wrapping_add(1);
            }
            mem1 += 1;
            mem2 += 1;
            i = i.wrapping_add(1);
        }
        if equal_bytes as u32 != size {
            self.set_instr(jump_ptr);
        } else {
            self.adv(14);
        }
    }

    /// `static void Cmd_setbyte(void)` (battle_script_commands.c:3788)
    pub fn cmd_setbyte(&mut self) {
        let p = self.iw(1);
        let v = self.ib(5);
        self.w8(p, v);
        self.adv(6);
    }

    /// `static void Cmd_addbyte(void)` (battle_script_commands.c:3796)
    pub fn cmd_addbyte(&mut self) {
        let p = self.iw(1);
        let v = self.r8(p).wrapping_add(self.ib(5));
        self.w8(p, v);
        self.adv(6);
    }

    /// `static void Cmd_subbyte(void)` (battle_script_commands.c:3803)
    pub fn cmd_subbyte(&mut self) {
        let p = self.iw(1);
        let v = self.r8(p).wrapping_sub(self.ib(5));
        self.w8(p, v);
        self.adv(6);
    }

    /// `static void Cmd_copyarray(void)` (battle_script_commands.c:3810)
    pub fn cmd_copyarray(&mut self) {
        let dest = self.iw(1);
        let src = self.iw(5);
        let size = self.ib(9) as i32;
        for i in 0..size {
            let v = self.r8(src + i as u32);
            self.w8(dest + i as u32, v);
        }
        self.adv(10);
    }

    /// `static void Cmd_copyarraywithindex(void)` (battle_script_commands.c:3823)
    pub fn cmd_copyarraywithindex(&mut self) {
        let dest = self.iw(1);
        let src = self.iw(5);
        let index = self.iw(9);
        let size = self.ib(13) as i32;
        for i in 0..size {
            let idx = self.r8(index) as u32;
            let v = self.r8(src + i as u32 + idx);
            self.w8(dest + i as u32, v);
        }
        self.adv(14);
    }

    /// `static void Cmd_orbyte(void)` (battle_script_commands.c:3837)
    pub fn cmd_orbyte(&mut self) {
        let p = self.iw(1);
        let v = self.r8(p) | self.ib(5);
        self.w8(p, v);
        self.adv(6);
    }

    /// `static void Cmd_orhalfword(void)` (battle_script_commands.c:3844)
    pub fn cmd_orhalfword(&mut self) {
        let p = self.iw(1);
        let val = self.ih(5);
        let v = self.r16(p) | val;
        self.w16(p, v);
        self.adv(7);
    }

    /// `static void Cmd_orword(void)` (battle_script_commands.c:3853)
    pub fn cmd_orword(&mut self) {
        let p = self.iw(1);
        let val = self.iw(5);
        let v = self.r32(p) | val;
        self.w32(p, v);
        self.adv(9);
    }

    /// `static void Cmd_bicbyte(void)` (battle_script_commands.c:3862)
    pub fn cmd_bicbyte(&mut self) {
        let p = self.iw(1);
        let v = self.r8(p) & !self.ib(5);
        self.w8(p, v);
        self.adv(6);
    }

    /// `static void Cmd_bichalfword(void)` (battle_script_commands.c:3869)
    pub fn cmd_bichalfword(&mut self) {
        let p = self.iw(1);
        let val = self.ih(5);
        let v = self.r16(p) & !val;
        self.w16(p, v);
        self.adv(7);
    }

    /// `static void Cmd_bicword(void)` (battle_script_commands.c:3878)
    pub fn cmd_bicword(&mut self) {
        let p = self.iw(1);
        let val = self.iw(5);
        let v = self.r32(p) & !val;
        self.w32(p, v);
        self.adv(9);
    }

    /// `static void Cmd_pause(void)` (battle_script_commands.c:3887)
    pub fn cmd_pause(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            let value = self.ih(1);
            let c = self.get(self.pause_counter_battle()).wrapping_add(1);
            self.set(self.pause_counter_battle(), c);
            if c >= value {
                self.set(self.pause_counter_battle(), 0);
                self.adv(3);
            }
        }
    }

    /// `static void Cmd_waitstate(void)` (battle_script_commands.c:3900)
    pub fn cmd_waitstate(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            self.adv(1);
        }
    }

    /// `static void Cmd_healthbar_update(void)` (battle_script_commands.c:3906)
    pub fn cmd_healthbar_update(&mut self) {
        if self.ib(1) as u32 == BS_TARGET {
            let t = self.get(self.battler_target());
            self.set(self.active_battler(), t);
        } else {
            let a = self.get(self.battler_attacker());
            self.set(self.active_battler(), a);
        }
        let dmg = self.get(self.battle_move_damage());
        self.btl_controller_emit_health_bar_update(BUFFER_A as u8, dmg as u16);
        let ab = self.get(self.active_battler());
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_return(void)` (battle_script_commands.c:3918)
    pub fn cmd_return(&mut self) {
        self.battle_script_pop();
    }

    /// `static void Cmd_end(void)` (battle_script_commands.c:3923)
    pub fn cmd_cmd_end(&mut self) {
        // Emerald's Battle Arena (bit 18 is FireRed's BATTLE_TYPE_LEGENDARY_FRLG).
        if self.emerald() && self.get(self.battle_type_flags()) & emerald::BATTLE_TYPE_ARENA != 0 {
            let a = self.get(self.battler_attacker());
            self.battle_arena_add_skill_points(a);
        }
        self.set(self.move_result_flags(), 0);
        self.set(self.active_battler(), 0);
        self.set(self.current_action_func_id(), B_ACTION_TRY_FINISH as u8);
    }

    /// `static void Cmd_end2(void)` (battle_script_commands.c:3933)
    pub fn cmd_end2(&mut self) {
        self.set(self.active_battler(), 0);
        self.set(self.current_action_func_id(), B_ACTION_TRY_FINISH as u8);
    }

    /// `static void Cmd_end3(void)` (battle_script_commands.c:3940): pops the main function stack.
    pub fn cmd_end3(&mut self) {
        self.battle_script_pop();
        let stack: BattleCallbacksStack = self.deref(self.battle_resources().battle_callback_stack());
        let size = self.get(stack.size());
        if size != 0 {
            self.set(stack.size(), size - 1);
        }
        let size = self.get(stack.size());
        let f = self.get(stack.function(size as usize));
        self.set(self.battle_main_func(), f);
    }

    /// `static void Cmd_call(void)` (battle_script_commands.c:3948)
    pub fn cmd_cmd_call(&mut self) {
        let ret = self.instr() + 5;
        self.battle_script_push(ret);
        let p = self.iw(1);
        self.set_instr(p);
    }

    /// `static void Cmd_jumpiftype2(void)` (battle_script_commands.c:3954)
    pub fn cmd_jumpiftype2(&mut self) {
        let c = self.ib(1);
        let battler = self.get_battler_for_battle_script(c);
        let m = self.battle_mons(battler as usize);
        let t = self.ib(2);
        if t == self.get(m.type1()) || t == self.get(m.type2()) {
            let p = self.iw(3);
            self.set_instr(p);
        } else {
            self.adv(7);
        }
    }

    /// `static void Cmd_jumpifabilitypresent(void)` (battle_script_commands.c:3964)
    pub fn cmd_jumpifabilitypresent(&mut self) {
        let ability = self.ib(1);
        if self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ability, 0, 0) != 0 {
            let p = self.iw(2);
            self.set_instr(p);
        } else {
            self.adv(6);
        }
    }

    /// `static void Cmd_endselectionscript(void)` (battle_script_commands.c:3972)
    pub fn cmd_endselectionscript(&mut self) {
        let a = self.get(self.battler_attacker()) as usize;
        self.set(self.battle_struct().selection_script_finished(a), 1);
    }

    /// `static void Cmd_playanimation(void)` (battle_script_commands.c:3977)
    pub fn cmd_playanimation(&mut self) {
        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let argument_ptr = self.iw(3);
        let anim = self.ib(2) as u32;

        if anim == B_ANIM_STATS_CHANGE || anim == B_ANIM_SNATCH_MOVE || anim == B_ANIM_SUBSTITUTE_FADE {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(7);
        } else if self.get(self.hit_marker()) & HITMARKER_NO_ANIMATIONS != 0 {
            let ret = self.instr() + 7;
            self.battle_script_push(ret);
            let p = self.sym_addr("BattleScript_Pausex20");
            self.set_instr(p);
        } else if anim == B_ANIM_RAIN_CONTINUES || anim == B_ANIM_SUN_CONTINUES || anim == B_ANIM_SANDSTORM_CONTINUES || anim == B_ANIM_HAIL_CONTINUES {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(7);
        } else if self.get(self.statuses3(b as usize)) & STATUS3_SEMI_INVULNERABLE != 0 {
            self.adv(7);
        } else {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(7);
        }
    }

    /// `static void Cmd_playanimation_var(void)` (battle_script_commands.c:4019): as
    /// `playanimation`, with the animation's id read through a pointer.
    pub fn cmd_playanimation_var(&mut self) {
        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let animation_id_ptr = self.iw(2);
        let argument_ptr = self.iw(6);
        let anim = self.r8(animation_id_ptr) as u32;

        if anim == B_ANIM_STATS_CHANGE || anim == B_ANIM_SNATCH_MOVE || anim == B_ANIM_SUBSTITUTE_FADE {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation_var");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(10);
        } else if self.get(self.hit_marker()) & HITMARKER_NO_ANIMATIONS != 0 {
            self.adv(10);
        } else if anim == B_ANIM_RAIN_CONTINUES || anim == B_ANIM_SUN_CONTINUES || anim == B_ANIM_SANDSTORM_CONTINUES || anim == B_ANIM_HAIL_CONTINUES {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation_var");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(10);
        } else if self.get(self.statuses3(b as usize)) & STATUS3_SEMI_INVULNERABLE != 0 {
            self.adv(10);
        } else {
            let arg = self.c2_read_arg16(argument_ptr, "playanimation_var");
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, anim as u8, arg);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            self.adv(10);
        }
    }

    /// `static void Cmd_setgraphicalstatchangevalues(void)` (battle_script_commands.c:4061)
    pub fn cmd_setgraphicalstatchangevalues(&mut self) {
        let mut value: u8 = 0;
        let sc = self.get(self.battle_scripting().stat_changer()) as u32;
        // FireRed's `STAT_ANIM_PLUS1` (no `+ 1`) is the same value: its STAT_ANIM_* are Emerald's + 1.
        match sc & 0xF0 {
            0x10 => value = (emerald::STAT_ANIM_PLUS1 + 1) as u8,
            0x20 => value = (emerald::STAT_ANIM_PLUS2 + 1) as u8,
            0x90 => value = (emerald::STAT_ANIM_MINUS1 + 1) as u8,
            0xA0 => value = (emerald::STAT_ANIM_MINUS2 + 1) as u8,
            _ => {}
        }
        let arg1 = ((sc & 0xF) as i32 + value as i32 - 1) as u8;
        self.set(self.battle_scripting().anim_arg1(), arg1);
        self.set(self.battle_scripting().anim_arg2(), 0);
        self.adv(1);
    }

    /// `static void Cmd_playstatchangeanimation(void)` (battle_script_commands.c:4084)
    pub fn cmd_playstatchangeanimation(&mut self) {
        let mut curr_stat: u32 = 0;
        let mut stat_anim_id: u16 = 0;
        let mut changeable_stats_count: i32 = 0;

        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let mut stats_to_check: u8 = self.ib(2);
        let flags = self.ib(3) as u32;
        let mon = self.battle_mons(b as usize);

        if flags & STAT_CHANGE_NEGATIVE != 0 {
            // goes down (FireRed's `STAT_ANIM_MINUS2 - 1` is the same value)
            let starting_stat_anim_id: i16 = if flags & STAT_CHANGE_BY_TWO != 0 { emerald::STAT_ANIM_MINUS2 as i16 } else { emerald::STAT_ANIM_MINUS1 as i16 };
            while stats_to_check != 0 {
                if stats_to_check & 1 != 0 {
                    if flags & STAT_CHANGE_CANT_PREVENT != 0 {
                        if self.get(mon.stat_stages(curr_stat as usize)) as i32 > MIN_STAT_STAGE as i32 {
                            stat_anim_id = (starting_stat_anim_id as i32 + curr_stat as i32) as u16;
                            changeable_stats_count += 1;
                        }
                    } else {
                        let side = self.c2_side(b);
                        let ability = self.get(mon.ability()) as u32;
                        if self.get(self.side_timers(side as usize).mist_timer()) == 0
                            && ability != ABILITY_CLEAR_BODY
                            && ability != ABILITY_WHITE_SMOKE
                            && !(ability == ABILITY_KEEN_EYE && curr_stat == STAT_ACC)
                            && !(ability == ABILITY_HYPER_CUTTER && curr_stat == STAT_ATK)
                        {
                            if self.get(mon.stat_stages(curr_stat as usize)) as i32 > MIN_STAT_STAGE as i32 {
                                stat_anim_id = (starting_stat_anim_id as i32 + curr_stat as i32) as u16;
                                changeable_stats_count += 1;
                            }
                        }
                    }
                }
                stats_to_check >>= 1;
                curr_stat += 1;
            }
            if changeable_stats_count > 1 {
                // more than one stat, so the colour is grey
                stat_anim_id = if flags & STAT_CHANGE_BY_TWO != 0 { STAT_ANIM_MULTIPLE_MINUS2 as u16 } else { STAT_ANIM_MULTIPLE_MINUS1 as u16 };
            }
        } else {
            // goes up
            let starting_stat_anim_id: i16 = if flags & STAT_CHANGE_BY_TWO != 0 { emerald::STAT_ANIM_PLUS2 as i16 } else { emerald::STAT_ANIM_PLUS1 as i16 };
            while stats_to_check != 0 {
                if stats_to_check & 1 != 0 && (self.get(mon.stat_stages(curr_stat as usize)) as i32) < MAX_STAT_STAGE as i32 {
                    stat_anim_id = (starting_stat_anim_id as i32 + curr_stat as i32) as u16;
                    changeable_stats_count += 1;
                }
                stats_to_check >>= 1;
                curr_stat += 1;
            }
            if changeable_stats_count > 1 {
                stat_anim_id = if flags & STAT_CHANGE_BY_TWO != 0 { STAT_ANIM_MULTIPLE_PLUS2 as u16 } else { STAT_ANIM_MULTIPLE_PLUS1 as u16 };
            }
        }

        if flags & STAT_CHANGE_MULTIPLE_STATS != 0 && changeable_stats_count < 2 {
            self.adv(4);
        } else if changeable_stats_count != 0 && self.get(self.battle_scripting().stat_anim_played()) == 0 {
            self.btl_controller_emit_battle_animation(BUFFER_A as u8, B_ANIM_STATS_CHANGE as u8, stat_anim_id);
            let ab = self.get(self.active_battler());
            self.mark_battler_for_controller_exec(ab);
            if flags & STAT_CHANGE_MULTIPLE_STATS != 0 && changeable_stats_count > 1 {
                self.set(self.battle_scripting().stat_anim_played(), 1);
            }
            self.adv(4);
        } else {
            self.adv(4);
        }
    }

    /// `static void Cmd_moveend(void)` (battle_script_commands.c:4183)
    pub fn cmd_moveend(&mut self) {
        let mut effect = false;
        let hold_effect_atk: u8;

        let chosen_move = self.get(self.chosen_move());
        let originally_used_move: u16 = if chosen_move as u32 == MOVE_UNAVAILABLE { MOVE_NONE as u16 } else { chosen_move };

        let end_mode = self.ib(1);
        let end_state = self.ib(2);

        let attacker = self.get(self.battler_attacker());
        let atk_item = self.get(self.battle_mons(attacker as usize).item());
        if atk_item as u32 == ITEM_ENIGMA_BERRY {
            hold_effect_atk = self.get(self.enigma_berries(attacker as usize).hold_effect());
        } else {
            hold_effect_atk = self.item_id_get_hold_effect(atk_item);
        }

        let choiced_move_atk = self.battle_struct().choiced_move(attacker as usize);
        let current_move = self.get(self.current_move());
        let move_type = self.c2_move_type(current_move);

        let st = self.battle_scripting().moveend_state();
        loop {
            match self.get(st) as u32 {
                MOVEEND_RAGE => {
                    let t = self.get(self.battler_target());
                    let a = self.get(self.battler_attacker());
                    let tm = self.battle_mons(t as usize);
                    if self.get(tm.status2()) & STATUS2_RAGE != 0
                        && self.get(tm.hp()) != 0
                        && a != t
                        && self.get_battler_side(a) != self.get_battler_side(t)
                        && self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                        && self.c2_target_turn_damaged()
                        && self.get(self.battle_moves(self.get(self.current_move()) as usize).power()) != 0
                        && (self.get(tm.stat_stages(STAT_ATK as usize)) as i32) < MAX_STAT_STAGE as i32
                    {
                        self.update(tm.stat_stages(STAT_ATK as usize), |v| v.wrapping_add(1));
                        self.battle_script_push_cursor();
                        let p = self.sym_addr("BattleScript_RageIsBuilding");
                        self.set_instr(p);
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_DEFROST => {
                    let t = self.get(self.battler_target());
                    let a = self.get(self.battler_attacker());
                    let tm = self.battle_mons(t as usize);
                    if self.get(tm.status1()) & STATUS1_FREEZE != 0
                        && self.get(tm.hp()) != 0
                        && a != t
                        && self.get(self.special_statuses(t as usize).special_dmg()) != 0
                        && self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                        && move_type as u32 == TYPE_FIRE
                    {
                        self.update(tm.status1(), |v| v & !STATUS1_FREEZE);
                        self.set(self.active_battler(), t);
                        self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, tm.status1().addr);
                        let ab = self.get(self.active_battler());
                        self.mark_battler_for_controller_exec(ab);
                        self.battle_script_push_cursor();
                        let p = self.sym_addr("BattleScript_DefrostedViaFireMove");
                        self.set_instr(p);
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_SYNCHRONIZE_TARGET => {
                    let t = self.get(self.battler_target());
                    if self.ability_battle_effects(ABILITYEFFECT_SYNCHRONIZE as u8, t, 0, 0, 0) != 0 {
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_ON_DAMAGE_ABILITIES => {
                    let t = self.get(self.battler_target());
                    if self.ability_battle_effects(ABILITYEFFECT_ON_DAMAGE as u8, t, 0, 0, 0) != 0 {
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_IMMUNITY_ABILITIES => {
                    if self.ability_battle_effects(ABILITYEFFECT_IMMUNITY as u8, 0, 0, 0, 0) != 0 {
                        effect = true; // it loops through all battlers, so we increment after it is done with all of them
                    } else {
                        self.update(st, |v| v.wrapping_add(1));
                    }
                }
                MOVEEND_SYNCHRONIZE_ATTACKER => {
                    let a = self.get(self.battler_attacker());
                    if self.ability_battle_effects(ABILITYEFFECT_ATK_SYNCHRONIZE as u8, a, 0, 0, 0) != 0 {
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_CHOICE_MOVE => 'choice: {
                    let chosen = self.get(self.chosen_move()) as u32;
                    let cm = self.get(choiced_move_atk) as u32;
                    if self.get(self.hit_marker()) & HITMARKER_OBEYS != 0
                        && hold_effect_atk as u32 == HOLD_EFFECT_CHOICE_BAND
                        && chosen != MOVE_STRUGGLE
                        && (cm == MOVE_NONE || cm == MOVE_UNAVAILABLE)
                    {
                        if chosen == MOVE_BATON_PASS && self.get(self.move_result_flags()) as u32 & MOVE_RESULT_FAILED == 0 {
                            self.update(st, |v| v.wrapping_add(1));
                            break 'choice;
                        }
                        self.set(choiced_move_atk, chosen as u16);
                    }
                    let a = self.get(self.battler_attacker());
                    let mut i = 0;
                    while i < MAX_MON_MOVES as usize {
                        if self.get(self.battle_mons(a as usize).moves(i)) == self.get(choiced_move_atk) {
                            break;
                        }
                        i += 1;
                    }
                    if i == MAX_MON_MOVES as usize {
                        self.set(choiced_move_atk, MOVE_NONE as u16);
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_CHANGED_ITEMS => {
                    let n = self.get(self.battlers_count()) as usize;
                    for i in 0..n {
                        let changed_item = self.battle_struct().changed_items(i);
                        let ci = self.get(changed_item);
                        if ci as u32 != ITEM_NONE {
                            self.set(self.battle_mons(i).item(), ci);
                            self.set(changed_item, ITEM_NONE as u16);
                        }
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_ITEM_EFFECTS_ALL => {
                    if self.item_battle_effects(ITEMEFFECT_MOVE_END as u8, 0, false) != 0 {
                        effect = true;
                    } else {
                        self.update(st, |v| v.wrapping_add(1));
                    }
                }
                MOVEEND_KINGSROCK_SHELLBELL => {
                    if self.item_battle_effects(ITEMEFFECT_KINGSROCK_SHELLBELL as u8, 0, false) != 0 {
                        effect = true;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_ATTACKER_INVISIBLE => {
                    let a = self.get(self.battler_attacker());
                    if self.get(self.statuses3(a as usize)) & STATUS3_SEMI_INVULNERABLE != 0 && self.get(self.hit_marker()) & HITMARKER_NO_ANIMATIONS != 0 {
                        self.set(self.active_battler(), a);
                        self.btl_controller_emit_sprite_invisibility(BUFFER_A as u8, true);
                        self.mark_battler_for_controller_exec(a);
                        self.update(st, |v| v.wrapping_add(1));
                        return;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_ATTACKER_VISIBLE => {
                    let a = self.get(self.battler_attacker());
                    if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0
                        || self.get(self.statuses3(a as usize)) & STATUS3_SEMI_INVULNERABLE == 0
                        || self.was_unable_to_use_move(a)
                    {
                        self.set(self.active_battler(), a);
                        self.btl_controller_emit_sprite_invisibility(BUFFER_A as u8, false);
                        self.mark_battler_for_controller_exec(a);
                        self.update(self.statuses3(a as usize), |v| v & !STATUS3_SEMI_INVULNERABLE);
                        self.set(self.special_statuses(a as usize).restored_battler_sprite(), 1);
                        self.update(st, |v| v.wrapping_add(1));
                        return;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_TARGET_VISIBLE => {
                    let t = self.get(self.battler_target());
                    if self.get(self.special_statuses(t as usize).restored_battler_sprite()) == 0
                        && t < self.get(self.battlers_count())
                        && self.get(self.statuses3(t as usize)) & STATUS3_SEMI_INVULNERABLE == 0
                    {
                        self.set(self.active_battler(), t);
                        self.btl_controller_emit_sprite_invisibility(BUFFER_A as u8, false);
                        self.mark_battler_for_controller_exec(t);
                        self.update(self.statuses3(t as usize), |v| v & !STATUS3_SEMI_INVULNERABLE);
                        self.update(st, |v| v.wrapping_add(1));
                        return;
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_SUBSTITUTE => {
                    let n = self.get(self.battlers_count()) as usize;
                    for i in 0..n {
                        if self.get(self.disable_structs(i).substitute_hp()) == 0 {
                            self.update(self.battle_mons(i).status2(), |v| v & !STATUS2_SUBSTITUTE);
                        }
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_UPDATE_LAST_MOVES => {
                    if self.get(self.hit_marker()) & HITMARKER_SWAP_ATTACKER_TARGET != 0 {
                        let a = self.get(self.battler_attacker());
                        self.set(self.active_battler(), a);
                        let t = self.get(self.battler_target());
                        self.set(self.battler_attacker(), t);
                        self.set(self.battler_target(), a);
                        self.update(self.hit_marker(), |v| v & !HITMARKER_SWAP_ATTACKER_TARGET);
                    }
                    let a = self.get(self.battler_attacker());
                    let t = self.get(self.battler_target());
                    let chosen = self.get(self.chosen_move());
                    if self.get(self.hit_marker()) & HITMARKER_ATTACKSTRING_PRINTED != 0 {
                        self.set(self.last_printed_moves(a as usize), chosen);
                    }
                    if self.get(self.absent_battler_flags()) as u32 & self.c2_bit(a as u32) == 0
                        && self.get(self.battle_struct().absent_battler_flags()) as u32 & self.c2_bit(a as u32) == 0
                        && self.get(self.battle_moves(originally_used_move as usize).effect()) as u32 != EFFECT_BATON_PASS
                    {
                        if self.get(self.hit_marker()) & HITMARKER_OBEYS != 0 {
                            self.set(self.last_moves(a as usize), chosen);
                            let cur = self.get(self.current_move());
                            self.set(self.last_resulting_moves(a as usize), cur);
                        } else {
                            self.set(self.last_moves(a as usize), MOVE_UNAVAILABLE as u16);
                            self.set(self.last_resulting_moves(a as usize), MOVE_UNAVAILABLE as u16);
                        }

                        if self.get(self.hit_marker()) & self.c2_fainted(t as u32) == 0 {
                            self.set(self.last_hit_by(t as usize), a);
                        }

                        if self.get(self.hit_marker()) & HITMARKER_OBEYS != 0 && self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                            if chosen as u32 == MOVE_UNAVAILABLE {
                                self.set(self.last_landed_moves(t as usize), chosen);
                            } else {
                                let cur = self.get(self.current_move());
                                self.set(self.last_landed_moves(t as usize), cur);
                                let ty = self.c2_move_type(cur);
                                self.set(self.last_hit_by_type(t as usize), ty as u16);
                            }
                        } else {
                            self.set(self.last_landed_moves(t as usize), MOVE_UNAVAILABLE as u16);
                        }
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_MIRROR_MOVE => {
                    let a = self.get(self.battler_attacker());
                    let t = self.get(self.battler_target());
                    if self.get(self.absent_battler_flags()) as u32 & self.c2_bit(a as u32) == 0
                        && self.get(self.battle_struct().absent_battler_flags()) as u32 & self.c2_bit(a as u32) == 0
                        && self.get(self.battle_moves(originally_used_move as usize).flags()) as u32 & FLAG_MIRROR_MOVE_AFFECTED != 0
                        && self.get(self.hit_marker()) & HITMARKER_OBEYS != 0
                        && a != t
                        && self.get(self.hit_marker()) & self.c2_fainted(t as u32) == 0
                        && self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                    {
                        let chosen = self.get(self.chosen_move());
                        let bs = self.battle_struct();
                        self.set(bs.last_taken_move(t as usize * 2), chosen as u8);
                        self.set(bs.last_taken_move(t as usize * 2 + 1), (chosen >> 8) as u8);
                        let from = bs.last_taken_move_from(0).addr;
                        self.w8(from + a as u32 * 2 + t as u32 * 8, chosen as u8);
                        self.w8(from + a as u32 * 2 + t as u32 * 8 + 1, (chosen >> 8) as u8);
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_NEXT_TARGET => {
                    // For moves hitting two opposing Pokémon.
                    let a = self.get(self.battler_attacker());
                    let cur = self.get(self.current_move());
                    if self.get(self.hit_marker()) & HITMARKER_UNABLE_TO_USE_MOVE == 0
                        && self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                        && self.get(self.protect_structs(a as usize).charging_turn()) == 0
                        && self.get(self.battle_moves(cur as usize).target()) as u32 == MOVE_TARGET_BOTH
                        && self.get(self.hit_marker()) & HITMARKER_NO_ATTACKSTRING == 0
                    {
                        let t = self.get(self.battler_target());
                        let pos = self.get_battler_position(t);
                        let battler_id = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
                        if self.get(self.battle_mons(battler_id as usize).hp()) != 0 {
                            self.set(self.battler_target(), battler_id);
                            self.update(self.hit_marker(), |v| v | HITMARKER_NO_ATTACKSTRING);
                            self.set(st, 0);
                            self.move_values_clean_up();
                            let cur = self.get(self.current_move());
                            let eff = self.get(self.battle_moves(cur as usize).effect());
                            let script = self.c2_move_effect_script(eff);
                            self.battle_script_push(script);
                            let p = self.sym_addr("BattleScript_FlushMessageBox");
                            self.set_instr(p);
                            return;
                        } else {
                            self.update(self.hit_marker(), |v| v | HITMARKER_NO_ATTACKSTRING);
                        }
                    }
                    self.update(st, |v| v.wrapping_add(1));
                }
                MOVEEND_COUNT => {}
                _ => {}
            }

            if end_mode == 1 && !effect {
                self.set(st, MOVEEND_COUNT as u8);
            }
            if end_mode == 2 && end_state == self.get(st) {
                self.set(st, MOVEEND_COUNT as u8);
            }
            if !(self.get(st) as u32 != MOVEEND_COUNT && !effect) {
                break;
            }
        }

        if self.get(st) as u32 == MOVEEND_COUNT && !effect {
            self.adv(3);
        }
    }

    /// `static void Cmd_typecalc2(void)` (battle_script_commands.c:4473)
    pub fn cmd_typecalc2(&mut self) {
        let mut flags: u8 = 0;
        let mut i: usize = 0;
        let current_move = self.get(self.current_move());
        let move_type = self.get(self.battle_moves(current_move as usize).type_());
        let t = self.get(self.battler_target());
        let tm = self.battle_mons(t as usize);

        if self.get(tm.ability()) as u32 == ABILITY_LEVITATE && move_type as u32 == TYPE_GROUND {
            let ab = self.get(tm.ability());
            self.set(self.last_used_ability(), ab);
            self.update(self.move_result_flags(), |v| v | (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE) as u8);
            self.set(self.last_landed_moves(t as usize), 0);
            self.set(self.battle_communication(MISS_TYPE as usize), B_MSG_GROUND_MISS as u8);
            let lua = self.get(self.last_used_ability());
            self.record_ability_battle(t, lua);
        } else {
            while self.get(self.type_effectiveness(i)) as u32 != TYPE_ENDTABLE {
                let atk_type = self.get(self.type_effectiveness(i));
                if atk_type as u32 == TYPE_FORESIGHT {
                    if self.get(tm.status2()) & STATUS2_FORESIGHT != 0 {
                        break;
                    } else {
                        i += 3;
                        continue;
                    }
                }
                if atk_type == move_type {
                    let def_type = self.get(self.type_effectiveness(i + 1));
                    let mul = self.get(self.type_effectiveness(i + 2)) as u32;
                    let type1 = self.get(tm.type1());
                    let type2 = self.get(tm.type2());
                    // check type1
                    if def_type == type1 {
                        if mul == TYPE_MUL_NO_EFFECT {
                            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_DOESNT_AFFECT_FOE as u8);
                            break;
                        }
                        if mul == TYPE_MUL_NOT_EFFECTIVE {
                            flags |= MOVE_RESULT_NOT_VERY_EFFECTIVE as u8;
                        }
                        if mul == TYPE_MUL_SUPER_EFFECTIVE {
                            flags |= MOVE_RESULT_SUPER_EFFECTIVE as u8;
                        }
                    }
                    // check type2
                    if def_type == type2 {
                        if type1 != type2 && mul == TYPE_MUL_NO_EFFECT {
                            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_DOESNT_AFFECT_FOE as u8);
                            break;
                        }
                        if def_type == type2 && type1 != type2 && mul == TYPE_MUL_NOT_EFFECTIVE {
                            flags |= MOVE_RESULT_NOT_VERY_EFFECTIVE as u8;
                        }
                        if def_type == type2 && type1 != type2 && mul == TYPE_MUL_SUPER_EFFECTIVE {
                            flags |= MOVE_RESULT_SUPER_EFFECTIVE as u8;
                        }
                    }
                }
                i += 3;
            }
        }

        let a = self.get(self.battler_attacker());
        let fl = flags as u32;
        if self.get(tm.ability()) as u32 == ABILITY_WONDER_GUARD
            && fl & MOVE_RESULT_NO_EFFECT == 0
            && self.c2_attacks_this_turn(a, current_move) == 2
            && (fl & MOVE_RESULT_SUPER_EFFECTIVE == 0 || (fl & (MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE)) == (MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE))
            && self.get(self.battle_moves(current_move as usize).power()) != 0
        {
            self.set(self.last_used_ability(), ABILITY_WONDER_GUARD as u8);
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.last_landed_moves(t as usize), 0);
            self.set(self.battle_communication(MISS_TYPE as usize), B_MSG_AVOIDED_DMG as u8);
            let lua = self.get(self.last_used_ability());
            self.record_ability_battle(t, lua);
        }
        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_DOESNT_AFFECT_FOE != 0 {
            self.set(self.protect_structs(a as usize).target_not_affected(), 1);
        }

        self.adv(1);
    }

    /// `static void Cmd_returnatktoball(void)` (battle_script_commands.c:4568)
    pub fn cmd_returnatktoball(&mut self) {
        let a = self.get(self.battler_attacker());
        self.set(self.active_battler(), a);
        if self.get(self.hit_marker()) & self.c2_fainted(a as u32) == 0 {
            self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, false);
            self.mark_battler_for_controller_exec(a);
        }
        self.adv(1);
    }

    /// `static void Cmd_getswitchedmondata(void)` (battle_script_commands.c:4579)
    pub fn cmd_getswitchedmondata(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let id = self.get(self.battle_struct().mon_to_switch_into_id(b as usize));
        self.set(self.battler_party_indexes(b as usize), id as u16);
        let bit = self.c2_bit(self.get(self.battler_party_indexes(b as usize)) as u32);
        self.btl_controller_emit_get_mon_data(BUFFER_A as u8, REQUEST_ALL_BATTLE as u8, bit as u8);
        self.mark_battler_for_controller_exec(b);
        self.adv(2);
    }

    /// `static void Cmd_switchindataupdate(void)` (battle_script_commands.c:4594)
    pub fn cmd_switchindataupdate(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let size = BattlePokemon::sizeof(self.l) as usize;
        let mon_data = self.c2_mon_addr(b);
        let old_data = self.mem.read(mon_data, size).to_vec();
        let buf = self.battle_buffer_b(b as usize, 4).addr;
        for i in 0..size {
            let v = self.r8(buf + i as u32);
            self.w8(mon_data + i as u32, v);
        }

        let m = self.battle_mons(b as usize);
        let species = self.get(m.species()) as usize;
        let t0 = self.get(self.species_info(species).types(0));
        self.set(m.type1(), t0);
        let species = self.get(m.species()) as usize;
        let t1 = self.get(self.species_info(species).types(1));
        self.set(m.type2(), t1);
        let species = self.get(m.species());
        let ability_num = self.get(m.ability_num()) as u8;
        let ability = self.get_ability_by_species(species, ability_num);
        self.set(m.ability(), ability);

        // check knocked off item
        let side = self.get_battler_side(b);
        let pi = self.get(self.battler_party_indexes(b as usize)) as u32;
        if self.get(self.wish_future_knock().knocked_off_mons(side as usize)) as u32 & self.c2_bit(pi) != 0 {
            self.set(m.item(), ITEM_NONE as u16);
        }

        let cur = self.get(self.current_move());
        if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_BATON_PASS {
            let off_stages = m.stat_stages(0).addr - mon_data;
            for i in 0..NUM_BATTLE_STATS as usize {
                self.set(m.stat_stages(i), old_data[off_stages as usize + i] as i8);
            }
            let off_s2 = (m.status2().addr - mon_data) as usize;
            let s2 = u32::from_le_bytes([old_data[off_s2], old_data[off_s2 + 1], old_data[off_s2 + 2], old_data[off_s2 + 3]]);
            self.set(m.status2(), s2);
        }

        self.switch_in_clear_set_data();

        let b = self.get(self.active_battler());
        let m = self.battle_mons(b as usize);
        // Emerald's Battle Palace (bit 17 is FireRed's BATTLE_TYPE_WILD_SCRIPTED).
        if self.emerald()
            && self.get(self.battle_type_flags()) & emerald::BATTLE_TYPE_PALACE != 0
            && self.get(m.max_hp()) / 2 >= self.get(m.hp())
            && self.get(m.hp()) != 0
            && self.get(m.status1()) & STATUS1_SLEEP == 0
        {
            let bit = self.c2_bit(b as u32) as u8;
            self.update(self.battle_struct().palace_flags(), |v| v | bit);
        }

        self.set(self.battle_scripting().battler(), b);
        // PREPARE_MON_NICK_BUFFER(gBattleTextBuff1, ...): text buffer
        self.adv(2);
    }

    /// `static void Cmd_switchinanim(void)` (battle_script_commands.c:4647)
    pub fn cmd_switchinanim(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let c = self.ib(1);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);

        let no_dex = if self.firered() {
            BATTLE_TYPE_LINK
                | BATTLE_TYPE_LEGENDARY
                | firered::BATTLE_TYPE_OLD_MAN_TUTORIAL
                | firered::BATTLE_TYPE_POKEDUDE
                | BATTLE_TYPE_EREADER_TRAINER
                | firered::BATTLE_TYPE_GHOST
        } else {
            BATTLE_TYPE_LINK
                | BATTLE_TYPE_EREADER_TRAINER
                | emerald::BATTLE_TYPE_RECORDED_LINK
                | emerald::BATTLE_TYPE_TRAINER_HILL
                | emerald::BATTLE_TYPE_FRONTIER
        };
        if self.get_battler_side(b) as u32 == B_SIDE_OPPONENT && self.get(self.battle_type_flags()) & no_dex == 0 {
            let m = self.battle_mons(b as usize);
            let species = self.get(m.species());
            let n = self.species_to_national_pokedex_num(species);
            let personality = self.get(m.personality());
            self.handle_set_pokedex_flag(n, 2 /* FLAG_SET_SEEN (pokedex.h) */, personality);
        }

        let bit = self.c2_bit(b as u32) as u8;
        self.update(self.absent_battler_flags(), |v| v & !bit);

        let pi = self.get(self.battler_party_indexes(b as usize));
        let dont_clear = self.ib(2) != 0;
        self.btl_controller_emit_switch_in_anim(BUFFER_A as u8, pi as u8, dont_clear);
        self.mark_battler_for_controller_exec(b);

        self.adv(3);

        // Emerald's Battle Arena (bit 18 is FireRed's BATTLE_TYPE_LEGENDARY_FRLG).
        if self.emerald() && self.get(self.battle_type_flags()) & emerald::BATTLE_TYPE_ARENA != 0 {
            self.battle_arena_init_points();
        }
    }

    /// The search loops of `Cmd_jumpifcantswitch`: the first of `party[from..to]` that could
    /// switch in (`to` if none).
    fn c2_first_switchable(&mut self, party: u32, from: i32, to: i32, battler: u8) -> i32 {
        let mon_size = self.l.pokemon.sizeof;
        let mut i = from;
        while i < to {
            let mon = party + i as u32 * mon_size;
            if self.get_mon_data(mon, MON_DATA_SPECIES) != SPECIES_NONE
                && self.get_mon_data(mon, MON_DATA_IS_EGG) == 0
                && self.get_mon_data(mon, MON_DATA_HP) != 0
                && self.get(self.battler_party_indexes(battler as usize)) as i32 != i
            {
                break;
            }
            i += 1;
        }
        i
    }

    /// `static void Cmd_jumpifcantswitch(void)` (battle_script_commands.c:4673)
    pub fn cmd_jumpifcantswitch(&mut self) {
        let c = self.ib(1) & !(SWITCH_IGNORE_ESCAPE_PREVENTION as u8);
        let b = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), b);
        let flags = self.get(self.battle_type_flags());
        let m = self.battle_mons(b as usize);
        let player_party = self.player_party(0).addr;
        let enemy_party = self.enemy_party(0).addr;
        // FireRed has no in-game partner, Battle Tower link multi or two-opponent battles (its bit
        // 15 is BATTLE_TYPE_GHOST): its multi branch is Emerald's link one.
        let is_em = self.emerald();

        if self.ib(1) as u32 & SWITCH_IGNORE_ESCAPE_PREVENTION == 0
            && (self.get(m.status2()) & (STATUS2_WRAPPED | STATUS2_ESCAPE_PREVENTION) != 0 || self.get(self.statuses3(b as usize)) & STATUS3_ROOTED != 0)
        {
            let p = self.iw(2);
            self.set_instr(p);
        } else if is_em && flags & emerald::BATTLE_TYPE_INGAME_PARTNER != 0 {
            let party = if self.get_battler_side(b) as u32 == B_SIDE_OPPONENT { enemy_party } else { player_party };
            let mut last_mon_id = 0;
            if b & 2 != 0 {
                last_mon_id = MULTI_PARTY_SIZE as i32;
            }
            let i = self.c2_first_switchable(party, last_mon_id, last_mon_id + MULTI_PARTY_SIZE as i32, b);
            if i == last_mon_id + MULTI_PARTY_SIZE as i32 {
                let p = self.iw(2);
                self.set_instr(p);
            } else {
                self.adv(6);
            }
        } else if flags & BATTLE_TYPE_MULTI != 0 {
            let party;
            let mut last_mon_id;
            if is_em && flags & emerald::BATTLE_TYPE_TOWER_LINK_MULTI != 0 {
                if self.get_battler_side(b) as u32 == B_SIDE_PLAYER {
                    party = player_party;
                    last_mon_id = 0;
                    let id = self.get_battler_multiplayer_id(b as u16);
                    if self.get_link_trainer_flank_id(id as u8) == 1 {
                        last_mon_id = MULTI_PARTY_SIZE as i32;
                    }
                } else {
                    party = enemy_party;
                    last_mon_id = if b == 1 { 0 } else { MULTI_PARTY_SIZE as i32 };
                }
            } else {
                party = if self.get_battler_side(b) as u32 == B_SIDE_OPPONENT { enemy_party } else { player_party };
                last_mon_id = 0;
                let id = self.get_battler_multiplayer_id(b as u16);
                if self.get_link_trainer_flank_id(id as u8) == 1 {
                    last_mon_id = MULTI_PARTY_SIZE as i32;
                }
            }
            let i = self.c2_first_switchable(party, last_mon_id, last_mon_id + MULTI_PARTY_SIZE as i32, b);
            if i == last_mon_id + MULTI_PARTY_SIZE as i32 {
                let p = self.iw(2);
                self.set_instr(p);
            } else {
                self.adv(6);
            }
        } else if is_em && flags & emerald::BATTLE_TYPE_TWO_OPPONENTS != 0 && self.get_battler_side(b) as u32 == B_SIDE_OPPONENT {
            let party = enemy_party;
            let mut last_mon_id = 0;
            if b as u32 == B_POSITION_OPPONENT_RIGHT {
                last_mon_id = (PARTY_SIZE / 2) as i32;
            }
            let i = self.c2_first_switchable(party, last_mon_id, last_mon_id + (PARTY_SIZE / 2) as i32, b);
            if i == last_mon_id + (PARTY_SIZE / 2) as i32 {
                let p = self.iw(2);
                self.set_instr(p);
            } else {
                self.adv(6);
            }
        } else {
            let battler_in1;
            let battler_in2;
            let party;
            if self.get_battler_side(b) as u32 == B_SIDE_OPPONENT {
                battler_in1 = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
                if flags & BATTLE_TYPE_DOUBLE != 0 {
                    battler_in2 = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);
                } else {
                    battler_in2 = battler_in1;
                }
                party = enemy_party;
            } else {
                battler_in1 = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
                if flags & BATTLE_TYPE_DOUBLE != 0 {
                    battler_in2 = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
                } else {
                    battler_in2 = battler_in1;
                }
                party = player_party;
            }
            let mon_size = self.l.pokemon.sizeof;
            let mut i = 0;
            while i < PARTY_SIZE {
                let mon = party + i * mon_size;
                if self.get_mon_data(mon, MON_DATA_HP) != 0
                    && self.get_mon_data(mon, MON_DATA_SPECIES) != SPECIES_NONE
                    && self.get_mon_data(mon, MON_DATA_IS_EGG) == 0
                    && i != self.get(self.battler_party_indexes(battler_in1 as usize)) as u32
                    && i != self.get(self.battler_party_indexes(battler_in2 as usize)) as u32
                {
                    break;
                }
                i += 1;
            }
            if i == PARTY_SIZE {
                let p = self.iw(2);
                self.set_instr(p);
            } else {
                self.adv(6);
            }
        }
    }

    /// `static void ChooseMonToSendOut(u8 slotId)` (battle_script_commands.c:4828): opens the
    /// party screen to choose a new Pokémon to send out (`slotId` is the one to replace).
    pub fn choose_mon_to_send_out(&mut self, slot_id: u8) {
        let ab = self.get(self.active_battler());
        let pi = self.get(self.battler_party_indexes(ab as usize));
        self.set(self.battle_struct().battler_party_indexes(ab as usize), pi as u8);
        if self.emerald() {
            self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), PARTY_SIZE as u8);
            let bit = self.c2_bit(ab as u32) as u8;
            self.update(self.battle_struct().field_93(), |v| v & !bit);
        }

        let orders = self.battle_struct().battler_party_orders(ab as usize, 0).addr;
        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_SEND_OUT as u8, slot_id, ABILITY_NONE as u8, orders);
        self.mark_battler_for_controller_exec(ab);
    }

    /// `HasNoMonsToSwitch(b, on1, on2)` in `Cmd_openpartyscreen`.
    fn c2_ops_no_mons(&mut self, b: u8, on1: u8, on2: u8) -> bool {
        self.has_no_mons_to_switch(b, on1, on2)
    }

    /// `gAbsentBattlerFlags |= gBitTable[b]; gHitMarker &= ~HITMARKER_FAINTED(b);`
    fn c2_ops_absent(&mut self, b: u8) {
        let bit = self.c2_bit(b as u32) as u8;
        self.update(self.absent_battler_flags(), |v| v | bit);
        let f = self.c2_fainted(b as u32);
        self.update(self.hit_marker(), |v| v & !f);
    }

    /// `BtlController_EmitLinkStandbyMsg(BUFFER_A, LINK_STANDBY_MSG_ONLY, FALSE);
    /// MarkBattlerForControllerExec(gActiveBattler);`
    fn c2_link_standby(&mut self) {
        self.btl_controller_emit_link_standby_msg(BUFFER_A as u8, LINK_STANDBY_MSG_ONLY as u8, false);
        let ab = self.get(self.active_battler());
        self.mark_battler_for_controller_exec(ab);
    }

    /// `BtlController_EmitCantSwitch(BUFFER_A); MarkBattlerForControllerExec(gActiveBattler);`
    fn c2_cant_switch(&mut self) {
        self.btl_controller_emit_cant_switch(BUFFER_A as u8);
        let ab = self.get(self.active_battler());
        self.mark_battler_for_controller_exec(ab);
    }

    /// `static void Cmd_openpartyscreen(void)` (battle_script_commands.c:4838)
    pub fn cmd_openpartyscreen(&mut self) {
        let mut flags: u32 = 0;
        let mut hitmarker_faint_bits: u8;
        let battler_id: u8;
        let jump_ptr = self.iw(2);
        let type_flags = self.get(self.battle_type_flags());

        if self.ib(1) as u32 == BS_FAINTED_LINK_MULTIPLE_1 {
            if type_flags & BATTLE_TYPE_MULTI != 0 || type_flags & BATTLE_TYPE_DOUBLE == 0 {
                self.set(self.active_battler(), 0);
                while self.get(self.active_battler()) < self.get(self.battlers_count()) {
                    let ab = self.get(self.active_battler());
                    if self.get(self.hit_marker()) & self.c2_fainted(ab as u32) != 0 {
                        if self.has_no_mons_to_switch(ab, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                            self.c2_ops_absent(ab);
                            self.c2_link_standby();
                        } else if self.get(self.special_statuses(ab as usize).fainted_has_replacement()) == 0 {
                            self.choose_mon_to_send_out(PARTY_SIZE as u8);
                            let ab = self.get(self.active_battler());
                            self.set(self.special_statuses(ab as usize).fainted_has_replacement(), 1);
                        }
                    } else {
                        self.c2_link_standby();
                    }
                    self.update(self.active_battler(), |v| v.wrapping_add(1));
                }
            } else if type_flags & BATTLE_TYPE_DOUBLE != 0 {
                hitmarker_faint_bits = (self.get(self.hit_marker()) >> 28) as u8;
                let hfb = hitmarker_faint_bits as u32;

                if self.c2_bit(0) & hfb != 0 {
                    self.set(self.active_battler(), 0);
                    if self.c2_ops_no_mons(0, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                        self.c2_ops_absent(0);
                        self.c2_cant_switch();
                    } else if self.get(self.special_statuses(0).fainted_has_replacement()) == 0 {
                        let s = self.get(self.battle_struct().mon_to_switch_into_id(2));
                        self.choose_mon_to_send_out(s);
                        self.set(self.special_statuses(0).fainted_has_replacement(), 1);
                    } else {
                        self.c2_link_standby();
                        flags |= 1;
                    }
                }
                if self.c2_bit(2) & hfb != 0 && self.c2_bit(0) & hfb == 0 {
                    self.set(self.active_battler(), 2);
                    if self.c2_ops_no_mons(2, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                        self.c2_ops_absent(2);
                        self.c2_cant_switch();
                    } else if self.get(self.special_statuses(2).fainted_has_replacement()) == 0 {
                        let s = self.get(self.battle_struct().mon_to_switch_into_id(0));
                        self.choose_mon_to_send_out(s);
                        self.set(self.special_statuses(2).fainted_has_replacement(), 1);
                    } else if flags & 1 == 0 {
                        self.c2_link_standby();
                    }
                }
                if self.c2_bit(1) & hfb != 0 {
                    self.set(self.active_battler(), 1);
                    if self.c2_ops_no_mons(1, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                        self.c2_ops_absent(1);
                        self.c2_cant_switch();
                    } else if self.get(self.special_statuses(1).fainted_has_replacement()) == 0 {
                        let s = self.get(self.battle_struct().mon_to_switch_into_id(3));
                        self.choose_mon_to_send_out(s);
                        self.set(self.special_statuses(1).fainted_has_replacement(), 1);
                    } else {
                        self.c2_link_standby();
                        flags |= 2;
                    }
                }
                if self.c2_bit(3) & hfb != 0 && self.c2_bit(1) & hfb == 0 {
                    self.set(self.active_battler(), 3);
                    if self.c2_ops_no_mons(3, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                        self.c2_ops_absent(3);
                        self.c2_cant_switch();
                    } else if self.get(self.special_statuses(3).fainted_has_replacement()) == 0 {
                        let s = self.get(self.battle_struct().mon_to_switch_into_id(1));
                        self.choose_mon_to_send_out(s);
                        self.set(self.special_statuses(3).fainted_has_replacement(), 1);
                    } else if flags & 2 == 0 {
                        self.c2_link_standby();
                    }
                }

                let has_replacement_0 = self.get(self.special_statuses(0).fainted_has_replacement());
                if has_replacement_0 == 0 {
                    let has_replacement_2 = self.get(self.special_statuses(2).fainted_has_replacement());
                    if has_replacement_2 == 0 && hitmarker_faint_bits != 0 {
                        if self.get(self.absent_battler_flags()) as u32 & self.c2_bit(0) != 0 {
                            self.set(self.active_battler(), 2);
                        } else {
                            self.set(self.active_battler(), 0);
                        }
                        self.c2_link_standby();
                    }
                }
                let has_replacement_1 = self.get(self.special_statuses(1).fainted_has_replacement());
                if has_replacement_1 == 0 {
                    let has_replacement_3 = self.get(self.special_statuses(3).fainted_has_replacement());
                    if has_replacement_3 == 0 && hitmarker_faint_bits != 0 {
                        if self.get(self.absent_battler_flags()) as u32 & self.c2_bit(1) != 0 {
                            self.set(self.active_battler(), 3);
                        } else {
                            self.set(self.active_battler(), 1);
                        }
                        self.c2_link_standby();
                    }
                }
            }
            self.adv(6);
        } else if self.ib(1) as u32 == BS_FAINTED_LINK_MULTIPLE_2 {
            if type_flags & BATTLE_TYPE_MULTI == 0 {
                if type_flags & BATTLE_TYPE_DOUBLE != 0 {
                    hitmarker_faint_bits = (self.get(self.hit_marker()) >> 28) as u8;
                    let hfb = hitmarker_faint_bits as u32;
                    if self.c2_bit(2) & hfb != 0 && self.c2_bit(0) & hfb != 0 {
                        self.set(self.active_battler(), 2);
                        let on1 = self.get(self.battle_buffer_b(0, 1));
                        if self.has_no_mons_to_switch(2, on1, PARTY_SIZE as u8) {
                            self.c2_ops_absent(2);
                            self.c2_cant_switch();
                        } else if self.get(self.special_statuses(2).fainted_has_replacement()) == 0 {
                            let s = self.get(self.battle_struct().mon_to_switch_into_id(0));
                            self.choose_mon_to_send_out(s);
                            self.set(self.special_statuses(2).fainted_has_replacement(), 1);
                        }
                    }
                    if self.c2_bit(3) & hfb != 0 && hfb & self.c2_bit(1) != 0 {
                        self.set(self.active_battler(), 3);
                        let on1 = self.get(self.battle_buffer_b(1, 1));
                        if self.has_no_mons_to_switch(3, on1, PARTY_SIZE as u8) {
                            self.c2_ops_absent(3);
                            self.c2_cant_switch();
                        } else if self.get(self.special_statuses(3).fainted_has_replacement()) == 0 {
                            let s = self.get(self.battle_struct().mon_to_switch_into_id(1));
                            self.choose_mon_to_send_out(s);
                            self.set(self.special_statuses(3).fainted_has_replacement(), 1);
                        }
                    }
                    self.adv(6);
                } else {
                    // Not multi or double battle
                    self.adv(6);
                }
            } else {
                // Multi battle
                self.adv(6);
            }

            hitmarker_faint_bits = (self.get(self.hit_marker()) >> 28) as u8;

            self.set(self.battler_fainted(), 0);
            loop {
                let f = self.get(self.battler_fainted());
                if !(self.c2_bit(f as u32) & hitmarker_faint_bits as u32 == 0 && f < self.get(self.battlers_count())) {
                    break;
                }
                self.set(self.battler_fainted(), f.wrapping_add(1));
            }

            if self.get(self.battler_fainted()) == self.get(self.battlers_count()) {
                self.set_instr(jump_ptr);
            }
        } else {
            if self.ib(1) as u32 & PARTY_SCREEN_OPTIONAL != 0 {
                hitmarker_faint_bits = PARTY_ACTION_CHOOSE_MON as u8; // used here as the caseId for the EmitChoose function
            } else {
                hitmarker_faint_bits = PARTY_ACTION_SEND_OUT as u8;
            }

            let c = self.ib(1) & !(PARTY_SCREEN_OPTIONAL as u8);
            battler_id = self.get_battler_for_battle_script(c);
            if self.get(self.special_statuses(battler_id as usize).fainted_has_replacement()) != 0 {
                self.adv(6);
            } else if self.has_no_mons_to_switch(battler_id, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                self.set(self.active_battler(), battler_id);
                self.c2_ops_absent(battler_id);
                self.set_instr(jump_ptr);
            } else {
                self.set(self.active_battler(), battler_id);
                let ab = battler_id;
                let pi = self.get(self.battler_party_indexes(ab as usize));
                self.set(self.battle_struct().battler_party_indexes(ab as usize), pi as u8);
                if self.emerald() {
                    self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), PARTY_SIZE as u8);
                    let bit = self.c2_bit(ab as u32) as u8;
                    self.update(self.battle_struct().field_93(), |v| v & !bit);
                }

                let partner = self.get(self.battle_struct().mon_to_switch_into_id((ab ^ BIT_FLANK as u8) as usize));
                let orders = self.battle_struct().battler_party_orders(ab as usize, 0).addr;
                self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, hitmarker_faint_bits, partner, ABILITY_NONE as u8, orders);
                self.mark_battler_for_controller_exec(ab);

                self.adv(6);

                if self.get_battler_position(ab) as u32 == B_POSITION_PLAYER_LEFT && self.get(self.battle_results().player_switches_counter()) < 255 {
                    self.update(self.battle_results().player_switches_counter(), |v| v + 1);
                }

                if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI != 0 {
                    self.set(self.active_battler(), 0);
                    while self.get(self.active_battler()) < self.get(self.battlers_count()) {
                        if self.get(self.active_battler()) != battler_id {
                            self.c2_link_standby();
                        }
                        self.update(self.active_battler(), |v| v.wrapping_add(1));
                    }
                } else {
                    let pos = self.get_battler_position(battler_id);
                    let mut b = self.get_battler_at_position(pos ^ BIT_SIDE as u8);
                    self.set(self.active_battler(), b);
                    if self.get(self.absent_battler_flags()) as u32 & self.c2_bit(b as u32) != 0 {
                        b ^= BIT_FLANK as u8;
                        self.set(self.active_battler(), b);
                    }
                    self.c2_link_standby();
                }
            }
        }
    }

    /// `static void Cmd_switchhandleorder(void)` (battle_script_commands.c:5125)
    pub fn cmd_switchhandleorder(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        let case = self.ib(2);
        if self.firered() {
            // FireRed: no recorded battles (`field_93`); its case 2 is Emerald's case 3 with a
            // plain multi test, and it has no case 3.
            match case {
                0 => {
                    let n = self.get(self.battlers_count()) as usize;
                    for i in 0..n {
                        if self.get(self.battle_buffer_b(i, 0)) as u32 == CONTROLLER_CHOSENMONRETURNVALUE {
                            let v = self.get(self.battle_buffer_b(i, 1));
                            self.set(self.battle_struct().mon_to_switch_into_id(i), v);
                        }
                    }
                }
                1 => {
                    if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI == 0 {
                        // UpdatePartyOwnerOnSwitch_NonMulti
                        self.switch_party_order(ab);
                    }
                }
                2 => {
                    let v = self.get(self.battle_buffer_b(ab as usize, 1));
                    self.set(self.battle_communication(0), v);
                    self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), v);

                    if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI != 0 {
                        let orders = self.battle_struct().battler_party_orders(0, 0).addr;
                        let b2 = self.get(self.battle_buffer_b(ab as usize, 2));
                        let b3 = self.get(self.battle_buffer_b(ab as usize, 3));
                        let a0 = orders + ab as u32 * 3;
                        let v = self.r8(a0) & 0xF;
                        self.w8(a0, v);
                        let v = self.r8(a0) | (b2 & 0xF0);
                        self.w8(a0, v);
                        self.w8(a0 + 1, b3);
                        let p0 = orders + (ab ^ BIT_FLANK as u8) as u32 * 3;
                        let v = self.r8(p0) & 0xF0;
                        self.w8(p0, v);
                        let v = self.r8(p0) | ((b2 & 0xF0) >> 4);
                        self.w8(p0, v);
                        self.w8(p0 + 2, b3);
                    } else {
                        // UpdatePartyOwnerOnSwitch_NonMulti
                        self.switch_party_order(ab);
                    }
                    // PREPARE_SPECIES_BUFFER / PREPARE_MON_NICK_BUFFER: text buffers
                }
                _ => {}
            }
            self.adv(3);
            return;
        }
        if case == 0 {
            let n = self.get(self.battlers_count()) as usize;
            for i in 0..n {
                if self.get(self.battle_buffer_b(i, 0)) as u32 == CONTROLLER_CHOSENMONRETURNVALUE {
                    let v = self.get(self.battle_buffer_b(i, 1));
                    self.set(self.battle_struct().mon_to_switch_into_id(i), v);
                    if self.get(self.battle_struct().field_93()) as u32 & self.c2_bit(i as u32) == 0 {
                        let v = self.get(self.battle_buffer_b(i, 1));
                        self.recorded_battle_set_battler_action(i as u8, v);
                        let bit = self.c2_bit(i as u32) as u8;
                        self.update(self.battle_struct().field_93(), |x| x | bit);
                    }
                }
            }
        } else if case == 1 {
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI == 0 {
                self.switch_party_order(ab);
            }
        } else if case == 2 || case == 3 {
            if case == 2 && self.get(self.battle_struct().field_93()) as u32 & self.c2_bit(ab as u32) == 0 {
                let v = self.get(self.battle_buffer_b(ab as usize, 1));
                self.recorded_battle_set_battler_action(ab, v);
                let bit = self.c2_bit(ab as u32) as u8;
                self.update(self.battle_struct().field_93(), |x| x | bit);
            }
            // case 2 falls through
            let v = self.get(self.battle_buffer_b(ab as usize, 1));
            self.set(self.battle_communication(0), v);
            self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), v);

            let tf = self.get(self.battle_type_flags());
            if tf & BATTLE_TYPE_LINK != 0 && tf & BATTLE_TYPE_MULTI != 0 {
                let orders = self.battle_struct().battler_party_orders(0, 0).addr;
                let b2 = self.get(self.battle_buffer_b(ab as usize, 2));
                let b3 = self.get(self.battle_buffer_b(ab as usize, 3));
                let a0 = orders + ab as u32 * 3;
                let v = self.r8(a0) & 0xF;
                self.w8(a0, v);
                let v = self.r8(a0) | (b2 & 0xF0);
                self.w8(a0, v);
                self.w8(a0 + 1, b3);
                let p0 = orders + (ab ^ BIT_FLANK as u8) as u32 * 3;
                let v = self.r8(p0) & 0xF0;
                self.w8(p0, v);
                let v = self.r8(p0) | ((b2 & 0xF0) >> 4);
                self.w8(p0, v);
                self.w8(p0 + 2, b3);
            } else if tf & emerald::BATTLE_TYPE_INGAME_PARTNER != 0 {
                let m = self.get(self.battle_struct().mon_to_switch_into_id(ab as usize));
                self.switch_party_order_in_game_multi(ab, m);
            } else {
                self.switch_party_order(ab);
            }

            // PREPARE_SPECIES_BUFFER / PREPARE_MON_NICK_BUFFER: text buffers
        }

        self.adv(3);
    }

    /// `static void Cmd_switchineffects(void)` (battle_script_commands.c:5192)
    pub fn cmd_switchineffects(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        self.update_sent_pokes_to_opponent_value(ab);

        let f = self.c2_fainted(ab as u32);
        self.update(self.hit_marker(), |v| v & !f);
        self.set(self.special_statuses(ab as usize).fainted_has_replacement(), 0);

        let side = self.get_battler_side(ab) as usize;
        let ss = self.get(self.side_statuses(side)) as u32;
        if ss & SIDE_STATUS_SPIKES_DAMAGED == 0
            && ss & SIDE_STATUS_SPIKES != 0
            && !self.c2_is_of_type(ab, TYPE_FLYING)
            && self.get(self.battle_mons(ab as usize).ability()) as u32 != ABILITY_LEVITATE
        {
            let side = self.get_battler_side(ab) as usize;
            self.update(self.side_statuses(side), |v| v | SIDE_STATUS_SPIKES_DAMAGED as u16);

            // Emerald only (FireRed keeps a pending Destiny Bond here).
            if self.emerald() {
                self.update(self.battle_mons(ab as usize).status2(), |v| v & !STATUS2_DESTINY_BOND);
                self.update(self.hit_marker(), |v| v & !HITMARKER_DESTINYBOND);
            }

            let side = self.get_battler_side(ab) as usize;
            let spikes_dmg = ((5 - self.get(self.side_timers(side).spikes_amount()) as i32) * 2) as u8;
            if spikes_dmg == 0 {
                self.unsupported("division by zero in Cmd_switchineffects");
            }
            let dmg = self.get(self.battle_mons(ab as usize).max_hp()) as i32 / spikes_dmg as i32;
            self.set(self.battle_move_damage(), dmg);
            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }

            self.set(self.battle_scripting().battler(), ab);
            self.battle_script_push_cursor();

            let c = self.ib(1) as u32;
            let p = if c == BS_TARGET {
                self.sym_addr("BattleScript_SpikesOnTarget")
            } else if c == BS_ATTACKER {
                self.sym_addr("BattleScript_SpikesOnAttacker")
            } else {
                self.sym_addr("BattleScript_SpikesOnFaintedBattler")
            };
            self.set_instr(p);
        } else {
            // There is a hack here to ensure the truant counter will be 0 when the battler's next
            // turn starts. The truant counter is not updated in the case where a mon switches in
            // after a lost judgment in the battle arena.
            let ds = self.disable_structs(ab as usize);
            if self.firered() {
                // FireRed has no Battle Arena hack.
                if self.get(self.battle_mons(ab as usize).ability()) as u32 == ABILITY_TRUANT {
                    self.set(ds.truant_counter(), 1);
                }
            } else {
                if self.get(self.battle_mons(ab as usize).ability()) as u32 == ABILITY_TRUANT && self.get(ds.truant_switch_in_hack()) == 0 {
                    self.set(ds.truant_counter(), 1);
                }
                self.set(ds.truant_switch_in_hack(), 0);
            }

            if self.ability_battle_effects(ABILITYEFFECT_ON_SWITCHIN as u8, ab, 0, 0, 0) == 0
                && {
                    let ab = self.get(self.active_battler());
                    self.item_battle_effects(ITEMEFFECT_ON_SWITCH_IN as u8, ab, false) == 0
                }
            {
                let ab = self.get(self.active_battler());
                let side = self.get_battler_side(ab) as usize;
                self.update(self.side_statuses(side), |v| v & !(SIDE_STATUS_SPIKES_DAMAGED as u16));

                let n = self.get(self.battlers_count()) as usize;
                for i in 0..n {
                    if self.get(self.battler_by_turn_order(i)) == ab {
                        self.set(self.actions_by_turn_order(i), B_ACTION_CANCEL_PARTNER as u8);
                    }
                }

                for i in 0..n {
                    let side = self.get_battler_side(i as u8) as usize;
                    let hp = self.get(self.battle_mons(i).hp());
                    self.set(self.battle_struct().hp_on_switchout(side), hp);
                }

                if self.ib(1) as u32 == BS_FAINTED_LINK_MULTIPLE_1 {
                    let hitmarker_faint_bits = self.get(self.hit_marker()) >> 28;
                    self.update(self.battler_fainted(), |v| v.wrapping_add(1));
                    loop {
                        let f = self.get(self.battler_fainted());
                        if hitmarker_faint_bits & self.c2_bit(f as u32) != 0 && self.get(self.absent_battler_flags()) as u32 & self.c2_bit(f as u32) == 0 {
                            break;
                        }
                        if f >= self.get(self.battlers_count()) {
                            break;
                        }
                        self.set(self.battler_fainted(), f.wrapping_add(1));
                    }
                }
                self.adv(2);
            }
        }
    }

    /// `static void Cmd_trainerslidein(void)` (battle_script_commands.c:5274)
    pub fn cmd_trainerslidein(&mut self) {
        let p = self.ib(1);
        // FireRed: 0 is B_POSITION_PLAYER_LEFT, anything else B_POSITION_OPPONENT_LEFT.
        let p = if self.firered() {
            if p == 0 { B_POSITION_PLAYER_LEFT as u8 } else { B_POSITION_OPPONENT_LEFT as u8 }
        } else {
            p
        };
        let ab = self.get_battler_at_position(p);
        self.set(self.active_battler(), ab);
        self.btl_controller_emit_trainer_slide(BUFFER_A as u8);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_playse(void)` (battle_script_commands.c:5283)
    pub fn cmd_playse(&mut self) {
        let ab = self.get(self.battler_attacker());
        self.set(self.active_battler(), ab);
        let song = self.ih(1);
        self.btl_controller_emit_play_se(BUFFER_A as u8, song);
        self.mark_battler_for_controller_exec(ab);
        self.adv(3);
    }

    /// `static void Cmd_fanfare(void)` (battle_script_commands.c:5292)
    pub fn cmd_fanfare(&mut self) {
        let ab = self.get(self.battler_attacker());
        self.set(self.active_battler(), ab);
        let song = self.ih(1);
        self.btl_controller_emit_play_fanfare_or_bgm(BUFFER_A as u8, song, false);
        self.mark_battler_for_controller_exec(ab);
        self.adv(3);
    }

    /// `static void Cmd_playfaintcry(void)` (battle_script_commands.c:5301)
    pub fn cmd_playfaintcry(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        self.btl_controller_emit_fainting_cry(BUFFER_A as u8);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_endlinkbattle(void)` (battle_script_commands.c:5310)
    pub fn cmd_endlinkbattle(&mut self) {
        let ab = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
        self.set(self.active_battler(), ab);
        let o = self.get(self.battle_outcome());
        self.btl_controller_emit_end_link_battle(BUFFER_A as u8, o);
        self.mark_battler_for_controller_exec(ab);
        self.adv(1);
    }

    /// `static void Cmd_returntoball(void)` (battle_script_commands.c:5319)
    pub fn cmd_returntoball(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, true);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `&gPlayerParty[gBattleStruct->expGetterMonId]`.
    fn c2_exp_getter_mon(&self) -> u32 {
        let id = self.get(self.battle_struct().exp_getter_mon_id()) as usize;
        self.player_party(id).addr
    }

    /// `static void Cmd_handlelearnnewmove(void)` (battle_script_commands.c:5328)
    pub fn cmd_handlelearnnewmove(&mut self) {
        let learned_move_ptr = self.iw(1);
        let nothing_to_learn_ptr = self.iw(5);

        let mon = self.c2_exp_getter_mon();
        let first = self.ib(9) != 0;
        let mut learn_move = self.mon_try_learning_new_move(mon, first);
        while learn_move as u32 == MON_ALREADY_KNOWS_MOVE {
            let mon = self.c2_exp_getter_mon();
            learn_move = self.mon_try_learning_new_move(mon, false);
        }

        if learn_move as u32 == MOVE_NONE {
            self.set_instr(nothing_to_learn_ptr);
        } else if learn_move as u32 == MON_HAS_MAX_MOVES {
            self.adv(10);
        } else {
            let ab = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
            self.set(self.active_battler(), ab);
            let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
            if self.get(self.battler_party_indexes(ab as usize)) == getter && self.get(self.battle_mons(ab as usize).status2()) & STATUS2_TRANSFORMED == 0 {
                let m = self.c2_mon_addr(ab);
                self.give_move_to_battle_mon(m, learn_move);
            }
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                let ab = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
                self.set(self.active_battler(), ab);
                let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
                if self.get(self.battler_party_indexes(ab as usize)) == getter && self.get(self.battle_mons(ab as usize).status2()) & STATUS2_TRANSFORMED == 0 {
                    let m = self.c2_mon_addr(ab);
                    self.give_move_to_battle_mon(m, learn_move);
                }
            }
            self.set_instr(learned_move_ptr);
        }
    }

    /// `MOVE_IS_PERMANENT(battler, moveSlot)`.
    fn c2_move_is_permanent(&self, battler: usize, slot: u32) -> bool {
        self.get(self.battle_mons(battler).status2()) & STATUS2_TRANSFORMED == 0
            && self.get(self.disable_structs(battler).mimicked_moves()) & self.c2_bit(slot) == 0
    }

    /// States 2 to 4 of `Cmd_yesnoboxlearnmove`: the summary screen where the player picks the
    /// move to forget (`slot`; `None` backs out, as `GetMoveSlotToReplace` gives `MAX_MON_MOVES`).
    /// The screen itself is not modelled: only what the battle sees afterwards.
    fn c2_learn_move_summary(&mut self, slot: Option<u8>) {
        let st = self.battle_scripting().learn_move_state();
        // case 2: FreeAllWindowBuffers(); ShowSelectMovePokemonSummaryScreen(...) (display)
        self.update(st, |v| v.wrapping_add(1));
        // Leaving the summary screen runs ReshowBattleScreenAfterMenu to the end, which leaves
        // its two counters so (in both games), and gMain.callback2 back at BattleMainCB2.
        self.set(self.battle_scripting().reshow_main_state(), 21);
        self.set(self.battle_scripting().reshow_helper_state(), 0);
        // FireRed has no extra wait state: its case 3 is Emerald's case 4, and its later states
        // are Emerald's - 1.
        let fr = self.firered() as u8;
        if fr == 0 {
            // case 3
            self.update(st, |v| v.wrapping_add(1));
        }
        // case 4 (FireRed: 3)
        let move_position: u8 = slot.unwrap_or(MAX_MON_MOVES as u8);
        if move_position as u32 == MAX_MON_MOVES {
            self.set(st, 5 - fr);
        } else {
            if move_position as u32 > MAX_MON_MOVES {
                self.unsupported(format!("the controller chose move slot {move_position} to forget"));
            }
            let mon = self.c2_exp_getter_mon();
            let move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + move_position as u32) as u16;
            if self.is_hm_move2(move_id) {
                let ab = self.get(self.active_battler());
                self.prepare_string_battle(STRINGID_HMMOVESCANTBEFORGOTTEN as u16, ab);
                self.set(st, 6 - fr);
            } else {
                let p = self.iw(1);
                self.set_instr(p);

                // PREPARE_MOVE_BUFFER(gBattleTextBuff2, moveId): text buffer

                let mtl = self.get(self.move_to_learn());
                let mon = self.c2_exp_getter_mon();
                self.remove_mon_pp_bonus(mon, move_position);
                let mon = self.c2_exp_getter_mon();
                self.set_mon_move_slot(mon, mtl, move_position);

                let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
                if self.get(self.battler_party_indexes(0)) == getter && self.c2_move_is_permanent(0, move_position as u32) {
                    let m = self.c2_mon_addr(0);
                    self.remove_battle_mon_pp_bonus(m, move_position);
                    let mtl = self.get(self.move_to_learn());
                    self.set_battle_mon_move_slot(m, mtl, move_position);
                }
                let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                    && self.get(self.battler_party_indexes(2)) == getter
                    && self.c2_move_is_permanent(2, move_position as u32)
                {
                    let m = self.c2_mon_addr(2);
                    self.remove_battle_mon_pp_bonus(m, move_position);
                    let mtl = self.get(self.move_to_learn());
                    self.set_battle_mon_move_slot(m, mtl, move_position);
                }
            }
        }
    }

    /// `static void Cmd_yesnoboxlearnmove(void)` (battle_script_commands.c:5368): "Delete a move
    /// to make room for it?". The player's answer is the controller's
    /// (`controller_learn_move`): a slot answers YES and picks that move on the summary screen;
    /// `None` answers NO (DOWN, then A, as the emulator's driver does).
    pub fn cmd_yesnoboxlearnmove(&mut self) {
        self.set(self.active_battler(), 0);
        let st = self.battle_scripting().learn_move_state();
        // FireRed's states from 3 on are Emerald's - 1 (Emerald has one more fade wait).
        let fr = self.firered() as u8;
        let state = self.get(st);
        let state = if fr != 0 && state >= 3 { state + 1 } else { state };

        match state {
            0 => {
                // HandleBattleWindow, BattlePutTextOnWindow (display)
                self.update(st, |v| v.wrapping_add(1));
                self.set(self.battle_communication(CURSOR_POSITION as usize), 0);
                // BattleCreateYesNoCursorAt(0) (display)
            }
            1 => {
                let mtl = self.get(self.move_to_learn());
                match self.controller_learn_move(mtl) {
                    Some(slot) => {
                        // A on YES: HandleBattleWindow(WINDOW_CLEAR), BeginNormalPaletteFade (display)
                        self.update(st, |v| v.wrapping_add(1));
                        self.c2_learn_move_summary(Some(slot));
                    }
                    None => {
                        // DOWN: the cursor on NO; then A
                        self.set(self.battle_communication(CURSOR_POSITION as usize), 1);
                        self.set(st, 5 - fr);
                    }
                }
            }
            2 => {
                // Back on the summary screen after "HM moves can't be forgotten now".
                let mtl = self.get(self.move_to_learn());
                let slot = self.controller_learn_move(mtl);
                self.c2_learn_move_summary(slot);
            }
            3 | 4 => self.unsupported("Cmd_yesnoboxlearnmove in the summary screen's states"),
            5 => {
                // HandleBattleWindow(YESNOBOX_X_Y, WINDOW_CLEAR) (display)
                self.adv(5);
            }
            6 => {
                if self.get(self.battle_controller_exec_flags()) == 0 {
                    self.set(st, 2);
                }
            }
            _ => {}
        }
    }

    /// `static void Cmd_yesnoboxstoplearningmove(void)` (battle_script_commands.c:5484): "Stop
    /// learning the move?". Reached when the player did not learn it, so the answer is YES (A).
    pub fn cmd_yesnoboxstoplearningmove(&mut self) {
        let st = self.battle_scripting().learn_move_state();
        match self.get(st) {
            0 => {
                // HandleBattleWindow, BattlePutTextOnWindow (display)
                self.update(st, |v| v.wrapping_add(1));
                self.set(self.battle_communication(CURSOR_POSITION as usize), 0);
                // BattleCreateYesNoCursorAt(0) (display)
            }
            1 => {
                // A on YES
                if self.get(self.battle_communication(1)) != 0 {
                    let p = self.iw(1);
                    self.set_instr(p);
                } else {
                    self.adv(5);
                }
                // HandleBattleWindow(YESNOBOX_X_Y, WINDOW_CLEAR) (display)
            }
            _ => {}
        }
    }

    /// `static void Cmd_hitanimation(void)` (battle_script_commands.c:5531)
    pub fn cmd_hitanimation(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0 {
            self.adv(2);
        } else if self.get(self.hit_marker()) & HITMARKER_IGNORE_SUBSTITUTE == 0
            || self.get(self.battle_mons(ab as usize).status2()) & STATUS2_SUBSTITUTE == 0
            || self.get(self.disable_structs(ab as usize).substitute_hp()) == 0
        {
            self.btl_controller_emit_hit_animation(BUFFER_A as u8);
            self.mark_battler_for_controller_exec(ab);
            self.adv(2);
        } else {
            self.adv(2);
        }
    }

    /// `static u32 GetTrainerMoneyToGive(u16 trainerId)` (battle_script_commands.c:5551)
    pub fn get_trainer_money_to_give(&mut self, trainer_id: u16) -> u32 {
        let mut i: u32 = 0;
        let mut last_mon_level: u32 = 0;
        let money_reward: u32;

        if trainer_id as u32 == TRAINER_SECRET_BASE {
            self.unsupported("GetTrainerMoneyToGive for a secret base");
        } else {
            let tr = self.trainers(trainer_id as usize);
            let party = self.r32(tr.party().addr);
            let size = self.get(tr.party_size()) as u32;
            // Every TrainerMon struct has `lvl` at offset 2; their sizes are 6, 14, 8 and 16.
            let elem = match self.get(tr.party_flags()) as u32 {
                0 => Some(6),
                F_TRAINER_PARTY_CUSTOM_MOVESET => Some(14),
                F_TRAINER_PARTY_HELD_ITEM => Some(8),
                x if x == F_TRAINER_PARTY_CUSTOM_MOVESET | F_TRAINER_PARTY_HELD_ITEM => Some(16),
                _ => None,
            };
            if let Some(elem) = elem {
                last_mon_level = self.r8(party.wrapping_add(size.wrapping_sub(1).wrapping_mul(elem)) + 2) as u32;
            }

            let table = self.sym_addr("gTrainerMoneyTable");
            while self.r8(table + 2 * i) != 0xFF {
                if self.r8(table + 2 * i) == self.get(tr.trainer_class()) {
                    break;
                }
                i += 1;
            }

            let mult = self.get(self.battle_struct().money_multiplier()) as u32;
            let value = self.r8(table + 2 * i + 1) as u32;
            let tf = self.get(self.battle_type_flags());
            if tf & emerald::BATTLE_TYPE_TWO_OPPONENTS != 0 {
                money_reward = (4u32).wrapping_mul(last_mon_level).wrapping_mul(mult).wrapping_mul(value);
            } else if tf & BATTLE_TYPE_DOUBLE != 0 {
                money_reward = (4u32).wrapping_mul(last_mon_level).wrapping_mul(mult).wrapping_mul(2).wrapping_mul(value);
            } else {
                money_reward = (4u32).wrapping_mul(last_mon_level).wrapping_mul(mult).wrapping_mul(value);
            }
        }

        money_reward
    }

    /// `AddMoney(&gSaveBlock1Ptr->money, toAdd)` (money.c; the money is kept XORed with
    /// `gSaveBlock2Ptr->encryptionKey`).
    fn c2_add_money(&mut self, to_add: u32) {
        const MAX_MONEY: u32 = 999_999;
        let (money_ptr, key_ptr) = self.c2_money_ptrs();
        let get_money = |b: &Self| b.r32(money_ptr) ^ b.r32(key_ptr);
        let mut to_set = get_money(self);
        if to_set.wrapping_add(to_add) > MAX_MONEY {
            to_set = MAX_MONEY;
        } else {
            to_set = to_set.wrapping_add(to_add);
            if to_set < get_money(self) {
                to_set = MAX_MONEY;
            }
        }
        let v = self.r32(key_ptr) ^ to_set;
        self.w32(money_ptr, v);
    }

    /// `&gSaveBlock1Ptr->money` and `&gSaveBlock2Ptr->encryptionKey` (Emerald: 0x490 and 0xAC;
    /// FireRed, pret's and the stp build: 0x290 and 0xF20).
    fn c2_money_ptrs(&self) -> (u32, u32) {
        let (money_off, key_off) = if self.firered() { (0x290, 0xF20) } else { (0x490, 0xAC) };
        (self.get(self.save_block1_ptr()) + money_off, self.get(self.save_block2_ptr()) + key_off)
    }

    /// `u8 GetPlayerPartyHighestLevel(void)` (FireRed's pokemon.c).
    fn c2_get_player_party_highest_level(&mut self) -> u8 {
        let mut level: u8 = 1;
        for slot in 0..PARTY_SIZE as usize {
            let mon = self.player_party(slot).addr;
            if self.get_mon_data(mon, MON_DATA_SANITY_HAS_SPECIES) == 1 && self.get_mon_data(mon, MON_DATA_SANITY_IS_EGG) == 0 {
                let mon_level = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
                if mon_level > level {
                    level = mon_level;
                }
            }
        }
        level
    }

    /// `u32 ComputeWhiteOutMoneyLoss(void)` (FireRed's overworld.c, with its static
    /// `CountBadgesForOverworldWhiteOutLossCalculation`).
    fn c2_compute_white_out_money_loss(&mut self) -> u32 {
        let mut nbadges: u8 = 0;
        let flags = self.sym_addr_in("sWhiteOutMoneyLossBadgeFlagIDs", "overworld.o");
        for i in 0..8u32 {
            let id = self.r16(flags + 2 * i);
            if self.flag_get(id) {
                nbadges += 1;
            }
        }
        let toplevel = self.c2_get_player_party_highest_level();
        let mults = self.sym_addr_in("sWhiteOutMoneyLossMultipliers", "overworld.o");
        let mut losings = (toplevel as u32 * 4).wrapping_mul(self.r8(mults + nbadges as u32) as u32);
        let (money_ptr, key_ptr) = self.c2_money_ptrs();
        let money = self.r32(money_ptr) ^ self.r32(key_ptr);
        if losings > money {
            losings = money;
        }
        losings
    }

    /// FireRed's `Cmd_getmoneyreward` (battle_script_commands.c:5324): `getmoneyreward <ptr>`, on
    /// a win and on a loss; jumps to the pointer when the amount is 0.
    fn c2_getmoneyreward_fr(&mut self) {
        let mut i: u32 = 0;
        let money_reward: u32;
        let mut last_mon_level: u8 = 0;

        if self.get(self.battle_outcome()) as u32 == B_OUTCOME_WON {
            let a = self.get(self.trainer_battle_opponent_a());
            if a as u32 == TRAINER_SECRET_BASE {
                self.unsupported("Cmd_getmoneyreward for a secret base");
            }
            let tr = self.trainers(a as usize);
            let party = self.r32(tr.party().addr);
            let size = self.get(tr.party_size()) as u32;
            // Every TrainerMon struct has `lvl` at offset 2; their sizes are 6, 14, 8 and 16.
            let elem = match self.get(tr.party_flags()) as u32 {
                0 => Some(6),
                F_TRAINER_PARTY_CUSTOM_MOVESET => Some(14),
                F_TRAINER_PARTY_HELD_ITEM => Some(8),
                x if x == F_TRAINER_PARTY_CUSTOM_MOVESET | F_TRAINER_PARTY_HELD_ITEM => Some(16),
                _ => None,
            };
            if let Some(elem) = elem {
                last_mon_level = self.r8(party.wrapping_add(size.wrapping_sub(1).wrapping_mul(elem)) + 2);
            }
            let table = self.sym_addr("gTrainerMoneyTable");
            while self.r8(table + 2 * i) != 0xFF {
                if self.r8(table + 2 * i) == self.get(tr.trainer_class()) {
                    break;
                }
                i += 1;
            }
            let mult = self.get(self.battle_struct().money_multiplier()) as u32;
            let double = if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 { 2 } else { 1 };
            let value = self.r8(table + 2 * i + 1) as u32;
            money_reward = (4u32).wrapping_mul(last_mon_level as u32).wrapping_mul(mult).wrapping_mul(double).wrapping_mul(value);
            self.c2_add_money(money_reward);
        } else {
            money_reward = self.c2_compute_white_out_money_loss();
        }
        // PREPARE_WORD_NUMBER_BUFFER(gBattleTextBuff1, 5, moneyReward): text buffer
        if money_reward != 0 {
            self.adv(5);
        } else {
            let p = self.iw(1);
            self.set_instr(p);
        }
    }

    /// `static void Cmd_getmoneyreward(void)` (battle_script_commands.c:5608)
    pub fn cmd_getmoneyreward(&mut self) {
        if self.firered() {
            return self.c2_getmoneyreward_fr();
        }
        let a = self.get(self.trainer_battle_opponent_a());
        let mut money_reward = self.get_trainer_money_to_give(a);
        if self.get(self.battle_type_flags()) & emerald::BATTLE_TYPE_TWO_OPPONENTS != 0 {
            let b = self.get(self.var::<u16>("gTrainerBattleOpponent_B"));
            money_reward = money_reward.wrapping_add(self.get_trainer_money_to_give(b));
        }
        self.c2_add_money(money_reward);
        // PREPARE_WORD_NUMBER_BUFFER(gBattleTextBuff1, 5, moneyReward): text buffer
        self.adv(1);
    }

    /// `static void Cmd_updatebattlermoves(void)` (battle_script_commands.c:5621): never used.
    pub fn cmd_updatebattlermoves(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        match self.get(self.battle_communication(0)) {
            0 => {
                self.btl_controller_emit_get_mon_data(BUFFER_A as u8, REQUEST_ALL_BATTLE as u8, 0);
                self.mark_battler_for_controller_exec(ab);
                self.update(self.battle_communication(0), |v| v.wrapping_add(1));
            }
            1 => {
                if self.get(self.battle_controller_exec_flags()) == 0 {
                    let buffer_poke = BattlePokemon::at(self.battle_buffer_b(ab as usize, 4).addr, self.l);
                    for i in 0..MAX_MON_MOVES as usize {
                        let mv = self.get(buffer_poke.moves(i));
                        self.set(self.battle_mons(ab as usize).moves(i), mv);
                        let pp = self.get(buffer_poke.pp(i));
                        self.set(self.battle_mons(ab as usize).pp(i), pp);
                    }
                    self.adv(2);
                }
            }
            _ => {}
        }
    }

    /// `static void Cmd_swapattackerwithtarget(void)` (battle_script_commands.c:5648)
    pub fn cmd_swapattackerwithtarget(&mut self) {
        let a = self.get(self.battler_attacker());
        self.set(self.active_battler(), a);
        let t = self.get(self.battler_target());
        self.set(self.battler_attacker(), t);
        self.set(self.battler_target(), a);

        if self.get(self.hit_marker()) & HITMARKER_SWAP_ATTACKER_TARGET != 0 {
            self.update(self.hit_marker(), |v| v & !HITMARKER_SWAP_ATTACKER_TARGET);
        } else {
            self.update(self.hit_marker(), |v| v | HITMARKER_SWAP_ATTACKER_TARGET);
        }
        self.adv(1);
    }

    /// `static void Cmd_incrementgamestat(void)` (battle_script_commands.c:5662)
    pub fn cmd_incrementgamestat(&mut self) {
        let a = self.get(self.battler_attacker());
        if self.get_battler_side(a) as u32 == B_SIDE_PLAYER {
            let s = self.ib(1);
            self.increment_game_stat(s);
        }
        self.adv(2);
    }

    /// `static void Cmd_drawpartystatussummary(void)` (battle_script_commands.c:5670)
    pub fn cmd_drawpartystatussummary(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        let party = if self.get_battler_side(ab) as u32 == B_SIDE_PLAYER { self.player_party(0).addr } else { self.enemy_party(0).addr };
        let mon_size = self.l.pokemon.sizeof;
        // struct HpAndStatus { u16 hp; u32 status; } hpStatuses[PARTY_SIZE] (8 bytes each)
        let hp_statuses = self.tmp(8 * PARTY_SIZE as usize);
        let egg = self.e.species_egg as u32;
        for i in 0..PARTY_SIZE {
            let mon = party + i * mon_size;
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE || self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == egg {
                self.w16(hp_statuses + 8 * i, 0xFFFF);
                self.w32(hp_statuses + 8 * i + 4, 0);
            } else {
                let hp = self.get_mon_data(mon, MON_DATA_HP);
                self.w16(hp_statuses + 8 * i, hp as u16);
                let status = self.get_mon_data(mon, MON_DATA_STATUS);
                self.w32(hp_statuses + 8 * i + 4, status);
            }
        }

        self.btl_controller_emit_draw_party_status_summary(BUFFER_A as u8, hp_statuses, 1);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_hidepartystatussummary(void)` (battle_script_commands.c:5707)
    pub fn cmd_hidepartystatussummary(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        self.btl_controller_emit_hide_party_status_summary(BUFFER_A as u8);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_jumptocalledmove(void)` (battle_script_commands.c:5716)
    pub fn cmd_jumptocalledmove(&mut self) {
        let called = self.get(self.called_move());
        if self.ib(1) != 0 {
            self.set(self.current_move(), called);
        } else {
            self.set(self.current_move(), called);
            self.set(self.chosen_move(), called);
        }
        let cur = self.get(self.current_move());
        let eff = self.get(self.battle_moves(cur as usize).effect());
        let p = self.c2_move_effect_script(eff);
        self.set_instr(p);
    }

    /// The common test of the three status animation commands.
    fn c2_can_animate_status(&self, ab: u8) -> bool {
        self.get(self.statuses3(ab as usize)) & STATUS3_SEMI_INVULNERABLE == 0
            && self.get(self.disable_structs(ab as usize).substitute_hp()) == 0
            && self.get(self.hit_marker()) & HITMARKER_NO_ANIMATIONS == 0
    }

    /// `static void Cmd_statusanimation(void)` (battle_script_commands.c:5726)
    pub fn cmd_statusanimation(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            let c = self.ib(1);
            let ab = self.get_battler_for_battle_script(c);
            self.set(self.active_battler(), ab);
            if self.c2_can_animate_status(ab) {
                let s1 = self.get(self.battle_mons(ab as usize).status1());
                self.btl_controller_emit_status_animation(BUFFER_A as u8, false, s1);
                self.mark_battler_for_controller_exec(ab);
            }
            self.adv(2);
        }
    }

    /// `static void Cmd_status2animation(void)` (battle_script_commands.c:5742)
    pub fn cmd_status2animation(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            let c = self.ib(1);
            let ab = self.get_battler_for_battle_script(c);
            self.set(self.active_battler(), ab);
            let wanted_to_animate = self.iw(2);
            if self.c2_can_animate_status(ab) {
                let s2 = self.get(self.battle_mons(ab as usize).status2());
                self.btl_controller_emit_status_animation(BUFFER_A as u8, true, s2 & wanted_to_animate);
                self.mark_battler_for_controller_exec(ab);
            }
            self.adv(6);
        }
    }

    /// `static void Cmd_chosenstatusanimation(void)` (battle_script_commands.c:5761)
    pub fn cmd_chosenstatusanimation(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            let c = self.ib(1);
            let ab = self.get_battler_for_battle_script(c);
            self.set(self.active_battler(), ab);
            let wanted_status = self.iw(3);
            if self.c2_can_animate_status(ab) {
                let status2 = self.ib(2) != 0;
                self.btl_controller_emit_status_animation(BUFFER_A as u8, status2, wanted_status);
                self.mark_battler_for_controller_exec(ab);
            }
            self.adv(7);
        }
    }

    /// `static void Cmd_yesnobox(void)` (battle_script_commands.c:5780): the Shift-style "Will you
    /// change Pokémon?" box. The player answers NO (DOWN, then A, as the emulator's driver does).
    pub fn cmd_yesnobox(&mut self) {
        match self.get(self.battle_communication(0)) {
            0 => {
                // HandleBattleWindow, BattlePutTextOnWindow (display)
                self.update(self.battle_communication(0), |v| v.wrapping_add(1));
                self.set(self.battle_communication(CURSOR_POSITION as usize), 0);
                // BattleCreateYesNoCursorAt(0) (display)
            }
            1 => {
                // DOWN: the cursor on NO
                if self.get(self.battle_communication(CURSOR_POSITION as usize)) == 0 {
                    self.set(self.battle_communication(CURSOR_POSITION as usize), 1);
                }
                // A
                // HandleBattleWindow(YESNOBOX_X_Y, WINDOW_CLEAR) (display)
                self.adv(1);
            }
            _ => {}
        }
    }

    /// `static void Cmd_cancelallactions(void)` (battle_script_commands.c:5823)
    pub fn cmd_cancelallactions(&mut self) {
        let n = self.get(self.battlers_count()) as usize;
        for i in 0..n {
            self.set(self.actions_by_turn_order(i), B_ACTION_CANCEL_PARTNER as u8);
        }
        self.adv(1);
    }

    /// `static void Cmd_adjustsetdamage(void)` (battle_script_commands.c:5834): as
    /// adjustnormaldamage, without the random damage multiplier.
    pub fn cmd_adjustsetdamage(&mut self) {
        let hold_effect: u8;
        let param: u8;
        let t = self.get(self.battler_target());
        let item = self.get(self.battle_mons(t as usize).item());

        if item as u32 == ITEM_ENIGMA_BERRY {
            hold_effect = self.get(self.enigma_berries(t as usize).hold_effect());
            param = self.get(self.enigma_berries(t as usize).hold_effect_param());
        } else {
            hold_effect = self.item_id_get_hold_effect(item);
            param = self.item_id_get_hold_effect_param(item);
        }

        self.set(self.potential_item_effect_battler(), t);

        if hold_effect as u32 == HOLD_EFFECT_FOCUS_BAND && (self.random("Cmd_adjustsetdamage") as u32 % 100) < param as u32 {
            self.record_item_effect_battle(t, hold_effect);
            self.set(self.special_statuses(t as usize).focus_banded(), 1);
        }
        let cur = self.get(self.current_move());
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_SUBSTITUTE == 0
            && (self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_FALSE_SWIPE
                || self.get(self.protect_structs(t as usize).endured()) != 0
                || self.get(self.special_statuses(t as usize).focus_banded()) != 0)
            && (self.get(self.battle_mons(t as usize).hp()) as i32) <= self.get(self.battle_move_damage())
        {
            let hp = self.get(self.battle_mons(t as usize).hp()) as i32;
            self.set(self.battle_move_damage(), hp - 1);
            if self.get(self.protect_structs(t as usize).endured()) != 0 {
                self.update(self.move_result_flags(), |v| v | MOVE_RESULT_FOE_ENDURED as u8);
            } else if self.get(self.special_statuses(t as usize).focus_banded()) != 0 {
                self.update(self.move_result_flags(), |v| v | MOVE_RESULT_FOE_HUNG_ON as u8);
                let it = self.get(self.battle_mons(t as usize).item());
                self.set(self.last_used_item(), it);
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_removeitem(void)` (battle_script_commands.c:5874)
    pub fn cmd_removeitem(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        let item = self.get(self.battle_mons(ab as usize).item());
        self.set(self.battle_struct().used_held_items(ab as usize), item);
        self.set(self.battle_mons(ab as usize).item(), ITEM_NONE as u16);

        let p = self.battle_mons(ab as usize).item().addr;
        self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, p);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_atknameinbuff1(void)` (battle_script_commands.c:5890)
    pub fn cmd_atknameinbuff1(&mut self) {
        // PREPARE_MON_NICK_BUFFER(gBattleTextBuff1, ...): text buffer
        self.adv(1);
    }

    /// `static void Cmd_drawlvlupbox(void)` (battle_script_commands.c:5897): the level-up box (and,
    /// for a Pokémon not in battle, the banner with its name). Its pages wait for a press, which
    /// the player gives at once.
    pub fn cmd_drawlvlupbox(&mut self) {
        let st = self.battle_scripting().drawlvlupbox_state();
        let bg1_x = self.var::<u16>("gBattle_BG1_X");
        let bg1_y = self.var::<u16>("gBattle_BG1_Y");
        let bg2_y = self.var::<u16>("gBattle_BG2_Y");

        if self.get(st) == 0 {
            // If the Pokémon getting exp is not in battle, slide out a banner with its name and
            // icon on it; otherwise skip ahead.
            if self.is_mon_getting_exp_sent_out() {
                self.set(st, 3);
            } else {
                self.set(st, 1);
            }
        }

        match self.get(st) {
            1 => {
                // Start the level-up banner
                self.set(bg2_y, 96);
                // SetBgAttribute, ShowBg (display)
                self.init_level_up_banner();
                self.set(st, 2);
            }
            2 => {
                if !self.slide_in_level_up_banner() {
                    self.set(st, 3);
                }
            }
            3 => {
                // Init the level-up box
                self.set(bg1_x, 0);
                self.set(bg1_y, 256);
                // SetBgAttribute, ShowBg, HandleBattleWindow (display)
                self.set(st, 4);
            }
            4 => {
                // Draw page 1 of the level-up box
                self.draw_level_up_window1();
                // PutWindowTilemap, CopyWindowToVram (display)
                self.update(st, |v| v.wrapping_add(1));
            }
            5 | 7 => {
                // Wait for the draw after each page (IsDma3ManagerBusyWithBgCopy: done)
                self.set(bg1_y, 0);
                self.update(st, |v| v.wrapping_add(1));
            }
            6 => {
                // gMain.newKeys != 0: the player presses a button. Draw page 2.
                self.draw_level_up_window2();
                self.update(st, |v| v.wrapping_add(1));
            }
            8 => {
                // gMain.newKeys != 0: the player presses a button. Close the box (display).
                self.update(st, |v| v.wrapping_add(1));
            }
            9 => {
                if !self.slide_out_level_up_banner() {
                    // ClearWindowTilemap, CopyWindowToVram, SetBgAttribute, ShowBg (display)
                    self.set(st, 10);
                }
            }
            10 => {
                // IsDma3ManagerBusyWithBgCopy: done. SetBgAttribute, ShowBg (display)
                self.adv(1);
            }
            _ => {}
        }
    }

    /// `static void DrawLevelUpWindow1(void)` (battle_script_commands.c:5998): display.
    pub fn draw_level_up_window1(&mut self) {
        // GetMonLevelUpWindowStats, DrawLevelUpWindowPg1 (display)
    }

    /// `static void DrawLevelUpWindow2(void)` (battle_script_commands.c:6006): display.
    pub fn draw_level_up_window2(&mut self) {
        // GetMonLevelUpWindowStats, DrawLevelUpWindowPg2 (display)
    }

    /// `static void InitLevelUpBanner(void)` (battle_script_commands.c:6014)
    pub fn init_level_up_banner(&mut self) {
        self.set(self.var::<u16>("gBattle_BG2_Y"), 0);
        self.set(self.var::<u16>("gBattle_BG2_X"), LEVEL_UP_BANNER_START);
        // LoadPalette, CopyToWindowPixelBuffer, PutWindowTilemap, CopyWindowToVram (display)
        self.put_mon_icon_on_lvl_up_banner();
    }

    /// `static bool8 SlideInLevelUpBanner(void)` (battle_script_commands.c:6027)
    pub fn slide_in_level_up_banner(&mut self) -> bool {
        // IsDma3ManagerBusyWithBgCopy(): never busy here
        let bg2_x = self.var::<u16>("gBattle_BG2_X");
        if self.get(bg2_x) == LEVEL_UP_BANNER_END {
            return false;
        }
        if self.get(bg2_x) == LEVEL_UP_BANNER_START {
            self.draw_level_up_banner_text();
        }
        self.update(bg2_x, |v| v.wrapping_add(8));
        if self.get(bg2_x) >= LEVEL_UP_BANNER_END {
            self.set(bg2_x, LEVEL_UP_BANNER_END);
        }
        self.get(bg2_x) != LEVEL_UP_BANNER_END
    }

    /// `static void DrawLevelUpBannerText(void)` (battle_script_commands.c:6045): display (it
    /// prints the name and level into the banner's window through `gStringVar4`).
    pub fn draw_level_up_banner_text(&mut self) {
        // display
    }

    /// `static bool8 SlideOutLevelUpBanner(void)` (battle_script_commands.c:6106)
    pub fn slide_out_level_up_banner(&mut self) -> bool {
        let bg2_x = self.var::<u16>("gBattle_BG2_X");
        if self.get(bg2_x) == LEVEL_UP_BANNER_START {
            return false;
        }
        if (self.get(bg2_x) as i32) - 16 < LEVEL_UP_BANNER_START as i32 {
            self.set(bg2_x, LEVEL_UP_BANNER_START);
        } else {
            self.update(bg2_x, |v| v.wrapping_sub(16));
        }
        self.get(bg2_x) != LEVEL_UP_BANNER_START
    }

    /// `static void PutMonIconOnLvlUpBanner(void)` (battle_script_commands.c:6122): display (the
    /// mon's icon sprite).
    pub fn put_mon_icon_on_lvl_up_banner(&mut self) {
        // display
    }

    /// `static void SpriteCB_MonIconOnLvlUpBanner(struct Sprite *sprite)` (battle_script_commands.c:6149): display.
    #[allow(unused_variables)]
    pub fn sprite_cb_mon_icon_on_lvl_up_banner(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        // display
    }

    /// `static bool32 IsMonGettingExpSentOut(void)` (battle_script_commands.c:6168)
    pub fn is_mon_getting_exp_sent_out(&mut self) -> bool {
        let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
        if self.get(self.battler_party_indexes(0)) == getter {
            return true;
        }
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && self.get(self.battler_party_indexes(2)) == getter {
            return true;
        }
        false
    }

    /// `static void Cmd_resetsentmonsvalue(void)` (battle_script_commands.c:6178)
    pub fn cmd_resetsentmonsvalue(&mut self) {
        self.reset_sent_pokes_to_opponent_value();
        self.adv(1);
    }

    /// `static void Cmd_setatktoplayer0(void)` (battle_script_commands.c:6184)
    pub fn cmd_setatktoplayer0(&mut self) {
        let b = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
        self.set(self.battler_attacker(), b);
        self.adv(1);
    }

    /// `static void Cmd_makevisible(void)` (battle_script_commands.c:6190)
    pub fn cmd_makevisible(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        self.btl_controller_emit_sprite_invisibility(BUFFER_A as u8, false);
        self.mark_battler_for_controller_exec(ab);
        self.adv(2);
    }

    /// `static void Cmd_recordlastability(void)` (battle_script_commands.c:6199)
    pub fn cmd_recordlastability(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);
        let lua = self.get(self.last_used_ability());
        self.record_ability_battle(ab, lua);
        // The command takes two bytes, but the game (without BUGFIX) moves on by one.
        self.adv(1);
    }

    /// `void BufferMoveToLearnIntoBattleTextBuff2(void)` (battle_script_commands.c:6212)
    pub fn buffer_move_to_learn_into_battle_text_buff2(&mut self) {
        // PREPARE_MOVE_BUFFER(gBattleTextBuff2, gMoveToLearn): text buffer
    }

    /// `static void Cmd_buffermovetolearn(void)` (battle_script_commands.c:6217)
    pub fn cmd_buffermovetolearn(&mut self) {
        self.buffer_move_to_learn_into_battle_text_buff2();
        self.adv(1);
    }

    /// `static void Cmd_jumpifplayerran(void)` (battle_script_commands.c:6223)
    pub fn cmd_jumpifplayerran(&mut self) {
        let f = self.get(self.battler_fainted());
        if self.try_run_from_battle(f) {
            let p = self.iw(1);
            self.set_instr(p);
        } else {
            self.adv(5);
        }
    }

    /// `static void Cmd_hpthresholds(void)` (battle_script_commands.c:6231)
    pub fn cmd_hpthresholds(&mut self) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
            let c = self.ib(1);
            let ab = self.get_battler_for_battle_script(c);
            self.set(self.active_battler(), ab);
            let opposing = (ab ^ BIT_SIDE as u8) as usize;

            let hp = self.get(self.battle_mons(opposing).hp()) as i32;
            let max_hp = self.get(self.battle_mons(opposing).max_hp()) as i32;
            if max_hp == 0 {
                self.unsupported("division by zero in Cmd_hpthresholds");
            }
            let mut result = hp * 100 / max_hp;
            if result == 0 {
                result = 1;
            }
            let scale = if result > 69 || hp == 0 {
                0
            } else if result > 39 {
                1
            } else if result > 9 {
                2
            } else {
                3
            };
            self.set(self.battle_struct().hp_scale(), scale);
        }
        self.adv(2);
    }

    /// `static void Cmd_hpthresholds2(void)` (battle_script_commands.c:6258)
    pub fn cmd_hpthresholds2(&mut self) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
            let c = self.ib(1);
            let ab = self.get_battler_for_battle_script(c);
            self.set(self.active_battler(), ab);
            let opposing = ab ^ BIT_SIDE as u8;
            let side = self.get_battler_side(opposing) as usize;
            let hp_switchout = self.get(self.battle_struct().hp_on_switchout(side)) as u8;
            let hp = self.get(self.battle_mons(opposing as usize).hp()) as i32;
            if hp_switchout == 0 {
                self.unsupported("division by zero in Cmd_hpthresholds2");
            }
            let result = (hp_switchout as i32 - hp) * 100 / hp_switchout as i32;

            let scale = if hp >= hp_switchout as i32 {
                0
            } else if result <= 29 {
                1
            } else if result <= 69 {
                2
            } else {
                3
            };
            self.set(self.battle_struct().hp_scale(), scale);
        }
        self.adv(2);
    }

    /// `static void Cmd_useitemonopponent(void)` (battle_script_commands.c:6284)
    pub fn cmd_useitemonopponent(&mut self) {
        let a = self.get(self.battler_attacker());
        self.set(self.battler_in_menu_id(), a);
        let pi = self.get(self.battler_party_indexes(a as usize));
        let mon = self.enemy_party(pi as usize).addr;
        let item = self.get(self.last_used_item());
        self.pokemon_use_item_effects(mon, item, pi as u8, 0, true);
        self.adv(1);
    }

    /// `static void Cmd_various(void)` (battle_script_commands.c:6291)
    pub fn cmd_various(&mut self) {
        let c = self.ib(1);
        let ab = self.get_battler_for_battle_script(c);
        self.set(self.active_battler(), ab);

        // FireRed's numbering is Emerald's up to 7; from 8 on it has its own commands.
        if self.firered() && self.ib(2) as u32 > VARIOUS_RESET_PLAYER_FAINTED {
            let cmd = self.ib(2) as u32;
            self.c2_various_fr(cmd);
            self.adv(3);
            return;
        }

        match self.ib(2) as u32 {
            VARIOUS_CANCEL_MULTI_TURN_MOVES => {
                self.cancel_multi_turn_moves(ab);
            }
            VARIOUS_SET_MAGIC_COAT_TARGET => {
                let t = self.get(self.battler_target());
                self.set(self.battler_attacker(), t);
                let side = (self.get_battler_side(t) ^ BIT_SIDE as u8) as usize;
                let timers = self.side_timers(side);
                let fm_target = self.get(timers.followme_target());
                if self.get(timers.followme_timer()) != 0 && self.get(self.battle_mons(fm_target as usize).hp()) != 0 {
                    self.set(self.battler_target(), fm_target);
                } else {
                    let ab = self.get(self.active_battler());
                    self.set(self.battler_target(), ab);
                }
            }
            VARIOUS_IS_RUNNING_IMPOSSIBLE => {
                let v = self.is_running_from_battle_impossible();
                self.set(self.battle_communication(0), v);
            }
            VARIOUS_GET_MOVE_TARGET => {
                let cur = self.get(self.current_move());
                let t = self.get_move_target(cur, NO_TARGET_OVERRIDE as u8);
                self.set(self.battler_target(), t);
            }
            VARIOUS_GET_BATTLER_FAINTED => {
                let v = (self.get(self.hit_marker()) & self.c2_fainted(ab as u32) != 0) as u8;
                self.set(self.battle_communication(0), v);
            }
            VARIOUS_RESET_INTIMIDATE_TRACE_BITS => {
                let ss = self.special_statuses(ab as usize);
                self.set(ss.intimidated_mon(), 0);
                self.set(ss.traced(), 0);
                // The stp Emerald build's switch-in ability flag (pret's and FireRed have neither
                // the field nor this).
                if self.e.stp && self.emerald() {
                    self.set(ss.switch_in_ability_done(), 0);
                }
            }
            VARIOUS_UPDATE_CHOICE_MOVE_ON_LVL_UP => {
                let getter = self.get(self.battle_struct().exp_getter_mon_id()) as u16;
                if self.get(self.battler_party_indexes(0)) == getter || self.get(self.battler_party_indexes(2)) == getter {
                    let ab: u8 = if self.get(self.battler_party_indexes(0)) == getter { 0 } else { 2 };
                    self.set(self.active_battler(), ab);
                    let choiced_move = self.battle_struct().choiced_move(ab as usize);
                    let mut i = 0;
                    while i < MAX_MON_MOVES as usize {
                        if self.get(self.battle_mons(ab as usize).moves(i)) == self.get(choiced_move) {
                            break;
                        }
                        i += 1;
                    }
                    if i == MAX_MON_MOVES as usize {
                        self.set(choiced_move, MOVE_NONE as u16);
                    }
                }
            }
            VARIOUS_RESET_PLAYER_FAINTED => {
                let tf = self.get(self.battle_type_flags());
                if tf & (BATTLE_TYPE_LINK | BATTLE_TYPE_DOUBLE) == 0
                    && tf & BATTLE_TYPE_TRAINER != 0
                    && self.get(self.battle_mons(0).hp()) != 0
                    && self.get(self.battle_mons(1).hp()) != 0
                {
                    self.update(self.hit_marker(), |v| v & !HITMARKER_PLAYER_FAINTED);
                }
            }
            x if x == emerald::VARIOUS_PALACE_FLAVOR_TEXT => {
                // Try and print end-of-turn Battle Palace flavour text
                self.set(self.battle_communication(0), 0);
                let ab = self.get(self.battle_communication(1));
                self.set(self.active_battler(), ab);
                self.set(self.battle_scripting().battler(), ab);
                let m = self.battle_mons(ab as usize);
                if self.get(self.battle_struct().palace_flags()) as u32 & self.c2_bit(ab as u32) == 0
                    && self.get(m.max_hp()) / 2 >= self.get(m.hp())
                    && self.get(m.hp()) != 0
                    && self.get(m.status1()) & STATUS1_SLEEP == 0
                {
                    let bit = self.c2_bit(ab as u32) as u8;
                    self.update(self.battle_struct().palace_flags(), |v| v | bit);
                    self.set(self.battle_communication(0), 1);
                    let personality = self.get(m.personality());
                    let nature = self.get_nature_from_personality(personality);
                    let table = self.sym_addr_in("sBattlePalaceNatureToFlavorTextId", "battle_script_commands.o");
                    let v = self.r8(table + nature as u32);
                    self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), v);
                }
            }
            x if x == emerald::VARIOUS_ARENA_JUDGMENT_WINDOW => {
                let state = self.battle_communication(0).addr;
                let i = self.battle_arena_show_judgment_window(state);
                // BattleArena_ShowJudgmentWindow's last state was an intermediate step: return
                // without advancing, so that it is called again.
                if i as u32 == emerald::ARENA_RESULT_RUNNING {
                    return;
                }
                self.set(self.battle_communication(1), i);
            }
            x if x == emerald::VARIOUS_ARENA_OPPONENT_MON_LOST => {
                self.set(self.battle_mons(1).hp(), 0);
                let f = self.c2_fainted(1);
                self.update(self.hit_marker(), |v| v | f);
                let bit = self.c2_bit(self.get(self.battler_party_indexes(1)) as u32) as u8;
                self.update(self.battle_struct().arena_lost_opponent_mons(), |v| v | bit);
                self.set(self.disable_structs(1).truant_switch_in_hack(), 1);
            }
            x if x == emerald::VARIOUS_ARENA_PLAYER_MON_LOST => {
                self.set(self.battle_mons(0).hp(), 0);
                let f = self.c2_fainted(0);
                self.update(self.hit_marker(), |v| v | f);
                self.update(self.hit_marker(), |v| v | HITMARKER_PLAYER_FAINTED);
                let bit = self.c2_bit(self.get(self.battler_party_indexes(0)) as u32) as u8;
                self.update(self.battle_struct().arena_lost_player_mons(), |v| v | bit);
                self.set(self.disable_structs(0).truant_switch_in_hack(), 1);
            }
            x if x == emerald::VARIOUS_ARENA_BOTH_MONS_LOST => {
                self.set(self.battle_mons(0).hp(), 0);
                self.set(self.battle_mons(1).hp(), 0);
                let f0 = self.c2_fainted(0);
                self.update(self.hit_marker(), |v| v | f0);
                let f1 = self.c2_fainted(1);
                self.update(self.hit_marker(), |v| v | f1);
                self.update(self.hit_marker(), |v| v | HITMARKER_PLAYER_FAINTED);
                let bit0 = self.c2_bit(self.get(self.battler_party_indexes(0)) as u32) as u8;
                self.update(self.battle_struct().arena_lost_player_mons(), |v| v | bit0);
                let bit1 = self.c2_bit(self.get(self.battler_party_indexes(1)) as u32) as u8;
                self.update(self.battle_struct().arena_lost_opponent_mons(), |v| v | bit1);
                self.set(self.disable_structs(0).truant_switch_in_hack(), 1);
                self.set(self.disable_structs(1).truant_switch_in_hack(), 1);
            }
            x if x == emerald::VARIOUS_EMIT_YESNOBOX => {
                self.btl_controller_emit_yes_no_box(BUFFER_A as u8);
                self.mark_battler_for_controller_exec(ab);
            }
            x if x == emerald::VARIOUS_DRAW_ARENA_REF_TEXT_BOX => {
                self.draw_arena_referee_text_box();
            }
            x if x == emerald::VARIOUS_ERASE_ARENA_REF_TEXT_BOX => {
                self.erase_arena_referee_text_box();
            }
            x if x == emerald::VARIOUS_ARENA_JUDGMENT_STRING => {
                self.unsupported("Cmd_various: the Battle Arena's judgment string");
            }
            x if x == emerald::VARIOUS_ARENA_WAIT_STRING => {
                self.unsupported("Cmd_various: the Battle Arena's judgment string");
            }
            x if x == emerald::VARIOUS_WAIT_CRY => {
                // if (!IsCryFinished()) return; (sound: the cry is over at once here)
            }
            x if x == emerald::VARIOUS_RETURN_OPPONENT_MON1 => {
                self.set(self.active_battler(), 1);
                if self.get(self.battle_mons(1).hp()) != 0 {
                    self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, false);
                    self.mark_battler_for_controller_exec(1);
                }
            }
            x if x == emerald::VARIOUS_RETURN_OPPONENT_MON2 => {
                if self.get(self.battlers_count()) > 3 {
                    self.set(self.active_battler(), 3);
                    if self.get(self.battle_mons(3).hp()) != 0 {
                        self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, false);
                        self.mark_battler_for_controller_exec(3);
                    }
                }
            }
            x if x == emerald::VARIOUS_VOLUME_DOWN || x == emerald::VARIOUS_VOLUME_UP => {
                // m4aMPlayVolumeControl (sound)
            }
            x if x == emerald::VARIOUS_SET_ALREADY_STATUS_MOVE_ATTEMPT => {
                let bit = self.c2_bit(ab as u32) as u8;
                self.update(self.battle_struct().already_statused_move_attempt(), |v| v | bit);
            }
            x if x == emerald::VARIOUS_PALACE_TRY_ESCAPE_STATUS => {
                if self.battle_palace_try_escape_status(ab) != 0 {
                    return;
                }
            }
            x if x == emerald::VARIOUS_SET_TELEPORT_OUTCOME => {
                if self.get_battler_side(ab) as u32 == B_SIDE_PLAYER {
                    self.set(self.battle_outcome(), B_OUTCOME_PLAYER_TELEPORTED as u8);
                } else {
                    self.set(self.battle_outcome(), B_OUTCOME_MON_TELEPORTED as u8);
                }
            }
            x if x == emerald::VARIOUS_PLAY_TRAINER_DEFEATED_MUSIC => {
                self.btl_controller_emit_play_fanfare_or_bgm(BUFFER_A as u8, emerald::MUS_VICTORY_TRAINER as u16, true);
                self.mark_battler_for_controller_exec(ab);
            }
            _ => {}
        }

        self.adv(3);
    }

    /// FireRed's `Cmd_various` cases from 8 on (battle_script_commands.c:6062).
    fn c2_various_fr(&mut self, cmd: u32) {
        match cmd {
            firered::VARIOUS_GET_BATTLERS_FOR_RECALL => {
                let ms = self.battle_communication(MULTISTRING_CHOOSER as usize);
                self.set(ms, 0);
                self.set(self.active_battler(), 1);
                let mut i = 0u32;
                while (self.get(self.active_battler()) as u32) < MAX_BATTLERS_COUNT {
                    let b = self.get(self.active_battler());
                    if b < self.get(self.battlers_count()) && self.get(self.battle_mons(b as usize).hp()) != 0 {
                        let bit = self.c2_bit(i) as u8;
                        self.update(ms, |v| v | bit);
                    }
                    i += 1;
                    self.set(self.active_battler(), b.wrapping_add(2));
                }
            }
            firered::VARIOUS_RETURN_OPPONENT_MON1 => {
                self.set(self.active_battler(), 1);
                if self.get(self.battle_mons(1).hp()) != 0 {
                    self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, false);
                    self.mark_battler_for_controller_exec(1);
                }
            }
            firered::VARIOUS_RETURN_OPPONENT_MON2 => {
                if self.get(self.battlers_count()) > 3 {
                    self.set(self.active_battler(), 3);
                    if self.get(self.battle_mons(3).hp()) != 0 {
                        self.btl_controller_emit_return_mon_to_ball(BUFFER_A as u8, false);
                        self.mark_battler_for_controller_exec(3);
                    }
                }
            }
            firered::VARIOUS_CHECK_POKEFLUTE => {
                let ms = self.battle_communication(MULTISTRING_CHOOSER as usize);
                self.set(ms, 0);
                let n = self.get(self.battlers_count()) as usize;
                for i in 0..n {
                    let m = self.battle_mons(i);
                    if self.get(m.ability()) as u32 != ABILITY_SOUNDPROOF {
                        self.update(m.status1(), |v| v & !STATUS1_SLEEP);
                        self.update(m.status2(), |v| v & !STATUS2_NIGHTMARE);
                    }
                }
                let parties = [(self.player_party(0).addr, B_POSITION_PLAYER_LEFT), (self.enemy_party(0).addr, B_POSITION_OPPONENT_LEFT)];
                for (party, position) in parties {
                    let mut mon_to_check: u32 = 0;
                    for i in 0..PARTY_SIZE {
                        let mon = party + i * self.l.pokemon.sizeof;
                        let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
                        let ability_num = self.get_mon_data(mon, MON_DATA_ABILITY_NUM) as u8;
                        let status = self.get_mon_data(mon, MON_DATA_STATUS);
                        // AILMENT_FNT (7) is the sleep mask here.
                        if species as u32 != SPECIES_NONE
                            && species != self.e.species_egg
                            && status & AILMENT_FNT != 0
                            && self.get_ability_by_species(species, ability_num) as u32 != ABILITY_SOUNDPROOF
                        {
                            mon_to_check |= 1 << i;
                        }
                    }
                    if mon_to_check != 0 {
                        let b = self.get_battler_at_position(position as u8);
                        self.set(self.active_battler(), b);
                        let status = self.tmp_u32(0);
                        self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, mon_to_check as u8, 4, status);
                        let ab = self.get(self.active_battler());
                        self.mark_battler_for_controller_exec(ab);
                        self.set(ms, 1);
                    }
                }
            }
            firered::VARIOUS_WAIT_FANFARE => {
                // if (!IsFanfareTaskInactive()) return; (sound: the fanfare is over at once here)
            }
            _ => {}
        }
    }

    /// `static void Cmd_setprotectlike(void)` (battle_script_commands.c:6477): Protect and Endure.
    pub fn cmd_setprotectlike(&mut self) {
        let mut not_last_turn = true;
        let a = self.get(self.battler_attacker()) as usize;
        let last_move = self.get(self.last_resulting_moves(a)) as u32;
        let ds = self.disable_structs(a);

        if last_move != MOVE_PROTECT && last_move != MOVE_DETECT && last_move != MOVE_ENDURE {
            self.set(ds.protect_uses(), 0);
        }

        if self.get(self.current_turn_action_number()) as i32 == self.get(self.battlers_count()) as i32 - 1 {
            not_last_turn = false;
        }

        let rates = self.sym_addr_in("sProtectSuccessRates", "battle_script_commands.o");
        let rate = self.r16(rates + 2 * self.get(ds.protect_uses()) as u32);
        if rate >= self.random("Cmd_setprotectlike") && not_last_turn {
            let cur = self.get(self.current_move());
            if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_PROTECT {
                self.set(self.protect_structs(a).protected(), 1);
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_PROTECTED_ITSELF as u8);
            }
            if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_ENDURE {
                self.set(self.protect_structs(a).endured(), 1);
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_BRACED_ITSELF as u8);
            }
            self.update(ds.protect_uses(), |v| v.wrapping_add(1));
        } else {
            self.set(ds.protect_uses(), 0);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_PROTECT_FAILED as u8);
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
        }

        self.adv(1);
    }

    /// `static void Cmd_tryexplosion(void)` (battle_script_commands.c:6512)
    pub fn cmd_tryexplosion(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }

        // Explosion can only fail if any battler has Damp
        self.set(self.battler_target(), 0);
        while self.get(self.battler_target()) < self.get(self.battlers_count()) {
            let t = self.get(self.battler_target());
            if self.get(self.battle_mons(t as usize).ability()) as u32 == ABILITY_DAMP {
                break;
            }
            self.set(self.battler_target(), t.wrapping_add(1));
        }

        if self.get(self.battler_target()) == self.get(self.battlers_count()) {
            // Success, no battlers with Damp. Drop the user's HP bar to 0
            let a = self.get(self.battler_attacker());
            self.set(self.active_battler(), a);
            let hp = self.get(self.battle_mons(a as usize).hp()) as i32;
            self.set(self.battle_move_damage(), hp);
            self.btl_controller_emit_health_bar_update(BUFFER_A as u8, INSTANT_HP_BAR_DROP as u16);
            self.mark_battler_for_controller_exec(a);
            self.adv(1);

            // Find the first target
            self.set(self.battler_target(), 0);
            while self.get(self.battler_target()) < self.get(self.battlers_count()) {
                let t = self.get(self.battler_target());
                if t != self.get(self.battler_attacker()) && self.get(self.absent_battler_flags()) as u32 & self.c2_bit(t as u32) == 0 {
                    break;
                }
                self.set(self.battler_target(), t.wrapping_add(1));
            }
        } else {
            // Failed, a battler has Damp
            self.set(self.last_used_ability(), ABILITY_DAMP as u8);
            let t = self.get(self.battler_target());
            let ab = self.get(self.battle_mons(t as usize).ability());
            self.record_ability_battle(t, ab);
            let p = self.sym_addr("BattleScript_DampStopsExplosion");
            self.set_instr(p);
        }
    }

    /// `static void Cmd_setatkhptozero(void)` (battle_script_commands.c:6551)
    pub fn cmd_setatkhptozero(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }
        let a = self.get(self.battler_attacker());
        self.set(self.active_battler(), a);
        self.set(self.battle_mons(a as usize).hp(), 0);
        let p = self.battle_mons(a as usize).hp().addr;
        self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HP_BATTLE as u8, 0, 2, p);
        self.mark_battler_for_controller_exec(a);
        self.adv(1);
    }

    /// `static void Cmd_jumpifnexttargetvalid(void)` (battle_script_commands.c:6564)
    pub fn cmd_jumpifnexttargetvalid(&mut self) {
        let jump_ptr = self.iw(1);

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            self.update(self.battler_target(), |v| v.wrapping_add(1));
            loop {
                let t = self.get(self.battler_target());
                if t != self.get(self.battler_attacker()) && self.get(self.absent_battler_flags()) as u32 & self.c2_bit(t as u32) == 0 {
                    break;
                }
                self.set(self.battler_target(), t.wrapping_add(1));
            }

            if self.get(self.battler_target()) >= self.get(self.battlers_count()) {
                self.adv(5);
            } else {
                self.set_instr(jump_ptr);
            }
        } else {
            self.adv(5);
        }
    }

    /// `static void Cmd_tryhealhalfhealth(void)` (battle_script_commands.c:6589)
    pub fn cmd_tryhealhalfhealth(&mut self) {
        let fail_ptr = self.iw(1);

        if self.ib(5) as u32 == BS_ATTACKER {
            let a = self.get(self.battler_attacker());
            self.set(self.battler_target(), a);
        }
        let t = self.get(self.battler_target()) as usize;
        let mut dmg = self.get(self.battle_mons(t).max_hp()) as i32 / 2;
        self.set(self.battle_move_damage(), dmg);
        if dmg == 0 {
            dmg = 1;
            self.set(self.battle_move_damage(), dmg);
        }
        self.set(self.battle_move_damage(), dmg.wrapping_mul(-1));

        if self.get(self.battle_mons(t).hp()) == self.get(self.battle_mons(t).max_hp()) {
            self.set_instr(fail_ptr);
        } else {
            self.adv(6);
        }
    }

    /// `static void Cmd_trymirrormove(void)` (battle_script_commands.c:6607)
    pub fn cmd_trymirrormove(&mut self) {
        let mut valid_moves = [0u16; MAX_BATTLERS_COUNT as usize];
        for i in 0..(MAX_BATTLERS_COUNT as usize - 1) {
            // -1 to exclude the user
            valid_moves[i] = MOVE_NONE as u16;
        }

        let a = self.get(self.battler_attacker()) as u32;
        let from = self.battle_struct().last_taken_move_from(0).addr;
        let mut valid_moves_count: i32 = 0;
        let n = self.get(self.battlers_count()) as u32;
        for i in 0..n {
            if i != a {
                let at = i * 2 + a * 8 + from;
                let mv = u16::from_le_bytes([self.r8(at), self.r8(at + 1)]);
                if mv as u32 != MOVE_NONE && mv as u32 != MOVE_UNAVAILABLE {
                    valid_moves[valid_moves_count as usize] = mv;
                    valid_moves_count += 1;
                }
            }
        }

        let at = self.battle_struct().last_taken_move(0).addr + a * 2;
        let mv = u16::from_le_bytes([self.r8(at), self.r8(at + 1)]);

        if mv as u32 != MOVE_NONE && mv as u32 != MOVE_UNAVAILABLE {
            self.update(self.hit_marker(), |v| v & !HITMARKER_ATTACKSTRING_PRINTED);
            self.set(self.current_move(), mv);
            let t = self.get_move_target(mv, NO_TARGET_OVERRIDE as u8);
            self.set(self.battler_target(), t);
            let cur = self.get(self.current_move());
            let eff = self.get(self.battle_moves(cur as usize).effect());
            let p = self.c2_move_effect_script(eff);
            self.set_instr(p);
        } else if valid_moves_count != 0 {
            self.update(self.hit_marker(), |v| v & !HITMARKER_ATTACKSTRING_PRINTED);
            let i = self.random("Cmd_trymirrormove") as i32 % valid_moves_count;
            self.set(self.current_move(), valid_moves[i as usize]);
            let cur = self.get(self.current_move());
            let t = self.get_move_target(cur, NO_TARGET_OVERRIDE as u8);
            self.set(self.battler_target(), t);
            let cur = self.get(self.current_move());
            let eff = self.get(self.battle_moves(cur as usize).effect());
            let p = self.c2_move_effect_script(eff);
            self.set_instr(p);
        } else {
            // no valid moves found
            self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
            self.adv(1);
        }
    }

    /// `static void Cmd_setrain(void)` (battle_script_commands.c:6655)
    pub fn cmd_setrain(&mut self) {
        if self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN != 0 {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_WEATHER_FAILED as u8);
        } else {
            self.set(self.battle_weather(), B_WEATHER_RAIN_TEMPORARY as u16);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_STARTED_RAIN as u8);
            self.set(self.wish_future_knock().weather_duration(), 5);
        }
        self.adv(1);
    }

    /// `static void Cmd_setreflect(void)` (battle_script_commands.c:6671)
    pub fn cmd_setreflect(&mut self) {
        let a = self.get(self.battler_attacker());
        let side = self.c2_side(a) as usize;
        if self.get(self.side_statuses(side)) as u32 & SIDE_STATUS_REFLECT != 0 {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_SIDE_STATUS_FAILED as u8);
        } else {
            self.update(self.side_statuses(side), |v| v | SIDE_STATUS_REFLECT as u16);
            let side = self.c2_side(a) as usize;
            self.set(self.side_timers(side).reflect_timer(), 5);
            let side = self.c2_side(a) as usize;
            self.set(self.side_timers(side).reflect_battler_id(), a);

            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && self.count_alive_mons_in_battle(BATTLE_ALIVE_ATK_SIDE as u8) == 2 {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_SET_REFLECT_DOUBLE as u8);
            } else {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_SET_REFLECT_SINGLE as u8);
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_setseeded(void)` (battle_script_commands.c:6692)
    pub fn cmd_setseeded(&mut self) {
        let t = self.get(self.battler_target());
        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0 || self.get(self.statuses3(t as usize)) & STATUS3_LEECHSEED != 0 {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_LEECH_SEED_MISS as u8);
        } else if self.c2_is_of_type(t, TYPE_GRASS) {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_LEECH_SEED_FAIL as u8);
        } else {
            let a = self.get(self.battler_attacker()) as u32;
            self.update(self.statuses3(t as usize), |v| v | a);
            self.update(self.statuses3(t as usize), |v| v | STATUS3_LEECHSEED);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_LEECH_SEED_SET as u8);
        }
        self.adv(1);
    }

    /// `static void Cmd_manipulatedamage(void)` (battle_script_commands.c:6714)
    pub fn cmd_manipulatedamage(&mut self) {
        let d = self.battle_move_damage();
        match self.ib(1) as u32 {
            DMG_CHANGE_SIGN => self.update(d, |v| v.wrapping_mul(-1)),
            DMG_RECOIL_FROM_MISS => {
                self.update(d, |v| v / 2);
                if self.get(d) == 0 {
                    self.set(d, 1);
                }
                let t = self.get(self.battler_target()) as usize;
                let half = self.get(self.battle_mons(t).max_hp()) as i32 / 2;
                if half < self.get(d) {
                    self.set(d, half);
                }
            }
            DMG_DOUBLED => self.update(d, |v| v.wrapping_mul(2)),
            _ => {}
        }
        self.adv(2);
    }

    /// `static void Cmd_trysetrest(void)` (battle_script_commands.c:6736)
    pub fn cmd_trysetrest(&mut self) {
        let fail_jump = self.iw(1);
        let a = self.get(self.battler_attacker());
        self.set(self.battler_target(), a);
        self.set(self.active_battler(), a);
        let m = self.battle_mons(a as usize);
        let max_hp = self.get(m.max_hp()) as i32;
        self.set(self.battle_move_damage(), max_hp * -1);

        if self.get(m.hp()) == self.get(m.max_hp()) {
            self.set_instr(fail_jump);
        } else {
            if self.get(m.status1()) & ((!STATUS1_SLEEP) as u8 as u32) != 0 {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_REST_STATUSED as u8);
            } else {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_REST as u8);
            }
            self.set(m.status1(), 3); // STATUS1_SLEEP_TURN(3)
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, m.status1().addr);
            self.mark_battler_for_controller_exec(a);
            self.adv(5);
        }
    }

    /// `static void Cmd_jumpifnotfirstturn(void)` (battle_script_commands.c:6760)
    pub fn cmd_jumpifnotfirstturn(&mut self) {
        let fail_jump = self.iw(1);
        let a = self.get(self.battler_attacker()) as usize;
        if self.get(self.disable_structs(a).is_first_turn()) != 0 {
            self.adv(5);
        } else {
            self.set_instr(fail_jump);
        }
    }

    /// `static void Cmd_nop(void)` (battle_script_commands.c:6770)
    pub fn cmd_nop(&mut self) {
        self.adv(1);
    }

    /// `bool8 UproarWakeUpCheck(u8 battlerId)` (battle_script_commands.c:6775)
    pub fn uproar_wake_up_check(&mut self, battler_id: u8) -> bool {
        let n = self.get(self.battlers_count()) as usize;
        let mut i = 0;
        while i < n {
            if self.get(self.battle_mons(i).status2()) & STATUS2_UPROAR == 0 || self.get(self.battle_mons(battler_id as usize).ability()) as u32 == ABILITY_SOUNDPROOF {
                i += 1;
                continue;
            }

            self.set(self.battle_scripting().battler(), i as u8);

            let t = self.get(self.battler_target());
            if t == 0xFF {
                self.set(self.battler_target(), i as u8);
            } else if t as usize == i {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_CANT_SLEEP_UPROAR as u8);
            } else {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_UPROAR_KEPT_AWAKE as u8);
            }
            break;
        }

        i != n
    }

    /// `static void Cmd_jumpifcantmakeasleep(void)` (battle_script_commands.c:6802)
    pub fn cmd_jumpifcantmakeasleep(&mut self) {
        let jump_ptr = self.iw(1);
        let t = self.get(self.battler_target());

        if self.uproar_wake_up_check(t) {
            self.set_instr(jump_ptr);
        } else if self.get(self.battle_mons(t as usize).ability()) as u32 == ABILITY_INSOMNIA || self.get(self.battle_mons(t as usize).ability()) as u32 == ABILITY_VITAL_SPIRIT {
            let ab = self.get(self.battle_mons(t as usize).ability());
            self.set(self.last_used_ability(), ab);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_STAYED_AWAKE_USING as u8);
            self.set_instr(jump_ptr);
            let lua = self.get(self.last_used_ability());
            self.record_ability_battle(t, lua);
        } else {
            self.adv(5);
        }
    }

    /// `static void Cmd_stockpile(void)` (battle_script_commands.c:6824)
    pub fn cmd_stockpile(&mut self) {
        let a = self.get(self.battler_attacker()) as usize;
        let counter = self.disable_structs(a).stockpile_counter();
        if self.get(counter) == 3 {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_CANT_STOCKPILE as u8);
        } else {
            self.update(counter, |v| v.wrapping_add(1));
            // PREPARE_BYTE_NUMBER_BUFFER(gBattleTextBuff1, ...): text buffer
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_STOCKPILED as u8);
        }
        self.adv(1);
    }

    /// `static void Cmd_stockpiletobasedamage(void)` (battle_script_commands.c:6842)
    pub fn cmd_stockpiletobasedamage(&mut self) {
        let jump_ptr = self.iw(1);
        let a = self.get(self.battler_attacker());
        let counter = self.disable_structs(a as usize).stockpile_counter();
        if self.get(counter) == 0 {
            self.set_instr(jump_ptr);
        } else {
            if self.get(self.battle_communication(MISS_TYPE as usize)) as u32 != B_MSG_PROTECTED {
                let t = self.get(self.battler_target());
                let side = self.c2_side(t) as usize;
                let side_status = self.get(self.side_statuses(side));
                let cur = self.get(self.current_move());
                let atk = self.c2_mon_addr(a);
                let def = self.c2_mon_addr(t);
                let base = self.calculate_base_damage(atk, def, cur as u32, side_status, 0, 0, a, t);
                let a = self.get(self.battler_attacker()) as usize;
                let counter = self.disable_structs(a).stockpile_counter();
                let dmg = base.wrapping_mul(self.get(counter) as i32);
                self.set(self.battle_move_damage(), dmg);
                let c = self.get(counter);
                self.set(self.battle_scripting().anim_turn(), c);

                if self.get(self.protect_structs(a).helping_hand()) != 0 {
                    let d = self.get(self.battle_move_damage());
                    self.set(self.battle_move_damage(), d.wrapping_mul(15) / 10);
                }
            }

            let a = self.get(self.battler_attacker()) as usize;
            self.set(self.disable_structs(a).stockpile_counter(), 0);
            self.adv(5);
        }
    }

    /// `static void Cmd_stockpiletohpheal(void)` (battle_script_commands.c:6868)
    pub fn cmd_stockpiletohpheal(&mut self) {
        let jump_ptr = self.iw(1);
        let a = self.get(self.battler_attacker());
        let counter = self.disable_structs(a as usize).stockpile_counter();
        let m = self.battle_mons(a as usize);

        if self.get(counter) == 0 {
            self.set_instr(jump_ptr);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_SWALLOW_FAILED as u8);
        } else if self.get(m.max_hp()) == self.get(m.hp()) {
            self.set(counter, 0);
            self.set_instr(jump_ptr);
            self.set(self.battler_target(), a);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_SWALLOW_FULL_HP as u8);
        } else {
            let shift = 3 - self.get(counter) as i32;
            if !(0..32).contains(&shift) {
                self.unsupported("Cmd_stockpiletohpheal: a stockpile count above 3");
            }
            let mut dmg = self.get(m.max_hp()) as i32 / (1i32 << shift);
            self.set(self.battle_move_damage(), dmg);
            if dmg == 0 {
                dmg = 1;
                self.set(self.battle_move_damage(), dmg);
            }
            self.set(self.battle_move_damage(), dmg.wrapping_mul(-1));

            let c = self.get(counter);
            self.set(self.battle_scripting().anim_turn(), c);
            self.set(counter, 0);
            self.adv(5);
            self.set(self.battler_target(), a);
        }
    }

    /// `static void Cmd_negativedamage(void)` (battle_script_commands.c:6899)
    pub fn cmd_negativedamage(&mut self) {
        let dealt = self.get(self.hp_dealt());
        self.set(self.battle_move_damage(), (dealt / 2).wrapping_neg());
        if self.get(self.battle_move_damage()) == 0 {
            self.set(self.battle_move_damage(), -1);
        }
        self.adv(1);
    }

    /// `static u8 ChangeStatBuffs(s8 statValue, u8 statId, u8 flags, const u8 *BS_ptr)` (battle_script_commands.c:6911):
    /// `STAT_CHANGE_WORKED` (0) or `STAT_CHANGE_DIDNT_WORK` (1).
    pub fn change_stat_buffs(&mut self, stat_value: i8, stat_id: u8, flags: u8, bs_ptr: u32 /* u8 *BS_ptr (an address) */) -> u8 {
        const STAT_CHANGE_WORKED: u8 = 0;
        const STAT_CHANGE_DIDNT_WORK: u8 = 1;
        let mut stat_value = stat_value;
        let mut flags = flags;
        let mut certain = false;
        let mut not_protect_affected = false;

        if flags as u32 & MOVE_EFFECT_AFFECTS_USER != 0 {
            let a = self.get(self.battler_attacker());
            self.set(self.active_battler(), a);
        } else {
            let t = self.get(self.battler_target());
            self.set(self.active_battler(), t);
        }
        flags &= !(MOVE_EFFECT_AFFECTS_USER as u8);

        if flags as u32 & MOVE_EFFECT_CERTAIN != 0 {
            certain = true;
        }
        flags &= !(MOVE_EFFECT_CERTAIN as u8);

        if flags as u32 & STAT_CHANGE_NOT_PROTECT_AFFECTED != 0 {
            not_protect_affected = true;
        }
        flags &= !(STAT_CHANGE_NOT_PROTECT_AFFECTED as u8);

        // PREPARE_STAT_BUFFER(gBattleTextBuff1, statId): text buffer

        let ab = self.get(self.active_battler());
        let m = self.battle_mons(ab as usize);
        let cur = self.get(self.current_move()) as u32;

        if stat_value <= -1 {
            // Stat decrease.
            let side = self.c2_side(ab) as usize;
            if self.get(self.side_timers(side).mist_timer()) != 0 && !certain && cur != MOVE_CURSE {
                if flags as u32 == STAT_CHANGE_ALLOW_PTR {
                    if self.get(self.special_statuses(ab as usize).stat_lowered()) != 0 {
                        self.set_instr(bs_ptr);
                    } else {
                        self.battle_script_push(bs_ptr);
                        self.set(self.battle_scripting().battler(), ab);
                        let p = self.sym_addr("BattleScript_MistProtected");
                        self.set_instr(p);
                        self.set(self.special_statuses(ab as usize).stat_lowered(), 1);
                    }
                }
                return STAT_CHANGE_DIDNT_WORK;
            } else if cur != MOVE_CURSE && !not_protect_affected && self.jump_if_move_affected_by_protect(0) {
                let p = self.sym_addr("BattleScript_ButItFailed");
                self.set_instr(p);
                return STAT_CHANGE_DIDNT_WORK;
            } else if (self.get(m.ability()) as u32 == ABILITY_CLEAR_BODY || self.get(m.ability()) as u32 == ABILITY_WHITE_SMOKE) && !certain && cur != MOVE_CURSE {
                if flags as u32 == STAT_CHANGE_ALLOW_PTR {
                    if self.get(self.special_statuses(ab as usize).stat_lowered()) != 0 {
                        self.set_instr(bs_ptr);
                    } else {
                        self.battle_script_push(bs_ptr);
                        self.set(self.battle_scripting().battler(), ab);
                        let p = self.sym_addr("BattleScript_AbilityNoStatLoss");
                        self.set_instr(p);
                        let a = self.get(m.ability());
                        self.set(self.last_used_ability(), a);
                        self.record_ability_battle(ab, a);
                        self.set(self.special_statuses(ab as usize).stat_lowered(), 1);
                    }
                }
                return STAT_CHANGE_DIDNT_WORK;
            } else if self.get(m.ability()) as u32 == ABILITY_KEEN_EYE && !certain && stat_id as u32 == STAT_ACC {
                if flags as u32 == STAT_CHANGE_ALLOW_PTR {
                    self.battle_script_push(bs_ptr);
                    self.set(self.battle_scripting().battler(), ab);
                    let p = self.sym_addr("BattleScript_AbilityNoSpecificStatLoss");
                    self.set_instr(p);
                    let a = self.get(m.ability());
                    self.set(self.last_used_ability(), a);
                    self.record_ability_battle(ab, a);
                }
                return STAT_CHANGE_DIDNT_WORK;
            } else if self.get(m.ability()) as u32 == ABILITY_HYPER_CUTTER && !certain && stat_id as u32 == STAT_ATK {
                if flags as u32 == STAT_CHANGE_ALLOW_PTR {
                    self.battle_script_push(bs_ptr);
                    self.set(self.battle_scripting().battler(), ab);
                    let p = self.sym_addr("BattleScript_AbilityNoSpecificStatLoss");
                    self.set_instr(p);
                    let a = self.get(m.ability());
                    self.set(self.last_used_ability(), a);
                    self.record_ability_battle(ab, a);
                }
                return STAT_CHANGE_DIDNT_WORK;
            } else if self.get(m.ability()) as u32 == ABILITY_SHIELD_DUST && flags == 0 {
                return STAT_CHANGE_DIDNT_WORK;
            } else {
                // try to decrease
                stat_value = (-(((stat_value as i32) >> 4) & 7)) as i8;
                // gBattleTextBuff2 (STRINGID_STATHARSHLY / STRINGID_STATFELL): text buffer
                if self.get(m.stat_stages(stat_id as usize)) as i32 == MIN_STAT_STAGE as i32 {
                    self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_STAT_WONT_DECREASE as u8);
                } else {
                    // B_MSG_ATTACKER_STAT_FELL or B_MSG_DEFENDER_STAT_FELL
                    let v = (self.get(self.battler_target()) == ab) as u8;
                    self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), v);
                }
            }
        } else {
            // stat increase
            stat_value = (((stat_value as i32) >> 4) & 7) as i8;
            // gBattleTextBuff2 (STRINGID_STATSHARPLY / STRINGID_STATROSE): text buffer
            if self.get(m.stat_stages(stat_id as usize)) as i32 == MAX_STAT_STAGE as i32 {
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_STAT_WONT_INCREASE as u8);
            } else {
                // B_MSG_ATTACKER_STAT_ROSE or B_MSG_DEFENDER_STAT_ROSE
                let v = (self.get(self.battler_target()) == ab) as u8;
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), v);
            }
        }

        let stage = m.stat_stages(stat_id as usize);
        self.update(stage, |v| (v as i32 + stat_value as i32) as i8);
        if (self.get(stage) as i32) < MIN_STAT_STAGE as i32 {
            self.set(stage, MIN_STAT_STAGE as i8);
        }
        if self.get(stage) as i32 > MAX_STAT_STAGE as i32 {
            self.set(stage, MAX_STAT_STAGE as i8);
        }

        let chooser = self.get(self.battle_communication(MULTISTRING_CHOOSER as usize)) as u32;
        if chooser == B_MSG_STAT_WONT_INCREASE && flags as u32 & STAT_CHANGE_ALLOW_PTR != 0 {
            self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
        }
        let chooser = self.get(self.battle_communication(MULTISTRING_CHOOSER as usize)) as u32;
        if chooser == B_MSG_STAT_WONT_INCREASE && flags as u32 & STAT_CHANGE_ALLOW_PTR == 0 {
            return STAT_CHANGE_DIDNT_WORK;
        }

        STAT_CHANGE_WORKED
    }

    /// `static void Cmd_statbuffchange(void)` (battle_script_commands.c:7074)
    pub fn cmd_statbuffchange(&mut self) {
        let jump_ptr = self.iw(2);
        let sc = self.get(self.battle_scripting().stat_changer());
        let flags = self.ib(1);
        if self.change_stat_buffs((sc & 0xF0) as i8, sc & 0xF, flags, jump_ptr) == 0 {
            self.adv(6);
        }
    }

    /// `static void Cmd_normalisebuffs(void)` (battle_script_commands.c:7082): Haze.
    pub fn cmd_normalisebuffs(&mut self) {
        let n = self.get(self.battlers_count()) as usize;
        for i in 0..n {
            for j in 0..NUM_BATTLE_STATS as usize {
                self.set(self.battle_mons(i).stat_stages(j), DEFAULT_STAT_STAGE as i8);
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_setbide(void)` (battle_script_commands.c:7095)
    pub fn cmd_setbide(&mut self) {
        let a = self.get(self.battler_attacker()) as usize;
        self.update(self.battle_mons(a).status2(), |v| v | STATUS2_MULTIPLETURNS);
        let cur = self.get(self.current_move());
        self.set(self.locked_moves(a), cur);
        self.set(self.taken_dmg(a), 0);
        self.update(self.battle_mons(a).status2(), |v| v | ((2 << 8) & STATUS2_BIDE)); // STATUS2_BIDE_TURN(2)
        self.adv(1);
    }
}

/// `LEVEL_UP_BANNER_START`, `LEVEL_UP_BANNER_END` (battle_script_commands.c).
const LEVEL_UP_BANNER_START: u16 = 416;
const LEVEL_UP_BANNER_END: u16 = 512;
