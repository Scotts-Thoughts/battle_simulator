//! Ported from the decomp: `battle_script_commands.c` from `Cmd_confuseifrepeatingattackends`
//! (line 7105) to the end (see each function's C name).
//!
//! Text buffers (`PREPARE_*_BUFFER`, `gBattleTextBuff*`) are left out (the checker masks them);
//! display work is left out with a `// display` comment. Catching (`Cmd_handleballthrow` and the
//! commands after a catch) hands the battle over.
//!
//! FireRed's differences (`self.firered()`) are inline, from its `battle_script_commands.c`;
//! `Cmd_trainerslideout` is Emerald's only (FireRed's table has `Cmd_stpvarinc` at 0xF8 instead,
//! and the table is read from the ROM).

#![allow(clippy::all)]

use crate::prelude::*;

/// `MIMIC_FORBIDDEN_END` (battle_script_commands.c).
const MIMIC_FORBIDDEN_END: u16 = 0xFFFE;
/// `METRONOME_FORBIDDEN_END`.
const METRONOME_FORBIDDEN_END: u16 = 0xFFFF;
/// `ASSIST_FORBIDDEN_END`.
const ASSIST_FORBIDDEN_END: u16 = 0xFFFF;
/// `MAX_MONEY` (money.c).
const MAX_MONEY: u32 = 999_999;
/// `sizeof(struct MovePpInfo)`: `u16 moves[4]; u8 pp[4]; u8 ppBonuses;` and a pad byte.
const MOVE_PP_INFO_SIZE: usize = 14;

impl<'e> Battle<'e> {
    // --- Helpers (macros of the C) ---------------------------------------------------------------

    #[inline]
    fn c3_atk(&self) -> u8 {
        self.get(self.battler_attacker())
    }

    #[inline]
    fn c3_tgt(&self) -> u8 {
        self.get(self.battler_target())
    }

    /// `gBattlescriptCurrInstr = T1_READ_PTR(gBattlescriptCurrInstr + off)`.
    #[inline]
    fn c3_jump(&mut self, off: u32) {
        let a = self.iw(off);
        self.set_instr(a);
    }

    /// `gBattlescriptCurrInstr = <battle script symbol>`.
    #[inline]
    fn c3_goto(&mut self, script: &str) {
        let a = self.sym_addr(script);
        self.set_instr(a);
    }

    /// `IS_BATTLER_OF_TYPE(battler, type)`.
    fn c3_is_of_type(&self, b: u8, t: u8) -> bool {
        let m = self.battle_mons(b as usize);
        self.get(m.type1()) == t || self.get(m.type2()) == t
    }

    /// `SET_BATTLER_TYPE(battler, type)`.
    fn c3_set_type(&mut self, b: u8, t: u8) {
        let m = self.battle_mons(b as usize);
        self.set(m.type1(), t);
        self.set(m.type2(), t);
    }

    /// `GET_BATTLER_SIDE(battler)`: `GetBattlerPosition(battler) & BIT_SIDE`.
    fn c3_side_macro(&mut self, b: u8) -> u8 {
        self.get_battler_position(b) & BIT_SIDE as u8
    }

    /// `WEATHER_HAS_EFFECT`.
    fn c3_weather_has_effect(&mut self) -> bool {
        self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
            && self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0
    }

    fn c3_or_status2(&mut self, b: u8, v: u32) {
        let f = self.battle_mons(b as usize).status2();
        self.update(f, |x| x | v);
    }

    fn c3_and_status2(&mut self, b: u8, v: u32) {
        let f = self.battle_mons(b as usize).status2();
        self.update(f, |x| x & v);
    }

    fn c3_or_status3(&mut self, b: u8, v: u32) {
        let f = self.statuses3(b as usize);
        self.update(f, |x| x | v);
    }

    fn c3_and_status3(&mut self, b: u8, v: u32) {
        let f = self.statuses3(b as usize);
        self.update(f, |x| x & v);
    }

    fn c3_or_result(&mut self, v: u32) {
        let f = self.move_result_flags();
        self.update(f, |x| x | v as u8);
    }

    fn c3_or_hit_marker(&mut self, v: u32) {
        let f = self.hit_marker();
        self.update(f, |x| x | v);
    }

    fn c3_and_hit_marker(&mut self, v: u32) {
        let f = self.hit_marker();
        self.update(f, |x| x & v);
    }

    fn c3_multistring(&mut self, v: u32) {
        self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), v as u8);
    }

    /// `gAbsentBattlerFlags & gBitTable[b]`.
    fn c3_absent(&self, b: u8) -> bool {
        self.get(self.absent_battler_flags()) as u32 & (1u32 << b) != 0
    }

    /// `gBattleScriptsForMoveEffects[gBattleMoves[move].effect]`.
    fn c3_move_effect_script(&self, mv: u16) -> u32 {
        let effect = self.get(self.battle_moves(mv as usize).effect()) as u32;
        let table = self.sym_addr("gBattleScriptsForMoveEffects");
        self.r32(table + effect * 4)
    }

    /// `sMovesForbiddenToCopy[i]`.
    fn c3_forbidden(&self, i: i32) -> u16 {
        let a = self.sym_addr_in("sMovesForbiddenToCopy", "battle_script_commands.o");
        self.r16(a.wrapping_add((i as u32).wrapping_mul(2)))
    }

    /// `gPlayerParty` or `gEnemyParty`, and the size of a `struct Pokemon`.
    fn c3_party(&self, player: bool) -> (u32, u32) {
        let base = if player { self.player_party(0).addr } else { self.enemy_party(0).addr };
        (base, Pokemon::sizeof(self.l))
    }

    /// `SetMonData(mon, field, &value)` for a `u16` local.
    fn c3_set_mon_data_u16(&mut self, mon: u32, field: u32, value: u16) {
        let p = self.tmp_u16(value);
        self.set_mon_data(mon, field as i32, p);
    }

    /// `AddMoney(&gSaveBlock1Ptr->money, toAdd)` (money.c, with `GetMoney`/`SetMoney`: the money
    /// is kept xored with `gSaveBlock2Ptr->encryptionKey`).
    fn c3_add_money(&mut self, to_add: u32) {
        // SaveBlock1.money and SaveBlock2.encryptionKey (include/global.h of each decomp)
        let (money_off, key_off) = if self.emerald() { (0x490, 0xAC) } else { (0x290, 0xF20) };
        let money_ptr = self.get(self.save_block1_ptr()) + money_off;
        let key_ptr = self.get(self.save_block2_ptr()) + key_off;
        let get_money = |b: &Battle| b.r32(money_ptr) ^ b.r32(key_ptr);
        let mut to_set = get_money(self);
        if to_set.wrapping_add(to_add) > MAX_MONEY {
            to_set = MAX_MONEY;
        } else {
            to_set = to_set.wrapping_add(to_add);
            if to_set < get_money(self) {
                to_set = MAX_MONEY;
            }
        }
        let key = self.r32(key_ptr);
        self.w32(money_ptr, key ^ to_set);
    }

    // --- The commands ----------------------------------------------------------------------------

    /// `static void Cmd_confuseifrepeatingattackends(void)` (battle_script_commands.c:7105)
    pub fn cmd_confuseifrepeatingattackends(&mut self) {
        let a = self.c3_atk();
        if self.get(self.battle_mons(a as usize).status2()) & STATUS2_LOCK_CONFUSE == 0 {
            self.set(self.battle_communication(MOVE_EFFECT_BYTE as usize), (MOVE_EFFECT_THRASH | MOVE_EFFECT_AFFECTS_USER) as u8);
        }
        self.adv(1);
    }

    /// `static void Cmd_setmultihitcounter(void)` (battle_script_commands.c:7113)
    pub fn cmd_setmultihitcounter(&mut self) {
        if self.ib(1) != 0 {
            let v = self.ib(1);
            self.set(self.multi_hit_counter(), v);
        } else {
            let r = self.random("Cmd_setmultihitcounter") & 3;
            self.set(self.multi_hit_counter(), r as u8);
            if self.get(self.multi_hit_counter()) > 1 {
                let r = (self.random("Cmd_setmultihitcounter") & 3) + 2;
                self.set(self.multi_hit_counter(), r as u8);
            } else {
                self.update(self.multi_hit_counter(), |x| x.wrapping_add(2));
            }
        }
        self.adv(2);
    }

    /// `static void Cmd_initmultihitstring(void)` (battle_script_commands.c:7131)
    pub fn cmd_initmultihitstring(&mut self) {
        // PREPARE_BYTE_NUMBER_BUFFER(gBattleScripting.multihitString, 1, 0): the string lives in
        // gBattleScripting, so it is written.
        let a = self.battle_scripting().multihit_string(0).addr;
        self.w8(a, B_BUFF_PLACEHOLDER_BEGIN as u8);
        self.w8(a + 1, B_BUFF_NUMBER as u8);
        self.w8(a + 2, 1);
        self.w8(a + 3, 1);
        self.w8(a + 4, 0);
        self.w8(a + 5, B_BUFF_EOS as u8);
        self.adv(1);
    }

    /// `static bool8 TryDoForceSwitchOut(void)` (battle_script_commands.c:7138)
    pub fn try_do_force_switch_out(&mut self) -> bool {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let al = self.get(self.battle_mons(a as usize).level()) as i32;
        let tl = self.get(self.battle_mons(t as usize).level()) as i32;
        if al >= tl {
            let pi = self.get(self.battler_party_indexes(t as usize));
            self.set(self.battle_struct().battler_party_indexes(t as usize), pi as u8);
        } else {
            let random = (self.random("TryDoForceSwitchOut") & 0xFF) as i32;
            if (((random * (al + tl)) >> 8) + 1) as u32 <= (tl / 4) as u32 {
                self.c3_jump(1);
                return false;
            }
            let pi = self.get(self.battler_party_indexes(t as usize));
            self.set(self.battle_struct().battler_party_indexes(t as usize), pi as u8);
        }
        self.c3_goto("BattleScript_SuccessForceOut");
        true
    }

    /// `MON_CAN_BATTLE(mon)` (FireRed's battle_script_commands.c).
    fn c3_mon_can_battle(&mut self, mon: u32) -> bool {
        self.get_mon_data(mon, MON_DATA_SPECIES) != 0 && self.get_mon_data(mon, MON_DATA_IS_EGG) != 1 && self.get_mon_data(mon, MON_DATA_HP) != 0
    }

    /// FireRed's `Cmd_forcerandomswitch` (battle_script_commands.c:6909): the slot write and the
    /// party order update only when the switch happens.
    fn c3_forcerandomswitch_fr(&mut self) {
        let flags = self.get(self.battle_type_flags());
        if flags & BATTLE_TYPE_TRAINER != 0 {
            let mut i: u8;
            let mut valid: u8;
            let t = self.c3_tgt();
            let player = self.get_battler_side(t) == B_SIDE_PLAYER as u8;
            let (party, msize) = self.c3_party(player);
            let mon = |i: u8| party.wrapping_add(i as u32 * msize);

            if flags & BATTLE_TYPE_MULTI != 0 {
                self.unsupported("Cmd_forcerandomswitch in a multi battle");
            } else {
                valid = 0;
                i = 0;
                while (i as u32) < PARTY_SIZE {
                    if self.get_mon_data(mon(i), MON_DATA_SPECIES) != SPECIES_NONE
                        && self.get_mon_data(mon(i), MON_DATA_IS_EGG) == 0
                        && self.get_mon_data(mon(i), MON_DATA_HP) != 0
                    {
                        valid = valid.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
            }

            // Fails if there's only 1 mon left in single battle or there's less than 3 left in
            // non-multi double battle.
            if (valid < 2 && flags & (BATTLE_TYPE_DOUBLE | BATTLE_TYPE_MULTI) != BATTLE_TYPE_DOUBLE)
                || (valid < 3 && flags & BATTLE_TYPE_DOUBLE != 0 && flags & BATTLE_TYPE_MULTI == 0)
            {
                self.c3_jump(1);
            } else if self.try_do_force_switch_out() {
                let t = self.c3_tgt();
                if flags & BATTLE_TYPE_DOUBLE != 0 {
                    loop {
                        i = (self.random("Cmd_forcerandomswitch") as u32 % PARTY_SIZE) as u8;
                        let excluded = i == self.get(self.battler_party_indexes(t as usize)) as u8
                            || i == self.get(self.battler_party_indexes((t ^ BIT_FLANK as u8) as usize)) as u8;
                        if !(excluded || !self.c3_mon_can_battle(mon(i))) {
                            break;
                        }
                    }
                } else {
                    loop {
                        i = (self.random("Cmd_forcerandomswitch") as u32 % PARTY_SIZE) as u8;
                        let excluded = i == self.get(self.battler_party_indexes(t as usize)) as u8;
                        if !(excluded || !self.c3_mon_can_battle(mon(i))) {
                            break;
                        }
                    }
                }
                self.set(self.battle_struct().mon_to_switch_into_id(t as usize), i);
                if !self.is_multi_battle() {
                    // UpdatePartyOwnerOnSwitch_NonMulti
                    self.switch_party_order(t);
                }
                self.switch_party_order_link_multi(t, i, 0);
                self.switch_party_order_link_multi(t ^ BIT_FLANK as u8, i, 1);
            }
        } else {
            self.try_do_force_switch_out();
        }
    }

    /// `static void Cmd_forcerandomswitch(void)` (battle_script_commands.c:7159)
    pub fn cmd_forcerandomswitch(&mut self) {
        if self.firered() {
            return self.c3_forcerandomswitch_fr();
        }
        let flags = self.get(self.battle_type_flags());
        let t = self.c3_tgt();
        let mut i: i32;
        let battler1_party_id: i32;
        let battler2_party_id: i32;
        let first_mon_id: i32;
        let last_mon_id: i32;
        let mons_count: i32;
        let mut valid_mons: i32 = 0;
        let min_needed: i32;

        if flags & BATTLE_TYPE_TRAINER != 0 {
            let player = self.get_battler_side(t) == B_SIDE_PLAYER as u8;
            let (party, msize) = self.c3_party(player);
            let partner = (t ^ BIT_FLANK as u8) as usize;

            if (flags & BATTLE_TYPE_BATTLE_TOWER != 0 && flags & BATTLE_TYPE_LINK != 0)
                || (flags & BATTLE_TYPE_BATTLE_TOWER != 0 && flags & emerald::BATTLE_TYPE_RECORDED_LINK != 0)
                || (flags & emerald::BATTLE_TYPE_INGAME_PARTNER != 0)
            {
                if (t & BIT_FLANK as u8) != B_FLANK_LEFT as u8 {
                    first_mon_id = PARTY_SIZE as i32 / 2;
                    last_mon_id = PARTY_SIZE as i32;
                } else {
                    first_mon_id = 0;
                    last_mon_id = PARTY_SIZE as i32 / 2;
                }
                mons_count = PARTY_SIZE as i32 / 2;
                min_needed = 1;
                battler2_party_id = self.get(self.battler_party_indexes(t as usize)) as i32;
                battler1_party_id = self.get(self.battler_party_indexes(partner)) as i32;
            } else if (flags & BATTLE_TYPE_MULTI != 0 && flags & BATTLE_TYPE_LINK != 0)
                || (flags & BATTLE_TYPE_MULTI != 0 && flags & emerald::BATTLE_TYPE_RECORDED_LINK != 0)
            {
                self.unsupported("Cmd_forcerandomswitch in a link multi battle");
            } else if flags & emerald::BATTLE_TYPE_TWO_OPPONENTS != 0 {
                if self.get_battler_side(t) == B_SIDE_PLAYER as u8 {
                    first_mon_id = 0;
                    last_mon_id = PARTY_SIZE as i32;
                    mons_count = PARTY_SIZE as i32;
                    min_needed = 2;
                } else {
                    if (t & BIT_FLANK as u8) != B_FLANK_LEFT as u8 {
                        first_mon_id = PARTY_SIZE as i32 / 2;
                        last_mon_id = PARTY_SIZE as i32;
                    } else {
                        first_mon_id = 0;
                        last_mon_id = PARTY_SIZE as i32 / 2;
                    }
                    mons_count = PARTY_SIZE as i32 / 2;
                    min_needed = 1;
                }
                battler2_party_id = self.get(self.battler_party_indexes(t as usize)) as i32;
                battler1_party_id = self.get(self.battler_party_indexes(partner)) as i32;
            } else if flags & BATTLE_TYPE_DOUBLE != 0 {
                first_mon_id = 0;
                last_mon_id = PARTY_SIZE as i32;
                mons_count = PARTY_SIZE as i32;
                min_needed = 2;
                battler2_party_id = self.get(self.battler_party_indexes(t as usize)) as i32;
                battler1_party_id = self.get(self.battler_party_indexes(partner)) as i32;
            } else {
                first_mon_id = 0;
                last_mon_id = PARTY_SIZE as i32;
                mons_count = PARTY_SIZE as i32;
                min_needed = 1;
                battler2_party_id = self.get(self.battler_party_indexes(t as usize)) as i32;
                battler1_party_id = self.get(self.battler_party_indexes(t as usize)) as i32;
            }

            let mon = |i: i32| party.wrapping_add((i as u32).wrapping_mul(msize));
            i = first_mon_id;
            while i < last_mon_id {
                if self.get_mon_data(mon(i), MON_DATA_SPECIES) != SPECIES_NONE
                    && self.get_mon_data(mon(i), MON_DATA_IS_EGG) == 0
                    && self.get_mon_data(mon(i), MON_DATA_HP) != 0
                {
                    valid_mons += 1;
                }
                i += 1;
            }

            if valid_mons <= min_needed {
                self.c3_jump(1);
            } else {
                if self.try_do_force_switch_out() {
                    loop {
                        loop {
                            i = (self.random("Cmd_forcerandomswitch") as i32) % mons_count;
                            i += first_mon_id;
                            if !(i == battler2_party_id || i == battler1_party_id) {
                                break;
                            }
                        }
                        if !(self.get_mon_data(mon(i), MON_DATA_SPECIES) == SPECIES_NONE
                            || self.get_mon_data(mon(i), MON_DATA_IS_EGG) == 1
                            || self.get_mon_data(mon(i), MON_DATA_HP) == 0)
                        {
                            break;
                        }
                    }
                }
                self.set(self.battle_struct().mon_to_switch_into_id(t as usize), i as u8);

                if !self.is_multi_battle() {
                    self.switch_party_order(t);
                }

                if (flags & BATTLE_TYPE_LINK != 0 && flags & BATTLE_TYPE_BATTLE_TOWER != 0)
                    || (flags & BATTLE_TYPE_LINK != 0 && flags & BATTLE_TYPE_MULTI != 0)
                    || (flags & emerald::BATTLE_TYPE_RECORDED_LINK != 0 && flags & BATTLE_TYPE_BATTLE_TOWER != 0)
                    || (flags & emerald::BATTLE_TYPE_RECORDED_LINK != 0 && flags & BATTLE_TYPE_MULTI != 0)
                {
                    self.switch_party_order_link_multi(t, i as u8, 0);
                    self.switch_party_order_link_multi(t ^ BIT_FLANK as u8, i as u8, 1);
                }

                if flags & emerald::BATTLE_TYPE_INGAME_PARTNER != 0 {
                    self.switch_party_order_in_game_multi(t, i as u8);
                }
            }
        } else {
            self.try_do_force_switch_out();
        }
    }

    /// Conversion's type for a move slot (`TYPE_MYSTERY` is Ghost or Normal by the user's type).
    fn c3_conversion_type(&self, a: u8, slot: usize) -> u8 {
        let mv = self.get(self.battle_mons(a as usize).moves(slot));
        let mut move_type = self.get(self.battle_moves(mv as usize).type_());
        if move_type == TYPE_MYSTERY as u8 {
            if self.c3_is_of_type(a, TYPE_GHOST as u8) {
                move_type = TYPE_GHOST as u8;
            } else {
                move_type = TYPE_NORMAL as u8;
            }
        }
        move_type
    }

    /// `static void Cmd_tryconversiontypechange(void)` (battle_script_commands.c:7317)
    pub fn cmd_tryconversiontypechange(&mut self) {
        let a = self.c3_atk();
        let mut valid_moves: u8 = 0;
        let mut move_checked: u8;
        let mut move_type: u8;

        while valid_moves < MAX_MON_MOVES as u8 {
            if self.get(self.battle_mons(a as usize).moves(valid_moves as usize)) == MOVE_NONE as u16 {
                break;
            }
            valid_moves += 1;
        }

        move_checked = 0;
        while move_checked < valid_moves {
            move_type = self.c3_conversion_type(a, move_checked as usize);
            let m = self.battle_mons(a as usize);
            if move_type != self.get(m.type1()) && move_type != self.get(m.type2()) {
                break;
            }
            move_checked += 1;
        }

        if move_checked == valid_moves {
            self.c3_jump(1);
        } else {
            loop {
                loop {
                    // MOD(Random(), MAX_MON_MOVES)
                    move_checked = (self.random("Cmd_tryconversiontypechange") & 3) as u8;
                    if move_checked < valid_moves {
                        break;
                    }
                }
                move_type = self.c3_conversion_type(a, move_checked as usize);
                let m = self.battle_mons(a as usize);
                if !(move_type == self.get(m.type1()) || move_type == self.get(m.type2())) {
                    break;
                }
            }
            self.c3_set_type(a, move_type);
            // PREPARE_TYPE_BUFFER: text
            self.adv(5);
        }
    }

    /// `static void Cmd_givepaydaymoney(void)` (battle_script_commands.c:7378)
    pub fn cmd_givepaydaymoney(&mut self) {
        // FireRed has no recorded battles.
        let recorded = if self.emerald() { emerald::BATTLE_TYPE_RECORDED_LINK } else { 0 };
        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LINK | recorded) == 0 && self.get(self.payday_money()) != 0 {
            let bonus_money = (self.get(self.payday_money()) as u32).wrapping_mul(self.get(self.battle_struct().money_multiplier()) as u32);
            self.c3_add_money(bonus_money);
            // PREPARE_HWORD_NUMBER_BUFFER: text
            let next = self.instr() + 1;
            self.battle_script_push(next);
            self.c3_goto("BattleScript_PrintPayDayMoneyString");
        } else {
            self.adv(1);
        }
    }

    /// `static void Cmd_setlightscreen(void)` (battle_script_commands.c:7396)
    pub fn cmd_setlightscreen(&mut self) {
        let a = self.c3_atk();
        let side = self.c3_side_macro(a) as usize;
        if self.get(self.side_statuses(side)) as u32 & SIDE_STATUS_LIGHTSCREEN != 0 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.c3_multistring(B_MSG_SIDE_STATUS_FAILED);
        } else {
            let side = self.c3_side_macro(a) as usize;
            self.update(self.side_statuses(side), |x| x | SIDE_STATUS_LIGHTSCREEN as u16);
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).lightscreen_timer(), 5);
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).lightscreen_battler_id(), a);

            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && self.count_alive_mons_in_battle(BATTLE_ALIVE_ATK_SIDE as u8) == 2 {
                self.c3_multistring(B_MSG_SET_LIGHTSCREEN_DOUBLE);
            } else {
                self.c3_multistring(B_MSG_SET_LIGHTSCREEN_SINGLE);
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_tryKO(void)` (battle_script_commands.c:7418)
    pub fn cmd_try_ko(&mut self) {
        let t = self.c3_tgt();
        let a = self.c3_atk();
        let hold_effect: u8;
        let param: u8;
        let item = self.get(self.battle_mons(t as usize).item());
        if item == ITEM_ENIGMA_BERRY as u16 {
            hold_effect = self.get(self.enigma_berries(t as usize).hold_effect());
            param = self.get(self.enigma_berries(t as usize).hold_effect_param());
        } else {
            hold_effect = self.item_id_get_hold_effect(item);
            let item = self.get(self.battle_mons(t as usize).item());
            param = self.item_id_get_hold_effect_param(item);
        }

        self.set(self.potential_item_effect_battler(), t);

        if hold_effect == HOLD_EFFECT_FOCUS_BAND as u8 && (self.random("Cmd_tryKO") % 100) < param as u16 {
            self.record_item_effect_battle(t, HOLD_EFFECT_FOCUS_BAND as u8);
            self.set(self.special_statuses(t as usize).focus_banded(), 1);
        }

        if self.get(self.battle_mons(t as usize).ability()) == ABILITY_STURDY as u8 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.set(self.last_used_ability(), ABILITY_STURDY as u8);
            self.c3_goto("BattleScript_SturdyPreventsOHKO");
            self.record_ability_battle(t, ABILITY_STURDY as u8);
        } else {
            let mut chance: u16;
            let level = |b: &Battle, x: u8| b.get(b.battle_mons(x as usize).level()) as i32;
            let cur = self.get(self.current_move());
            if self.get(self.statuses3(t as usize)) & STATUS3_ALWAYS_HITS == 0 {
                chance = (self.get(self.battle_moves(cur as usize).accuracy()) as i32 + (level(self, a) - level(self, t))) as u16;
                if (self.random("Cmd_tryKO") % 100) as i32 + 1 < chance as i32 && level(self, a) >= level(self, t) {
                    chance = 1;
                } else {
                    chance = 0;
                }
            } else if self.get(self.disable_structs(t as usize).battler_with_sure_hit()) == a && level(self, a) >= level(self, t) {
                chance = 1;
            } else {
                chance = (self.get(self.battle_moves(cur as usize).accuracy()) as i32 + (level(self, a) - level(self, t))) as u16;
                if (self.random("Cmd_tryKO") % 100) as i32 + 1 < chance as i32 && level(self, a) >= level(self, t) {
                    chance = 1;
                } else {
                    chance = 0;
                }
            }
            if chance != 0 {
                if self.get(self.protect_structs(t as usize).endured()) != 0 {
                    let hp = self.get(self.battle_mons(t as usize).hp()) as i32;
                    self.set(self.battle_move_damage(), hp - 1);
                    self.c3_or_result(MOVE_RESULT_FOE_ENDURED);
                } else if self.get(self.special_statuses(t as usize).focus_banded()) != 0 {
                    let hp = self.get(self.battle_mons(t as usize).hp()) as i32;
                    self.set(self.battle_move_damage(), hp - 1);
                    self.c3_or_result(MOVE_RESULT_FOE_HUNG_ON);
                    let item = self.get(self.battle_mons(t as usize).item());
                    self.set(self.last_used_item(), item);
                } else {
                    let hp = self.get(self.battle_mons(t as usize).hp()) as i32;
                    self.set(self.battle_move_damage(), hp);
                    self.c3_or_result(MOVE_RESULT_ONE_HIT_KO);
                }
                self.adv(5);
            } else {
                self.c3_or_result(MOVE_RESULT_MISSED);
                if level(self, a) >= level(self, t) {
                    self.c3_multistring(B_MSG_KO_MISS);
                } else {
                    self.c3_multistring(B_MSG_KO_UNAFFECTED);
                }
                self.c3_jump(1);
            }
        }
    }

    /// `static void Cmd_damagetohalftargethp(void)` (battle_script_commands.c:7505)
    pub fn cmd_damagetohalftargethp(&mut self) {
        let t = self.c3_tgt();
        let hp = self.get(self.battle_mons(t as usize).hp()) as i32;
        self.set(self.battle_move_damage(), hp / 2);
        if self.get(self.battle_move_damage()) == 0 {
            self.set(self.battle_move_damage(), 1);
        }
        self.adv(1);
    }

    /// `static void Cmd_setsandstorm(void)` (battle_script_commands.c:7514)
    pub fn cmd_setsandstorm(&mut self) {
        if self.get(self.battle_weather()) as u32 & B_WEATHER_SANDSTORM != 0 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.c3_multistring(B_MSG_WEATHER_FAILED);
        } else {
            self.set(self.battle_weather(), B_WEATHER_SANDSTORM_TEMPORARY as u16);
            self.c3_multistring(B_MSG_STARTED_SANDSTORM);
            self.set(self.wish_future_knock().weather_duration(), 5);
        }
        self.adv(1);
    }

    /// `static void Cmd_weatherdamage(void)` (battle_script_commands.c:7530)
    pub fn cmd_weatherdamage(&mut self) {
        let a = self.c3_atk();
        let m = self.battle_mons(a as usize);
        if self.firered() {
            // IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE: the Marowak ghost takes no weather damage.
            let flags = self.get(self.battle_type_flags());
            if flags & firered::BATTLE_TYPE_GHOST != 0
                && flags & firered::BATTLE_TYPE_GHOST_UNVEILED == 0
                && self.get_battler_side(a) == B_SIDE_OPPONENT as u8
            {
                self.set(self.battle_move_damage(), 0);
                self.adv(1);
                return;
            }
        }
        if self.c3_weather_has_effect() {
            if self.get(self.battle_weather()) as u32 & B_WEATHER_SANDSTORM != 0 {
                let (t1, t2) = (self.get(m.type1()) as u32, self.get(m.type2()) as u32);
                if t1 != TYPE_ROCK
                    && t1 != TYPE_STEEL
                    && t1 != TYPE_GROUND
                    && t2 != TYPE_ROCK
                    && t2 != TYPE_STEEL
                    && t2 != TYPE_GROUND
                    && self.get(m.ability()) as u32 != ABILITY_SAND_VEIL
                    && self.get(self.statuses3(a as usize)) & STATUS3_UNDERGROUND == 0
                    && self.get(self.statuses3(a as usize)) & STATUS3_UNDERWATER == 0
                {
                    self.set(self.battle_move_damage(), (self.get(m.max_hp()) / 16) as i32);
                    if self.get(self.battle_move_damage()) == 0 {
                        self.set(self.battle_move_damage(), 1);
                    }
                } else {
                    self.set(self.battle_move_damage(), 0);
                }
            }
            if self.get(self.battle_weather()) as u32 & B_WEATHER_HAIL != 0 {
                if !self.c3_is_of_type(a, TYPE_ICE as u8)
                    && self.get(self.statuses3(a as usize)) & STATUS3_UNDERGROUND == 0
                    && self.get(self.statuses3(a as usize)) & STATUS3_UNDERWATER == 0
                {
                    self.set(self.battle_move_damage(), (self.get(m.max_hp()) / 16) as i32);
                    if self.get(self.battle_move_damage()) == 0 {
                        self.set(self.battle_move_damage(), 1);
                    }
                } else {
                    self.set(self.battle_move_damage(), 0);
                }
            }
        } else {
            self.set(self.battle_move_damage(), 0);
        }

        if self.c3_absent(a) {
            self.set(self.battle_move_damage(), 0);
        }
        self.adv(1);
    }

    /// `static void Cmd_tryinfatuating(void)` (battle_script_commands.c:7582)
    pub fn cmd_tryinfatuating(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let mon_of = |b: &mut Battle, x: u8| {
            let pi = b.get(b.battler_party_indexes(x as usize)) as usize;
            if b.get_battler_side(x) == B_SIDE_PLAYER as u8 { b.player_party(pi).addr } else { b.enemy_party(pi).addr }
        };
        let mon_attacker = mon_of(self, a);
        let mon_target = mon_of(self, t);

        let species_attacker = self.get_mon_data(mon_attacker, MON_DATA_SPECIES) as u16;
        let personality_attacker = self.get_mon_data(mon_attacker, MON_DATA_PERSONALITY);
        let species_target = self.get_mon_data(mon_target, MON_DATA_SPECIES) as u16;
        let personality_target = self.get_mon_data(mon_target, MON_DATA_PERSONALITY);

        if self.get(self.battle_mons(t as usize).ability()) == ABILITY_OBLIVIOUS as u8 {
            self.c3_goto("BattleScript_ObliviousPreventsAttraction");
            self.set(self.last_used_ability(), ABILITY_OBLIVIOUS as u8);
            self.record_ability_battle(t, ABILITY_OBLIVIOUS as u8);
        } else {
            let fail = self.get_gender_from_species_and_personality(species_attacker, personality_attacker)
                == self.get_gender_from_species_and_personality(species_target, personality_target)
                || self.get(self.battle_mons(t as usize).status2()) & STATUS2_INFATUATION != 0
                || self.get_gender_from_species_and_personality(species_attacker, personality_attacker) == MON_GENDERLESS as u8
                || self.get_gender_from_species_and_personality(species_target, personality_target) == MON_GENDERLESS as u8;
            if fail {
                self.c3_jump(1);
            } else {
                // STATUS2_INFATUATED_WITH(gBattlerAttacker)
                self.c3_or_status2(t, (1u32 << a) << 16);
                self.adv(5);
            }
        }
    }

    /// `static void Cmd_updatestatusicon(void)` (battle_script_commands.c:7627)
    pub fn cmd_updatestatusicon(&mut self) {
        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }

        if self.firered() && self.ib(1) == BS_PLAYER2 as u8 {
            // FireRed (the Poké Flute): every battler that is not absent. The loop starts at
            // gBattleControllerExecFlags, 0 here.
            let start = self.get(self.battle_controller_exec_flags()) as u8;
            self.set(self.active_battler(), start);
            while self.get(self.active_battler()) < self.get(self.battlers_count()) {
                let b = self.get(self.active_battler());
                if !self.c3_absent(b) {
                    let m = self.battle_mons(b as usize);
                    let (s1, s2) = (self.get(m.status1()), self.get(m.status2()));
                    self.btl_controller_emit_status_icon_update(BUFFER_A as u8, s1, s2);
                    self.mark_battler_for_controller_exec(b);
                }
                self.set(self.active_battler(), b.wrapping_add(1));
            }
            self.adv(2);
            return;
        }

        if self.ib(1) != BS_ATTACKER_WITH_PARTNER as u8 {
            let case_id = self.ib(1);
            let b = self.get_battler_for_battle_script(case_id);
            self.set(self.active_battler(), b);
            let m = self.battle_mons(b as usize);
            let (s1, s2) = (self.get(m.status1()), self.get(m.status2()));
            self.btl_controller_emit_status_icon_update(BUFFER_A as u8, s1, s2);
            self.mark_battler_for_controller_exec(b);
            self.adv(2);
        } else {
            let a = self.c3_atk();
            self.set(self.active_battler(), a);
            if !self.c3_absent(a) {
                let m = self.battle_mons(a as usize);
                let (s1, s2) = (self.get(m.status1()), self.get(m.status2()));
                self.btl_controller_emit_status_icon_update(BUFFER_A as u8, s1, s2);
                self.mark_battler_for_controller_exec(a);
            }
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                let pos = self.get_battler_position(a);
                let b = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
                self.set(self.active_battler(), b);
                if !self.c3_absent(b) {
                    let m = self.battle_mons(b as usize);
                    let (s1, s2) = (self.get(m.status1()), self.get(m.status2()));
                    self.btl_controller_emit_status_icon_update(BUFFER_A as u8, s1, s2);
                    self.mark_battler_for_controller_exec(b);
                }
            }
            self.adv(2);
        }
    }

    /// `static void Cmd_setmist(void)` (battle_script_commands.c:7660)
    pub fn cmd_setmist(&mut self) {
        let a = self.c3_atk();
        let side = self.c3_side_macro(a) as usize;
        if self.get(self.side_timers(side).mist_timer()) != 0 {
            self.c3_or_result(MOVE_RESULT_FAILED);
            self.c3_multistring(B_MSG_MIST_FAILED);
        } else {
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).mist_timer(), 5);
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).mist_battler_id(), a);
            let side = self.c3_side_macro(a) as usize;
            self.update(self.side_statuses(side), |x| x | SIDE_STATUS_MIST as u16);
            self.c3_multistring(B_MSG_SET_MIST);
        }
        self.adv(1);
    }

    /// `static void Cmd_setfocusenergy(void)` (battle_script_commands.c:7677)
    pub fn cmd_setfocusenergy(&mut self) {
        let a = self.c3_atk();
        if self.get(self.battle_mons(a as usize).status2()) & STATUS2_FOCUS_ENERGY != 0 {
            self.c3_or_result(MOVE_RESULT_FAILED);
            self.c3_multistring(B_MSG_FOCUS_ENERGY_FAILED);
        } else {
            self.c3_or_status2(a, STATUS2_FOCUS_ENERGY);
            self.c3_multistring(B_MSG_GETTING_PUMPED);
        }
        self.adv(1);
    }

    /// `static void Cmd_transformdataexecution(void)` (battle_script_commands.c:7692)
    pub fn cmd_transformdataexecution(&mut self) {
        self.set(self.chosen_move(), MOVE_UNAVAILABLE as u16);
        self.adv(1);
        let a = self.c3_atk();
        let t = self.c3_tgt();
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_TRANSFORMED != 0 || self.get(self.statuses3(t as usize)) & STATUS3_SEMI_INVULNERABLE != 0 {
            self.c3_or_result(MOVE_RESULT_FAILED);
            self.c3_multistring(B_MSG_TRANSFORM_FAILED);
        } else {
            self.c3_or_status2(a, STATUS2_TRANSFORMED);
            let d = self.disable_structs(a as usize);
            self.set(d.disabled_move(), MOVE_NONE as u16);
            self.set(d.disable_timer(), 0);
            let p = self.get(self.battle_mons(t as usize).personality());
            self.set(d.transformed_mon_personality(), p);
            self.set(d.mimicked_moves(), 0);

            // PREPARE_SPECIES_BUFFER: text

            let atk_mon = self.battle_mons(a as usize).addr;
            let tgt_mon = self.battle_mons(t as usize).addr;
            // for (i = 0; i < offsetof(struct BattlePokemon, pp); i++)
            let pp_off = self.l.battle_pokemon.pp;
            for i in 0..pp_off {
                let v = self.r8(tgt_mon + i);
                self.w8(atk_mon + i, v);
            }

            for i in 0..MAX_MON_MOVES as usize {
                let mv = self.get(self.battle_mons(a as usize).moves(i));
                let pp = self.get(self.battle_moves(mv as usize).pp());
                if pp < 5 {
                    self.set(self.battle_mons(a as usize).pp(i), pp);
                } else {
                    self.set(self.battle_mons(a as usize).pp(i), 5);
                }
            }

            self.set(self.active_battler(), a);
            self.btl_controller_emit_reset_action_move_selection(BUFFER_A as u8, RESET_MOVE_SELECTION as u8);
            self.mark_battler_for_controller_exec(a);
            self.c3_multistring(B_MSG_TRANSFORMED);
        }
    }

    /// `static void Cmd_setsubstitute(void)` (battle_script_commands.c:7736)
    pub fn cmd_setsubstitute(&mut self) {
        let a = self.c3_atk();
        let m = self.battle_mons(a as usize);
        let mut hp: u32 = (self.get(m.max_hp()) / 4) as u32;
        if self.get(m.max_hp()) / 4 == 0 {
            hp = 1;
        }

        if self.get(m.hp()) as u32 <= hp {
            self.set(self.battle_move_damage(), 0);
            self.c3_multistring(B_MSG_SUBSTITUTE_FAILED);
        } else {
            self.set(self.battle_move_damage(), (self.get(m.max_hp()) / 4) as i32);
            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }
            self.c3_or_status2(a, STATUS2_SUBSTITUTE);
            self.c3_and_status2(a, !STATUS2_WRAPPED);
            let dmg = self.get(self.battle_move_damage());
            self.set(self.disable_structs(a as usize).substitute_hp(), dmg as u8);
            self.c3_multistring(B_MSG_SET_SUBSTITUTE);
            self.c3_or_hit_marker(HITMARKER_IGNORE_SUBSTITUTE);
        }
        self.adv(1);
    }

    /// `static bool8 IsMoveUncopyableByMimic(u16 move)` (battle_script_commands.c:7763)
    pub fn is_move_uncopyable_by_mimic(&mut self, move_: u16) -> bool {
        let mut i: i32 = 0;
        while self.c3_forbidden(i) != MIMIC_FORBIDDEN_END && self.c3_forbidden(i) != move_ {
            i += 1;
        }
        self.c3_forbidden(i) != MIMIC_FORBIDDEN_END
    }

    /// `static void Cmd_mimicattackcopy(void)` (battle_script_commands.c:7772)
    pub fn cmd_mimicattackcopy(&mut self) {
        self.set(self.chosen_move(), MOVE_UNAVAILABLE as u16);
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let last = self.get(self.last_moves(t as usize));

        if self.is_move_uncopyable_by_mimic(last)
            || self.get(self.battle_mons(a as usize).status2()) & STATUS2_TRANSFORMED != 0
            || last == MOVE_NONE as u16
            || last == MOVE_UNAVAILABLE as u16
        {
            self.c3_jump(1);
        } else {
            let mut i = 0usize;
            while i < MAX_MON_MOVES as usize {
                if self.get(self.battle_mons(a as usize).moves(i)) == last {
                    break;
                }
                i += 1;
            }

            if i == MAX_MON_MOVES as usize {
                let pos = self.get(self.curr_move_pos()) as usize;
                self.set(self.battle_mons(a as usize).moves(pos), last);
                let pp = self.get(self.battle_moves(last as usize).pp());
                if pp < 5 {
                    self.set(self.battle_mons(a as usize).pp(pos), pp);
                } else {
                    self.set(self.battle_mons(a as usize).pp(pos), 5);
                }
                // PREPARE_MOVE_BUFFER: text
                let f = self.disable_structs(a as usize).mimicked_moves();
                self.update(f, |x| x | (1u32 << pos));
                self.adv(5);
            } else {
                self.c3_jump(1);
            }
        }
    }

    /// `static void Cmd_metronome(void)` (battle_script_commands.c:7813)
    pub fn cmd_metronome(&mut self) {
        loop {
            // MOVES_COUNT < 512: GF's method
            let mv = ((self.random("Cmd_metronome") & 0x1FF) + 1) as u16;
            self.set(self.current_move(), mv);
            if self.get(self.current_move()) as u32 >= MOVES_COUNT {
                continue;
            }

            let cur = self.get(self.current_move());
            let mut i: i32 = -1;
            loop {
                i += 1;
                if self.c3_forbidden(i) == cur {
                    break;
                }
                if self.c3_forbidden(i) == METRONOME_FORBIDDEN_END {
                    break;
                }
            }

            if self.c3_forbidden(i) == METRONOME_FORBIDDEN_END {
                self.c3_and_hit_marker(!HITMARKER_ATTACKSTRING_PRINTED);
                let s = self.c3_move_effect_script(cur);
                self.set_instr(s);
                let t = self.get_move_target(cur, NO_TARGET_OVERRIDE as u8);
                self.set(self.battler_target(), t);
                return;
            }
        }
    }

    /// `static void Cmd_dmgtolevel(void)` (battle_script_commands.c:7854)
    pub fn cmd_dmgtolevel(&mut self) {
        let a = self.c3_atk();
        let l = self.get(self.battle_mons(a as usize).level()) as i32;
        self.set(self.battle_move_damage(), l);
        self.adv(1);
    }

    /// `static void Cmd_psywavedamageeffect(void)` (battle_script_commands.c:7860)
    pub fn cmd_psywavedamageeffect(&mut self) {
        let mut rand_damage: i32;
        loop {
            rand_damage = (self.random("Cmd_psywavedamageeffect") % 16) as i32;
            if rand_damage <= 10 {
                break;
            }
        }
        rand_damage *= 10;
        let a = self.c3_atk();
        let l = self.get(self.battle_mons(a as usize).level()) as i32;
        self.set(self.battle_move_damage(), l * (rand_damage + 50) / 100);
        self.adv(1);
    }

    /// `static void Cmd_counterdamagecalculator(void)` (battle_script_commands.c:7871)
    pub fn cmd_counterdamagecalculator(&mut self) {
        let a = self.c3_atk();
        let ps = self.protect_structs(a as usize);
        let side_attacker = self.get_battler_side(a);
        let pb = self.get(ps.physical_battler_id());
        let side_target = self.get_battler_side(pb);

        if self.get(ps.physical_dmg()) != 0 && side_attacker != side_target && self.get(self.battle_mons(self.get(ps.physical_battler_id()) as usize).hp()) != 0 {
            self.set(self.battle_move_damage(), self.get(ps.physical_dmg()).wrapping_mul(2) as i32);
            let st = self.side_timers(side_target as usize);
            if self.get(st.followme_timer()) != 0 && self.get(self.battle_mons(self.get(st.followme_target()) as usize).hp()) != 0 {
                let v = self.get(st.followme_target());
                self.set(self.battler_target(), v);
            } else {
                let v = self.get(ps.physical_battler_id());
                self.set(self.battler_target(), v);
            }
            self.adv(5);
        } else {
            self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_mirrorcoatdamagecalculator(void)` (battle_script_commands.c:7897)
    pub fn cmd_mirrorcoatdamagecalculator(&mut self) {
        let a = self.c3_atk();
        let ps = self.protect_structs(a as usize);
        let side_attacker = self.get_battler_side(a);
        let sb = self.get(ps.special_battler_id());
        let side_target = self.get_battler_side(sb);

        if self.get(ps.special_dmg()) != 0 && side_attacker != side_target && self.get(self.battle_mons(self.get(ps.special_battler_id()) as usize).hp()) != 0 {
            self.set(self.battle_move_damage(), self.get(ps.special_dmg()).wrapping_mul(2) as i32);
            let st = self.side_timers(side_target as usize);
            if self.get(st.followme_timer()) != 0 && self.get(self.battle_mons(self.get(st.followme_target()) as usize).hp()) != 0 {
                let v = self.get(st.followme_target());
                self.set(self.battler_target(), v);
            } else {
                let v = self.get(ps.special_battler_id());
                self.set(self.battler_target(), v);
            }
            self.adv(5);
        } else {
            self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_disablelastusedattack(void)` (battle_script_commands.c:7920)
    pub fn cmd_disablelastusedattack(&mut self) {
        let t = self.c3_tgt();
        let m = self.battle_mons(t as usize);
        let last = self.get(self.last_moves(t as usize));
        let mut i = 0usize;
        while i < MAX_MON_MOVES as usize {
            if self.get(m.moves(i)) == last {
                break;
            }
            i += 1;
        }
        let d = self.disable_structs(t as usize);
        if self.get(d.disabled_move()) == MOVE_NONE as u16 && i != MAX_MON_MOVES as usize && self.get(m.pp(i)) != 0 {
            // PREPARE_MOVE_BUFFER: text
            let mv = self.get(m.moves(i));
            self.set(d.disabled_move(), mv);
            let r = (self.random("Cmd_disablelastusedattack") & 3) + 2;
            self.set(d.disable_timer(), r as u32);
            let v = self.get(d.disable_timer());
            self.set(d.disable_timer_start_value(), v);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_trysetencore(void)` (battle_script_commands.c:7945)
    pub fn cmd_trysetencore(&mut self) {
        let t = self.c3_tgt();
        let m = self.battle_mons(t as usize);
        let last = self.get(self.last_moves(t as usize));
        let mut i = 0usize;
        while i < MAX_MON_MOVES as usize {
            if self.get(m.moves(i)) == last {
                break;
            }
            i += 1;
        }

        if last == MOVE_STRUGGLE as u16 || last == MOVE_ENCORE as u16 || last == MOVE_MIRROR_MOVE as u16 {
            i = MAX_MON_MOVES as usize;
        }

        let d = self.disable_structs(t as usize);
        if self.get(d.encored_move()) == MOVE_NONE as u16 && i != MAX_MON_MOVES as usize && self.get(m.pp(i)) != 0 {
            let mv = self.get(m.moves(i));
            self.set(d.encored_move(), mv);
            self.set(d.encored_move_pos(), i as u8);
            let r = (self.random("Cmd_trysetencore") & 3) + 3;
            self.set(d.encore_timer(), r as u32);
            let v = self.get(d.encore_timer());
            self.set(d.encore_timer_start_value(), v);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_painsplitdmgcalc(void)` (battle_script_commands.c:7977)
    pub fn cmd_painsplitdmgcalc(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_SUBSTITUTE == 0 {
            let ahp = self.get(self.battle_mons(a as usize).hp()) as i32;
            let thp = self.get(self.battle_mons(t as usize).hp()) as i32;
            let hp_diff = (ahp + thp) / 2;
            self.set(self.battle_move_damage(), thp - hp_diff);
            let pain_split_hp = self.get(self.battle_move_damage());
            let store_loc = self.battle_scripting().pain_split_hp().addr;
            self.w8(store_loc, pain_split_hp as u8);
            self.w8(store_loc + 1, ((pain_split_hp as u32 & 0x0000_FF00) >> 8) as u8);
            self.w8(store_loc + 2, ((pain_split_hp as u32 & 0x00FF_0000) >> 16) as u8);
            self.w8(store_loc + 3, ((pain_split_hp as u32 & 0xFF00_0000) >> 24) as u8);

            self.set(self.battle_move_damage(), ahp - hp_diff);
            self.set(self.special_statuses(t as usize).dmg(), 0xFFFF);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_settypetorandomresistance(void)` (battle_script_commands.c:8002)
    pub fn cmd_settypetorandomresistance(&mut self) {
        let a = self.c3_atk();
        let last_landed = self.get(self.last_landed_moves(a as usize));
        if last_landed == MOVE_NONE as u16 || last_landed == MOVE_UNAVAILABLE as u16 {
            self.c3_jump(1);
        } else if self.is_two_turns_move(last_landed) && self.get(self.battle_mons(self.get(self.last_hit_by(a as usize)) as usize).status2()) & STATUS2_MULTIPLETURNS != 0 {
            self.c3_jump(1);
        } else {
            let te = self.type_effectiveness(0).addr;
            // sizeof(gTypeEffectiveness)
            let te_size: i32 = match self.e.sym("gTypeEffectiveness") {
                Some(s) if s.size != 0 => s.size as i32,
                _ => self.unsupported("the size of gTypeEffectiveness is not in the symbols"),
            };
            let atk_type = |b: &Battle, i: i32| b.r8(te.wrapping_add(i as u32));
            let def_type = |b: &Battle, i: i32| b.r8(te.wrapping_add(i as u32 + 1));
            let mult = |b: &Battle, i: i32| b.r8(te.wrapping_add(i as u32 + 2));
            let mut i: i32 = 0; // always set by the first loop
            let mut rands: i32 = 0;
            loop {
                if rands >= 1000 {
                    break;
                }
                loop {
                    i = (self.random("Cmd_settypetorandomresistance") % 128) as i32;
                    if !(i as u32 > (te_size / 3) as u32) {
                        break;
                    }
                }
                i *= 3;

                let hit_type = self.get(self.last_hit_by_type(a as usize));
                if atk_type(self, i) as u16 == hit_type && mult(self, i) as u32 <= TYPE_MUL_NOT_EFFECTIVE && !self.c3_is_of_type(a, def_type(self, i)) {
                    let d = def_type(self, i);
                    self.c3_set_type(a, d);
                    // PREPARE_TYPE_BUFFER: text
                    self.adv(5);
                    return;
                }
                rands += 1;
            }

            let mut j: i32 = 0;
            rands = 0;
            while (rands as u32) < te_size as u32 {
                let at = atk_type(self, j) as u32;
                if at == TYPE_ENDTABLE || at == TYPE_FORESIGHT {
                    // break (out of the switch)
                } else {
                    let hit_type = self.get(self.last_hit_by_type(a as usize));
                    // TYPE_EFFECT_DEF_TYPE(i), with the i of the loop above, as in the C
                    if atk_type(self, j) as u16 == hit_type && mult(self, j) <= 5 && !self.c3_is_of_type(a, def_type(self, i)) {
                        let d = def_type(self, rands);
                        self.c3_set_type(a, d);
                        // PREPARE_TYPE_BUFFER: text
                        self.adv(5);
                        return;
                    }
                }
                j += 3;
                rands += 3;
            }

            self.c3_jump(1);
        }
    }

    /// `static void Cmd_setalwayshitflag(void)` (battle_script_commands.c:8062)
    pub fn cmd_setalwayshitflag(&mut self) {
        let t = self.c3_tgt();
        self.c3_and_status3(t, !STATUS3_ALWAYS_HITS);
        // STATUS3_ALWAYS_HITS_TURN(2)
        self.c3_or_status3(t, (2 << 3) & STATUS3_ALWAYS_HITS);
        let a = self.c3_atk();
        self.set(self.disable_structs(t as usize).battler_with_sure_hit(), a);
        self.adv(1);
    }

    /// `static void Cmd_copymovepermanently(void)` (battle_script_commands.c:8071)
    pub fn cmd_copymovepermanently(&mut self) {
        self.set(self.chosen_move(), MOVE_UNAVAILABLE as u16);
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let last = self.get(self.last_printed_moves(t as usize));

        if self.get(self.battle_mons(a as usize).status2()) & STATUS2_TRANSFORMED == 0
            && last != MOVE_STRUGGLE as u16
            && last != MOVE_NONE as u16
            && last != MOVE_UNAVAILABLE as u16
            && last != MOVE_SKETCH as u16
        {
            let m = self.battle_mons(a as usize);
            let mut i = 0usize;
            while i < MAX_MON_MOVES as usize {
                if self.get(m.moves(i)) == MOVE_SKETCH as u16 {
                    i += 1;
                    continue;
                }
                if self.get(m.moves(i)) == last {
                    break;
                }
                i += 1;
            }

            if i != MAX_MON_MOVES as usize {
                self.c3_jump(1);
            } else {
                let pos = self.get(self.curr_move_pos()) as usize;
                self.set(m.moves(pos), last);
                let pp = self.get(self.battle_moves(last as usize).pp());
                self.set(m.pp(pos), pp);
                self.set(self.active_battler(), a);

                // struct MovePpInfo movePpData (a stack local: its pad byte is left 0 here; on
                // the GBA it is whatever the stack held)
                let data = self.tmp(MOVE_PP_INFO_SIZE);
                for i in 0..MAX_MON_MOVES as usize {
                    let mv = self.get(m.moves(i));
                    self.w16(data + i as u32 * 2, mv);
                    let pp = self.get(m.pp(i));
                    self.w8(data + 8 + i as u32, pp);
                }
                let bonuses = self.get(m.pp_bonuses());
                self.w8(data + 12, bonuses);

                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_MOVES_PP_BATTLE as u8, 0, MOVE_PP_INFO_SIZE as u8, data);
                self.mark_battler_for_controller_exec(a);

                // PREPARE_MOVE_BUFFER: text
                self.adv(5);
            }
        } else {
            self.c3_jump(1);
        }
    }

    /// `static bool8 IsTwoTurnsMove(u16 move)` (battle_script_commands.c:8124)
    pub fn is_two_turns_move(&mut self, move_: u16) -> bool {
        let e = self.get(self.battle_moves(move_ as usize).effect()) as u32;
        e == EFFECT_SKULL_BASH || e == EFFECT_RAZOR_WIND || e == EFFECT_SKY_ATTACK || e == EFFECT_SOLAR_BEAM || e == EFFECT_SEMI_INVULNERABLE || e == EFFECT_BIDE
    }

    /// `static bool8 IsInvalidForSleepTalkOrAssist(u16 move)` (battle_script_commands.c:8137)
    pub fn is_invalid_for_sleep_talk_or_assist(&mut self, move_: u16) -> bool {
        let m = move_ as u32;
        m == MOVE_NONE || m == MOVE_SLEEP_TALK || m == MOVE_ASSIST || m == MOVE_MIRROR_MOVE || m == MOVE_METRONOME
    }

    /// `static u8 AttacksThisTurn(u8 battlerId, u16 move)` (battle_script_commands.c:8149): 1 on
    /// a charging turn, otherwise 2. The stub generator missed it (a comment after its
    /// signature). `Cmd_typecalc`, `CheckWonderGuardAndLevitate`, `TypeCalc` (cmds1) and
    /// `Cmd_typecalc2` (cmds2) call it.
    pub fn attacks_this_turn(&mut self, battler_id: u8, move_: u16) -> u8 {
        let _ = battler_id; // unused, as in the C
        let e = self.get(self.battle_moves(move_ as usize).effect()) as u32;
        if e == EFFECT_SOLAR_BEAM && (self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0) {
            return 2;
        }
        if e == EFFECT_SKULL_BASH || e == EFFECT_RAZOR_WIND || e == EFFECT_SKY_ATTACK || e == EFFECT_SOLAR_BEAM || e == EFFECT_SEMI_INVULNERABLE || e == EFFECT_BIDE {
            if self.get(self.hit_marker()) & HITMARKER_CHARGING != 0 {
                return 1;
            }
        }
        2
    }

    /// `static void Cmd_trychoosesleeptalkmove(void)` (battle_script_commands.c:8169)
    pub fn cmd_trychoosesleeptalkmove(&mut self) {
        let a = self.c3_atk();
        let mut unusable_moves_bits: u8 = 0;
        for i in 0..MAX_MON_MOVES as usize {
            let mv = self.get(self.battle_mons(a as usize).moves(i));
            if self.is_invalid_for_sleep_talk_or_assist(mv) || mv == MOVE_FOCUS_PUNCH as u16 || mv == MOVE_UPROAR as u16 || self.is_two_turns_move(mv) {
                unusable_moves_bits |= 1u8 << i;
            }
        }

        unusable_moves_bits = self.check_move_limitations(a, unusable_moves_bits, !(MOVE_LIMITATION_PP as u8));
        // `ALL_MOVES_MASK` / FireRed's `(1 << MAX_MON_MOVES) - 1`: 15 in both.
        if unusable_moves_bits as u32 == emerald::ALL_MOVES_MASK {
            self.adv(5);
        } else {
            let mut move_position: u32;
            loop {
                // MOD(Random(), MAX_MON_MOVES)
                move_position = (self.random("Cmd_trychoosesleeptalkmove") & 3) as u32;
                if (1u32 << move_position) & unusable_moves_bits as u32 == 0 {
                    break;
                }
            }
            let mv = self.get(self.battle_mons(a as usize).moves(move_position as usize));
            self.set(self.called_move(), mv);
            self.set(self.curr_move_pos(), move_position as u8);
            self.c3_and_hit_marker(!HITMARKER_ATTACKSTRING_PRINTED);
            let called = self.get(self.called_move());
            let t = self.get_move_target(called, NO_TARGET_OVERRIDE as u8);
            self.set(self.battler_target(), t);
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_setdestinybond(void)` (battle_script_commands.c:8207)
    pub fn cmd_setdestinybond(&mut self) {
        let a = self.c3_atk();
        self.c3_or_status2(a, STATUS2_DESTINY_BOND);
        self.adv(1);
    }

    /// `static void TrySetDestinyBondToHappen(void)` (battle_script_commands.c:8213)
    pub fn try_set_destiny_bond_to_happen(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let side_attacker = self.get_battler_side(a);
        let side_target = self.get_battler_side(t);
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_DESTINY_BOND != 0 && side_attacker != side_target && self.get(self.hit_marker()) & HITMARKER_GRUDGE == 0 {
            self.c3_or_hit_marker(HITMARKER_DESTINYBOND);
        }
    }

    /// `static void Cmd_trysetdestinybondtohappen(void)` (battle_script_commands.c:8225)
    pub fn cmd_trysetdestinybondtohappen(&mut self) {
        self.try_set_destiny_bond_to_happen();
        self.adv(1);
    }

    /// `static void Cmd_remaininghptopower(void)` (battle_script_commands.c:8231)
    pub fn cmd_remaininghptopower(&mut self) {
        let a = self.c3_atk();
        let m = self.battle_mons(a as usize);
        let (hp, max_hp) = (self.get(m.hp()) as i16, self.get(m.max_hp()) as i16);
        let hp_fraction = self.get_scaled_hp_fraction(hp, max_hp, 48) as i32;
        let table = self.sym_addr_in("sFlailHpScaleToPowerTable", "battle_script_commands.o");
        let mut i: i32 = 0;
        // sizeof(sFlailHpScaleToPowerTable) == 12
        while i < 12 {
            if hp_fraction <= self.r8(table + i as u32) as i32 {
                break;
            }
            i += 2;
        }
        let p = self.r8(table + (i + 1) as u32);
        self.set(self.dynamic_base_power(), p as u16);
        self.adv(1);
    }

    /// `static void Cmd_tryspiteppreduce(void)` (battle_script_commands.c:8246)
    pub fn cmd_tryspiteppreduce(&mut self) {
        let t = self.c3_tgt();
        let last = self.get(self.last_moves(t as usize));
        if last != MOVE_NONE as u16 && last != MOVE_UNAVAILABLE as u16 {
            let m = self.battle_mons(t as usize);
            let mut i = 0usize;
            while i < MAX_MON_MOVES as usize {
                if last == self.get(m.moves(i)) {
                    break;
                }
                i += 1;
            }

            if i != MAX_MON_MOVES as usize && self.get(m.pp(i)) > 1 {
                let mut pp_to_deduct = ((self.random("Cmd_tryspiteppreduce") & 3) + 2) as i32;
                if (self.get(m.pp(i)) as i32) < pp_to_deduct {
                    pp_to_deduct = self.get(m.pp(i)) as i32;
                }
                // PREPARE_MOVE_BUFFER, ConvertIntToDecimalStringN(gBattleTextBuff2, ...),
                // PREPARE_BYTE_NUMBER_BUFFER: text
                self.update(m.pp(i), |x| (x as i32 - pp_to_deduct) as u8);
                self.set(self.active_battler(), t);

                if self.get(self.disable_structs(t as usize).mimicked_moves()) & (1u32 << i) == 0 && self.get(m.status2()) & STATUS2_TRANSFORMED == 0 {
                    let p = m.pp(i).addr;
                    self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (REQUEST_PPMOVE1_BATTLE as usize + i) as u8, 0, 1, p);
                    self.mark_battler_for_controller_exec(t);
                }

                self.adv(5);

                if self.get(m.pp(i)) == 0 {
                    self.cancel_multi_turn_moves(t);
                }
            } else {
                self.c3_jump(1);
            }
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_healpartystatus(void)` (battle_script_commands.c:8298)
    pub fn cmd_healpartystatus(&mut self) {
        let zero: u32 = 0;
        let mut to_heal: u8 = 0;
        let a = self.c3_atk();
        let flags = self.get(self.battle_type_flags());

        if self.get(self.current_move()) == MOVE_HEAL_BELL as u16 {
            self.c3_multistring(B_MSG_BELL);

            let player = self.get_battler_side(a) == B_SIDE_PLAYER as u8;
            let (party, msize) = self.c3_party(player);

            if self.get(self.battle_mons(a as usize).ability()) != ABILITY_SOUNDPROOF as u8 {
                self.set(self.battle_mons(a as usize).status1(), 0);
                self.c3_and_status2(a, !STATUS2_NIGHTMARE);
            } else {
                let ab = self.get(self.battle_mons(a as usize).ability());
                self.record_ability_battle(a, ab);
                let f = self.battle_communication(MULTISTRING_CHOOSER as usize);
                self.update(f, |x| x | B_MSG_BELL_SOUNDPROOF_ATTACKER as u8);
            }

            // gActiveBattler = gBattleScripting.battler = GetBattlerAtPosition(...)
            let pos = self.get_battler_position(a);
            let b = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
            self.set(self.battle_scripting().battler(), b);
            self.set(self.active_battler(), b);

            if flags & BATTLE_TYPE_DOUBLE != 0 && !self.c3_absent(b) {
                if self.get(self.battle_mons(b as usize).ability()) != ABILITY_SOUNDPROOF as u8 {
                    self.set(self.battle_mons(b as usize).status1(), 0);
                    self.c3_and_status2(b, !STATUS2_NIGHTMARE);
                } else {
                    let ab = self.get(self.battle_mons(b as usize).ability());
                    self.record_ability_battle(b, ab);
                    let f = self.battle_communication(MULTISTRING_CHOOSER as usize);
                    self.update(f, |x| x | B_MSG_BELL_SOUNDPROOF_PARTNER as u8);
                }
            }

            for i in 0..PARTY_SIZE as u32 {
                let mon = party + i * msize;
                let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
                let ability_num = self.get_mon_data(mon, MON_DATA_ABILITY_NUM) as u8;

                if species != SPECIES_NONE as u16 && species != self.e.species_egg {
                    let ability: u8;
                    let b = self.get(self.active_battler());
                    if self.get(self.battler_party_indexes(a as usize)) as u32 == i {
                        ability = self.get(self.battle_mons(a as usize).ability());
                    } else if flags & BATTLE_TYPE_DOUBLE != 0 && self.get(self.battler_party_indexes(b as usize)) as u32 == i && !self.c3_absent(b) {
                        ability = self.get(self.battle_mons(b as usize).ability());
                    } else {
                        ability = self.get_ability_by_species(species, ability_num);
                    }

                    if ability != ABILITY_SOUNDPROOF as u8 {
                        to_heal |= 1u8 << i;
                    }
                }
            }
        } else {
            // Aromatherapy
            self.c3_multistring(B_MSG_SOOTHING_AROMA);
            to_heal = ((1u32 << PARTY_SIZE) - 1) as u8;

            self.set(self.battle_mons(a as usize).status1(), 0);
            self.c3_and_status2(a, !STATUS2_NIGHTMARE);

            let pos = self.get_battler_position(a);
            let b = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
            self.set(self.active_battler(), b);
            if flags & BATTLE_TYPE_DOUBLE != 0 && !self.c3_absent(b) {
                self.set(self.battle_mons(b as usize).status1(), 0);
                self.c3_and_status2(b, !STATUS2_NIGHTMARE);
            }
        }

        if to_heal != 0 {
            self.set(self.active_battler(), a);
            let p = self.tmp_u32(zero);
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, to_heal, 4, p);
            self.mark_battler_for_controller_exec(a);
        }

        self.adv(1);
    }

    /// `static void Cmd_cursetarget(void)` (battle_script_commands.c:8396)
    pub fn cmd_cursetarget(&mut self) {
        let t = self.c3_tgt();
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_CURSED != 0 {
            self.c3_jump(1);
        } else {
            self.c3_or_status2(t, STATUS2_CURSED);
            let a = self.c3_atk();
            let v = (self.get(self.battle_mons(a as usize).max_hp()) / 2) as i32;
            self.set(self.battle_move_damage(), v);
            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }
            self.adv(5);
        }
    }

    /// `static void Cmd_trysetspikes(void)` (battle_script_commands.c:8413)
    pub fn cmd_trysetspikes(&mut self) {
        let a = self.c3_atk();
        let target_side = (self.get_battler_side(a) ^ BIT_SIDE as u8) as usize;

        if self.get(self.side_timers(target_side).spikes_amount()) == 3 {
            self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
            self.c3_jump(1);
        } else {
            self.update(self.side_statuses(target_side), |x| x | SIDE_STATUS_SPIKES as u16);
            self.update(self.side_timers(target_side).spikes_amount(), |x| x.wrapping_add(1));
            self.adv(5);
        }
    }

    /// `static void Cmd_setforesight(void)` (battle_script_commands.c:8430)
    pub fn cmd_setforesight(&mut self) {
        let t = self.c3_tgt();
        self.c3_or_status2(t, STATUS2_FORESIGHT);
        self.adv(1);
    }

    /// `static void Cmd_trysetperishsong(void)` (battle_script_commands.c:8436)
    pub fn cmd_trysetperishsong(&mut self) {
        let mut not_affected_count: i32 = 0;
        let mut i: i32 = 0;
        while i < self.get(self.battlers_count()) as i32 {
            if self.get(self.statuses3(i as usize)) & STATUS3_PERISH_SONG != 0 || self.get(self.battle_mons(i as usize).ability()) == ABILITY_SOUNDPROOF as u8 {
                not_affected_count += 1;
            } else {
                self.c3_or_status3(i as u8, STATUS3_PERISH_SONG);
                let d = self.disable_structs(i as usize);
                self.set(d.perish_song_timer(), 3);
                self.set(d.perish_song_timer_start_value(), 3);
            }
            i += 1;
        }

        let a = self.c3_atk();
        self.pressure_pp_lose_on_using_perish_song(a);

        if not_affected_count == self.get(self.battlers_count()) as i32 {
            self.c3_jump(1);
        } else {
            self.adv(5);
        }
    }

    /// `static void Cmd_rolloutdamagecalculation(void)` (battle_script_commands.c:8464)
    pub fn cmd_rolloutdamagecalculation(&mut self) {
        let a = self.c3_atk();
        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0 {
            self.cancel_multi_turn_moves(a);
            self.c3_goto("BattleScript_MoveMissedPause");
        } else {
            let d = self.disable_structs(a as usize);
            if self.get(self.battle_mons(a as usize).status2()) & STATUS2_MULTIPLETURNS == 0 {
                self.set(d.rollout_timer(), 5);
                self.set(d.rollout_timer_start_value(), 5);
                self.c3_or_status2(a, STATUS2_MULTIPLETURNS);
                let cur = self.get(self.current_move());
                self.set(self.locked_moves(a as usize), cur);
            }
            // --rolloutTimer (a bitfield: the store keeps its width)
            let v = self.get(d.rollout_timer()).wrapping_sub(1);
            self.set(d.rollout_timer(), v);
            if self.get(d.rollout_timer()) == 0 {
                self.c3_and_status2(a, !STATUS2_MULTIPLETURNS);
            }

            let cur = self.get(self.current_move());
            let p = self.get(self.battle_moves(cur as usize).power());
            self.set(self.dynamic_base_power(), p as u16);

            let mut i: i32 = 1;
            while i < (5 - self.get(d.rollout_timer()) as i32) {
                self.update(self.dynamic_base_power(), |x| x.wrapping_mul(2));
                i += 1;
            }

            if self.get(self.battle_mons(a as usize).status2()) & STATUS2_DEFENSE_CURL != 0 {
                self.update(self.dynamic_base_power(), |x| x.wrapping_mul(2));
            }
            self.adv(1);
        }
    }

    /// `static void Cmd_jumpifconfusedandstatmaxed(void)` (battle_script_commands.c:8499)
    pub fn cmd_jumpifconfusedandstatmaxed(&mut self) {
        let t = self.c3_tgt();
        let stat = self.ib(1) as usize;
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_CONFUSION != 0 && self.get(self.battle_mons(t as usize).stat_stages(stat)) == MAX_STAT_STAGE as i8 {
            self.c3_jump(2);
        } else {
            self.adv(6);
        }
    }

    /// `static void Cmd_furycuttercalc(void)` (battle_script_commands.c:8508)
    pub fn cmd_furycuttercalc(&mut self) {
        let a = self.c3_atk();
        let d = self.disable_structs(a as usize);
        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0 {
            self.set(d.fury_cutter_counter(), 0);
            self.c3_goto("BattleScript_MoveMissedPause");
        } else {
            if self.get(d.fury_cutter_counter()) != 5 {
                self.update(d.fury_cutter_counter(), |x| x.wrapping_add(1));
            }
            let cur = self.get(self.current_move());
            let p = self.get(self.battle_moves(cur as usize).power());
            self.set(self.dynamic_base_power(), p as u16);

            let mut i: i32 = 1;
            while i < self.get(d.fury_cutter_counter()) as i32 {
                self.update(self.dynamic_base_power(), |x| x.wrapping_mul(2));
                i += 1;
            }
            self.adv(1);
        }
    }

    /// `static void Cmd_friendshiptodamagecalculation(void)` (battle_script_commands.c:8531)
    pub fn cmd_friendshiptodamagecalculation(&mut self) {
        let a = self.c3_atk();
        let cur = self.get(self.current_move());
        let f = self.get(self.battle_mons(a as usize).friendship()) as i32;
        if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_RETURN {
            self.set(self.dynamic_base_power(), (10 * f / 25) as u16);
        } else {
            // EFFECT_FRUSTRATION
            self.set(self.dynamic_base_power(), (10 * (MAX_FRIENDSHIP as i32 - f) / 25) as u16);
        }
        self.adv(1);
    }

    /// `static void Cmd_presentdamagecalculation(void)` (battle_script_commands.c:8541)
    pub fn cmd_presentdamagecalculation(&mut self) {
        let rand = (self.random("Cmd_presentdamagecalculation") & 0xFF) as i32;
        let t = self.c3_tgt();

        if rand < 102 {
            self.set(self.dynamic_base_power(), 40);
        } else if rand < 178 {
            self.set(self.dynamic_base_power(), 80);
        } else if rand < 204 {
            self.set(self.dynamic_base_power(), 120);
        } else {
            let v = (self.get(self.battle_mons(t as usize).max_hp()) / 4) as i32;
            self.set(self.battle_move_damage(), v);
            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }
            self.update(self.battle_move_damage(), |x| x.wrapping_mul(-1));
        }
        if rand < 204 {
            self.c3_goto("BattleScript_HitFromCritCalc");
        } else if self.get(self.battle_mons(t as usize).max_hp()) == self.get(self.battle_mons(t as usize).hp()) {
            self.c3_goto("BattleScript_AlreadyAtFullHp");
        } else {
            self.update(self.move_result_flags(), |x| x & !(MOVE_RESULT_DOESNT_AFFECT_FOE as u8));
            self.c3_goto("BattleScript_PresentHealTarget");
        }
    }

    /// `static void Cmd_setsafeguard(void)` (battle_script_commands.c:8569)
    pub fn cmd_setsafeguard(&mut self) {
        let a = self.c3_atk();
        let side = self.c3_side_macro(a) as usize;
        if self.get(self.side_statuses(side)) as u32 & SIDE_STATUS_SAFEGUARD != 0 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.c3_multistring(B_MSG_SIDE_STATUS_FAILED);
        } else {
            let side = self.c3_side_macro(a) as usize;
            self.update(self.side_statuses(side), |x| x | SIDE_STATUS_SAFEGUARD as u16);
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).safeguard_timer(), 5);
            let side = self.c3_side_macro(a) as usize;
            self.set(self.side_timers(side).safeguard_battler_id(), a);
            self.c3_multistring(B_MSG_SET_SAFEGUARD);
        }
        self.adv(1);
    }

    /// `static void Cmd_magnitudedamagecalculation(void)` (battle_script_commands.c:8587)
    pub fn cmd_magnitudedamagecalculation(&mut self) {
        let magnitude = (self.random("Cmd_magnitudedamagecalculation") % 100) as i32;
        let power = if magnitude < 5 {
            10
        } else if magnitude < 15 {
            30
        } else if magnitude < 35 {
            50
        } else if magnitude < 65 {
            70
        } else if magnitude < 85 {
            90
        } else if magnitude < 95 {
            110
        } else {
            150
        };
        self.set(self.dynamic_base_power(), power);
        // PREPARE_BYTE_NUMBER_BUFFER(gBattleTextBuff1, 2, magnitude): text

        self.c3_select_first_valid_target();
        self.adv(1);
    }

    /// `for (gBattlerTarget = 0; gBattlerTarget < gBattlersCount; gBattlerTarget++)` skipping the
    /// attacker, up to the first battler present (on `gBattlerTarget` itself, as in the C).
    fn c3_select_first_valid_target(&mut self) {
        self.set(self.battler_target(), 0);
        while self.get(self.battler_target()) < self.get(self.battlers_count()) {
            let t = self.c3_tgt();
            if t == self.c3_atk() {
                self.set(self.battler_target(), t.wrapping_add(1));
                continue;
            }
            if !self.c3_absent(t) {
                break;
            }
            self.set(self.battler_target(), t.wrapping_add(1));
        }
    }

    /// `static void Cmd_jumpifnopursuitswitchdmg(void)` (battle_script_commands.c:8640)
    pub fn cmd_jumpifnopursuitswitchdmg(&mut self) {
        let a = self.c3_atk();
        let t;
        if self.get(self.multi_hit_counter()) == 1 {
            if self.get_battler_side(a) == B_SIDE_PLAYER as u8 {
                t = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
            } else {
                t = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
            }
        } else if self.get_battler_side(a) == B_SIDE_PLAYER as u8 {
            t = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);
        } else {
            t = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
        }
        self.set(self.battler_target(), t);

        if self.get(self.chosen_action_by_battler(t as usize)) == B_ACTION_USE_MOVE as u8
            && a == self.get(self.battle_struct().move_target(t as usize))
            && self.get(self.battle_mons(t as usize).status1()) & (STATUS1_SLEEP | STATUS1_FREEZE) == 0
            && self.get(self.battle_mons(a as usize).hp()) != 0
            && self.get(self.disable_structs(t as usize).truant_counter()) == 0
            && self.get(self.chosen_move_by_battler(t as usize)) == MOVE_PURSUIT as u16
        {
            let mut i = 0usize;
            while i < self.get(self.battlers_count()) as usize {
                if self.get(self.battler_by_turn_order(i)) == t {
                    self.set(self.actions_by_turn_order(i), B_ACTION_TRY_FINISH as u8);
                }
                i += 1;
            }

            self.set(self.current_move(), MOVE_PURSUIT as u16);
            // gCurrMovePos = gChosenMovePos = *(gBattleStruct->chosenMovePositions + gBattlerTarget)
            let pos = self.get(self.battle_struct().chosen_move_positions(t as usize));
            self.set(self.chosen_move_pos(), pos);
            self.set(self.curr_move_pos(), pos);
            self.adv(5);
            self.set(self.battle_scripting().anim_turn(), 1);
            self.c3_and_hit_marker(!HITMARKER_ATTACKSTRING_PRINTED);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_setsunny(void)` (battle_script_commands.c:8684)
    pub fn cmd_setsunny(&mut self) {
        if self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.c3_multistring(B_MSG_WEATHER_FAILED);
        } else {
            self.set(self.battle_weather(), B_WEATHER_SUN_TEMPORARY as u16);
            self.c3_multistring(B_MSG_STARTED_SUNLIGHT);
            self.set(self.wish_future_knock().weather_duration(), 5);
        }
        self.adv(1);
    }

    /// `static void Cmd_maxattackhalvehp(void)` (battle_script_commands.c:8702)
    pub fn cmd_maxattackhalvehp(&mut self) {
        let a = self.c3_atk();
        let m = self.battle_mons(a as usize);
        let mut half_hp: u32 = (self.get(m.max_hp()) / 2) as u32;
        if self.get(m.max_hp()) / 2 == 0 {
            half_hp = 1;
        }

        if self.get(m.stat_stages(STAT_ATK as usize)) < MAX_STAT_STAGE as i8 && self.get(m.hp()) as u32 > half_hp {
            self.set(m.stat_stages(STAT_ATK as usize), MAX_STAT_STAGE as i8);
            self.set(self.battle_move_damage(), (self.get(m.max_hp()) / 2) as i32);
            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_copyfoestats(void)` (battle_script_commands.c:8726)
    pub fn cmd_copyfoestats(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        for i in 0..NUM_BATTLE_STATS as usize {
            let v = self.get(self.battle_mons(t as usize).stat_stages(i));
            self.set(self.battle_mons(a as usize).stat_stages(i), v);
        }
        self.adv(5); // an unused jump pointer
    }

    /// `static void Cmd_rapidspinfree(void)` (battle_script_commands.c:8738)
    pub fn cmd_rapidspinfree(&mut self) {
        let a = self.c3_atk();
        if self.get(self.battle_mons(a as usize).status2()) & STATUS2_WRAPPED != 0 {
            let t = self.c3_tgt();
            self.set(self.battle_scripting().battler(), t);
            self.c3_and_status2(a, !STATUS2_WRAPPED);
            let by = self.get(self.battle_struct().wrapped_by(a as usize));
            self.set(self.battler_target(), by);

            let lo = self.get(self.battle_struct().wrapped_move(a as usize * 2));
            let hi = self.get(self.battle_struct().wrapped_move(a as usize * 2 + 1));
            self.set(self.battle_text_buff1(0), B_BUFF_PLACEHOLDER_BEGIN as u8);
            self.set(self.battle_text_buff1(1), B_BUFF_MOVE as u8);
            self.set(self.battle_text_buff1(2), lo);
            self.set(self.battle_text_buff1(3), hi);
            self.set(self.battle_text_buff1(4), B_BUFF_EOS as u8);

            self.battle_script_push_cursor();
            self.c3_goto("BattleScript_WrapFree");
        } else if self.get(self.statuses3(a as usize)) & STATUS3_LEECHSEED != 0 {
            self.c3_and_status3(a, !STATUS3_LEECHSEED);
            self.c3_and_status3(a, !STATUS3_LEECHSEED_BATTLER);
            self.battle_script_push_cursor();
            self.c3_goto("BattleScript_LeechSeedFree");
        } else {
            let side = self.get_battler_side(a) as usize;
            if self.get(self.side_statuses(side)) as u32 & SIDE_STATUS_SPIKES != 0 {
                let side = self.get_battler_side(a) as usize;
                self.update(self.side_statuses(side), |x| x & !(SIDE_STATUS_SPIKES as u16));
                let side = self.get_battler_side(a) as usize;
                self.set(self.side_timers(side).spikes_amount(), 0);
                self.battle_script_push_cursor();
                self.c3_goto("BattleScript_SpikesFree");
            } else {
                self.adv(1);
            }
        }
    }

    /// `static void Cmd_setdefensecurlbit(void)` (battle_script_commands.c:8775)
    pub fn cmd_setdefensecurlbit(&mut self) {
        let a = self.c3_atk();
        self.c3_or_status2(a, STATUS2_DEFENSE_CURL);
        self.adv(1);
    }

    /// `static void Cmd_recoverbasedonsunlight(void)` (battle_script_commands.c:8781)
    pub fn cmd_recoverbasedonsunlight(&mut self) {
        let a = self.c3_atk();
        self.set(self.battler_target(), a);
        let m = self.battle_mons(a as usize);

        if self.get(m.hp()) != self.get(m.max_hp()) {
            let max_hp = self.get(m.max_hp()) as i32;
            if self.get(self.battle_weather()) == 0 || !self.c3_weather_has_effect() {
                self.set(self.battle_move_damage(), max_hp / 2);
            } else if self.get(self.battle_weather()) as u32 & B_WEATHER_SUN != 0 {
                self.set(self.battle_move_damage(), 20 * max_hp / 30);
            } else {
                self.set(self.battle_move_damage(), max_hp / 4);
            }

            if self.get(self.battle_move_damage()) == 0 {
                self.set(self.battle_move_damage(), 1);
            }
            self.update(self.battle_move_damage(), |x| x.wrapping_mul(-1));
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_hiddenpowercalc(void)` (battle_script_commands.c:8806)
    pub fn cmd_hiddenpowercalc(&mut self) {
        let a = self.c3_atk();
        let m = self.battle_mons(a as usize);
        let (hp, at, de, sp, sa, sd) = (self.get(m.hp_iv()), self.get(m.attack_iv()), self.get(m.defense_iv()), self.get(m.speed_iv()), self.get(m.sp_attack_iv()), self.get(m.sp_defense_iv()));
        let power_bits = (((hp & 2) >> 1) | (at & 2) | ((de & 2) << 1) | ((sp & 2) << 2) | ((sa & 2) << 3) | ((sd & 2) << 4)) as u8;
        let type_bits = ((hp & 1) | ((at & 1) << 1) | ((de & 1) << 2) | ((sp & 1) << 3) | ((sa & 1) << 4) | ((sd & 1) << 5)) as u8;

        self.set(self.dynamic_base_power(), ((40 * power_bits as i32) / 63 + 30) as u16);

        let dmt = self.battle_struct().dynamic_move_type();
        self.set(dmt, (((NUMBER_OF_MON_TYPES as i32 - 3) * type_bits as i32) / 63 + 1) as u8);
        if self.get(dmt) as u32 >= TYPE_MYSTERY {
            self.update(dmt, |x| x.wrapping_add(1));
        }
        self.update(dmt, |x| x | (F_DYNAMIC_TYPE_1 | F_DYNAMIC_TYPE_2) as u8);
        self.adv(1);
    }

    /// `static void Cmd_selectfirstvalidtarget(void)` (battle_script_commands.c:8834)
    pub fn cmd_selectfirstvalidtarget(&mut self) {
        self.c3_select_first_valid_target();
        self.adv(1);
    }

    /// `static void Cmd_trysetfutureattack(void)` (battle_script_commands.c:8846)
    pub fn cmd_trysetfutureattack(&mut self) {
        let t = self.c3_tgt();
        let a = self.c3_atk();
        let w = self.wish_future_knock();
        if self.get(w.future_sight_counter(t as usize)) != 0 {
            self.c3_jump(1);
        } else {
            // Emerald only: FireRed never sets SIDE_STATUS_FUTUREATTACK.
            if self.emerald() {
                let side = self.c3_side_macro(t) as usize;
                self.update(self.side_statuses(side), |x| x | SIDE_STATUS_FUTUREATTACK as u16);
            }
            let cur = self.get(self.current_move());
            self.set(w.future_sight_move(t as usize), cur);
            self.set(w.future_sight_attacker(t as usize), a);
            self.set(w.future_sight_counter(t as usize), 3);
            let side = self.c3_side_macro(t) as usize;
            let side_status = self.get(self.side_statuses(side));
            let (am, tm) = (self.battle_mons(a as usize).addr, self.battle_mons(t as usize).addr);
            let dmg = self.calculate_base_damage(am, tm, cur as u32, side_status, 0, 0, a, t);
            self.set(w.future_sight_dmg(t as usize), dmg);

            if self.get(self.protect_structs(a as usize).helping_hand()) != 0 {
                let v = self.get(w.future_sight_dmg(t as usize));
                self.set(w.future_sight_dmg(t as usize), v.wrapping_mul(15) / 10);
            }

            if self.get(self.current_move()) == MOVE_DOOM_DESIRE as u16 {
                self.c3_multistring(B_MSG_DOOM_DESIRE);
            } else {
                self.c3_multistring(B_MSG_FUTURE_SIGHT);
            }
            self.adv(5);
        }
    }

    /// `static void Cmd_trydobeatup(void)` (battle_script_commands.c:8874)
    pub fn cmd_trydobeatup(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let player = self.get_battler_side(a) == B_SIDE_PLAYER as u8;
        let (party, msize) = self.c3_party(player);
        let c0 = self.battle_communication(0);

        if self.get(self.battle_mons(t as usize).hp()) == 0 {
            self.c3_jump(1);
        } else {
            let before_loop = self.get(c0);
            while self.get(c0) < PARTY_SIZE as u8 {
                let mon = party + self.get(c0) as u32 * msize;
                if self.get_mon_data(mon, MON_DATA_HP) != 0
                    && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
                    && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != self.e.species_egg as u32
                    && self.get_mon_data(mon, MON_DATA_STATUS) == 0
                {
                    break;
                }
                self.update(c0, |x| x.wrapping_add(1));
            }
            if self.get(c0) < PARTY_SIZE as u8 {
                // PREPARE_MON_NICK_WITH_PREFIX_BUFFER: text
                self.adv(9);

                let mon = party + self.get(c0) as u32 * msize;
                let species = self.get_mon_data(mon, MON_DATA_SPECIES);
                let base_attack = self.get(self.species_info(species as usize).base_attack()) as i32;
                self.set(self.battle_move_damage(), base_attack);
                let cur = self.get(self.current_move());
                let power = self.get(self.battle_moves(cur as usize).power()) as i32;
                self.update(self.battle_move_damage(), |x| x.wrapping_mul(power));
                // (GetMonData(..., MON_DATA_LEVEL) * 2 / 5 + 2): u32 arithmetic
                let level = self.get_mon_data(mon, MON_DATA_LEVEL);
                let lv = level.wrapping_mul(2) / 5 + 2;
                self.update(self.battle_move_damage(), |x| (x as u32).wrapping_mul(lv) as i32);
                let tsp = self.get(self.battle_mons(t as usize).species());
                let base_def = self.get(self.species_info(tsp as usize).base_defense()) as i32;
                if base_def == 0 {
                    self.unsupported("division by zero in Cmd_trydobeatup");
                }
                self.update(self.battle_move_damage(), |x| x / base_def);
                self.update(self.battle_move_damage(), |x| x / 50 + 2);
                if self.get(self.protect_structs(a as usize).helping_hand()) != 0 {
                    self.update(self.battle_move_damage(), |x| x.wrapping_mul(15) / 10);
                }
                self.update(c0, |x| x.wrapping_add(1));
            } else if before_loop != 0 {
                self.c3_jump(1);
            } else {
                self.c3_jump(5);
            }
        }
    }

    /// `static void Cmd_setsemiinvulnerablebit(void)` (battle_script_commands.c:8921)
    pub fn cmd_setsemiinvulnerablebit(&mut self) {
        let a = self.c3_atk();
        let cur = self.get(self.current_move()) as u32;
        if cur == MOVE_FLY || cur == MOVE_BOUNCE {
            self.c3_or_status3(a, STATUS3_ON_AIR);
        } else if cur == MOVE_DIG {
            self.c3_or_status3(a, STATUS3_UNDERGROUND);
        } else if cur == MOVE_DIVE {
            self.c3_or_status3(a, STATUS3_UNDERWATER);
        }
        self.adv(1);
    }

    /// `static void Cmd_clearsemiinvulnerablebit(void)` (battle_script_commands.c:8940)
    pub fn cmd_clearsemiinvulnerablebit(&mut self) {
        let a = self.c3_atk();
        let cur = self.get(self.current_move()) as u32;
        if cur == MOVE_FLY || cur == MOVE_BOUNCE {
            self.c3_and_status3(a, !STATUS3_ON_AIR);
        } else if cur == MOVE_DIG {
            self.c3_and_status3(a, !STATUS3_UNDERGROUND);
        } else if cur == MOVE_DIVE {
            self.c3_and_status3(a, !STATUS3_UNDERWATER);
        }
        self.adv(1);
    }

    /// `static void Cmd_setminimize(void)` (battle_script_commands.c:8959)
    pub fn cmd_setminimize(&mut self) {
        if self.get(self.hit_marker()) & HITMARKER_OBEYS != 0 {
            let a = self.c3_atk();
            self.c3_or_status3(a, STATUS3_MINIMIZED);
        }
        self.adv(1);
    }

    /// `static void Cmd_sethail(void)` (battle_script_commands.c:8967)
    pub fn cmd_sethail(&mut self) {
        if self.get(self.battle_weather()) as u32 & B_WEATHER_HAIL != 0 {
            self.c3_or_result(MOVE_RESULT_MISSED);
            self.c3_multistring(B_MSG_WEATHER_FAILED);
        } else {
            self.set(self.battle_weather(), B_WEATHER_HAIL_TEMPORARY as u16);
            self.c3_multistring(B_MSG_STARTED_HAIL);
            self.set(self.wish_future_knock().weather_duration(), 5);
        }
        self.adv(1);
    }

    /// `static void Cmd_trymemento(void)` (battle_script_commands.c:8984)
    pub fn cmd_trymemento(&mut self) {
        let t = self.c3_tgt();
        let m = self.battle_mons(t as usize);
        if self.get(m.stat_stages(STAT_ATK as usize)) == MIN_STAT_STAGE as i8
            && self.get(m.stat_stages(STAT_SPATK as usize)) == MIN_STAT_STAGE as i8
            && self.get(self.battle_communication(MISS_TYPE as usize)) != B_MSG_PROTECTED as u8
        {
            self.c3_jump(1);
        } else {
            let a = self.c3_atk();
            self.set(self.active_battler(), a);
            let hp = self.get(self.battle_mons(a as usize).hp()) as i32;
            self.set(self.battle_move_damage(), hp);
            self.btl_controller_emit_health_bar_update(BUFFER_A as u8, INSTANT_HP_BAR_DROP as u16);
            self.mark_battler_for_controller_exec(a);
            self.adv(5);
        }
    }

    /// `static void Cmd_setforcedtarget(void)` (battle_script_commands.c:9005)
    pub fn cmd_setforcedtarget(&mut self) {
        let a = self.c3_atk();
        let side = self.get_battler_side(a) as usize;
        self.set(self.side_timers(side).followme_timer(), 1);
        let side = self.get_battler_side(a) as usize;
        self.set(self.side_timers(side).followme_target(), a);
        self.adv(1);
    }

    /// `static void Cmd_setcharge(void)` (battle_script_commands.c:9012)
    pub fn cmd_setcharge(&mut self) {
        let a = self.c3_atk();
        self.c3_or_status3(a, STATUS3_CHARGED_UP);
        let d = self.disable_structs(a as usize);
        self.set(d.charge_timer(), 2);
        self.set(d.charge_timer_start_value(), 2);
        self.adv(1);
    }

    /// `static void Cmd_callterrainattack(void)` (battle_script_commands.c:9021)
    pub fn cmd_callterrainattack(&mut self) {
        self.c3_and_hit_marker(!HITMARKER_ATTACKSTRING_PRINTED);
        let table = self.sym_addr_in("sNaturePowerMoves", "battle_script_commands.o");
        let terrain = self.get(self.battle_terrain()) as u32;
        let mv = self.r16(table + terrain * 2);
        self.set(self.current_move(), mv);
        let t = self.get_move_target(mv, NO_TARGET_OVERRIDE as u8);
        self.set(self.battler_target(), t);
        let s = self.c3_move_effect_script(mv);
        self.battle_script_push(s);
        self.adv(1);
    }

    /// `static void Cmd_cureifburnedparalysedorpoisoned(void)` (battle_script_commands.c:9031)
    pub fn cmd_cureifburnedparalysedorpoisoned(&mut self) {
        let a = self.c3_atk();
        let s1 = self.battle_mons(a as usize).status1();
        if self.get(s1) & (STATUS1_POISON | STATUS1_BURN | STATUS1_PARALYSIS | STATUS1_TOXIC_POISON) != 0 {
            self.set(s1, 0);
            self.adv(5);
            self.set(self.active_battler(), a);
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, s1.addr);
            self.mark_battler_for_controller_exec(a);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_settorment(void)` (battle_script_commands.c:9047)
    pub fn cmd_settorment(&mut self) {
        let t = self.c3_tgt();
        if self.get(self.battle_mons(t as usize).status2()) & STATUS2_TORMENT != 0 {
            self.c3_jump(1);
        } else {
            self.c3_or_status2(t, STATUS2_TORMENT);
            self.adv(5);
        }
    }

    /// `static void Cmd_jumpifnodamage(void)` (battle_script_commands.c:9060)
    pub fn cmd_jumpifnodamage(&mut self) {
        let a = self.c3_atk();
        let ps = self.protect_structs(a as usize);
        if self.get(ps.physical_dmg()) != 0 || self.get(ps.special_dmg()) != 0 {
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_settaunt(void)` (battle_script_commands.c:9068)
    pub fn cmd_settaunt(&mut self) {
        let t = self.c3_tgt();
        let d = self.disable_structs(t as usize);
        if self.get(d.taunt_timer()) == 0 {
            self.set(d.taunt_timer(), 2);
            self.set(d.taunt_timer2(), 2);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_trysethelpinghand(void)` (battle_script_commands.c:9082)
    pub fn cmd_trysethelpinghand(&mut self) {
        let a = self.c3_atk();
        let pos = self.get_battler_position(a);
        let t = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
        self.set(self.battler_target(), t);

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
            && !self.c3_absent(t)
            && self.get(self.protect_structs(a as usize).helping_hand()) == 0
            && self.get(self.protect_structs(t as usize).helping_hand()) == 0
        {
            self.set(self.protect_structs(t as usize).helping_hand(), 1);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_tryswapitems(void)` (battle_script_commands.c:9101)
    pub fn cmd_tryswapitems(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let flags = self.get(self.battle_type_flags());
        // Whether this is a "regular" battle: Emerald `!(flags & (LINK | EREADER | FRONTIER |
        // SECRET_BASE | RECORDED_LINK))`; FireRed `!(flags & (LINK | BATTLE_TOWER | EREADER)) &&
        // gTrainerBattleOpponent_A != TRAINER_SECRET_BASE`.
        let regular = if self.firered() {
            flags & (BATTLE_TYPE_LINK | BATTLE_TYPE_BATTLE_TOWER | BATTLE_TYPE_EREADER_TRAINER) == 0
                && self.get(self.trainer_battle_opponent_a()) as u32 != TRAINER_SECRET_BASE
        } else {
            let special = BATTLE_TYPE_LINK | BATTLE_TYPE_EREADER_TRAINER | emerald::BATTLE_TYPE_FRONTIER | emerald::BATTLE_TYPE_SECRET_BASE | emerald::BATTLE_TYPE_RECORDED_LINK;
            flags & special == 0
        };
        // Trainer Hill (Emerald) / Trainer Tower (FireRed)
        let no_swap = if self.firered() { firered::BATTLE_TYPE_TRAINER_TOWER } else { emerald::BATTLE_TYPE_TRAINER_HILL };
        // IS_ITEM_MAIL: the twelve mail items, ITEM_ORANGE_MAIL to ITEM_RETRO_MAIL
        let is_mail = |item: u16| (ITEM_ORANGE_MAIL..=ITEM_RETRO_MAIL).contains(&(item as u32));

        if flags & no_swap != 0 || (self.get_battler_side(a) == B_SIDE_OPPONENT as u8 && regular) {
            self.c3_jump(1);
        } else {
            let side_attacker = self.get_battler_side(a);
            let side_target = self.get_battler_side(t);
            let w = self.wish_future_knock();
            let api = self.get(self.battler_party_indexes(a as usize)) as u32;
            let tpi = self.get(self.battler_party_indexes(t as usize)) as u32;
            let ai = self.get(self.battle_mons(a as usize).item());
            let ti = self.get(self.battle_mons(t as usize).item());

            if regular
                && (self.get(w.knocked_off_mons(side_attacker as usize)) as u32 & (1u32 << api) != 0
                    || self.get(w.knocked_off_mons(side_target as usize)) as u32 & (1u32 << tpi) != 0)
            {
                self.c3_jump(1);
            } else if (ai == ITEM_NONE as u16 && ti == ITEM_NONE as u16) || ai == ITEM_ENIGMA_BERRY as u16 || ti == ITEM_ENIGMA_BERRY as u16 || is_mail(ai) || is_mail(ti) {
                self.c3_jump(1);
            } else if self.get(self.battle_mons(t as usize).ability()) == ABILITY_STICKY_HOLD as u8 {
                self.c3_goto("BattleScript_StickyHoldActivates");
                let ab = self.get(self.battle_mons(t as usize).ability());
                self.set(self.last_used_ability(), ab);
                self.record_ability_battle(t, ab);
            } else {
                let new_item_atk = self.battle_struct().changed_items(a as usize);
                let old_item_atk = self.get(self.battle_mons(a as usize).item());
                let ti = self.get(self.battle_mons(t as usize).item());
                self.set(new_item_atk, ti);

                self.set(self.battle_mons(a as usize).item(), ITEM_NONE as u16);
                self.set(self.battle_mons(t as usize).item(), old_item_atk);

                self.set(self.active_battler(), a);
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, new_item_atk.addr);
                self.mark_battler_for_controller_exec(a);

                self.set(self.active_battler(), t);
                let p = self.battle_mons(t as usize).item().addr;
                self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, p);
                self.mark_battler_for_controller_exec(t);

                let ct = self.battle_struct().choiced_move(t as usize).addr;
                self.w8(ct, 0);
                self.w8(ct + 1, 0);
                let ca = self.battle_struct().choiced_move(a as usize).addr;
                self.w8(ca, 0);
                self.w8(ca + 1, 0);

                self.adv(5);

                // PREPARE_ITEM_BUFFER x2: text
                let new_item = self.get(new_item_atk);
                if old_item_atk != ITEM_NONE as u16 && new_item != ITEM_NONE as u16 {
                    self.c3_multistring(B_MSG_ITEM_SWAP_BOTH);
                } else if old_item_atk == ITEM_NONE as u16 && new_item != ITEM_NONE as u16 {
                    self.c3_multistring(B_MSG_ITEM_SWAP_TAKEN);
                } else {
                    self.c3_multistring(B_MSG_ITEM_SWAP_GIVEN);
                }
            }
        }
    }

    /// `static void Cmd_trycopyability(void)` (battle_script_commands.c:9189)
    pub fn cmd_trycopyability(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let ab = self.get(self.battle_mons(t as usize).ability());
        if ab != ABILITY_NONE as u8 && ab != ABILITY_WONDER_GUARD as u8 {
            self.set(self.battle_mons(a as usize).ability(), ab);
            let ab = self.get(self.battle_mons(t as usize).ability());
            self.set(self.last_used_ability(), ab);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_trywish(void)` (battle_script_commands.c:9204)
    pub fn cmd_trywish(&mut self) {
        let w = self.wish_future_knock();
        match self.ib(1) {
            0 => {
                // use wish
                let a = self.c3_atk();
                if self.get(w.wish_counter(a as usize)) == 0 {
                    self.set(w.wish_counter(a as usize), 2);
                    let pi = self.get(self.battler_party_indexes(a as usize));
                    self.set(w.wish_mon_id(a as usize), pi as u8);
                    self.adv(6);
                } else {
                    self.c3_jump(2);
                }
            }
            1 => {
                // heal effect; PREPARE_MON_NICK_WITH_PREFIX_BUFFER: text
                let t = self.c3_tgt();
                let m = self.battle_mons(t as usize);
                self.set(self.battle_move_damage(), (self.get(m.max_hp()) / 2) as i32);
                if self.get(self.battle_move_damage()) == 0 {
                    self.set(self.battle_move_damage(), 1);
                }
                self.update(self.battle_move_damage(), |x| x.wrapping_mul(-1));

                if self.get(m.hp()) == self.get(m.max_hp()) {
                    self.c3_jump(2);
                } else {
                    self.adv(6);
                }
            }
            _ => {}
        }
    }

    /// `static void Cmd_trysetroots(void)` (battle_script_commands.c:9238)
    pub fn cmd_trysetroots(&mut self) {
        let a = self.c3_atk();
        if self.get(self.statuses3(a as usize)) & STATUS3_ROOTED != 0 {
            self.c3_jump(1);
        } else {
            self.c3_or_status3(a, STATUS3_ROOTED);
            self.adv(5);
        }
    }

    /// `static void Cmd_doubledamagedealtifdamaged(void)` (battle_script_commands.c:9251)
    pub fn cmd_doubledamagedealtifdamaged(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let ps = self.protect_structs(a as usize);
        if (self.get(ps.physical_dmg()) != 0 && self.get(ps.physical_battler_id()) == t) || (self.get(ps.special_dmg()) != 0 && self.get(ps.special_battler_id()) == t) {
            self.set(self.battle_scripting().dmg_multiplier(), 2);
        }
        self.adv(1);
    }

    /// `static void Cmd_setyawn(void)` (battle_script_commands.c:9264)
    pub fn cmd_setyawn(&mut self) {
        let t = self.c3_tgt();
        if self.get(self.statuses3(t as usize)) & STATUS3_YAWN != 0 || self.get(self.battle_mons(t as usize).status1()) & STATUS1_ANY != 0 {
            self.c3_jump(1);
        } else {
            // STATUS3_YAWN_TURN(2)
            self.c3_or_status3(t, (2 << 11) & STATUS3_YAWN);
            self.adv(5);
        }
    }

    /// `static void Cmd_setdamagetohealthdifference(void)` (battle_script_commands.c:9278)
    pub fn cmd_setdamagetohealthdifference(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let thp = self.get(self.battle_mons(t as usize).hp()) as i32;
        let ahp = self.get(self.battle_mons(a as usize).hp()) as i32;
        if thp <= ahp {
            self.c3_jump(1);
        } else {
            self.set(self.battle_move_damage(), thp - ahp);
            self.adv(5);
        }
    }

    /// `static void Cmd_scaledamagebyhealthratio(void)` (battle_script_commands.c:9291)
    pub fn cmd_scaledamagebyhealthratio(&mut self) {
        if self.get(self.dynamic_base_power()) == 0 {
            let cur = self.get(self.current_move());
            let power = self.get(self.battle_moves(cur as usize).power()) as i32;
            let a = self.c3_atk();
            let m = self.battle_mons(a as usize);
            let max_hp = self.get(m.max_hp()) as i32;
            if max_hp == 0 {
                self.unsupported("division by zero in Cmd_scaledamagebyhealthratio");
            }
            let v = self.get(m.hp()) as i32 * power / max_hp;
            self.set(self.dynamic_base_power(), v as u16);
            if self.get(self.dynamic_base_power()) == 0 {
                self.set(self.dynamic_base_power(), 1);
            }
        }
        self.adv(1);
    }

    /// `static void Cmd_tryswapabilities(void)` (battle_script_commands.c:9304)
    pub fn cmd_tryswapabilities(&mut self) {
        let a = self.c3_atk();
        let t = self.c3_tgt();
        let aa = self.get(self.battle_mons(a as usize).ability());
        let ta = self.get(self.battle_mons(t as usize).ability());
        if (aa == ABILITY_NONE as u8 && ta == ABILITY_NONE as u8)
            || aa == ABILITY_WONDER_GUARD as u8
            || ta == ABILITY_WONDER_GUARD as u8
            || self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT != 0
        {
            self.c3_jump(1);
        } else {
            let ability_atk = aa;
            self.set(self.battle_mons(a as usize).ability(), ta);
            self.set(self.battle_mons(t as usize).ability(), ability_atk);
            self.adv(5);
        }
    }

    /// `static void Cmd_tryimprison(void)` (battle_script_commands.c:9324)
    pub fn cmd_tryimprison(&mut self) {
        let a = self.c3_atk();
        if self.get(self.statuses3(a as usize)) & STATUS3_IMPRISONED_OTHERS != 0 {
            self.c3_jump(1);
        } else {
            let side_attacker = self.get_battler_side(a);
            self.pressure_pp_lose_on_using_imprison(a);
            let mut battler_id: u8 = 0;
            while battler_id < self.get(self.battlers_count()) {
                if side_attacker != self.get_battler_side(battler_id) {
                    let mut attacker_move_id = 0usize;
                    while attacker_move_id < MAX_MON_MOVES as usize {
                        let am = self.get(self.battle_mons(a as usize).moves(attacker_move_id));
                        let mut i = 0usize;
                        while i < MAX_MON_MOVES as usize {
                            if am == self.get(self.battle_mons(battler_id as usize).moves(i)) && am != MOVE_NONE as u16 {
                                break;
                            }
                            i += 1;
                        }
                        if i != MAX_MON_MOVES as usize {
                            break;
                        }
                        attacker_move_id += 1;
                    }
                    if attacker_move_id != MAX_MON_MOVES as usize {
                        self.c3_or_status3(a, STATUS3_IMPRISONED_OTHERS);
                        self.adv(5);
                        break;
                    }
                }
                battler_id += 1;
            }
            if battler_id == self.get(self.battlers_count()) {
                self.c3_jump(1);
            }
        }
    }

    /// `static void Cmd_trysetgrudge(void)` (battle_script_commands.c:9366)
    pub fn cmd_trysetgrudge(&mut self) {
        let a = self.c3_atk();
        if self.get(self.statuses3(a as usize)) & STATUS3_GRUDGE != 0 {
            self.c3_jump(1);
        } else {
            self.c3_or_status3(a, STATUS3_GRUDGE);
            self.adv(5);
        }
    }

    /// `static void Cmd_weightdamagecalculation(void)` (battle_script_commands.c:9379)
    pub fn cmd_weightdamagecalculation(&mut self) {
        let table = self.sym_addr_in("sWeightToDamageTable", "battle_script_commands.o");
        let entry = |b: &Battle, i: i32| b.r16(table + i as u32 * 2);
        let t = self.c3_tgt();
        let mut i: i32 = 0;
        while entry(self, i) != 0xFFFF {
            let species = self.get(self.battle_mons(t as usize).species());
            let dex = self.species_to_national_pokedex_num(species);
            if entry(self, i) > self.get_pokedex_height_weight(dex, 1) {
                break;
            }
            i += 2;
        }

        if entry(self, i) != 0xFFFF {
            let v = entry(self, i + 1);
            self.set(self.dynamic_base_power(), v);
        } else {
            self.set(self.dynamic_base_power(), 120);
        }
        self.adv(1);
    }

    /// `static void Cmd_assistattackselect(void)` (battle_script_commands.c:9396)
    pub fn cmd_assistattackselect(&mut self) {
        let a = self.c3_atk();
        let mut chooseable_moves_no: i32 = 0;
        let valid_moves = self.battle_struct().assist_possible_moves(0).addr;

        let player = self.c3_side_macro(a) == B_SIDE_PLAYER as u8;
        let (party, msize) = self.c3_party(player);

        for mon_id in 0..PARTY_SIZE as i32 {
            if mon_id == self.get(self.battler_party_indexes(a as usize)) as i32 {
                continue;
            }
            let mon = party + mon_id as u32 * msize;
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == self.e.species_egg as u32 {
                continue;
            }

            for move_id in 0..MAX_MON_MOVES {
                let mut i: i32 = 0;
                let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_id) as u16;

                if self.is_invalid_for_sleep_talk_or_assist(mv) {
                    continue;
                }

                while self.c3_forbidden(i) != ASSIST_FORBIDDEN_END && mv != self.c3_forbidden(i) {
                    i += 1;
                }

                if self.c3_forbidden(i) != ASSIST_FORBIDDEN_END {
                    continue;
                }
                if mv == MOVE_NONE as u16 {
                    continue;
                }

                self.w16(valid_moves + chooseable_moves_no as u32 * 2, mv);
                chooseable_moves_no += 1;
            }
        }
        if chooseable_moves_no != 0 {
            self.c3_and_hit_marker(!HITMARKER_ATTACKSTRING_PRINTED);
            let r = (self.random("Cmd_assistattackselect") & 0xFF) as i32;
            let idx = (r * chooseable_moves_no) >> 8;
            let mv = self.r16(valid_moves + idx as u32 * 2);
            self.set(self.called_move(), mv);
            let t = self.get_move_target(mv, NO_TARGET_OVERRIDE as u8);
            self.set(self.battler_target(), t);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_trysetmagiccoat(void)` (battle_script_commands.c:9449)
    pub fn cmd_trysetmagiccoat(&mut self) {
        let a = self.c3_atk();
        self.set(self.battler_target(), a);
        self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
        if self.get(self.current_turn_action_number()) as i32 == self.get(self.battlers_count()) as i32 - 1 {
            // moves last turn
            self.c3_jump(1);
        } else {
            self.set(self.protect_structs(a as usize).bounce_move(), 1);
            self.adv(5);
        }
    }

    /// `static void Cmd_trysetsnatch(void)` (battle_script_commands.c:9465)
    pub fn cmd_trysetsnatch(&mut self) {
        let a = self.c3_atk();
        self.set(self.special_statuses(a as usize).pp_not_affected_by_pressure(), 1);
        if self.get(self.current_turn_action_number()) as i32 == self.get(self.battlers_count()) as i32 - 1 {
            self.c3_jump(1);
        } else {
            self.set(self.protect_structs(a as usize).steal_move(), 1);
            self.adv(5);
        }
    }

    /// `static void Cmd_trygetintimidatetarget(void)` (battle_script_commands.c:9479)
    pub fn cmd_trygetintimidatetarget(&mut self) {
        let ib = self.get(self.battle_struct().intimidate_battler());
        self.set(self.battle_scripting().battler(), ib);
        let sb = self.get(self.battle_scripting().battler());
        let side = self.get_battler_side(sb);

        // PREPARE_ABILITY_BUFFER: text

        while self.get(self.battler_target()) < self.get(self.battlers_count()) {
            let t = self.c3_tgt();
            if self.get_battler_side(t) == side {
                self.set(self.battler_target(), t.wrapping_add(1));
                continue;
            }
            if !self.c3_absent(t) {
                break;
            }
            self.set(self.battler_target(), t.wrapping_add(1));
        }

        if self.get(self.battler_target()) >= self.get(self.battlers_count()) {
            self.c3_jump(1);
        } else {
            self.adv(5);
        }
    }

    /// `static void Cmd_switchoutabilities(void)` (battle_script_commands.c:9502)
    pub fn cmd_switchoutabilities(&mut self) {
        let case_id = self.ib(1);
        let b = self.get_battler_for_battle_script(case_id);
        self.set(self.active_battler(), b);

        if self.get(self.battle_mons(b as usize).ability()) == ABILITY_NATURAL_CURE as u8 {
            let s1 = self.battle_mons(b as usize).status1();
            self.set(s1, 0);
            let pi = self.get(self.battle_struct().battler_party_indexes(b as usize)) as u32;
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, (1u32 << pi) as u8, 4, s1.addr);
            self.mark_battler_for_controller_exec(b);
        }
        self.adv(2);
    }

    /// `static void Cmd_jumpifhasnohp(void)` (battle_script_commands.c:9521)
    pub fn cmd_jumpifhasnohp(&mut self) {
        let case_id = self.ib(1);
        let b = self.get_battler_for_battle_script(case_id);
        self.set(self.active_battler(), b);
        if self.get(self.battle_mons(b as usize).hp()) == 0 {
            self.c3_jump(2);
        } else {
            self.adv(6);
        }
    }

    /// `static void Cmd_getsecretpowereffect(void)` (battle_script_commands.c:9531)
    pub fn cmd_getsecretpowereffect(&mut self) {
        let effect = match self.get(self.battle_terrain()) as u32 {
            BATTLE_TERRAIN_GRASS => MOVE_EFFECT_POISON,
            BATTLE_TERRAIN_LONG_GRASS => MOVE_EFFECT_SLEEP,
            BATTLE_TERRAIN_SAND => MOVE_EFFECT_ACC_MINUS_1,
            BATTLE_TERRAIN_UNDERWATER => MOVE_EFFECT_DEF_MINUS_1,
            BATTLE_TERRAIN_WATER => MOVE_EFFECT_ATK_MINUS_1,
            BATTLE_TERRAIN_POND => MOVE_EFFECT_SPD_MINUS_1,
            BATTLE_TERRAIN_MOUNTAIN => MOVE_EFFECT_CONFUSION,
            BATTLE_TERRAIN_CAVE => MOVE_EFFECT_FLINCH,
            _ => MOVE_EFFECT_PARALYSIS,
        };
        self.set(self.battle_communication(MOVE_EFFECT_BYTE as usize), effect as u8);
        self.adv(1);
    }

    /// `static void Cmd_pickup(void)` (battle_script_commands.c:9566). pret's version differs
    /// only in how it asks for the Battle Pyramid (`CurrentBattlePyramidLocation() !=
    /// PYRAMID_LOCATION_NONE` for `InBattlePyramid()`), the same test.
    pub fn cmd_pickup(&mut self) {
        if self.firered() {
            return self.c3_pickup_fr();
        }
        let msize = Pokemon::sizeof(self.l);
        let party = self.player_party(0).addr;

        if self.in_battle_pike() {
        } else if self.in_battle_pyramid() != 0 {
            for i in 0..PARTY_SIZE as u32 {
                let mon = party + i * msize;
                let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
                let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;

                let ability = if self.get_mon_data(mon, MON_DATA_ABILITY_NUM) != 0 {
                    self.get(self.species_info(species as usize).abilities(1))
                } else {
                    self.get(self.species_info(species as usize).abilities(0))
                };

                if ability == ABILITY_PICKUP as u8
                    && species != SPECIES_NONE as u16
                    && species != self.e.species_egg
                    && held_item == ITEM_NONE as u16
                    && (self.random("Cmd_pickup") % 10) == 0
                {
                    let held_item = self.get_battle_pyramid_pickup_item_id();
                    self.c3_set_mon_data_u16(mon, MON_DATA_HELD_ITEM, held_item);
                }
            }
        } else {
            let items = self.sym_addr_in("sPickupItems", "battle_script_commands.o");
            let rare = self.sym_addr_in("sRarePickupItems", "battle_script_commands.o");
            let probs = self.sym_addr_in("sPickupProbabilities", "battle_script_commands.o");
            for i in 0..PARTY_SIZE as u32 {
                let mon = party + i * msize;
                let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
                let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;

                let ability = if self.get_mon_data(mon, MON_DATA_ABILITY_NUM) != 0 {
                    self.get(self.species_info(species as usize).abilities(1))
                } else {
                    self.get(self.species_info(species as usize).abilities(0))
                };

                if ability == ABILITY_PICKUP as u8
                    && species != SPECIES_NONE as u16
                    && species != self.e.species_egg
                    && held_item == ITEM_NONE as u16
                    && (self.random("Cmd_pickup") % 10) == 0
                {
                    let rand = (self.random("Cmd_pickup") % 100) as i32;
                    let mut lvl_div_by_10 = (self.get_mon_data(mon, MON_DATA_LEVEL).wrapping_sub(1) / 10) as u8;
                    if lvl_div_by_10 > 9 {
                        lvl_div_by_10 = 9;
                    }

                    // ARRAY_COUNT(sPickupProbabilities) == 9
                    for j in 0..9i32 {
                        if self.r8(probs + j as u32) as i32 > rand {
                            // SetMonData(..., &sPickupItems[lvlDivBy10 + j]): a pointer into ROM
                            let p = items + (lvl_div_by_10 as u32 + j as u32) * 2;
                            self.set_mon_data(mon, MON_DATA_HELD_ITEM as i32, p);
                            break;
                        } else if rand == 99 || rand == 98 {
                            let p = rare + (lvl_div_by_10 as u32 + (99 - rand) as u32) * 2;
                            self.set_mon_data(mon, MON_DATA_HELD_ITEM as i32, p);
                            break;
                        }
                    }
                }
            }
        }
        self.adv(1);
    }

    /// FireRed's `Cmd_pickup` (battle_script_commands.c:9265): one fixed table, no level bands.
    /// The stp build first gives TM10 to the first eligible mon, without drawing, while
    /// `FLAG_STP_PICKUP_HIDDEN_POWER` is set.
    fn c3_pickup_fr(&mut self) {
        let msize = Pokemon::sizeof(self.l);
        let party = self.player_party(0).addr;
        // `struct PickupItem { u16 itemId; u8 chance; }`: 4 bytes.
        let items = self.sym_addr_in("sPickupItems", "battle_script_commands.o");
        let mut force_tm10_pickup = self.e.stp && self.flag_get(firered::FLAG_STP_PICKUP_HIDDEN_POWER as u16);

        for i in 0..PARTY_SIZE as u32 {
            let mon = party + i * msize;
            let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
            let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
            let ability = if self.get_mon_data(mon, MON_DATA_ABILITY_NUM) != ABILITY_NONE {
                self.get(self.species_info(species as usize).abilities(1))
            } else {
                self.get(self.species_info(species as usize).abilities(0))
            };
            if self.e.stp {
                if ability == ABILITY_PICKUP as u8 && species != SPECIES_NONE as u16 && species != self.e.species_egg && held_item == ITEM_NONE as u16 {
                    if force_tm10_pickup {
                        self.c3_set_mon_data_u16(mon, MON_DATA_HELD_ITEM, ITEM_TM10 as u16);
                        self.flag_clear(firered::FLAG_STP_PICKUP_HIDDEN_POWER as u16);
                        force_tm10_pickup = false;
                    } else if self.random("Cmd_pickup") % 10 == 0 {
                        self.c3_pickup_fr_item(mon, items);
                    }
                }
            } else if ability == ABILITY_PICKUP as u8
                && species != SPECIES_NONE as u16
                && species != self.e.species_egg
                && held_item == ITEM_NONE as u16
                && self.random("Cmd_pickup") % 10 == 0
            {
                self.c3_pickup_fr_item(mon, items);
            }
        }
        self.adv(1);
    }

    /// The item roll of FireRed's `Cmd_pickup`: the first of the 15 entries whose chance is above
    /// `Random() % 100` (else the 16th), given as `&sPickupItems[j]`.
    fn c3_pickup_fr_item(&mut self, mon: u32, items: u32) {
        let random = (self.random("Cmd_pickup") % 100) as i32;
        let mut j: u32 = 0;
        while j < 15 {
            if self.r8(items + j * 4 + 2) as i32 > random {
                break;
            }
            j += 1;
        }
        self.set_mon_data(mon, MON_DATA_HELD_ITEM as i32, items + j * 4);
    }

    /// `static void Cmd_docastformchangeanimation(void)` (battle_script_commands.c:9643)
    pub fn cmd_docastformchangeanimation(&mut self) {
        let b = self.get(self.battle_scripting().battler());
        self.set(self.active_battler(), b);

        let form = self.battle_struct().form_to_change_into();
        if self.get(self.battle_mons(b as usize).status2()) & STATUS2_SUBSTITUTE != 0 {
            self.update(form, |x| x | CASTFORM_SUBSTITUTE as u8);
        }

        let f = self.get(form);
        self.btl_controller_emit_battle_animation(BUFFER_A as u8, B_ANIM_CASTFORM_CHANGE as u8, f as u16);
        self.mark_battler_for_controller_exec(b);
        self.adv(1);
    }

    /// `static void Cmd_trycastformdatachange(void)` (battle_script_commands.c:9656)
    pub fn cmd_trycastformdatachange(&mut self) {
        self.adv(1);
        let b = self.get(self.battle_scripting().battler());
        let form = self.castform_data_type_change(b);
        if form != 0 {
            let s = self.sym_addr("BattleScript_CastformChange");
            self.battle_script_push_cursor_and_callback(s);
            self.set(self.battle_struct().form_to_change_into(), form.wrapping_sub(1));
        }
    }

    /// `static void Cmd_settypebasedhalvers(void)` (battle_script_commands.c:9670)
    pub fn cmd_settypebasedhalvers(&mut self) {
        let mut worked = false;
        let a = self.c3_atk();
        let cur = self.get(self.current_move());

        if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_MUD_SPORT {
            if self.get(self.statuses3(a as usize)) & STATUS3_MUDSPORT == 0 {
                self.c3_or_status3(a, STATUS3_MUDSPORT);
                self.c3_multistring(B_MSG_WEAKEN_ELECTRIC);
                worked = true;
            }
        } else if self.get(self.statuses3(a as usize)) & STATUS3_WATERSPORT == 0 {
            // Water Sport
            self.c3_or_status3(a, STATUS3_WATERSPORT);
            self.c3_multistring(B_MSG_WEAKEN_FIRE);
            worked = true;
        }

        if worked {
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_setweatherballtype(void)` (battle_script_commands.c:9699)
    pub fn cmd_setweatherballtype(&mut self) {
        if self.c3_weather_has_effect() {
            let w = self.get(self.battle_weather()) as u32;
            if w & B_WEATHER_ANY != 0 {
                self.set(self.battle_scripting().dmg_multiplier(), 2);
            }
            let w = self.get(self.battle_weather()) as u32;
            let t = if w & B_WEATHER_RAIN != 0 {
                TYPE_WATER
            } else if w & B_WEATHER_SANDSTORM != 0 {
                TYPE_ROCK
            } else if w & B_WEATHER_SUN != 0 {
                TYPE_FIRE
            } else if w & B_WEATHER_HAIL != 0 {
                TYPE_ICE
            } else {
                TYPE_NORMAL
            };
            self.set(self.battle_struct().dynamic_move_type(), (t | F_DYNAMIC_TYPE_2) as u8);
        }
        self.adv(1);
    }

    /// `static void Cmd_tryrecycleitem(void)` (battle_script_commands.c:9720)
    pub fn cmd_tryrecycleitem(&mut self) {
        let a = self.c3_atk();
        self.set(self.active_battler(), a);
        let used_held_item = self.battle_struct().used_held_items(a as usize);
        if self.get(used_held_item) != ITEM_NONE as u16 && self.get(self.battle_mons(a as usize).item()) == ITEM_NONE as u16 {
            let v = self.get(used_held_item);
            self.set(self.last_used_item(), v);
            self.set(used_held_item, ITEM_NONE as u16);
            let v = self.get(self.last_used_item());
            self.set(self.battle_mons(a as usize).item(), v);

            let p = self.battle_mons(a as usize).item().addr;
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_HELDITEM_BATTLE as u8, 0, 2, p);
            self.mark_battler_for_controller_exec(a);
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_settypetoterrain(void)` (battle_script_commands.c:9743)
    pub fn cmd_settypetoterrain(&mut self) {
        let a = self.c3_atk();
        let table = self.sym_addr_in("sTerrainToType", "battle_script_commands.o");
        let terrain = self.get(self.battle_terrain()) as u32;
        let t = self.r8(table + terrain);
        if !self.c3_is_of_type(a, t) {
            let terrain = self.get(self.battle_terrain()) as u32;
            let t = self.r8(table + terrain);
            self.c3_set_type(a, t);
            // PREPARE_TYPE_BUFFER: text
            self.adv(5);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_pursuitdoubles(void)` (battle_script_commands.c:9759)
    pub fn cmd_pursuitdoubles(&mut self) {
        let a = self.c3_atk();
        let pos = self.get_battler_position(a);
        let b = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
        self.set(self.active_battler(), b);

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
            && !self.c3_absent(b)
            && self.get(self.chosen_action_by_battler(b as usize)) == B_ACTION_USE_MOVE as u8
            && self.get(self.chosen_move_by_battler(b as usize)) == MOVE_PURSUIT as u16
        {
            self.set(self.actions_by_turn_order(b as usize), B_ACTION_TRY_FINISH as u8);
            self.set(self.current_move(), MOVE_PURSUIT as u16);
            self.adv(5);
            self.set(self.battle_scripting().anim_turn(), 1);
            self.set(self.battle_scripting().pursuit_doubles_attacker(), a);
            self.set(self.battler_attacker(), b);
        } else {
            self.c3_jump(1);
        }
    }

    /// `static void Cmd_snatchsetbattlers(void)` (battle_script_commands.c:9781)
    pub fn cmd_snatchsetbattlers(&mut self) {
        let a = self.c3_atk();
        self.set(self.effect_battler(), a);

        let sb = self.get(self.battle_scripting().battler());
        if a == self.c3_tgt() {
            // gBattlerAttacker = gBattlerTarget = gBattleScripting.battler
            self.set(self.battler_target(), sb);
            self.set(self.battler_attacker(), sb);
        } else {
            self.set(self.battler_target(), sb);
        }

        let e = self.get(self.effect_battler());
        self.set(self.battle_scripting().battler(), e);
        self.adv(1);
    }

    /// `static void Cmd_removelightscreenreflect(void)` (battle_script_commands.c:9795)
    pub fn cmd_removelightscreenreflect(&mut self) {
        let a = self.c3_atk();
        let opposing_side = (self.get_battler_side(a) ^ BIT_SIDE as u8) as usize;
        let st = self.side_timers(opposing_side);

        if self.get(st.reflect_timer()) != 0 || self.get(st.lightscreen_timer()) != 0 {
            self.update(self.side_statuses(opposing_side), |x| x & !(SIDE_STATUS_REFLECT as u16));
            self.update(self.side_statuses(opposing_side), |x| x & !(SIDE_STATUS_LIGHTSCREEN as u16));
            self.set(st.reflect_timer(), 0);
            self.set(st.lightscreen_timer(), 0);
            self.set(self.battle_scripting().anim_turn(), 1);
            self.set(self.battle_scripting().anim_targets_hit(), 1);
        } else {
            self.set(self.battle_scripting().anim_turn(), 0);
            self.set(self.battle_scripting().anim_targets_hit(), 0);
        }
        self.adv(1);
    }

    // `Cmd_handleballthrow` (battle_script_commands.c:9817) has no port and is not registered:
    // catching hands the battle over. The commands below run only after a catch.

    /// `static void Cmd_givecaughtmon(void)` (battle_script_commands.c:9965)
    pub fn cmd_givecaughtmon(&mut self) {
        self.unsupported("Cmd_givecaughtmon: catching is not ported")
    }

    /// `static void Cmd_trysetcaughtmondexflags(void)` (battle_script_commands.c:9995)
    pub fn cmd_trysetcaughtmondexflags(&mut self) {
        self.unsupported("Cmd_trysetcaughtmondexflags: catching is not ported")
    }

    /// `static void Cmd_displaydexinfo(void)` (battle_script_commands.c:10011)
    pub fn cmd_displaydexinfo(&mut self) {
        self.unsupported("Cmd_displaydexinfo: catching is not ported")
    }

    /// `void HandleBattleWindow(u8 xStart, u8 yStart, u8 xEnd, u8 yEnd, u8 flags)`
    /// (battle_script_commands.c:10062): it only fills BG tilemap buffers.
    pub fn handle_battle_window(&mut self, x_start: u8, y_start: u8, x_end: u8, y_end: u8, flags: u8) {
        let _ = (x_start, y_start, x_end, y_end, flags);
        // display
    }

    /// `void BattleCreateYesNoCursorAt(u8 cursorPosition)` (battle_script_commands.c:10110)
    pub fn battle_create_yes_no_cursor_at(&mut self, cursor_position: u8) {
        let _ = cursor_position;
        // display
    }

    /// `void BattleDestroyYesNoCursorAt(u8 cursorPosition)` (battle_script_commands.c:10120)
    pub fn battle_destroy_yes_no_cursor_at(&mut self, cursor_position: u8) {
        let _ = cursor_position;
        // display
    }

    /// `static void Cmd_trygivecaughtmonnick(void)` (battle_script_commands.c:10130)
    pub fn cmd_trygivecaughtmonnick(&mut self) {
        self.unsupported("Cmd_trygivecaughtmonnick: catching is not ported")
    }

    /// `static void Cmd_subattackerhpbydmg(void)` (battle_script_commands.c:10206)
    pub fn cmd_subattackerhpbydmg(&mut self) {
        let a = self.c3_atk();
        let dmg = self.get(self.battle_move_damage());
        self.update(self.battle_mons(a as usize).hp(), |x| (x as i32).wrapping_sub(dmg) as u16);
        self.adv(1);
    }

    /// `static void Cmd_removeattackerstatus1(void)` (battle_script_commands.c:10212)
    pub fn cmd_removeattackerstatus1(&mut self) {
        let a = self.c3_atk();
        self.set(self.battle_mons(a as usize).status1(), 0);
        self.adv(1);
    }

    /// `static void Cmd_finishaction(void)` (battle_script_commands.c:10218)
    pub fn cmd_finishaction(&mut self) {
        self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
    }

    /// `static void Cmd_finishturn(void)` (battle_script_commands.c:10223)
    pub fn cmd_finishturn(&mut self) {
        self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
        let n = self.get(self.battlers_count());
        self.set(self.current_turn_action_number(), n);
    }

    /// `static void Cmd_trainerslideout(void)` (battle_script_commands.c:10229)
    pub fn cmd_trainerslideout(&mut self) {
        let pos = self.ib(1);
        let b = self.get_battler_at_position(pos);
        self.set(self.active_battler(), b);
        self.btl_controller_emit_trainer_slide_back(BUFFER_A as u8);
        self.mark_battler_for_controller_exec(b);
        self.adv(2);
    }

    /// `static void Cmd_stpvarinc(void)` (battle_script_commands.c:10238): the owner's build only
    /// (pret has no such command): `StpVar_Inc(T2_READ_16(gBattlescriptCurrInstr + 1))`, that is
    /// `sStpVars[var]++` (stp_vars.c), the blackout counter among them.
    pub fn cmd_stpvarinc(&mut self) {
        if !self.e.stp {
            self.unsupported("Cmd_stpvarinc outside the owner's build");
        }
        let var = self.ih(1) as u32;
        let a = self.sym_addr("sStpVars").wrapping_add(var.wrapping_mul(4));
        let v = self.r32(a);
        self.w32(a, v.wrapping_add(1));
        self.adv(3);
    }
    /// `static void Cmd_handleballthrow(void)`: catching (a wild battle) is not ported.
    pub fn cmd_handleballthrow(&mut self) {
        self.unsupported("Cmd_handleballthrow (catching) is not ported")
    }

}
