//! Ported from the decomp's `battle_util.c` (Emerald, the stp build; see each function's C
//! name). Where the stp build behaves differently from pret's (the cartridges), both are ported
//! and switched on `self.e.stp`: only AbilityBattleEffects' Download and Mummy cases.
//!
//! Text buffer macros (`PREPARE_*_BUFFER`, `StringCopy` into `gBattleTextBuff*`) are dropped
//! (the checker masks them), except where the logic reads the buffer back.

#![allow(clippy::all)]

use crate::consts::emerald as em;
use crate::consts::firered as fr;
use crate::prelude::*;

/// `gBitTable[i]`.
#[inline]
fn bit(i: u32) -> u32 {
    1u32 << (i & 31)
}

/// `STATUS2_INFATUATED_WITH(battler)`.
#[inline]
fn status2_infatuated_with(b: u32) -> u32 {
    bit(b) << 16
}

const B_BUFF_EOS: u8 = 0xFF;
const FLAVOR_SPICY: u8 = 0;
const FLAVOR_DRY: u8 = 1;
const FLAVOR_SWEET: u8 = 2;
const FLAVOR_BITTER: u8 = 3;
const FLAVOR_SOUR: u8 = 4;

// The enums of battle_util.c.
const ENDTURN_ORDER: u8 = 0;
const ENDTURN_REFLECT: u8 = 1;
const ENDTURN_LIGHT_SCREEN: u8 = 2;
const ENDTURN_MIST: u8 = 3;
const ENDTURN_SAFEGUARD: u8 = 4;
const ENDTURN_WISH: u8 = 5;
const ENDTURN_RAIN: u8 = 6;
const ENDTURN_SANDSTORM: u8 = 7;
const ENDTURN_SUN: u8 = 8;
const ENDTURN_HAIL: u8 = 9;
const ENDTURN_FIELD_COUNT: u8 = 10;

const ENDTURN_INGRAIN: u8 = 0;
const ENDTURN_ABILITIES: u8 = 1;
const ENDTURN_ITEMS1: u8 = 2;
const ENDTURN_LEECH_SEED: u8 = 3;
const ENDTURN_POISON: u8 = 4;
const ENDTURN_BAD_POISON: u8 = 5;
const ENDTURN_BURN: u8 = 6;
const ENDTURN_NIGHTMARES: u8 = 7;
const ENDTURN_CURSE: u8 = 8;
const ENDTURN_WRAP: u8 = 9;
const ENDTURN_UPROAR: u8 = 10;
const ENDTURN_THRASH: u8 = 11;
const ENDTURN_DISABLE: u8 = 12;
const ENDTURN_ENCORE: u8 = 13;
const ENDTURN_LOCK_ON: u8 = 14;
const ENDTURN_CHARGE: u8 = 15;
const ENDTURN_TAUNT: u8 = 16;
const ENDTURN_YAWN: u8 = 17;
const ENDTURN_ITEMS2: u8 = 18;
const ENDTURN_BATTLER_COUNT: u8 = 19;

const CANCELLER_FLAGS: u8 = 0;
const CANCELLER_ASLEEP: u8 = 1;
const CANCELLER_FROZEN: u8 = 2;
const CANCELLER_TRUANT: u8 = 3;
const CANCELLER_RECHARGE: u8 = 4;
const CANCELLER_FLINCH: u8 = 5;
const CANCELLER_DISABLED: u8 = 6;
const CANCELLER_TAUNTED: u8 = 7;
const CANCELLER_IMPRISONED: u8 = 8;
const CANCELLER_CONFUSED: u8 = 9;
const CANCELLER_PARALYSED: u8 = 10;
const CANCELLER_IN_LOVE: u8 = 11;
const CANCELLER_BIDE: u8 = 12;
const CANCELLER_THAW: u8 = 13;
const CANCELLER_END: u8 = 14;
// FireRed's enum inserts CANCELLER_GHOST after CANCELLER_PARALYSED, so its IN_LOVE..END are the
// above plus one. The stage below is matched on Emerald's numbering; FireRed's tracker values are
// mapped onto it (see `bu_canceller_stage`).
const CANCELLER_GHOST: u8 = 0x80;
const FR_CANCELLER_GHOST: u8 = 11;
const FR_CANCELLER_END: u8 = 15;

const FAINTED_ACTIONS_MAX_CASE: u8 = 7;

const ITEM_NO_EFFECT: u8 = 0;
const ITEM_STATUS_CHANGE: u8 = 1;
const ITEM_EFFECT_OTHER: u8 = 2;
const ITEM_PP_CHANGE: u8 = 3;
const ITEM_HP_CHANGE: u8 = 4;
const ITEM_STATS_CHANGE: u8 = 5;

/// `sSoundMovesTable` (without the `SOUND_MOVES_END` terminator).
const SOUND_MOVES: [u32; 10] = [
    MOVE_GROWL,
    MOVE_ROAR,
    MOVE_SING,
    MOVE_SUPERSONIC,
    MOVE_SCREECH,
    MOVE_SNORE,
    MOVE_UPROAR,
    MOVE_METAL_SOUND,
    MOVE_GRASS_WHISTLE,
    MOVE_HYPER_VOICE,
];

/// `sPkblToEscapeFactor`.
const PKBL_TO_ESCAPE_FACTOR: [[u8; 3]; 5] = [[0, 0, 0], [3, 5, 0], [2, 3, 0], [1, 2, 0], [1, 1, 0]];
/// `sGoNearCounterToCatchFactor`.
const GO_NEAR_COUNTER_TO_CATCH_FACTOR: [u8; 4] = [4, 3, 2, 1];
/// `sGoNearCounterToEscapeFactor`.
const GO_NEAR_COUNTER_TO_ESCAPE_FACTOR: [u8; 4] = [4, 4, 4, 4];

/// `GetCurrentWeather`'s field: `gWeather.currWeather` (`struct Weather` in field_weather.h; the
/// ROM's `GetCurrentWeather` reads `gWeather + 0x6D0`).
const WEATHER_CURR_WEATHER: u32 = 0x6D0;

// --- Helpers (this file's; prefixed so they do not clash with other files' methods) -------------
impl<'e> Battle<'e> {
    #[inline]
    fn bu_count(&self) -> u8 {
        self.get(self.battlers_count())
    }

    #[inline]
    fn bu_att(&self) -> u8 {
        self.get(self.battler_attacker())
    }

    #[inline]
    fn bu_tgt(&self) -> u8 {
        self.get(self.battler_target())
    }

    #[inline]
    fn bu_act(&self) -> u8 {
        self.get(self.active_battler())
    }

    #[inline]
    fn bu_set_att(&mut self, v: u8) {
        self.set(self.battler_attacker(), v)
    }

    #[inline]
    fn bu_set_tgt(&mut self, v: u8) {
        self.set(self.battler_target(), v)
    }

    #[inline]
    fn bu_set_act(&mut self, v: u8) {
        self.set(self.active_battler(), v)
    }

    /// `gAbsentBattlerFlags & gBitTable[b]`.
    #[inline]
    fn bu_absent(&self, b: u8) -> bool {
        self.get(self.absent_battler_flags()) as u32 & bit(b as u32) != 0
    }

    #[inline]
    fn bu_comm(&mut self, i: u32, v: u8) {
        self.set(self.battle_communication(i as usize), v)
    }

    #[inline]
    fn bu_hm_or(&mut self, m: u32) {
        self.update(self.hit_marker(), |v| v | m)
    }

    #[inline]
    fn bu_hm_clr(&mut self, m: u32) {
        self.update(self.hit_marker(), |v| v & !m)
    }

    #[inline]
    fn bu_mon(&self, b: u8) -> BattlePokemon {
        self.battle_mons(b as usize)
    }

    #[inline]
    fn bu_s1(&self, b: u8) -> u32 {
        self.get(self.bu_mon(b).status1())
    }

    #[inline]
    fn bu_s2(&self, b: u8) -> u32 {
        self.get(self.bu_mon(b).status2())
    }

    #[inline]
    fn bu_set_s1(&mut self, b: u8, v: u32) {
        self.set(self.bu_mon(b).status1(), v)
    }

    #[inline]
    fn bu_s3(&self, b: u8) -> u32 {
        self.get(self.statuses3(b as usize))
    }

    #[inline]
    fn bu_hp(&self, b: u8) -> u16 {
        self.get(self.bu_mon(b).hp())
    }

    #[inline]
    fn bu_max_hp(&self, b: u8) -> u16 {
        self.get(self.bu_mon(b).max_hp())
    }

    #[inline]
    fn bu_ability(&self, b: u8) -> u32 {
        self.get(self.bu_mon(b).ability()) as u32
    }

    #[inline]
    fn bu_dmg(&mut self, v: i32) {
        self.set(self.battle_move_damage(), v)
    }

    #[inline]
    fn bu_get_dmg(&self) -> i32 {
        self.get(self.battle_move_damage())
    }

    /// `gBattlescriptCurrInstr = name`.
    #[inline]
    fn bu_goto(&mut self, name: &str) {
        let a = self.sym_addr(name);
        self.set_instr(a)
    }

    /// `BattleScriptExecute(name)`.
    #[inline]
    fn bu_execute(&mut self, name: &str) {
        let a = self.sym_addr(name);
        self.battle_script_execute(a)
    }

    /// `BattleScriptPushCursorAndCallback(name)`.
    #[inline]
    fn bu_push_cb(&mut self, name: &str) {
        let a = self.sym_addr(name);
        self.battle_script_push_cursor_and_callback(a)
    }

    /// The `if (item == ITEM_ENIGMA_BERRY) holdEffect = gEnigmaBerries[b].holdEffect; else
    /// holdEffect = ItemId_GetHoldEffect(item);` idiom.
    fn bu_hold_effect_of(&mut self, b: u8) -> u8 {
        let item = self.get(self.bu_mon(b).item());
        if item as u32 == ITEM_ENIGMA_BERRY {
            self.get(self.enigma_berries(b as usize).hold_effect())
        } else {
            self.item_id_get_hold_effect(item)
        }
    }

    /// `BtlController_EmitSetMonData(BUFFER_A, REQUEST_STATUS_BATTLE, 0, 4, &gBattleMons[b].status1)`.
    fn bu_emit_status1(&mut self, b: u8) {
        let p = self.bu_mon(b).status1().addr;
        self.btl_controller_emit_set_mon_data(BUFFER_A as u8, REQUEST_STATUS_BATTLE as u8, 0, 4, p);
    }

    /// `MOVE_IS_PERMANENT(battler, moveSlot)`.
    fn bu_move_is_permanent(&self, b: u8, slot: u32) -> bool {
        self.bu_s2(b) & STATUS2_TRANSFORMED == 0 && self.get(self.disable_structs(b as usize).mimicked_moves()) & bit(slot) == 0
    }

    /// `TARGET_TURN_DAMAGED`.
    fn bu_target_turn_damaged(&self) -> bool {
        let s = self.special_statuses(self.bu_tgt() as usize);
        self.get(s.physical_dmg()) != 0 || self.get(s.special_dmg()) != 0
    }

    /// `WEATHER_HAS_EFFECT`: `!ABILITY_ON_FIELD(ABILITY_CLOUD_NINE) && !ABILITY_ON_FIELD(ABILITY_AIR_LOCK)`.
    fn bu_weather_has_effect(&mut self) -> bool {
        self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
            && self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0
    }

    /// `IS_BATTLER_OF_TYPE(b, t)`.
    fn bu_is_of_type(&self, b: u8, t: u32) -> bool {
        self.get(self.bu_mon(b).type1()) as u32 == t || self.get(self.bu_mon(b).type2()) as u32 == t
    }

    /// `SET_BATTLER_TYPE(b, t)`.
    fn bu_set_type(&mut self, b: u8, t: u8) {
        self.set(self.bu_mon(b).type1(), t);
        self.set(self.bu_mon(b).type2(), t);
    }

    /// `gBattleScriptsForMoveEffects[effect]` and the other script tables.
    fn bu_table(&self, name: &str, i: u32) -> u32 {
        let t = self.sym_addr(name);
        self.r32(t + 4 * i)
    }

    /// `GetCurrentWeather()` (field_weather.c): `gWeatherPtr->currWeather`.
    fn bu_get_current_weather(&self) -> u8 {
        let w = self.sym_addr("gWeather");
        self.r8(w + WEATHER_CURR_WEATHER)
    }

    /// `gBattleResources->battleScriptsStack`.
    fn bu_scripts_stack(&self) -> BattleScriptsStack {
        self.deref::<BattleScriptsStack>(self.battle_resources().battle_scripts_stack())
    }

    /// `gBattleResources->battleCallbackStack`.
    fn bu_callback_stack(&self) -> BattleCallbacksStack {
        self.deref::<BattleCallbacksStack>(self.battle_resources().battle_callback_stack())
    }

    /// `gBattleResources->flags->flags[b]` (its address).
    fn bu_resource_flags(&self, b: u8) -> u32 {
        let p = self.get(self.battle_resources().flags());
        p + 4 * b as u32
    }

    /// Target selection's absent-target fix-up (shared by HandleAction_UseMove's branches):
    /// `if (gAbsentBattlerFlags & gBitTable[gBattlerTarget]) { ... }`.
    fn bu_fix_absent_target(&mut self) {
        if self.bu_absent(self.bu_tgt()) {
            let att = self.bu_att();
            let tgt = self.bu_tgt();
            if self.get_battler_side(att) != self.get_battler_side(tgt) {
                let p = self.get_battler_position(tgt);
                let t = self.get_battler_at_position(p ^ BIT_FLANK as u8);
                self.bu_set_tgt(t);
            } else {
                let p = self.get_battler_position(att);
                let t = self.get_battler_at_position(p ^ BIT_SIDE as u8);
                self.bu_set_tgt(t);
                if self.bu_absent(self.bu_tgt()) {
                    let p = self.get_battler_position(self.bu_tgt());
                    let t = self.get_battler_at_position(p ^ BIT_FLANK as u8);
                    self.bu_set_tgt(t);
                }
            }
        }
    }

    /// The doubles' random target pick (`if (GetBattlerSide(gBattlerAttacker) == B_SIDE_PLAYER)
    /// { if (Random() & 1) ... }`), into gBattlerTarget.
    fn bu_random_foe_target(&mut self, caller: &'static str) {
        let att = self.bu_att();
        let t = if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
            if self.random(caller) & 1 != 0 {
                self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8)
            } else {
                self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8)
            }
        } else if self.random(caller) & 1 != 0 {
            self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8)
        } else {
            self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8)
        };
        self.bu_set_tgt(t);
    }

    /// The HITMARKER bits HandleAction_NothingIsFainted and HandleAction_ActionFinished clear.
    fn bu_action_hitmarker_mask() -> u32 {
        HITMARKER_DESTINYBOND
            | HITMARKER_IGNORE_SUBSTITUTE
            | HITMARKER_ATTACKSTRING_PRINTED
            | HITMARKER_NO_PPDEDUCT
            | HITMARKER_IGNORE_SAFEGUARD
            | HITMARKER_IGNORE_ON_AIR
            | HITMARKER_IGNORE_UNDERGROUND
            | HITMARKER_IGNORE_UNDERWATER
            | HITMARKER_PASSIVE_DAMAGE
            | HITMARKER_OBEYS
            | HITMARKER_WAKE_UP_CLEAR
            | HITMARKER_SYNCHRONISE_EFFECT
            | HITMARKER_CHARGING
            | HITMARKER_NEVER_SET
    }

    /// `x / y` in C `int` arithmetic, handing the battle over on a division by zero.
    fn bu_div(&self, x: i32, y: i32, what: &str) -> i32 {
        if y == 0 {
            self.unsupported(format!("division by zero in {what}"));
        }
        x.wrapping_div(y)
    }
}

impl<'e> Battle<'e> {
    /// `void HandleAction_UseMove(void)` (battle_util.c:78)
    pub fn handle_action_use_move(&mut self) {
        let mut side: u8;
        let mut var: u8 = 4;

        let att = self.get(self.battler_by_turn_order(self.get(self.current_turn_action_number()) as usize));
        self.bu_set_att(att);

        if self.get(self.battle_struct().absent_battler_flags()) as u32 & bit(att as u32) != 0 {
            self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
            return;
        }

        self.set(self.crit_multiplier(), 1);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        let tracker = self.bu_canceller_tracker();
        self.set(tracker, 0);
        self.set(self.move_result_flags(), 0);
        self.set(self.multi_hit_counter(), 0);
        self.bu_comm(MISS_TYPE, 0);
        let pos = self.get(self.battle_struct().chosen_move_positions(att as usize));
        self.set(self.chosen_move_pos(), pos);
        self.set(self.curr_move_pos(), pos);

        let ds = self.disable_structs(att as usize);
        let mon = self.bu_mon(att);
        // choose move
        if self.get(self.protect_structs(att as usize).no_valid_moves()) != 0 {
            self.set(self.protect_structs(att as usize).no_valid_moves(), 0);
            self.set(self.chosen_move(), MOVE_STRUGGLE as u16);
            self.set(self.current_move(), MOVE_STRUGGLE as u16);
            self.bu_hm_or(HITMARKER_NO_PPDEDUCT);
            let t = self.get_move_target(MOVE_STRUGGLE as u16, NO_TARGET_OVERRIDE as u8);
            self.set(self.battle_struct().move_target(att as usize), t);
        } else if self.bu_s2(att) & STATUS2_MULTIPLETURNS != 0 || self.bu_s2(att) & STATUS2_RECHARGE != 0 {
            let m = self.get(self.locked_moves(att as usize));
            self.set(self.chosen_move(), m);
            self.set(self.current_move(), m);
        }
        // encore forces you to use the same move
        else if self.get(ds.encored_move()) as u32 != MOVE_NONE
            && self.get(ds.encored_move()) == self.get(mon.moves(self.get(ds.encored_move_pos()) as usize))
        {
            let m = self.get(ds.encored_move());
            self.set(self.chosen_move(), m);
            self.set(self.current_move(), m);
            let p = self.get(ds.encored_move_pos());
            self.set(self.chosen_move_pos(), p);
            self.set(self.curr_move_pos(), p);
            let t = self.get_move_target(self.get(self.current_move()), NO_TARGET_OVERRIDE as u8);
            self.set(self.battle_struct().move_target(att as usize), t);
        }
        // check if the encored move wasn't overwritten
        else if self.get(ds.encored_move()) as u32 != MOVE_NONE
            && self.get(ds.encored_move()) != self.get(mon.moves(self.get(ds.encored_move_pos()) as usize))
        {
            let p = self.get(ds.encored_move_pos());
            self.set(self.chosen_move_pos(), p);
            self.set(self.curr_move_pos(), p);
            let m = self.get(mon.moves(self.get(self.curr_move_pos()) as usize));
            self.set(self.chosen_move(), m);
            self.set(self.current_move(), m);
            self.set(ds.encored_move(), MOVE_NONE as u16);
            self.set(ds.encored_move_pos(), 0);
            self.set(ds.encore_timer(), 0);
            let t = self.get_move_target(self.get(self.current_move()), NO_TARGET_OVERRIDE as u8);
            self.set(self.battle_struct().move_target(att as usize), t);
        } else if self.get(mon.moves(self.get(self.curr_move_pos()) as usize)) != self.get(self.chosen_move_by_battler(att as usize)) {
            let m = self.get(mon.moves(self.get(self.curr_move_pos()) as usize));
            self.set(self.chosen_move(), m);
            self.set(self.current_move(), m);
            let t = self.get_move_target(self.get(self.current_move()), NO_TARGET_OVERRIDE as u8);
            self.set(self.battle_struct().move_target(att as usize), t);
        } else {
            let m = self.get(mon.moves(self.get(self.curr_move_pos()) as usize));
            self.set(self.chosen_move(), m);
            self.set(self.current_move(), m);
        }

        // FireRed writes gBattleResults whatever the attacker's HP.
        if self.firered() || self.bu_hp(att) != 0 {
            let cm = self.get(self.current_move());
            if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
                self.set(self.battle_results().last_used_move_player(), cm);
            } else {
                self.set(self.battle_results().last_used_move_opponent(), cm);
            }
        }

        // choose target
        side = self.get_battler_side(att) ^ BIT_SIDE as u8;
        let cm = self.get(self.current_move()) as usize;
        let st = self.side_timers(side as usize);
        let ttype = self.get(self.battle_type_flags());
        if self.get(st.followme_timer()) != 0
            && self.get(self.battle_moves(cm).target()) as u32 == MOVE_TARGET_SELECTED
            && self.get_battler_side(att) != {
                let f = self.get(st.followme_target());
                self.get_battler_side(f)
            }
            && self.bu_hp(self.get(st.followme_target())) != 0
        {
            let f = self.get(st.followme_target());
            self.bu_set_tgt(f);
        } else if ttype & BATTLE_TYPE_DOUBLE != 0
            && self.get(st.followme_timer()) == 0
            && (self.get(self.battle_moves(cm).power()) != 0 || self.get(self.battle_moves(cm).target()) as u32 != MOVE_TARGET_USER)
            && self.bu_ability(self.get(self.battle_struct().move_target(att as usize))) != ABILITY_LIGHTNING_ROD
            && self.get(self.battle_moves(cm).type_()) as u32 == TYPE_ELECTRIC
        {
            side = self.get_battler_side(att);
            self.bu_set_act(0);
            while self.bu_act() < self.bu_count() {
                let a = self.bu_act();
                if side != self.get_battler_side(a)
                    && self.get(self.battle_struct().move_target(att as usize)) != a
                    && self.bu_ability(a) == ABILITY_LIGHTNING_ROD
                    && self.get_battler_turn_order_num(a) < var
                {
                    var = self.get_battler_turn_order_num(a);
                }
                self.bu_set_act(a.wrapping_add(1));
            }
            if var == 4 {
                let chosen = self.get(self.chosen_move()) as usize;
                if self.get(self.battle_moves(chosen).target()) as u32 & MOVE_TARGET_RANDOM != 0 {
                    self.bu_random_foe_target("HandleAction_UseMove");
                } else {
                    let t = self.get(self.battle_struct().move_target(att as usize));
                    self.bu_set_tgt(t);
                }
                self.bu_fix_absent_target();
            } else {
                let a = self.get(self.battler_by_turn_order(var as usize));
                self.bu_set_act(a);
                let ab = self.bu_ability(a) as u8;
                self.record_ability_battle(a, ab);
                self.set(self.special_statuses(a as usize).lightning_rod_redirected(), 1);
                self.bu_set_tgt(a);
            }
        } else if ttype & BATTLE_TYPE_DOUBLE != 0
            && self.get(self.battle_moves(self.get(self.chosen_move()) as usize).target()) as u32 & MOVE_TARGET_RANDOM != 0
        {
            self.bu_random_foe_target("HandleAction_UseMove");
            if self.bu_absent(self.bu_tgt()) && self.get_battler_side(att) != self.get_battler_side(self.bu_tgt()) {
                let p = self.get_battler_position(self.bu_tgt());
                let t = self.get_battler_at_position(p ^ BIT_FLANK as u8);
                self.bu_set_tgt(t);
            }
        } else {
            let t = self.get(self.battle_struct().move_target(att as usize));
            self.bu_set_tgt(t);
            self.bu_fix_absent_target();
        }

        if self.get(self.battle_type_flags()) & self.bu_em(em::BATTLE_TYPE_PALACE) != 0
            && self.get(self.protect_structs(att as usize).palace_unable_to_use_move()) != 0
        {
            // Battle Palace, select battle script for failure to use move
            if self.bu_hp(att) == 0 {
                self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
                return;
            } else if self.get(self.palace_selection_battle_scripts(att as usize)) != 0 {
                self.bu_comm(MULTISTRING_CHOOSER, em::B_MSG_INCAPABLE_OF_POWER as u8);
                let s = self.get(self.palace_selection_battle_scripts(att as usize));
                self.set_instr(s);
                self.set(self.palace_selection_battle_scripts(att as usize), 0);
            } else {
                self.bu_comm(MULTISTRING_CHOOSER, em::B_MSG_INCAPABLE_OF_POWER as u8);
                self.bu_goto("BattleScript_MoveUsedLoafingAround");
            }
        } else {
            let eff = self.get(self.battle_moves(self.get(self.current_move()) as usize).effect()) as u32;
            let s = self.bu_table("gBattleScriptsForMoveEffects", eff);
            self.set_instr(s);
        }

        if self.get(self.battle_type_flags()) & self.bu_em(em::BATTLE_TYPE_ARENA) != 0 {
            self.battle_arena_add_mind_points(att);
        }

        self.set(self.current_action_func_id(), B_ACTION_EXEC_SCRIPT as u8);
    }

    /// `void HandleAction_Switch(void)` (battle_util.c:294)
    pub fn handle_action_switch(&mut self) {
        let att = self.get(self.battler_by_turn_order(self.get(self.current_turn_action_number()) as usize));
        self.bu_set_att(att);
        // gBattle_BG0_X = 0; gBattle_BG0_Y = 0; (display)
        self.set(self.action_selection_cursor(att as usize), 0);
        self.set(self.move_selection_cursor(att as usize), 0);

        // PREPARE_MON_NICK_BUFFER (text buffer)

        self.set(self.battle_scripting().battler(), att);
        self.bu_goto("BattleScript_ActionSwitch");
        self.set(self.current_action_func_id(), B_ACTION_EXEC_SCRIPT as u8);

        let c = self.get(self.battle_results().player_switches_counter());
        if c < 255 {
            self.set(self.battle_results().player_switches_counter(), c + 1);
        }
    }

    /// `void HandleAction_UseItem(void)` (battle_util.c:312)
    pub fn handle_action_use_item(&mut self) {
        let att = self.get(self.battler_by_turn_order(self.get(self.current_turn_action_number()) as usize));
        self.bu_set_tgt(att);
        self.bu_set_att(att);
        // gBattle_BG0_X = 0; gBattle_BG0_Y = 0; (display)
        self.clear_fury_cutter_destiny_bond_grudge(att);
        let item = self.get(self.battle_buffer_b(att as usize, 1)) as u16 | ((self.get(self.battle_buffer_b(att as usize, 2)) as u16) << 8);
        self.set(self.last_used_item(), item);

        if item as u32 <= em::LAST_BALL {
            // is ball
            let s = self.bu_table("gBattlescriptsForBallThrow", item as u32);
            self.set_instr(s);
        } else if item as u32 == ITEM_POKE_DOLL || item as u32 == ITEM_FLUFFY_TAIL {
            let s = self.bu_table("gBattlescriptsForRunningByItem", 0); // BattleScript_RunByUsingItem
            self.set_instr(s);
        } else if self.firered() && item as u32 == ITEM_POKE_FLUTE {
            // FireRed's (FR battle_main.c:4165).
            let s = self.bu_table("gBattlescriptsForRunningByItem", 1); // BattleScript_UsePokeFlute
            self.set_instr(s);
        } else if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
            let s = self.bu_table("gBattlescriptsForUsingItem", 0); // BattleScript_PlayerUsesItem
            self.set_instr(s);
        } else {
            self.set(self.battle_scripting().battler(), att);
            let flags = self.battle_struct().ai_item_flags((att >> 1) as usize);

            match self.get(self.battle_struct().ai_item_type((att >> 1) as usize)) as u32 {
                AI_ITEM_FULL_RESTORE | AI_ITEM_HEAL_HP => {}
                AI_ITEM_CURE_CONDITION => {
                    self.bu_comm(MULTISTRING_CHOOSER, AI_HEAL_CONFUSION as u8);
                    if self.get(flags) as u32 & (1 << AI_HEAL_CONFUSION) != 0 {
                        if self.get(flags) as u32
                            & ((1 << AI_HEAL_PARALYSIS) | (1 << AI_HEAL_FREEZE) | (1 << AI_HEAL_BURN) | (1 << AI_HEAL_POISON) | (1 << AI_HEAL_SLEEP))
                            != 0
                        {
                            self.bu_comm(MULTISTRING_CHOOSER, AI_HEAL_SLEEP as u8);
                        }
                    } else {
                        // Check for other statuses, stopping at first (shouldn't be more than one)
                        while self.get(flags) & 1 == 0 {
                            if self.get(flags) == 0 {
                                self.unsupported("HandleAction_UseItem: AI_itemFlags is 0 (the game loops forever)");
                            }
                            self.update(flags, |v| v >> 1);
                            self.update(self.battle_communication(MULTISTRING_CHOOSER as usize), |v| v.wrapping_add(1));
                        }
                    }
                }
                AI_ITEM_X_STAT => {
                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_STAT_ROSE_ITEM as u8);
                    if self.get(flags) as u32 & (1 << em::AI_DIRE_HIT) != 0 {
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_USED_DIRE_HIT as u8);
                    } else {
                        // PREPARE_STAT_BUFFER(gBattleTextBuff1, STAT_ATK): kept, as the stat is read back below.
                        self.set(self.battle_text_buff1(0), B_BUFF_PLACEHOLDER_BEGIN as u8);
                        self.set(self.battle_text_buff1(1), B_BUFF_STAT as u8);
                        self.set(self.battle_text_buff1(2), STAT_ATK as u8);
                        self.set(self.battle_text_buff1(3), B_BUFF_EOS);
                        // PREPARE_STRING_BUFFER(gBattleTextBuff2, CHAR_X) (text buffer)

                        while self.get(flags) & 1 == 0 {
                            if self.get(flags) == 0 {
                                self.unsupported("HandleAction_UseItem: AI_itemFlags is 0 (the game loops forever)");
                            }
                            self.update(flags, |v| v >> 1);
                            self.update(self.battle_text_buff1(2), |v| v.wrapping_add(1));
                        }

                        let s = self.get(self.battle_text_buff1(2)).wrapping_add(em::STAT_ANIM_PLUS1 as u8);
                        self.set(self.battle_scripting().anim_arg1(), s);
                        self.set(self.battle_scripting().anim_arg2(), 0);
                    }
                }
                em::AI_ITEM_GUARD_SPEC => {
                    if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                        self.bu_comm(MULTISTRING_CHOOSER, 2);
                    } else {
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_SET_MIST as u8);
                    }
                }
                _ => {}
            }

            let t = self.get(self.battle_struct().ai_item_type((att / 2) as usize)) as u32;
            let s = self.bu_table("gBattlescriptsForUsingItem", t);
            self.set_instr(s);
        }
        self.set(self.current_action_func_id(), B_ACTION_EXEC_SCRIPT as u8);
    }

    /// `bool8 TryRunFromBattle(u8 battler)` (battle_util.c:407)
    pub fn try_run_from_battle(&mut self, battler: u8) -> bool {
        let mut effect: u8 = 0;
        let hold_effect = self.bu_hold_effect_of(battler);
        let b = battler as usize;
        let opp = (battler ^ BIT_SIDE as u8) as usize;

        self.set(self.potential_item_effect_battler(), battler);

        if hold_effect as u32 == HOLD_EFFECT_CAN_ALWAYS_RUN {
            let it = self.get(self.battle_mons(b).item());
            self.set(self.last_used_item(), it);
            self.set(self.protect_structs(b).flee_type(), FLEE_ITEM);
            effect += 1;
        } else if self.firered() && self.bu_ability(battler) == ABILITY_RUN_AWAY {
            // FireRed has no Pyramid.
            self.set(self.last_used_ability(), ABILITY_RUN_AWAY as u8);
            self.set(self.protect_structs(b).flee_type(), FLEE_ABILITY);
            effect += 1;
        } else if self.firered() && self.bu_ghost_without_scope() {
            if self.get_battler_side(battler) == B_SIDE_PLAYER as u8 {
                effect += 1;
            }
        } else if self.bu_ability(battler) == ABILITY_RUN_AWAY {
            if self.in_battle_pyramid() != 0 {
                self.update(self.battle_struct().run_tries(), |v| v.wrapping_add(1));
                let pm = self.get_pyramid_run_multiplier();
                let num = self.get(self.battle_mons(b).speed()) as i32 * pm as i32;
                let speed_var = (self.bu_div(num, self.get(self.battle_mons(opp).speed()) as i32, "TryRunFromBattle")
                    + self.get(self.battle_struct().run_tries()) as i32 * 30) as u8;
                if speed_var as u16 > (self.random("TryRunFromBattle") & 0xFF) {
                    self.set(self.last_used_ability(), ABILITY_RUN_AWAY as u8);
                    self.set(self.protect_structs(b).flee_type(), FLEE_ABILITY);
                    effect += 1;
                }
            } else {
                self.set(self.last_used_ability(), ABILITY_RUN_AWAY as u8);
                self.set(self.protect_structs(b).flee_type(), FLEE_ABILITY);
                effect += 1;
            }
        } else if self.get(self.battle_type_flags()) & self.bu_em(em::BATTLE_TYPE_FRONTIER | em::BATTLE_TYPE_TRAINER_HILL) != 0
            && self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER != 0
        {
            effect += 1;
        } else {
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
                if self.emerald() && self.in_battle_pyramid() != 0 {
                    let pm = self.get_pyramid_run_multiplier();
                    let num = self.get(self.battle_mons(b).speed()) as i32 * pm as i32;
                    let speed_var = (self.bu_div(num, self.get(self.battle_mons(opp).speed()) as i32, "TryRunFromBattle")
                        + self.get(self.battle_struct().run_tries()) as i32 * 30) as u8;
                    if speed_var as u16 > (self.random("TryRunFromBattle") & 0xFF) {
                        effect += 1;
                    }
                } else if self.get(self.battle_mons(b).speed()) < self.get(self.battle_mons(opp).speed()) {
                    let num = self.get(self.battle_mons(b).speed()) as i32 * 128;
                    let speed_var = (self.bu_div(num, self.get(self.battle_mons(opp).speed()) as i32, "TryRunFromBattle")
                        + self.get(self.battle_struct().run_tries()) as i32 * 30) as u8;
                    if speed_var as u16 > (self.random("TryRunFromBattle") & 0xFF) {
                        effect += 1;
                    }
                } else {
                    // same speed or faster
                    effect += 1;
                }
            }

            self.update(self.battle_struct().run_tries(), |v| v.wrapping_add(1));
        }

        if effect != 0 {
            let c = self.bu_count();
            self.set(self.current_turn_action_number(), c);
            self.set(self.battle_outcome(), B_OUTCOME_RAN as u8);
        }

        effect != 0
    }

    /// `void HandleAction_Run(void)` (battle_util.c:487)
    pub fn handle_action_run(&mut self) {
        let att = self.get(self.battler_by_turn_order(self.get(self.current_turn_action_number()) as usize));
        self.bu_set_att(att);

        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LINK | self.bu_em(em::BATTLE_TYPE_RECORDED_LINK)) != 0 {
            self.unsupported("HandleAction_Run in a link battle");
        } else if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
            if !self.try_run_from_battle(att) {
                // failed to run away
                self.clear_fury_cutter_destiny_bond_grudge(att);
                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_CANT_ESCAPE_2 as u8);
                self.bu_goto("BattleScript_PrintFailedToRunString");
                self.set(self.current_action_func_id(), B_ACTION_EXEC_SCRIPT as u8);
            }
        } else if self.bu_s2(att) & (STATUS2_WRAPPED | STATUS2_ESCAPE_PREVENTION) != 0 {
            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_ATTACKER_CANT_ESCAPE as u8);
            self.bu_goto("BattleScript_PrintFailedToRunString");
            self.set(self.current_action_func_id(), B_ACTION_EXEC_SCRIPT as u8);
        } else {
            let c = self.bu_count();
            self.set(self.current_turn_action_number(), c);
            self.set(self.battle_outcome(), B_OUTCOME_MON_FLED as u8);
        }
    }

    /// `void HandleAction_WatchesCarefully(void)` (battle_util.c:541)
    pub fn handle_action_watches_carefully(&mut self) {
        self.unsupported("HandleAction_WatchesCarefully (safari)")
    }

    /// `void HandleAction_SafariZoneBallThrow(void)` (battle_util.c:550)
    pub fn handle_action_safari_zone_ball_throw(&mut self) {
        self.unsupported("HandleAction_SafariZoneBallThrow (safari)")
    }

    /// `void HandleAction_ThrowPokeblock(void)` (battle_util.c:561)
    pub fn handle_action_throw_pokeblock(&mut self) {
        let _ = (PKBL_TO_ESCAPE_FACTOR, GO_NEAR_COUNTER_TO_CATCH_FACTOR, GO_NEAR_COUNTER_TO_ESCAPE_FACTOR);
        self.unsupported("HandleAction_ThrowPokeblock (safari)")
    }

    /// `void HandleAction_GoNear(void)` (battle_util.c:590)
    pub fn handle_action_go_near(&mut self) {
        self.unsupported("HandleAction_GoNear (safari)")
    }

    /// `void HandleAction_SafariZoneRun(void)` (battle_util.c:617)
    pub fn handle_action_safari_zone_run(&mut self) {
        self.unsupported("HandleAction_SafariZoneRun (safari)")
    }

    /// `void HandleAction_WallyBallThrow(void)` (battle_util.c:625)
    pub fn handle_action_wally_ball_throw(&mut self) {
        self.unsupported("HandleAction_WallyBallThrow (the Wally tutorial)")
    }

    /// FireRed's `static void HandleAction_ThrowBait(void)` (FR battle_main.c:4382). Safari.
    pub fn handle_action_throw_bait(&mut self) {
        self.unsupported("HandleAction_ThrowBait (safari)")
    }

    /// FireRed's `static void HandleAction_ThrowRock(void)` (FR battle_main.c:4398). Safari.
    pub fn handle_action_throw_rock(&mut self) {
        self.unsupported("HandleAction_ThrowRock (safari)")
    }

    /// FireRed's `static void HandleAction_OldManBallThrow(void)` (FR battle_main.c:4422). The Old
    /// Man's catching tutorial.
    pub fn handle_action_old_man_ball_throw(&mut self) {
        self.unsupported("HandleAction_OldManBallThrow (the Old Man tutorial)")
    }

    /// `void HandleAction_TryFinish(void)` (battle_util.c:638)
    pub fn handle_action_try_finish(&mut self) {
        if !self.handle_fainted_mon_actions() {
            self.set(self.battle_struct().fainted_actions_state(), 0);
            self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
        }
    }

    /// `void HandleAction_NothingIsFainted(void)` (battle_util.c:647)
    pub fn handle_action_nothing_is_fainted(&mut self) {
        let n = self.get(self.current_turn_action_number()).wrapping_add(1);
        self.set(self.current_turn_action_number(), n);
        let a = self.get(self.actions_by_turn_order(n as usize));
        self.set(self.current_action_func_id(), a);
        self.bu_hm_clr(Self::bu_action_hitmarker_mask());
    }

    /// `void HandleAction_ActionFinished(void)` (battle_util.c:658)
    pub fn handle_action_action_finished(&mut self) {
        if self.emerald() {
            // FireRed leaves monToSwitchIntoId as it is.
            let b = self.get(self.battler_by_turn_order(self.get(self.current_turn_action_number()) as usize));
            self.set(self.battle_struct().mon_to_switch_into_id(b as usize), PARTY_SIZE as u8);
        }
        let n = self.get(self.current_turn_action_number()).wrapping_add(1);
        self.set(self.current_turn_action_number(), n);
        let a = self.get(self.actions_by_turn_order(n as usize));
        self.set(self.current_action_func_id(), a);
        self.special_statuses_clear();
        self.bu_hm_clr(Self::bu_action_hitmarker_mask());

        self.set(self.current_move(), 0);
        self.bu_dmg(0);
        self.set(self.move_result_flags(), 0);
        self.set(self.battle_scripting().anim_turn(), 0);
        self.set(self.battle_scripting().anim_targets_hit(), 0);
        let att = self.bu_att() as usize;
        self.set(self.last_landed_moves(att), 0);
        self.set(self.last_hit_by_type(att), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_scripting().moveend_state(), 0);
        self.bu_comm(3, 0);
        self.bu_comm(4, 0);
        self.set(self.battle_scripting().multihit_move_effect(), 0);
        let st = self.bu_scripts_stack();
        self.set(st.size(), 0);
    }

    /// `void HandleAction_RunBattleScript(void)` (battle_util.c:3867; identical to
    /// RunBattleScriptCommands). Called through `sTurnActionsFuncsTable`: the registry needs an
    /// entry for it.
    pub fn handle_action_run_battle_script(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            self.exec_script_cmd();
        }
    }

    /// `u8 GetBattlerForBattleScript(u8 caseId)` (battle_util.c:694)
    pub fn get_battler_for_battle_script(&mut self, case_id: u8) -> u8 {
        let mut ret: u8 = 0;
        match case_id as u32 {
            BS_TARGET => ret = self.bu_tgt(),
            BS_ATTACKER => ret = self.bu_att(),
            BS_EFFECT_BATTLER => ret = self.get(self.effect_battler()),
            BS_BATTLER_0 => ret = 0,
            BS_SCRIPTING => ret = self.get(self.battle_scripting().battler()),
            BS_FAINTED => ret = self.get(self.battler_fainted()),
            BS_FAINTED_LINK_MULTIPLE_1 => ret = self.get(self.battler_fainted()),
            // FireRed's (FR battle_util.c:37): 0 for these four, BS_PLAYER2 and BS_OPPONENT2.
            BS_ATTACKER_WITH_PARTNER | BS_FAINTED_LINK_MULTIPLE_2 | BS_ATTACKER_SIDE | BS_NOT_ATTACKER_SIDE | BS_PLAYER2 | BS_OPPONENT2
                if self.firered() => {}
            BS_PLAYER1 if self.firered() => ret = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8),
            BS_ATTACKER_WITH_PARTNER | BS_FAINTED_LINK_MULTIPLE_2 | BS_ATTACKER_SIDE | BS_NOT_ATTACKER_SIDE | BS_PLAYER1 => {
                ret = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8)
            }
            BS_OPPONENT1 => ret = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8),
            BS_PLAYER2 => ret = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8),
            BS_OPPONENT2 => ret = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8),
            _ => {}
        }
        ret
    }

    /// `void PressurePPLose(u8 target, u8 attacker, u16 move)` (battle_util.c:740)
    pub fn pressure_pp_lose(&mut self, target: u8, attacker: u8, move_: u16) {
        if self.bu_ability(target) != ABILITY_PRESSURE {
            return;
        }

        let mon = self.bu_mon(attacker);
        let mut move_index: u32 = 0;
        while move_index < MAX_MON_MOVES {
            if self.get(mon.moves(move_index as usize)) == move_ {
                break;
            }
            move_index += 1;
        }

        if move_index == MAX_MON_MOVES {
            return;
        }

        let pp = mon.pp(move_index as usize);
        if self.get(pp) != 0 {
            self.update(pp, |v| v - 1);
        }

        if self.bu_move_is_permanent(attacker, move_index) {
            self.bu_set_act(attacker);
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (REQUEST_PPMOVE1_BATTLE + move_index) as u8, 0, 1, pp.addr);
            self.mark_battler_for_controller_exec(attacker);
        }
    }

    /// `void PressurePPLoseOnUsingImprison(u8 attacker)` (battle_util.c:767)
    pub fn pressure_pp_lose_on_using_imprison(&mut self, attacker: u8) {
        let mut imprison_pos: u32 = MAX_MON_MOVES;
        let atk_side = self.get_battler_side(attacker);
        let mon = self.bu_mon(attacker);

        let mut i: u8 = 0;
        while i < self.bu_count() {
            if atk_side != self.get_battler_side(i) && self.bu_ability(i) == ABILITY_PRESSURE {
                let mut j: u32 = 0;
                while j < MAX_MON_MOVES {
                    if self.get(mon.moves(j as usize)) as u32 == MOVE_IMPRISON {
                        break;
                    }
                    j += 1;
                }
                if j != MAX_MON_MOVES {
                    imprison_pos = j;
                    if self.get(mon.pp(j as usize)) != 0 {
                        self.update(mon.pp(j as usize), |v| v - 1);
                    }
                }
            }
            i += 1;
        }

        if imprison_pos != MAX_MON_MOVES && self.bu_move_is_permanent(attacker, imprison_pos) {
            self.bu_set_act(attacker);
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (REQUEST_PPMOVE1_BATTLE + imprison_pos) as u8, 0, 1, mon.pp(imprison_pos as usize).addr);
            self.mark_battler_for_controller_exec(attacker);
        }
    }

    /// `void PressurePPLoseOnUsingPerishSong(u8 attacker)` (battle_util.c:799)
    pub fn pressure_pp_lose_on_using_perish_song(&mut self, attacker: u8) {
        let mut perish_song_pos: u32 = MAX_MON_MOVES;
        let mon = self.bu_mon(attacker);

        let mut i: u8 = 0;
        while i < self.bu_count() {
            if self.bu_ability(i) == ABILITY_PRESSURE && i != attacker {
                let mut j: u32 = 0;
                while j < MAX_MON_MOVES {
                    if self.get(mon.moves(j as usize)) as u32 == MOVE_PERISH_SONG {
                        break;
                    }
                    j += 1;
                }
                if j != MAX_MON_MOVES {
                    perish_song_pos = j;
                    if self.get(mon.pp(j as usize)) != 0 {
                        self.update(mon.pp(j as usize), |v| v - 1);
                    }
                }
            }
            i += 1;
        }

        if perish_song_pos != MAX_MON_MOVES && self.bu_move_is_permanent(attacker, perish_song_pos) {
            self.bu_set_act(attacker);
            self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (REQUEST_PPMOVE1_BATTLE + perish_song_pos) as u8, 0, 1, mon.pp(perish_song_pos as usize).addr);
            self.mark_battler_for_controller_exec(attacker);
        }
    }

    /// `static void UNUSED MarkAllBattlersForControllerExec(void)` (battle_util.c:830)
    pub fn mark_all_battlers_for_controller_exec(&mut self) {
        let link = self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0;
        for i in 0..self.bu_count() as u32 {
            let m = if link { bit(i) << (32 - MAX_BATTLERS_COUNT) } else { bit(i) };
            self.update(self.battle_controller_exec_flags(), |v| v | m);
        }
    }

    /// `void MarkBattlerForControllerExec(u8 battlerId)` (battle_util.c:846)
    pub fn mark_battler_for_controller_exec(&mut self, battler_id: u8) {
        let m = if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
            bit(battler_id as u32) << (32 - MAX_BATTLERS_COUNT)
        } else {
            bit(battler_id as u32)
        };
        self.update(self.battle_controller_exec_flags(), |v| v | m);
    }

    /// `void MarkBattlerReceivedLinkData(u8 battlerId)` (battle_util.c:854)
    pub fn mark_battler_received_link_data(&mut self, _battler_id: u8) {
        self.unsupported("MarkBattlerReceivedLinkData (link)")
    }

    /// `void CancelMultiTurnMoves(u8 battler)` (battle_util.c:864)
    pub fn cancel_multi_turn_moves(&mut self, battler: u8) {
        let s2 = self.bu_mon(battler).status2();
        self.update(s2, |v| v & !STATUS2_MULTIPLETURNS);
        self.update(s2, |v| v & !STATUS2_LOCK_CONFUSE);
        self.update(s2, |v| v & !STATUS2_UPROAR);
        self.update(s2, |v| v & !STATUS2_BIDE);

        self.update(self.statuses3(battler as usize), |v| v & !STATUS3_SEMI_INVULNERABLE);

        self.set(self.disable_structs(battler as usize).rollout_timer(), 0);
        self.set(self.disable_structs(battler as usize).fury_cutter_counter(), 0);
    }

    /// `bool8 WasUnableToUseMove(u8 battler)` (battle_util.c:877)
    pub fn was_unable_to_use_move(&mut self, battler: u8) -> bool {
        let p = self.protect_structs(battler as usize);
        self.get(p.prlz_immobility()) != 0
            || self.get(p.target_not_affected()) != 0
            || self.get(p.used_imprisoned_move()) != 0
            || self.get(p.love_immobility()) != 0
            || self.get(p.used_disabled_move()) != 0
            || self.get(p.used_taunted_move()) != 0
            || self.get(p.flag2_unknown()) != 0
            || self.get(p.flinch_immobility()) != 0
            || self.get(p.confusion_self_dmg()) != 0
    }

    /// `void PrepareStringBattle(u16 stringId, u8 battler)` (battle_util.c:893)
    pub fn prepare_string_battle(&mut self, string_id: u16, battler: u8) {
        self.bu_set_act(battler);
        self.btl_controller_emit_print_string(BUFFER_A as u8, string_id);
        self.mark_battler_for_controller_exec(battler);
    }

    /// `void ResetSentPokesToOpponentValue(void)` (battle_util.c:900)
    pub fn reset_sent_pokes_to_opponent_value(&mut self) {
        let mut bits: u32 = 0;

        self.set(self.sent_pokes_to_opponent(0), 0);
        self.set(self.sent_pokes_to_opponent(1), 0);

        let mut i: u32 = 0;
        while i < self.bu_count() as u32 {
            bits |= bit(self.get(self.battler_party_indexes(i as usize)) as u32);
            i += 2;
        }

        let mut i: u32 = 1;
        while i < self.bu_count() as u32 {
            self.set(self.sent_pokes_to_opponent(((i & BIT_FLANK) >> 1) as usize), bits as u8);
            i += 2;
        }
    }

    /// `void OpponentSwitchInResetSentPokesToOpponentValue(u8 battler)` (battle_util.c:915)
    pub fn opponent_switch_in_reset_sent_pokes_to_opponent_value(&mut self, battler: u8) {
        let mut bits: u32 = 0;

        if self.get_battler_side(battler) == B_SIDE_OPPONENT as u8 {
            let flank = ((battler as u32 & BIT_FLANK) >> 1) as usize;
            self.set(self.sent_pokes_to_opponent(flank), 0);

            let mut i: u32 = 0;
            while i < self.bu_count() as u32 {
                if !self.bu_absent(i as u8) {
                    bits |= bit(self.get(self.battler_party_indexes(i as usize)) as u32);
                }
                i += 2;
            }
            self.set(self.sent_pokes_to_opponent(flank), bits as u8);
        }
    }

    /// `void UpdateSentPokesToOpponentValue(u8 battler)` (battle_util.c:934)
    pub fn update_sent_pokes_to_opponent_value(&mut self, battler: u8) {
        if self.get_battler_side(battler) == B_SIDE_OPPONENT as u8 {
            self.opponent_switch_in_reset_sent_pokes_to_opponent_value(battler);
        } else {
            let mut i: u32 = 1;
            while i < self.bu_count() as u32 {
                let m = bit(self.get(self.battler_party_indexes(battler as usize)) as u32) as u8;
                self.update(self.sent_pokes_to_opponent(((i & BIT_FLANK) >> 1) as usize), |v| v | m);
                i += 1;
            }
        }
    }

    /// `void BattleScriptPush(const u8 *bsPtr)` (battle_util.c:948)
    pub fn battle_script_push(&mut self, bs_ptr: u32 /* u8 *bsPtr (an address) */) {
        let st = self.bu_scripts_stack();
        let n = self.get(st.size());
        self.set(st.size(), n.wrapping_add(1));
        self.set(st.ptr(n as usize), bs_ptr);
    }

    /// `void BattleScriptPushCursor(void)` (battle_util.c:953)
    pub fn battle_script_push_cursor(&mut self) {
        let cur = self.instr();
        self.battle_script_push(cur);
    }

    /// `void BattleScriptPop(void)` (battle_util.c:958)
    pub fn battle_script_pop(&mut self) {
        let st = self.bu_scripts_stack();
        let n = self.get(st.size()).wrapping_sub(1);
        self.set(st.size(), n);
        let p = self.get(st.ptr(n as usize));
        self.set_instr(p);
    }

    /// `u8 TrySetCantSelectMoveBattleScript(void)` (battle_util.c:963)
    pub fn try_set_cant_select_move_battle_script(&mut self) -> u8 {
        let mut limitations: u8 = 0;
        let act = self.bu_act();
        let a = act as usize;
        let slot = self.get(self.battle_buffer_b(a, 2)) as usize;
        let move_ = self.get(self.bu_mon(act).moves(slot));
        let choiced_move = self.battle_struct().choiced_move(a);
        let palace = |b: &Self| b.get(b.battle_type_flags()) & b.bu_em(em::BATTLE_TYPE_PALACE) != 0;

        if self.get(self.disable_structs(a).disabled_move()) == move_ && move_ as u32 != MOVE_NONE {
            self.set(self.battle_scripting().battler(), act);
            self.set(self.current_move(), move_);
            if palace(self) {
                let s = self.sym_addr("BattleScript_SelectingDisabledMoveInPalace");
                self.set(self.palace_selection_battle_scripts(a), s);
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingDisabledMove");
                self.set(self.selection_battle_scripts(a), s);
                limitations = 1;
            }
        }

        if move_ == self.get(self.last_moves(a)) && move_ as u32 != MOVE_STRUGGLE && self.bu_s2(act) & STATUS2_TORMENT != 0 {
            self.cancel_multi_turn_moves(act);
            if palace(self) {
                let s = self.sym_addr("BattleScript_SelectingTormentedMoveInPalace");
                self.set(self.palace_selection_battle_scripts(a), s);
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingTormentedMove");
                self.set(self.selection_battle_scripts(a), s);
                limitations = limitations.wrapping_add(1);
            }
        }

        if self.get(self.disable_structs(a).taunt_timer()) != 0 && self.get(self.battle_moves(move_ as usize).power()) == 0 {
            self.set(self.current_move(), move_);
            if palace(self) {
                let s = self.sym_addr("BattleScript_SelectingNotAllowedMoveTauntInPalace");
                self.set(self.palace_selection_battle_scripts(a), s);
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingNotAllowedMoveTaunt");
                self.set(self.selection_battle_scripts(a), s);
                limitations = limitations.wrapping_add(1);
            }
        }

        if self.get_imprisoned_moves_count(act, move_) != 0 {
            self.set(self.current_move(), move_);
            if palace(self) {
                let s = self.sym_addr("BattleScript_SelectingImprisonedMoveInPalace");
                self.set(self.palace_selection_battle_scripts(a), s);
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingImprisonedMove");
                self.set(self.selection_battle_scripts(a), s);
                limitations = limitations.wrapping_add(1);
            }
        }

        let hold_effect = self.bu_hold_effect_of(act);

        self.set(self.potential_item_effect_battler(), act);

        let cm = self.get(choiced_move);
        if hold_effect as u32 == HOLD_EFFECT_CHOICE_BAND && cm as u32 != MOVE_NONE && cm as u32 != MOVE_UNAVAILABLE && cm != move_ {
            self.set(self.current_move(), cm);
            let it = self.get(self.bu_mon(act).item());
            self.set(self.last_used_item(), it);
            if palace(self) {
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingNotAllowedMoveChoiceItem");
                self.set(self.selection_battle_scripts(a), s);
                limitations = limitations.wrapping_add(1);
            }
        }

        let slot = self.get(self.battle_buffer_b(a, 2)) as usize;
        if self.get(self.bu_mon(act).pp(slot)) == 0 {
            if palace(self) {
                self.set(self.protect_structs(a).palace_unable_to_use_move(), 1);
            } else {
                let s = self.sym_addr("BattleScript_SelectingMoveWithNoPP");
                self.set(self.selection_battle_scripts(a), s);
                limitations = limitations.wrapping_add(1);
            }
        }

        limitations
    }

    /// `u8 CheckMoveLimitations(u8 battlerId, u8 unusableMoves, u8 check)` (battle_util.c:1069)
    pub fn check_move_limitations(&mut self, battler_id: u8, unusable_moves: u8, check: u8) -> u8 {
        let mut unusable_moves = unusable_moves;
        let b = battler_id as usize;
        let choiced_move = self.battle_struct().choiced_move(b);
        let check = check as u32;

        let hold_effect = self.bu_hold_effect_of(battler_id);

        self.set(self.potential_item_effect_battler(), battler_id);

        let mon = self.bu_mon(battler_id);
        let ds = self.disable_structs(b);
        for i in 0..MAX_MON_MOVES {
            let m = self.get(mon.moves(i as usize));
            let bt = bit(i) as u8;
            // No move
            if m as u32 == MOVE_NONE && check & MOVE_LIMITATION_ZEROMOVE != 0 {
                unusable_moves |= bt;
            }
            // No PP
            if self.get(mon.pp(i as usize)) == 0 && check & MOVE_LIMITATION_PP != 0 {
                unusable_moves |= bt;
            }
            // Disable
            if m == self.get(ds.disabled_move()) && check & MOVE_LIMITATION_DISABLED != 0 {
                unusable_moves |= bt;
            }
            // Torment
            if m == self.get(self.last_moves(b)) && check & MOVE_LIMITATION_TORMENTED != 0 && self.bu_s2(battler_id) & STATUS2_TORMENT != 0 {
                unusable_moves |= bt;
            }
            // Taunt
            if self.get(ds.taunt_timer()) != 0 && check & MOVE_LIMITATION_TAUNT != 0 && self.get(self.battle_moves(m as usize).power()) == 0 {
                unusable_moves |= bt;
            }
            // Imprison
            if self.get_imprisoned_moves_count(battler_id, m) != 0 && check & MOVE_LIMITATION_IMPRISON != 0 {
                unusable_moves |= bt;
            }
            // Encore
            if self.get(ds.encore_timer()) != 0 && self.get(ds.encored_move()) != m {
                unusable_moves |= bt;
            }
            // Choice Band
            let cm = self.get(choiced_move);
            if hold_effect as u32 == HOLD_EFFECT_CHOICE_BAND && cm as u32 != MOVE_NONE && cm as u32 != MOVE_UNAVAILABLE && cm != m {
                unusable_moves |= bt;
            }
        }
        unusable_moves
    }

    /// `bool8 AreAllMovesUnusable(void)` (battle_util.c:1112)
    pub fn are_all_moves_unusable(&mut self) -> bool {
        let act = self.bu_act();
        let unusable = self.check_move_limitations(act, 0, MOVE_LIMITATIONS_ALL as u8);

        if unusable as u32 == em::ALL_MOVES_MASK {
            // All moves are unusable.
            self.set(self.protect_structs(act as usize).no_valid_moves(), 1);
            let s = self.sym_addr("BattleScript_NoMovesLeft");
            self.set(self.selection_battle_scripts(act as usize), s);
            if self.firered() {
                // FireRed also picks Struggle's target (FR battle_util.c:414).
                let pos = self.get_battler_position(act) ^ BIT_SIDE as u8;
                let t = if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                    let r = (self.random("AreAllMovesUnusable") & 2) as u8;
                    self.get_battler_at_position(pos | r)
                } else {
                    self.get_battler_at_position(pos)
                };
                self.set(self.battle_buffer_b(act as usize, 3), t);
            }
        } else {
            self.set(self.protect_structs(act as usize).no_valid_moves(), 0);
        }

        unusable as u32 == em::ALL_MOVES_MASK
    }

    /// `u8 GetImprisonedMovesCount(u8 battlerId, u16 move)` (battle_util.c:1129)
    pub fn get_imprisoned_moves_count(&mut self, battler_id: u8, move_: u16) -> u8 {
        let mut imprisoned_moves: u8 = 0;
        let battler_side = self.get_battler_side(battler_id);

        let mut i: u8 = 0;
        while i < self.bu_count() {
            if battler_side != self.get_battler_side(i) && self.bu_s3(i) & STATUS3_IMPRISONED_OTHERS != 0 {
                let mut j = 0;
                while j < MAX_MON_MOVES {
                    if move_ == self.get(self.bu_mon(i).moves(j as usize)) {
                        break;
                    }
                    j += 1;
                }
                if j < MAX_MON_MOVES {
                    imprisoned_moves = imprisoned_moves.wrapping_add(1);
                }
            }
            i += 1;
        }

        imprisoned_moves
    }

    /// One of DoFieldEndTurnEffects' side-timer cases (Reflect, Light Screen, Safeguard): `while
    /// (turnSideTracker < 2) { ... }` and the tracker step after it. `msg`: the case sets
    /// `MULTISTRING_CHOOSER` to the side.
    fn bu_side_timer_case(&mut self, effect: &mut u8, battler_of: fn(SideTimer) -> F<u8>, timer_of: fn(SideTimer) -> F<u8>, status: u32, script: &str, msg: bool) {
        let bs = self.battle_struct();
        while self.get(bs.turn_side_tracker()) < 2 {
            let side = self.get(bs.turn_side_tracker());
            let st = self.side_timers(side as usize);
            let b = self.get(battler_of(st));
            self.bu_set_att(b);
            self.bu_set_act(b);
            if self.get(self.side_statuses(side as usize)) as u32 & status != 0 {
                let t = self.get(timer_of(st)).wrapping_sub(1);
                self.set(timer_of(st), t);
                if t == 0 {
                    self.update(self.side_statuses(side as usize), |v| v & !(status as u16));
                    self.bu_execute(script);
                    if msg {
                        self.bu_comm(MULTISTRING_CHOOSER, side);
                    }
                    // PREPARE_MOVE_BUFFER (text buffer)
                    *effect += 1;
                }
            }
            self.update(bs.turn_side_tracker(), |v| v.wrapping_add(1));
            if *effect != 0 {
                break;
            }
        }
        if *effect == 0 {
            self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
            self.set(bs.turn_side_tracker(), 0);
        }
    }

    /// `u8 DoFieldEndTurnEffects(void)` (battle_util.c:1168)
    pub fn do_field_end_turn_effects(&mut self) -> u8 {
        let mut effect: u8 = 0;
        let bs = self.battle_struct();

        self.bu_set_att(0);
        while self.bu_att() < self.bu_count() && self.bu_absent(self.bu_att()) {
            let a = self.bu_att();
            self.bu_set_att(a.wrapping_add(1));
        }
        self.bu_set_tgt(0);
        while self.bu_tgt() < self.bu_count() && self.bu_absent(self.bu_tgt()) {
            let t = self.bu_tgt();
            self.bu_set_tgt(t.wrapping_add(1));
        }

        loop {
            let mut tracker = self.get(bs.turn_counters_tracker());
            if tracker == ENDTURN_ORDER {
                let n = self.bu_count() as i32;
                for i in 0..n {
                    self.set(self.battler_by_turn_order(i as usize), i as u8);
                }
                let mut i = 0i32;
                while i < self.bu_count() as i32 - 1 {
                    let mut j = i + 1;
                    while j < self.bu_count() as i32 {
                        let b1 = self.get(self.battler_by_turn_order(i as usize));
                        let b2 = self.get(self.battler_by_turn_order(j as usize));
                        if self.get_who_strikes_first(b1, b2, false) != 0 {
                            self.swap_turn_order(i as u8, j as u8);
                        }
                        j += 1;
                    }
                    i += 1;
                }

                self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                self.set(bs.turn_side_tracker(), 0);
                // fall through
                tracker = ENDTURN_REFLECT;
            }
            match tracker {
                ENDTURN_REFLECT => {
                    self.bu_side_timer_case(&mut effect, |s| s.reflect_battler_id(), |s| s.reflect_timer(), SIDE_STATUS_REFLECT, "BattleScript_SideStatusWoreOff", false);
                }
                ENDTURN_LIGHT_SCREEN => {
                    self.bu_side_timer_case(&mut effect, |s| s.lightscreen_battler_id(), |s| s.lightscreen_timer(), SIDE_STATUS_LIGHTSCREEN, "BattleScript_SideStatusWoreOff", true);
                }
                ENDTURN_MIST => {
                    while self.get(bs.turn_side_tracker()) < 2 {
                        let side = self.get(bs.turn_side_tracker());
                        let st = self.side_timers(side as usize);
                        let b = self.get(st.mist_battler_id());
                        self.bu_set_att(b);
                        self.bu_set_act(b);
                        if self.get(st.mist_timer()) != 0 && {
                            let t = self.get(st.mist_timer()).wrapping_sub(1);
                            self.set(st.mist_timer(), t);
                            t == 0
                        } {
                            self.update(self.side_statuses(side as usize), |v| v & !(SIDE_STATUS_MIST as u16));
                            self.bu_execute("BattleScript_SideStatusWoreOff");
                            self.bu_comm(MULTISTRING_CHOOSER, side);
                            // PREPARE_MOVE_BUFFER (text buffer)
                            effect += 1;
                        }
                        self.update(bs.turn_side_tracker(), |v| v.wrapping_add(1));
                        if effect != 0 {
                            break;
                        }
                    }
                    if effect == 0 {
                        self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                        self.set(bs.turn_side_tracker(), 0);
                    }
                }
                ENDTURN_SAFEGUARD => {
                    self.bu_side_timer_case(&mut effect, |s| s.safeguard_battler_id(), |s| s.safeguard_timer(), SIDE_STATUS_SAFEGUARD, "BattleScript_SafeguardEnds", false);
                }
                ENDTURN_WISH => {
                    while self.get(bs.turn_side_tracker()) < self.bu_count() {
                        let a = self.get(self.battler_by_turn_order(self.get(bs.turn_side_tracker()) as usize));
                        self.bu_set_act(a);
                        let wc = self.wish_future_knock().wish_counter(a as usize);
                        if self.get(wc) != 0
                            && {
                                let t = self.get(wc).wrapping_sub(1);
                                self.set(wc, t);
                                t == 0
                            }
                            && self.bu_hp(a) != 0
                        {
                            self.bu_set_tgt(a);
                            self.bu_execute("BattleScript_WishComesTrue");
                            effect += 1;
                        }
                        self.update(bs.turn_side_tracker(), |v| v.wrapping_add(1));
                        if effect != 0 {
                            break;
                        }
                    }
                    if effect == 0 {
                        self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                    }
                }
                ENDTURN_RAIN => {
                    let w = self.get(self.battle_weather()) as u32;
                    if w & B_WEATHER_RAIN != 0 {
                        if w & B_WEATHER_RAIN_PERMANENT == 0 {
                            let d = self.wish_future_knock().weather_duration();
                            let t = self.get(d).wrapping_sub(1);
                            self.set(d, t);
                            if t == 0 {
                                self.update(self.battle_weather(), |v| v & !(B_WEATHER_RAIN_TEMPORARY as u16));
                                self.update(self.battle_weather(), |v| v & !(B_WEATHER_RAIN_DOWNPOUR as u16));
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_RAIN_STOPPED as u8);
                            } else if self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN_DOWNPOUR != 0 {
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_DOWNPOUR_CONTINUES as u8);
                            } else {
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_RAIN_CONTINUES as u8);
                            }
                        } else if w & B_WEATHER_RAIN_DOWNPOUR != 0 {
                            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_DOWNPOUR_CONTINUES as u8);
                        } else {
                            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_RAIN_CONTINUES as u8);
                        }

                        self.bu_execute("BattleScript_RainContinuesOrEnds");
                        effect += 1;
                    }
                    self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                }
                ENDTURN_SANDSTORM => {
                    let w = self.get(self.battle_weather()) as u32;
                    if w & B_WEATHER_SANDSTORM != 0 {
                        if w & B_WEATHER_SANDSTORM_PERMANENT == 0 && {
                            let d = self.wish_future_knock().weather_duration();
                            let t = self.get(d).wrapping_sub(1);
                            self.set(d, t);
                            t == 0
                        } {
                            self.update(self.battle_weather(), |v| v & !(B_WEATHER_SANDSTORM_TEMPORARY as u16));
                            self.bu_goto("BattleScript_SandStormHailEnds");
                        } else {
                            self.bu_goto("BattleScript_DamagingWeatherContinues");
                        }

                        self.set(self.battle_scripting().anim_arg1(), B_ANIM_SANDSTORM_CONTINUES as u8);
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_SANDSTORM as u8);
                        let s = self.instr();
                        self.battle_script_execute(s);
                        effect += 1;
                    }
                    self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                }
                ENDTURN_SUN => {
                    let w = self.get(self.battle_weather()) as u32;
                    if w & B_WEATHER_SUN != 0 {
                        if w & B_WEATHER_SUN_PERMANENT == 0 && {
                            let d = self.wish_future_knock().weather_duration();
                            let t = self.get(d).wrapping_sub(1);
                            self.set(d, t);
                            t == 0
                        } {
                            self.update(self.battle_weather(), |v| v & !(B_WEATHER_SUN_TEMPORARY as u16));
                            self.bu_goto("BattleScript_SunlightFaded");
                        } else {
                            self.bu_goto("BattleScript_SunlightContinues");
                        }

                        let s = self.instr();
                        self.battle_script_execute(s);
                        effect += 1;
                    }
                    self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                }
                ENDTURN_HAIL => {
                    let w = self.get(self.battle_weather()) as u32;
                    if w & B_WEATHER_HAIL != 0 {
                        let d = self.wish_future_knock().weather_duration();
                        let t = self.get(d).wrapping_sub(1);
                        self.set(d, t);
                        if t == 0 {
                            self.update(self.battle_weather(), |v| v & !(B_WEATHER_HAIL_TEMPORARY as u16));
                            self.bu_goto("BattleScript_SandStormHailEnds");
                        } else {
                            self.bu_goto("BattleScript_DamagingWeatherContinues");
                        }

                        self.set(self.battle_scripting().anim_arg1(), B_ANIM_HAIL_CONTINUES as u8);
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_HAIL as u8);
                        let s = self.instr();
                        self.battle_script_execute(s);
                        effect += 1;
                    }
                    self.update(bs.turn_counters_tracker(), |v| v.wrapping_add(1));
                }
                ENDTURN_FIELD_COUNT => {
                    effect += 1;
                }
                t => self.unsupported(format!("DoFieldEndTurnEffects: turnCountersTracker {t} (the game loops forever)")),
            }
            if effect != 0 {
                break;
            }
        }
        (!self.main_func_is("BattleTurnPassed")) as u8
    }

    /// `u8 DoBattlerEndTurnEffects(void)` (battle_util.c:1447)
    pub fn do_battler_end_turn_effects(&mut self) -> u8 {
        let mut effect: u8 = 0;
        let bs = self.battle_struct();

        self.bu_hm_or(HITMARKER_GRUDGE | HITMARKER_SKIP_DMG_TRACK);
        while self.get(bs.turn_effects_battler_id()) < self.bu_count() && self.get(bs.turn_effects_tracker()) <= ENDTURN_BATTLER_COUNT {
            let act = self.get(self.battler_by_turn_order(self.get(bs.turn_effects_battler_id()) as usize));
            self.bu_set_act(act);
            self.bu_set_att(act);
            if self.bu_absent(act) {
                self.update(bs.turn_effects_battler_id(), |v| v.wrapping_add(1));
            } else {
                let mon = self.bu_mon(act);
                let ds = self.disable_structs(act as usize);
                let max_hp = self.bu_max_hp(act) as i32;
                match self.get(bs.turn_effects_tracker()) {
                    ENDTURN_INGRAIN => {
                        if self.bu_s3(act) & STATUS3_ROOTED != 0 && self.bu_hp(act) != self.bu_max_hp(act) && self.bu_hp(act) != 0 {
                            self.bu_dmg(max_hp / 16);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            let d = self.bu_get_dmg().wrapping_mul(-1);
                            self.bu_dmg(d);
                            self.bu_execute("BattleScript_IngrainTurnHeal");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_ABILITIES => {
                        if self.ability_battle_effects(ABILITYEFFECT_ENDTURN as u8, act, 0, 0, 0) != 0 {
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_ITEMS1 => {
                        if self.item_battle_effects(ITEMEFFECT_NORMAL as u8, act, false) != 0 {
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_ITEMS2 => {
                        if self.item_battle_effects(ITEMEFFECT_NORMAL as u8, act, true) != 0 {
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_LEECH_SEED => {
                        if self.bu_s3(act) & STATUS3_LEECHSEED != 0
                            && self.bu_hp((self.bu_s3(act) & STATUS3_LEECHSEED_BATTLER) as u8) != 0
                            && self.bu_hp(act) != 0
                        {
                            let t = (self.bu_s3(act) & STATUS3_LEECHSEED_BATTLER) as u8; // Notice gBattlerTarget is actually the HP receiver.
                            self.bu_set_tgt(t);
                            self.bu_dmg(max_hp / 8);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            self.set(self.battle_scripting().anim_arg1(), t);
                            let a = self.bu_att();
                            self.set(self.battle_scripting().anim_arg2(), a);
                            self.bu_execute("BattleScript_LeechSeedTurnDrain");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_POISON => {
                        if self.bu_s1(act) & STATUS1_POISON != 0 && self.bu_hp(act) != 0 {
                            self.bu_dmg(max_hp / 8);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            self.bu_execute("BattleScript_PoisonTurnDmg");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_BAD_POISON => {
                        if self.bu_s1(act) & STATUS1_TOXIC_POISON != 0 && self.bu_hp(act) != 0 {
                            self.bu_dmg(max_hp / 16);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            if self.bu_s1(act) & STATUS1_TOXIC_COUNTER != 15 << 8 {
                                // not 16 turns
                                self.update(mon.status1(), |v| v.wrapping_add(1 << 8));
                            }
                            let mul = (self.bu_s1(act) & STATUS1_TOXIC_COUNTER) >> 8;
                            let d = (self.bu_get_dmg() as u32).wrapping_mul(mul) as i32;
                            self.bu_dmg(d);
                            self.bu_execute("BattleScript_PoisonTurnDmg");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_BURN => {
                        if self.bu_s1(act) & STATUS1_BURN != 0 && self.bu_hp(act) != 0 {
                            self.bu_dmg(max_hp / 8);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            self.bu_execute("BattleScript_BurnTurnDmg");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_NIGHTMARES => {
                        if self.bu_s2(act) & STATUS2_NIGHTMARE != 0 && self.bu_hp(act) != 0 {
                            // R/S does not perform this sleep check, which causes the nightmare effect to
                            // persist even after the affected Pokemon has been awakened by Shed Skin.
                            if self.bu_s1(act) & STATUS1_SLEEP != 0 {
                                self.bu_dmg(max_hp / 4);
                                if self.bu_get_dmg() == 0 {
                                    self.bu_dmg(1);
                                }
                                self.bu_execute("BattleScript_NightmareTurnDmg");
                                effect += 1;
                            } else {
                                self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                            }
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_CURSE => {
                        if self.bu_s2(act) & STATUS2_CURSED != 0 && self.bu_hp(act) != 0 {
                            self.bu_dmg(max_hp / 4);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            self.bu_execute("BattleScript_CurseTurnDmg");
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_WRAP => {
                        if self.bu_s2(act) & STATUS2_WRAPPED != 0 && self.bu_hp(act) != 0 {
                            self.update(mon.status2(), |v| v.wrapping_sub(1 << 13));
                            if self.bu_s2(act) & STATUS2_WRAPPED != 0 {
                                // damaged by wrap
                                let m0 = self.get(bs.wrapped_move(act as usize * 2));
                                let m1 = self.get(bs.wrapped_move(act as usize * 2 + 1));
                                self.set(self.battle_scripting().anim_arg1(), m0);
                                self.set(self.battle_scripting().anim_arg2(), m1);
                                // gBattleTextBuff1 = the move (text buffer)
                                self.bu_goto("BattleScript_WrapTurnDmg");
                                self.bu_dmg(max_hp / 16);
                                if self.bu_get_dmg() == 0 {
                                    self.bu_dmg(1);
                                }
                            } else {
                                // broke free
                                // gBattleTextBuff1 = the move (text buffer)
                                self.bu_goto("BattleScript_WrapEnds");
                            }
                            let s = self.instr();
                            self.battle_script_execute(s);
                            effect += 1;
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_UPROAR => {
                        if self.bu_s2(act) & STATUS2_UPROAR != 0 {
                            self.bu_set_att(0);
                            while self.bu_att() < self.bu_count() {
                                let a = self.bu_att();
                                if self.bu_s1(a) & STATUS1_SLEEP != 0 && self.bu_ability(a) != ABILITY_SOUNDPROOF {
                                    self.update(self.bu_mon(a).status1(), |v| v & !STATUS1_SLEEP);
                                    self.update(self.bu_mon(a).status2(), |v| v & !STATUS2_NIGHTMARE);
                                    self.bu_comm(MULTISTRING_CHOOSER, 1);
                                    self.bu_execute("BattleScript_MonWokeUpInUproar");
                                    self.bu_set_act(a);
                                    self.bu_emit_status1(a);
                                    self.mark_battler_for_controller_exec(a);
                                    break;
                                }
                                self.bu_set_att(a.wrapping_add(1));
                            }
                            if self.bu_att() != self.bu_count() {
                                effect = 2; // a pokemon was awaken
                            } else {
                                let a = self.bu_act();
                                self.bu_set_att(a);
                                self.update(self.bu_mon(a).status2(), |v| v.wrapping_sub(1 << 4));
                                if self.was_unable_to_use_move(a) {
                                    self.cancel_multi_turn_moves(a);
                                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_UPROAR_ENDS as u8);
                                } else if self.bu_s2(a) & STATUS2_UPROAR != 0 {
                                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_UPROAR_CONTINUES as u8);
                                    self.update(self.bu_mon(a).status2(), |v| v | STATUS2_MULTIPLETURNS);
                                } else {
                                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_UPROAR_ENDS as u8);
                                    self.cancel_multi_turn_moves(a);
                                }
                                self.bu_execute("BattleScript_PrintUproarOverTurns");
                                effect = 1;
                            }
                        }
                        if effect != 2 {
                            self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                        }
                    }
                    ENDTURN_THRASH => {
                        if self.bu_s2(act) & STATUS2_LOCK_CONFUSE != 0 {
                            self.update(mon.status2(), |v| v.wrapping_sub(1 << 10));
                            if self.was_unable_to_use_move(act) {
                                self.cancel_multi_turn_moves(act);
                            } else if self.bu_s2(act) & STATUS2_LOCK_CONFUSE == 0 && self.bu_s2(act) & STATUS2_MULTIPLETURNS != 0 {
                                self.update(mon.status2(), |v| v & !STATUS2_MULTIPLETURNS);
                                if self.bu_s2(act) & STATUS2_CONFUSION == 0 {
                                    self.bu_comm(MOVE_EFFECT_BYTE, (MOVE_EFFECT_CONFUSION | MOVE_EFFECT_AFFECTS_USER) as u8);
                                    self.set_move_effect(true, 0);
                                    if self.bu_s2(self.bu_act()) & STATUS2_CONFUSION != 0 {
                                        self.bu_execute("BattleScript_ThrashConfuses");
                                    }
                                    effect += 1;
                                }
                            }
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_DISABLE => {
                        if self.get(ds.disable_timer()) != 0 {
                            let mut i = 0;
                            while i < MAX_MON_MOVES {
                                if self.get(ds.disabled_move()) == self.get(mon.moves(i as usize)) {
                                    break;
                                }
                                i += 1;
                            }
                            if i == MAX_MON_MOVES {
                                // pokemon does not have the disabled move anymore
                                self.set(ds.disabled_move(), MOVE_NONE as u16);
                                self.set(ds.disable_timer(), 0);
                            } else if {
                                let t = self.get(ds.disable_timer()).wrapping_sub(1);
                                self.set(ds.disable_timer(), t);
                                self.get(ds.disable_timer()) == 0
                            } {
                                // disable ends
                                self.set(ds.disabled_move(), MOVE_NONE as u16);
                                self.bu_execute("BattleScript_DisabledNoMore");
                                effect += 1;
                            }
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_ENCORE => {
                        if self.get(ds.encore_timer()) != 0 {
                            let pos = self.get(ds.encored_move_pos()) as usize;
                            if self.get(mon.moves(pos)) != self.get(ds.encored_move()) {
                                // pokemon does not have the encored move anymore
                                self.set(ds.encored_move(), MOVE_NONE as u16);
                                self.set(ds.encore_timer(), 0);
                            } else if {
                                let t = self.get(ds.encore_timer()).wrapping_sub(1);
                                self.set(ds.encore_timer(), t);
                                self.get(ds.encore_timer()) == 0
                            } || self.get(mon.pp(pos)) == 0
                            {
                                self.set(ds.encored_move(), MOVE_NONE as u16);
                                self.set(ds.encore_timer(), 0);
                                self.bu_execute("BattleScript_EncoredNoMore");
                                effect += 1;
                            }
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_LOCK_ON => {
                        if self.bu_s3(act) & STATUS3_ALWAYS_HITS != 0 {
                            self.update(self.statuses3(act as usize), |v| v.wrapping_sub((1 << 3) & STATUS3_ALWAYS_HITS));
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_CHARGE => {
                        if self.get(ds.charge_timer()) != 0 && {
                            let t = self.get(ds.charge_timer()).wrapping_sub(1);
                            self.set(ds.charge_timer(), t);
                            self.get(ds.charge_timer()) == 0
                        } {
                            self.update(self.statuses3(act as usize), |v| v & !STATUS3_CHARGED_UP);
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_TAUNT => {
                        if self.get(ds.taunt_timer()) != 0 {
                            let t = self.get(ds.taunt_timer()).wrapping_sub(1);
                            self.set(ds.taunt_timer(), t);
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_YAWN => {
                        if self.bu_s3(act) & STATUS3_YAWN != 0 {
                            self.update(self.statuses3(act as usize), |v| v.wrapping_sub((1 << 11) & STATUS3_YAWN));
                            if self.bu_s3(act) & STATUS3_YAWN == 0
                                && self.bu_s1(act) & STATUS1_ANY == 0
                                && self.bu_ability(act) != ABILITY_VITAL_SPIRIT
                                && self.bu_ability(act) != ABILITY_INSOMNIA
                                && !self.uproar_wake_up_check(act)
                            {
                                self.cancel_multi_turn_moves(act);
                                let r = (self.random("DoBattlerEndTurnEffects") & 3) as u32 + 2; // 2-5 turns of sleep
                                self.update(mon.status1(), |v| v | r);
                                let a = self.bu_act();
                                self.bu_emit_status1(a);
                                self.mark_battler_for_controller_exec(a);
                                self.set(self.effect_battler(), a);
                                self.bu_execute("BattleScript_YawnMakesAsleep");
                                effect += 1;
                            }
                        }
                        self.update(bs.turn_effects_tracker(), |v| v.wrapping_add(1));
                    }
                    ENDTURN_BATTLER_COUNT => {
                        // done
                        self.set(bs.turn_effects_tracker(), 0);
                        self.update(bs.turn_effects_battler_id(), |v| v.wrapping_add(1));
                    }
                    _ => {}
                }
                if effect != 0 {
                    return effect;
                }
            }
        }
        self.bu_hm_clr(HITMARKER_GRUDGE | HITMARKER_SKIP_DMG_TRACK);
        0
    }

    /// `bool8 HandleWishPerishSongOnTurnEnd(void)` (battle_util.c:1768)
    pub fn handle_wish_perish_song_on_turn_end(&mut self) -> bool {
        let bs = self.battle_struct();
        self.bu_hm_or(HITMARKER_GRUDGE | HITMARKER_SKIP_DMG_TRACK);

        let mut state = self.get(bs.wish_perish_song_state());
        if state == 0 {
            while self.get(bs.wish_perish_song_battler_id()) < self.bu_count() {
                let act = self.get(bs.wish_perish_song_battler_id());
                self.bu_set_act(act);
                if self.bu_absent(act) {
                    self.update(bs.wish_perish_song_battler_id(), |v| v.wrapping_add(1));
                    continue;
                }

                self.update(bs.wish_perish_song_battler_id(), |v| v.wrapping_add(1));
                let wfk = self.wish_future_knock();
                let c = wfk.future_sight_counter(act as usize);
                if self.get(c) != 0
                    && {
                        let t = self.get(c).wrapping_sub(1);
                        self.set(c, t);
                        t == 0
                    }
                    && self.bu_hp(act) != 0
                {
                    if self.get(wfk.future_sight_move(act as usize)) as u32 == MOVE_FUTURE_SIGHT {
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_FUTURE_SIGHT as u8);
                    } else {
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_DOOM_DESIRE as u8);
                    }

                    // PREPARE_MOVE_BUFFER (text buffer)

                    self.bu_set_tgt(act);
                    let a = self.get(wfk.future_sight_attacker(act as usize));
                    self.bu_set_att(a);
                    let d = self.get(wfk.future_sight_dmg(act as usize));
                    self.bu_dmg(d);
                    self.set(self.special_statuses(act as usize).dmg(), 0xFFFF);
                    self.bu_execute("BattleScript_MonTookFutureAttack");

                    // FireRed has no SIDE_STATUS_FUTUREATTACK.
                    if self.emerald()
                        && self.get(wfk.future_sight_counter(act as usize)) == 0 && self.get(wfk.future_sight_counter((act ^ BIT_FLANK as u8) as usize)) == 0 {
                        let side = self.get_battler_position(self.bu_tgt()) & BIT_SIDE as u8;
                        self.update(self.side_statuses(side as usize), |v| v & !(SIDE_STATUS_FUTUREATTACK as u16));
                    }
                    return true;
                }
            }
            self.set(bs.wish_perish_song_state(), 1);
            self.set(bs.wish_perish_song_battler_id(), 0);
            // fall through
            state = 1;
        }
        if state == 1 {
            while self.get(bs.wish_perish_song_battler_id()) < self.bu_count() {
                let act = self.get(self.battler_by_turn_order(self.get(bs.wish_perish_song_battler_id()) as usize));
                self.bu_set_act(act);
                self.bu_set_att(act);
                if self.bu_absent(act) {
                    self.update(bs.wish_perish_song_battler_id(), |v| v.wrapping_add(1));
                    continue;
                }
                self.update(bs.wish_perish_song_battler_id(), |v| v.wrapping_add(1));
                if self.bu_s3(act) & STATUS3_PERISH_SONG != 0 {
                    // PREPARE_BYTE_NUMBER_BUFFER (text buffer)
                    let ds = self.disable_structs(act as usize);
                    if self.get(ds.perish_song_timer()) == 0 {
                        self.update(self.statuses3(act as usize), |v| v & !STATUS3_PERISH_SONG);
                        let hp = self.bu_hp(act) as i32;
                        self.bu_dmg(hp);
                        self.bu_goto("BattleScript_PerishSongTakesLife");
                    } else {
                        let t = self.get(ds.perish_song_timer()).wrapping_sub(1);
                        self.set(ds.perish_song_timer(), t);
                        self.bu_goto("BattleScript_PerishSongCountGoesDown");
                    }
                    let s = self.instr();
                    self.battle_script_execute(s);
                    return true;
                }
            }
            if self.firered() {
                // FireRed's case 1 ends with `break` (no Arena state).
                self.bu_hm_clr(HITMARKER_GRUDGE | HITMARKER_SKIP_DMG_TRACK);
                return false;
            }
            self.set(bs.wish_perish_song_state(), 2);
            self.set(bs.wish_perish_song_battler_id(), 0);
            // fall through
            state = 2;
        }
        if state == 2 && self.emerald() {
            if self.get(self.battle_type_flags()) & em::BATTLE_TYPE_ARENA != 0
                && self.get(bs.arena_turn_counter()) == 2
                && self.bu_hp(0) != 0
                && self.bu_hp(1) != 0
            {
                for i in 0..2u8 {
                    self.cancel_multi_turn_moves(i);
                }

                self.bu_goto("BattleScript_ArenaDoJudgment");
                self.bu_execute("BattleScript_ArenaDoJudgment");
                self.update(bs.wish_perish_song_state(), |v| v.wrapping_add(1));
                return true;
            }
        }

        self.bu_hm_clr(HITMARKER_GRUDGE | HITMARKER_SKIP_DMG_TRACK);

        false
    }

    /// `bool8 HandleFaintedMonActions(void)` (battle_util.c:1877)
    pub fn handle_fainted_mon_actions(&mut self) -> bool {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_SAFARI != 0 {
            return false;
        }
        let bs = self.battle_struct();
        loop {
            let mut state = self.get(bs.fainted_actions_state());
            if state == 0 {
                self.set(bs.fainted_actions_battler_id(), 0);
                self.update(bs.fainted_actions_state(), |v| v.wrapping_add(1));
                for i in 0..self.bu_count() {
                    if self.bu_absent(i) && !self.has_no_mons_to_switch(i, PARTY_SIZE as u8, PARTY_SIZE as u8) {
                        self.update(self.absent_battler_flags(), |v| v & !(bit(i as u32) as u8));
                    }
                }
                // fall through
                state = 1;
            }
            match state {
                1 => {
                    let mut done = false;
                    loop {
                        let id = self.get(bs.fainted_actions_battler_id());
                        self.set(self.battler_fainted(), id);
                        self.bu_set_tgt(id);
                        if self.bu_hp(id) == 0
                            && self.get(bs.given_exp_mons()) as u32 & bit(self.get(self.battler_party_indexes(id as usize)) as u32) == 0
                            && !self.bu_absent(id)
                        {
                            self.bu_execute("BattleScript_GiveExp");
                            self.set(bs.fainted_actions_state(), 2);
                            done = true;
                            break;
                        }
                        let n = id.wrapping_add(1);
                        self.set(bs.fainted_actions_battler_id(), n);
                        if n == self.bu_count() {
                            break;
                        }
                    }
                    if done {
                        return true;
                    }
                    self.set(bs.fainted_actions_state(), 3);
                }
                2 => {
                    let f = self.get(self.battler_fainted());
                    self.opponent_switch_in_reset_sent_pokes_to_opponent_value(f);
                    let n = self.get(bs.fainted_actions_battler_id()).wrapping_add(1);
                    self.set(bs.fainted_actions_battler_id(), n);
                    if n == self.bu_count() {
                        self.set(bs.fainted_actions_state(), 3);
                    } else {
                        self.set(bs.fainted_actions_state(), 1);
                    }
                }
                3 | 4 => {
                    if state == 3 {
                        self.set(bs.fainted_actions_battler_id(), 0);
                        self.update(bs.fainted_actions_state(), |v| v.wrapping_add(1));
                        // fall through
                    }
                    let mut done = false;
                    loop {
                        let id = self.get(bs.fainted_actions_battler_id());
                        self.set(self.battler_fainted(), id);
                        self.bu_set_tgt(id);
                        if self.bu_hp(id) == 0 && !self.bu_absent(id) {
                            self.bu_execute("BattleScript_HandleFaintedMon");
                            self.set(bs.fainted_actions_state(), 5);
                            done = true;
                            break;
                        }
                        let n = id.wrapping_add(1);
                        self.set(bs.fainted_actions_battler_id(), n);
                        if n == self.bu_count() {
                            break;
                        }
                    }
                    if done {
                        return true;
                    }
                    self.set(bs.fainted_actions_state(), 6);
                }
                5 => {
                    let n = self.get(bs.fainted_actions_battler_id()).wrapping_add(1);
                    self.set(bs.fainted_actions_battler_id(), n);
                    if n == self.bu_count() {
                        self.set(bs.fainted_actions_state(), 6);
                    } else {
                        self.set(bs.fainted_actions_state(), 4);
                    }
                }
                6 => {
                    if self.ability_battle_effects(ABILITYEFFECT_INTIMIDATE1 as u8, 0, 0, 0, 0) != 0
                        || self.ability_battle_effects(ABILITYEFFECT_TRACE as u8, 0, 0, 0, 0) != 0
                        || self.item_battle_effects(ITEMEFFECT_NORMAL as u8, 0, true) != 0
                        || self.ability_battle_effects(ABILITYEFFECT_FORECAST as u8, 0, 0, 0, 0) != 0
                    {
                        return true;
                    }
                    self.update(bs.fainted_actions_state(), |v| v.wrapping_add(1));
                }
                FAINTED_ACTIONS_MAX_CASE => {}
                t => self.unsupported(format!("HandleFaintedMonActions: faintedActionsState {t} (the game loops forever)")),
            }
            if self.get(bs.fainted_actions_state()) == FAINTED_ACTIONS_MAX_CASE {
                break;
            }
        }
        false
    }

    /// `void TryClearRageStatuses(void)` (battle_util.c:1956)
    pub fn try_clear_rage_statuses(&mut self) {
        for i in 0..self.bu_count() {
            if self.bu_s2(i) & STATUS2_RAGE != 0 && self.get(self.chosen_move_by_battler(i as usize)) as u32 != MOVE_RAGE {
                self.update(self.bu_mon(i).status2(), |v| v & !STATUS2_RAGE);
            }
        }
    }

    /// `u8 AtkCanceller_UnableToUseMove(void)` (battle_util.c:1985)
    pub fn atk_canceller_unable_to_use_move(&mut self) -> u8 {
        let mut effect: u8 = 0;
        let bide_dmg = self.battle_scripting().bide_dmg();
        let tracker = self.bu_canceller_tracker();
        let end = if self.firered() { FR_CANCELLER_END } else { CANCELLER_END };
        loop {
            let att = self.bu_att();
            let a = att as usize;
            let mon = self.bu_mon(att);
            let raw = self.get(tracker);
            match self.bu_canceller_stage(raw) {
                CANCELLER_FLAGS => {
                    // flags clear
                    self.update(mon.status2(), |v| v & !STATUS2_DESTINY_BOND);
                    self.update(self.statuses3(a), |v| v & !STATUS3_GRUDGE);
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_ASLEEP => {
                    // check being asleep
                    if self.bu_s1(att) & STATUS1_SLEEP != 0 {
                        if self.uproar_wake_up_check(att) {
                            self.update(mon.status1(), |v| v & !STATUS1_SLEEP);
                            self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                            self.battle_script_push_cursor();
                            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_WOKE_UP_UPROAR as u8);
                            self.bu_goto("BattleScript_MoveUsedWokeUp");
                            effect = 2;
                        } else {
                            let to_sub: u32 = if self.bu_ability(att) == ABILITY_EARLY_BIRD { 2 } else { 1 };
                            if self.bu_s1(att) & STATUS1_SLEEP < to_sub {
                                self.update(mon.status1(), |v| v & !STATUS1_SLEEP);
                            } else {
                                self.update(mon.status1(), |v| v.wrapping_sub(to_sub));
                            }
                            if self.bu_s1(att) & STATUS1_SLEEP != 0 {
                                let cm = self.get(self.current_move()) as u32;
                                if cm != MOVE_SNORE && cm != MOVE_SLEEP_TALK {
                                    self.bu_goto("BattleScript_MoveUsedIsAsleep");
                                    self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                                    effect = 2;
                                }
                            } else {
                                self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                                self.battle_script_push_cursor();
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_WOKE_UP as u8);
                                self.bu_goto("BattleScript_MoveUsedWokeUp");
                                effect = 2;
                            }
                        }
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_FROZEN => 'frozen: {
                    // check being frozen
                    if self.bu_s1(att) & STATUS1_FREEZE != 0 {
                        if self.random("AtkCanceller_UnableToUseMove") % 5 != 0 {
                            let cm = self.get(self.current_move()) as usize;
                            if self.get(self.battle_moves(cm).effect()) as u32 != EFFECT_THAW_HIT {
                                // unfreezing via a move effect happens in case 13
                                self.bu_goto("BattleScript_MoveUsedIsFrozen");
                                self.bu_hm_or(HITMARKER_NO_ATTACKSTRING);
                            } else {
                                self.update(tracker, |v| v.wrapping_add(1));
                                break 'frozen;
                            }
                        } else {
                            // unfreeze
                            self.update(mon.status1(), |v| v & !STATUS1_FREEZE);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_MoveUsedUnfroze");
                            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_DEFROSTED as u8);
                        }
                        effect = 2;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_TRUANT => {
                    // truant
                    if self.bu_ability(att) == ABILITY_TRUANT && self.get(self.disable_structs(a).truant_counter()) != 0 {
                        self.cancel_multi_turn_moves(att);
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_LOAFING as u8);
                        self.bu_goto("BattleScript_MoveUsedLoafingAround");
                        self.update(self.move_result_flags(), |v| v | MOVE_RESULT_MISSED as u8);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_RECHARGE => {
                    // recharge
                    if self.bu_s2(att) & STATUS2_RECHARGE != 0 {
                        self.update(mon.status2(), |v| v & !STATUS2_RECHARGE);
                        self.set(self.disable_structs(a).recharge_timer(), 0);
                        self.cancel_multi_turn_moves(att);
                        self.bu_goto("BattleScript_MoveUsedMustRecharge");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_FLINCH => {
                    // flinch
                    if self.bu_s2(att) & STATUS2_FLINCHED != 0 {
                        self.update(mon.status2(), |v| v & !STATUS2_FLINCHED);
                        self.set(self.protect_structs(a).flinch_immobility(), 1);
                        self.cancel_multi_turn_moves(att);
                        self.bu_goto("BattleScript_MoveUsedFlinched");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_DISABLED => {
                    // disabled move
                    let dm = self.get(self.disable_structs(a).disabled_move());
                    if dm == self.get(self.current_move()) && dm as u32 != MOVE_NONE {
                        self.set(self.protect_structs(a).used_disabled_move(), 1);
                        self.set(self.battle_scripting().battler(), att);
                        self.cancel_multi_turn_moves(att);
                        self.bu_goto("BattleScript_MoveUsedIsDisabled");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_TAUNTED => {
                    // taunt
                    let cm = self.get(self.current_move()) as usize;
                    if self.get(self.disable_structs(a).taunt_timer()) != 0 && self.get(self.battle_moves(cm).power()) == 0 {
                        self.set(self.protect_structs(a).used_taunted_move(), 1);
                        self.cancel_multi_turn_moves(att);
                        self.bu_goto("BattleScript_MoveUsedIsTaunted");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_IMPRISONED => {
                    // imprisoned
                    let cm = self.get(self.current_move());
                    if self.get_imprisoned_moves_count(att, cm) != 0 {
                        self.set(self.protect_structs(a).used_imprisoned_move(), 1);
                        self.cancel_multi_turn_moves(att);
                        self.bu_goto("BattleScript_MoveUsedIsImprisoned");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_CONFUSED => {
                    // confusion
                    if self.bu_s2(att) & STATUS2_CONFUSION != 0 {
                        self.update(mon.status2(), |v| v.wrapping_sub(1));
                        if self.bu_s2(att) & STATUS2_CONFUSION != 0 {
                            if self.random("AtkCanceller_UnableToUseMove") & 1 != 0 {
                                // The MULTISTRING_CHOOSER is used here as a bool to signal
                                // to BattleScript_MoveUsedIsConfused whether or not damage was taken
                                self.bu_comm(MULTISTRING_CHOOSER, 0);
                                self.battle_script_push_cursor();
                            } else {
                                // confusion dmg
                                self.bu_comm(MULTISTRING_CHOOSER, 1);
                                self.bu_set_tgt(att);
                                let d = self.calculate_base_damage(mon.addr, mon.addr, MOVE_POUND, 0, 40, 0, att, att);
                                self.bu_dmg(d);
                                self.set(self.protect_structs(a).confusion_self_dmg(), 1);
                                self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                            }
                            self.bu_goto("BattleScript_MoveUsedIsConfused");
                        } else {
                            // snapped out of confusion
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_MoveUsedIsConfusedNoMore");
                        }
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_PARALYSED => {
                    // paralysis
                    if self.bu_s1(att) & STATUS1_PARALYSIS != 0 && self.random("AtkCanceller_UnableToUseMove") % 4 == 0 {
                        self.set(self.protect_structs(a).prlz_immobility(), 1);
                        // This is removed in FRLG and Emerald for some reason
                        //CancelMultiTurnMoves(gBattlerAttacker);
                        self.bu_goto("BattleScript_MoveUsedIsParalyzed");
                        self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_GHOST => {
                    // FireRed's GHOST in pokemon tower
                    if self.bu_ghost_without_scope() {
                        if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
                            self.bu_goto("BattleScript_TooScaredToMove");
                        } else {
                            self.bu_goto("BattleScript_GhostGetOutGetOut");
                        }
                        self.bu_comm(MULTISTRING_CHOOSER, 0);
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_IN_LOVE => {
                    // infatuation
                    if self.bu_s2(att) & STATUS2_INFATUATION != 0 {
                        let z = self.count_trailing_zero_bits((self.bu_s2(att) & STATUS2_INFATUATION) >> 0x10);
                        self.set(self.battle_scripting().battler(), z as u8);
                        if self.random("AtkCanceller_UnableToUseMove") & 1 != 0 {
                            self.battle_script_push_cursor();
                        } else {
                            let s = self.sym_addr("BattleScript_MoveUsedIsInLoveCantAttack");
                            self.battle_script_push(s);
                            self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                            self.set(self.protect_structs(a).love_immobility(), 1);
                            self.cancel_multi_turn_moves(att);
                        }
                        self.bu_goto("BattleScript_MoveUsedIsInLove");
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_BIDE => {
                    // bide
                    if self.bu_s2(att) & STATUS2_BIDE != 0 {
                        self.update(mon.status2(), |v| v.wrapping_sub((1 << 8) & STATUS2_BIDE));
                        if self.bu_s2(att) & STATUS2_BIDE != 0 {
                            self.bu_goto("BattleScript_BideStoringEnergy");
                        } else {
                            // This is removed in FRLG and Emerald for some reason
                            //gBattleMons[gBattlerAttacker].status2 &= ~STATUS2_MULTIPLETURNS;
                            if self.get(self.taken_dmg(a)) != 0 {
                                self.set(self.current_move(), MOVE_BIDE as u16);
                                let d = self.get(self.taken_dmg(a)).wrapping_mul(2);
                                self.set(bide_dmg, d);
                                let t = self.get(self.taken_dmg_by_battler(a));
                                self.bu_set_tgt(t);
                                if self.bu_absent(t) {
                                    let t = self.get_move_target(MOVE_BIDE as u16, (MOVE_TARGET_SELECTED + 1) as u8);
                                    self.bu_set_tgt(t);
                                }
                                self.bu_goto("BattleScript_BideAttack");
                            } else {
                                self.bu_goto("BattleScript_BideNoEnergyToAttack");
                            }
                        }
                        effect = 1;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_THAW => {
                    // move thawing
                    if self.bu_s1(att) & STATUS1_FREEZE != 0 {
                        let cm = self.get(self.current_move()) as usize;
                        if self.get(self.battle_moves(cm).effect()) as u32 == EFFECT_THAW_HIT {
                            self.update(mon.status1(), |v| v & !STATUS1_FREEZE);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_MoveUsedUnfroze");
                            self.bu_comm(MULTISTRING_CHOOSER, B_MSG_DEFROSTED_BY_MOVE as u8);
                        }
                        effect = 2;
                    }
                    self.update(tracker, |v| v.wrapping_add(1));
                }
                CANCELLER_END => {}
                _ => self.unsupported(format!("AtkCanceller_UnableToUseMove: atkCancellerTracker {raw} (the game loops forever)")),
            }
            if !(self.get(tracker) != end && effect == 0) {
                break;
            }
        }

        if effect == 2 {
            let att = self.bu_att();
            self.bu_set_act(att);
            self.bu_emit_status1(att);
            self.mark_battler_for_controller_exec(att);
        }
        effect
    }

    /// The party loop HasNoMonsToSwitch's multi branches share: `for (i = from; i < to; i++) if
    /// (alive and not an egg) break; return i == to`.
    fn bu_no_alive_in(&mut self, party: u32, from: i32, to: i32, end: i32) -> bool {
        let mon_size = Pokemon::sizeof(self.l);
        let mut i = from;
        while i < to {
            let m = party + mon_size * i as u32;
            if self.get_mon_data(m, MON_DATA_HP) != 0
                && self.get_mon_data(m, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
                && self.get_mon_data(m, MON_DATA_SPECIES_OR_EGG) != self.e.species_egg as u32
            {
                break;
            }
            i += 1;
        }
        i == end
    }

    /// `bool8 HasNoMonsToSwitch(u8 battler, u8 partyIdBattlerOn1, u8 partyIdBattlerOn2)` (battle_util.c:2262)
    pub fn has_no_mons_to_switch(&mut self, battler: u8, party_id_battler_on1: u8, party_id_battler_on2: u8) -> bool {
        let mut party_id_battler_on1 = party_id_battler_on1;
        let mut party_id_battler_on2 = party_id_battler_on2;
        let flags = self.get(self.battle_type_flags());
        let player_party = self.player_party(0).addr;
        let enemy_party = self.enemy_party(0).addr;
        let mps = MULTI_PARTY_SIZE as i32;

        if flags & BATTLE_TYPE_DOUBLE == 0 {
            return false;
        }

        if flags & self.bu_em(em::BATTLE_TYPE_INGAME_PARTNER) != 0 {
            let party = if self.get_battler_side(battler) == B_SIDE_PLAYER as u8 { player_party } else { enemy_party };

            let player_id = ((battler as u32 & BIT_FLANK) / 2) as u8 as i32;
            self.bu_no_alive_in(party, player_id * mps, player_id * mps + mps, player_id * mps + mps)
        } else if flags & BATTLE_TYPE_MULTI != 0 {
            let party;
            let player_id: u8;
            if flags & self.bu_em(em::BATTLE_TYPE_TOWER_LINK_MULTI) != 0 {
                if self.get_battler_side(battler) == B_SIDE_PLAYER as u8 {
                    party = player_party;
                    let flank_id = self.get_battler_multiplayer_id(battler as u16) as u8;
                    player_id = self.get_link_trainer_flank_id(flank_id) as u8;
                } else {
                    party = enemy_party;
                    player_id = if battler == 1 { 0 } else { 1 };
                }
            } else {
                let flank_id = self.get_battler_multiplayer_id(battler as u16) as u8;

                party = if self.get_battler_side(battler) == B_SIDE_PLAYER as u8 { player_party } else { enemy_party };

                player_id = self.get_link_trainer_flank_id(flank_id) as u8;
            }

            let p = player_id as i32;
            self.bu_no_alive_in(party, p * mps, p * mps + mps, p * mps + mps)
        } else if flags & self.bu_em(em::BATTLE_TYPE_TWO_OPPONENTS) != 0 && self.get_battler_side(battler) == B_SIDE_OPPONENT as u8 {
            let party = enemy_party;

            let player_id: i32 = if battler == 1 { 0 } else { mps };

            self.bu_no_alive_in(party, player_id, player_id + mps, player_id + 3)
        } else {
            let flank_id;
            let player_id;
            let party;
            if self.get_battler_side(battler) == B_SIDE_OPPONENT as u8 {
                flank_id = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
                player_id = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);
                party = enemy_party;
            } else {
                flank_id = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
                player_id = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
                party = player_party;
            }

            if party_id_battler_on1 as u32 == PARTY_SIZE {
                party_id_battler_on1 = self.get(self.battler_party_indexes(flank_id as usize)) as u8;
            }
            if party_id_battler_on2 as u32 == PARTY_SIZE {
                party_id_battler_on2 = self.get(self.battler_party_indexes(player_id as usize)) as u8;
            }

            let mon_size = Pokemon::sizeof(self.l);
            let mut i: i32 = 0;
            while i < PARTY_SIZE as i32 {
                let m = party + mon_size * i as u32;
                if self.get_mon_data(m, MON_DATA_HP) != 0
                    && self.get_mon_data(m, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
                    && self.get_mon_data(m, MON_DATA_SPECIES_OR_EGG) != self.e.species_egg as u32
                    && i != party_id_battler_on1 as i32
                    && i != party_id_battler_on2 as i32
                    && i != self.get(self.battle_struct().mon_to_switch_into_id(flank_id as usize)) as i32
                    && i != self.get(self.battle_struct().mon_to_switch_into_id(player_id as usize)) as i32
                {
                    break;
                }
                i += 1;
            }
            i == PARTY_SIZE as i32
        }
    }

    /// `u8 CastformDataTypeChange(u8 battler)` (battle_util.c:2379)
    pub fn castform_data_type_change(&mut self, battler: u8) -> u8 {
        let mut form_change: u8 = 0;
        if self.get(self.bu_mon(battler).species()) as u32 != SPECIES_CASTFORM || self.bu_ability(battler) != ABILITY_FORECAST || self.bu_hp(battler) == 0 {
            return 0; // No change
        }
        if !self.bu_weather_has_effect() && !self.bu_is_of_type(battler, TYPE_NORMAL) {
            self.bu_set_type(battler, TYPE_NORMAL as u8);
            return (CASTFORM_NORMAL + 1) as u8;
        }
        if !self.bu_weather_has_effect() {
            return 0; // No change
        }
        let w = self.get(self.battle_weather()) as u32;
        if w & (B_WEATHER_RAIN | B_WEATHER_SUN | B_WEATHER_HAIL) == 0 && !self.bu_is_of_type(battler, TYPE_NORMAL) {
            self.bu_set_type(battler, TYPE_NORMAL as u8);
            form_change = (CASTFORM_NORMAL + 1) as u8;
        }
        if w & B_WEATHER_SUN != 0 && !self.bu_is_of_type(battler, TYPE_FIRE) {
            self.bu_set_type(battler, TYPE_FIRE as u8);
            form_change = (CASTFORM_FIRE + 1) as u8;
        }
        if w & B_WEATHER_RAIN != 0 && !self.bu_is_of_type(battler, TYPE_WATER) {
            self.bu_set_type(battler, TYPE_WATER as u8);
            form_change = (CASTFORM_WATER + 1) as u8;
        }
        if w & B_WEATHER_HAIL != 0 && !self.bu_is_of_type(battler, TYPE_ICE) {
            self.bu_set_type(battler, TYPE_ICE as u8);
            form_change = (CASTFORM_ICE + 1) as u8;
        }
        form_change
    }

    /// AbilityBattleEffects' contact-ability condition (Rough Skin, Effect Spore, Poison Point,
    /// Static) up to the Random() call: `!(gMoveResultFlags & MOVE_RESULT_NO_EFFECT) &&
    /// gBattleMons[gBattlerAttacker].hp != 0 && !confusionSelfDmg && TARGET_TURN_DAMAGED &&
    /// (flags & FLAG_MAKES_CONTACT)`.
    fn bu_contact_hit(&self, move_: u16) -> bool {
        let att = self.bu_att();
        self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
            && self.bu_hp(att) != 0
            && self.get(self.protect_structs(att as usize).confusion_self_dmg()) == 0
            && self.bu_target_turn_damaged()
            && self.get(self.battle_moves(move_ as usize).flags()) as u32 & FLAG_MAKES_CONTACT != 0
    }

    /// `u8 AbilityBattleEffects(u8 caseID, u8 battler, u8 ability, u8 special, u16 moveArg)` (battle_util.c:2414)
    pub fn ability_battle_effects(&mut self, case_id: u8, battler: u8, ability: u8, special: u8, move_arg: u16) -> u8 {
        let mut battler = battler;
        let mut effect: u32 = 0;
        const CALLER: &str = "AbilityBattleEffects";

        if self.bu_att() >= self.bu_count() {
            self.bu_set_att(battler);
        }

        let att = self.bu_att();
        let poke_atk = if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
            self.player_party(self.get(self.battler_party_indexes(att as usize)) as usize).addr
        } else {
            self.enemy_party(self.get(self.battler_party_indexes(att as usize)) as usize).addr
        };

        if self.bu_tgt() >= self.bu_count() {
            self.bu_set_tgt(battler);
        }

        let tgt = self.bu_tgt();
        let poke_def = if self.get_battler_side(tgt) == B_SIDE_PLAYER as u8 {
            self.player_party(self.get(self.battler_party_indexes(tgt as usize)) as usize).addr
        } else {
            self.enemy_party(self.get(self.battler_party_indexes(tgt as usize)) as usize).addr
        };

        let species_atk = self.get_mon_data(poke_atk, MON_DATA_SPECIES) as u16;
        let pid_atk = self.get_mon_data(poke_atk, MON_DATA_PERSONALITY);

        let species_def = self.get_mon_data(poke_def, MON_DATA_SPECIES) as u16;
        let pid_def = self.get_mon_data(poke_def, MON_DATA_PERSONALITY);

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_SAFARI == 0 {
            // Why isn't that check done at the beginning?
            let move_type: u8;
            let side: u8;

            if special != 0 {
                self.set(self.last_used_ability(), special);
            } else {
                let ab = self.bu_ability(battler) as u8;
                self.set(self.last_used_ability(), ab);
            }

            let move_: u16 = if move_arg != 0 { move_arg } else { self.get(self.current_move()) };

            // GET_MOVE_TYPE(move, moveType)
            let dmt = self.get(self.battle_struct().dynamic_move_type());
            if dmt != 0 {
                move_type = (dmt as u32 & DYNAMIC_TYPE_MASK) as u8;
            } else {
                move_type = self.get(self.battle_moves(move_ as usize).type_());
            }

            let lua = |b: &Self| b.get(b.last_used_ability()) as u32;

            // FireRed: no Intimidate or Trace against the Ghost (FR battle_util.c:1696).
            if self.firered() && self.bu_ghost_without_scope() && (lua(self) == ABILITY_INTIMIDATE || lua(self) == ABILITY_TRACE) {
                return effect as u8;
            }

            match case_id as u32 {
                ABILITYEFFECT_ON_SWITCHIN => {
                    // 0
                    if self.bu_att() >= self.bu_count() {
                        self.bu_set_att(battler);
                    }
                    let l = lua(self);
                    if l == ABILITYEFFECT_SWITCH_IN_WEATHER {
                        if self.get(self.battle_type_flags()) & self.bu_em(em::BATTLE_TYPE_RECORDED) == 0 {
                            match self.bu_get_current_weather() as u32 {
                                WEATHER_RAIN | WEATHER_RAIN_THUNDERSTORM | WEATHER_DOWNPOUR => {
                                    if self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN == 0 {
                                        self.set(self.battle_weather(), (B_WEATHER_RAIN_TEMPORARY | B_WEATHER_RAIN_PERMANENT) as u16);
                                        self.set(self.battle_scripting().anim_arg1(), B_ANIM_RAIN_CONTINUES as u8);
                                        self.set(self.battle_scripting().battler(), battler);
                                        effect += 1;
                                    }
                                }
                                WEATHER_SANDSTORM => {
                                    if self.get(self.battle_weather()) as u32 & B_WEATHER_SANDSTORM == 0 {
                                        self.set(self.battle_weather(), B_WEATHER_SANDSTORM as u16);
                                        self.set(self.battle_scripting().anim_arg1(), B_ANIM_SANDSTORM_CONTINUES as u8);
                                        self.set(self.battle_scripting().battler(), battler);
                                        effect += 1;
                                    }
                                }
                                WEATHER_DROUGHT => {
                                    if self.get(self.battle_weather()) as u32 & B_WEATHER_SUN == 0 {
                                        self.set(self.battle_weather(), B_WEATHER_SUN as u16);
                                        self.set(self.battle_scripting().anim_arg1(), B_ANIM_SUN_CONTINUES as u8);
                                        self.set(self.battle_scripting().battler(), battler);
                                        effect += 1;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if effect != 0 {
                            let w = self.bu_get_current_weather();
                            self.bu_comm(MULTISTRING_CHOOSER, w);
                            self.bu_push_cb("BattleScript_OverworldWeatherStarts");
                        }
                    } else if l == em::ABILITY_DOWNLOAD && self.e.stp && self.emerald() {
                        // The stp build's addition (pret's build has no such case).
                        if self.get(self.special_statuses(battler as usize).switch_in_ability_done()) == 0 {
                            let stat_id: u32;
                            let mut opposing_def: u32 = 0;
                            let mut opposing_sp_def: u32 = 0;

                            let mut opposing_battler: u32 = (battler as u32) ^ BIT_SIDE;
                            for _ in 0..2 {
                                let ob = opposing_battler as u8;
                                // `~(gAbsentBattlerFlags & gBitTable[opposingBattler])` is always true.
                                if self.bu_hp(ob) != 0 && opposing_battler < self.bu_count() as u32 {
                                    let m = self.bu_mon(ob);
                                    let s_def = self.get(m.stat_stages(STAT_DEF as usize)) as i32 as usize;
                                    let s_spdef = self.get(m.stat_stages(STAT_SPDEF as usize)) as i32 as usize;
                                    let n = self.get(m.defense()) as i32 * self.get(self.stat_stage_ratios(s_def, 0)) as i32;
                                    opposing_def = opposing_def.wrapping_add(self.bu_div(n, self.get(self.stat_stage_ratios(s_def, 1)) as i32, CALLER) as u32);
                                    let n = self.get(m.sp_defense()) as i32 * self.get(self.stat_stage_ratios(s_spdef, 0)) as i32;
                                    opposing_sp_def = opposing_sp_def.wrapping_add(self.bu_div(n, self.get(self.stat_stage_ratios(s_spdef, 1)) as i32, CALLER) as u32);
                                }
                                opposing_battler ^= BIT_FLANK;
                            }

                            stat_id = if opposing_def < opposing_sp_def { STAT_ATK } else { STAT_SPATK };

                            self.set(self.special_statuses(battler as usize).switch_in_ability_done(), 1);

                            let st = self.bu_mon(battler).stat_stages(stat_id as usize);
                            if (self.get(st) as i32) < MAX_STAT_STAGE as i32 {
                                self.update(st, |v| v.wrapping_add(1));
                                self.bu_set_att(battler);
                                self.set(self.battle_scripting().anim_arg1(), (em::STAT_ANIM_PLUS1 + stat_id) as u8);
                                self.set(self.battle_scripting().anim_arg2(), 0);
                                if stat_id == STAT_ATK {
                                    self.bu_push_cb("BattleScript_DownloadAttackActivates");
                                } else {
                                    self.bu_push_cb("BattleScript_DownloadSpAttackActivates");
                                }
                                self.set(self.battle_scripting().battler(), battler);
                                effect += 1;
                            }
                        }
                    } else if l == ABILITY_DRIZZLE {
                        if self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN_PERMANENT == 0 {
                            self.set(self.battle_weather(), (B_WEATHER_RAIN_PERMANENT | B_WEATHER_RAIN_TEMPORARY) as u16);
                            self.bu_push_cb("BattleScript_DrizzleActivates");
                            self.set(self.battle_scripting().battler(), battler);
                            effect += 1;
                        }
                    } else if l == ABILITY_SAND_STREAM {
                        if self.get(self.battle_weather()) as u32 & B_WEATHER_SANDSTORM_PERMANENT == 0 {
                            self.set(self.battle_weather(), B_WEATHER_SANDSTORM as u16);
                            self.bu_push_cb("BattleScript_SandstreamActivates");
                            self.set(self.battle_scripting().battler(), battler);
                            effect += 1;
                        }
                    } else if l == ABILITY_DROUGHT {
                        if self.get(self.battle_weather()) as u32 & B_WEATHER_SUN_PERMANENT == 0 {
                            self.set(self.battle_weather(), B_WEATHER_SUN as u16);
                            self.bu_push_cb("BattleScript_DroughtActivates");
                            self.set(self.battle_scripting().battler(), battler);
                            effect += 1;
                        }
                    } else if l == ABILITY_INTIMIDATE {
                        if self.get(self.special_statuses(battler as usize).intimidated_mon()) == 0 {
                            self.update(self.statuses3(battler as usize), |v| v | STATUS3_INTIMIDATE_POKES);
                            self.set(self.special_statuses(battler as usize).intimidated_mon(), 1);
                        }
                    } else if l == ABILITY_FORECAST {
                        effect = self.castform_data_type_change(battler) as u32;
                        if effect != 0 {
                            self.bu_push_cb("BattleScript_CastformChange");
                            self.set(self.battle_scripting().battler(), battler);
                            self.set(self.battle_struct().form_to_change_into(), (effect - 1) as u8);
                        }
                    } else if l == ABILITY_TRACE {
                        if self.get(self.special_statuses(battler as usize).traced()) == 0 {
                            self.update(self.statuses3(battler as usize), |v| v | STATUS3_TRACE);
                            self.set(self.special_statuses(battler as usize).traced(), 1);
                        }
                    } else if l == ABILITY_CLOUD_NINE || l == ABILITY_AIR_LOCK {
                        // that's a weird choice for a variable, why not use i or battler?
                        let mut target1: u8 = 0;
                        while target1 < self.bu_count() {
                            effect = self.castform_data_type_change(target1) as u32;
                            if effect != 0 {
                                self.bu_push_cb("BattleScript_CastformChange");
                                self.set(self.battle_scripting().battler(), target1);
                                self.set(self.battle_struct().form_to_change_into(), (effect - 1) as u8);
                                break;
                            }
                            target1 = target1.wrapping_add(1);
                        }
                    }
                }
                ABILITYEFFECT_ENDTURN => {
                    // 1
                    if self.bu_hp(battler) != 0 {
                        self.bu_set_att(battler);
                        match lua(self) {
                            ABILITY_RAIN_DISH => {
                                if self.bu_weather_has_effect() && self.get(self.battle_weather()) as u32 & B_WEATHER_RAIN != 0 && self.bu_max_hp(battler) > self.bu_hp(battler) {
                                    self.set(self.last_used_ability(), ABILITY_RAIN_DISH as u8); // why
                                    self.bu_push_cb("BattleScript_RainDishActivates");
                                    self.bu_dmg(self.bu_max_hp(battler) as i32 / 16);
                                    if self.bu_get_dmg() == 0 {
                                        self.bu_dmg(1);
                                    }
                                    let d = self.bu_get_dmg().wrapping_mul(-1);
                                    self.bu_dmg(d);
                                    effect += 1;
                                }
                            }
                            ABILITY_SHED_SKIN => {
                                if self.bu_s1(battler) & STATUS1_ANY != 0 && self.random(CALLER) % 3 == 0 {
                                    // StringCopy(gBattleTextBuff1, the status name) (text buffer)
                                    self.bu_set_s1(battler, 0);
                                    self.update(self.bu_mon(battler).status2(), |v| v & !STATUS2_NIGHTMARE); // fix nightmare glitch
                                    self.bu_set_act(battler);
                                    self.set(self.battle_scripting().battler(), battler);
                                    self.bu_push_cb("BattleScript_ShedSkinActivates");
                                    self.bu_emit_status1(battler);
                                    self.mark_battler_for_controller_exec(battler);
                                    effect += 1;
                                }
                            }
                            ABILITY_SPEED_BOOST => {
                                let st = self.bu_mon(battler).stat_stages(STAT_SPEED as usize);
                                if (self.get(st) as i32) < MAX_STAT_STAGE as i32 && self.get(self.disable_structs(battler as usize).is_first_turn()) != 2 {
                                    self.update(st, |v| v.wrapping_add(1));
                                    self.set(self.battle_scripting().anim_arg1(), (em::STAT_ANIM_PLUS1 + STAT_SPEED) as u8);
                                    self.set(self.battle_scripting().anim_arg2(), 0);
                                    self.bu_push_cb("BattleScript_SpeedBoostActivates");
                                    self.set(self.battle_scripting().battler(), battler);
                                    effect += 1;
                                }
                            }
                            ABILITY_TRUANT => {
                                let tc = self.disable_structs(self.bu_att() as usize).truant_counter();
                                self.update(tc, |v| v ^ 1);
                            }
                            _ => {}
                        }
                    }
                }
                ABILITYEFFECT_MOVES_BLOCK => {
                    // 2
                    if lua(self) == ABILITY_SOUNDPROOF {
                        if SOUND_MOVES.iter().any(|&m| m == move_ as u32) {
                            if self.bu_s2(self.bu_att()) & STATUS2_MULTIPLETURNS != 0 {
                                self.bu_hm_or(HITMARKER_NO_PPDEDUCT);
                            }
                            self.bu_goto("BattleScript_SoundproofProtected");
                            effect = 1;
                        }
                    }
                }
                ABILITYEFFECT_ABSORBING => {
                    // 3
                    if move_ != 0 {
                        let nfs = |b: &Self| b.get(b.protect_structs(b.bu_att() as usize).not_first_strike()) != 0;
                        match lua(self) {
                            ABILITY_VOLT_ABSORB => {
                                if move_type as u32 == TYPE_ELECTRIC && self.get(self.battle_moves(move_ as usize).power()) != 0 {
                                    if nfs(self) {
                                        self.bu_goto("BattleScript_MoveHPDrain");
                                    } else {
                                        self.bu_goto("BattleScript_MoveHPDrain_PPLoss");
                                    }

                                    effect = 1;
                                }
                            }
                            ABILITY_WATER_ABSORB => {
                                if move_type as u32 == TYPE_WATER && self.get(self.battle_moves(move_ as usize).power()) != 0 {
                                    if nfs(self) {
                                        self.bu_goto("BattleScript_MoveHPDrain");
                                    } else {
                                        self.bu_goto("BattleScript_MoveHPDrain_PPLoss");
                                    }

                                    effect = 1;
                                }
                            }
                            ABILITY_FLASH_FIRE => {
                                if move_type as u32 == TYPE_FIRE && self.bu_s1(battler) & STATUS1_FREEZE == 0 {
                                    let fa = self.bu_resource_flags(battler);
                                    if self.r32(fa) & RESOURCE_FLAG_FLASH_FIRE == 0 {
                                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_FLASH_FIRE_BOOST as u8);
                                        if nfs(self) {
                                            self.bu_goto("BattleScript_FlashFireBoost");
                                        } else {
                                            self.bu_goto("BattleScript_FlashFireBoost_PPLoss");
                                        }

                                        let v = self.r32(fa) | RESOURCE_FLAG_FLASH_FIRE;
                                        self.w32(fa, v);
                                        effect = 2;
                                    } else {
                                        self.bu_comm(MULTISTRING_CHOOSER, B_MSG_FLASH_FIRE_NO_BOOST as u8);
                                        if nfs(self) {
                                            self.bu_goto("BattleScript_FlashFireBoost");
                                        } else {
                                            self.bu_goto("BattleScript_FlashFireBoost_PPLoss");
                                        }

                                        effect = 2;
                                    }
                                }
                            }
                            _ => {}
                        }
                        if effect == 1 {
                            if self.bu_max_hp(battler) == self.bu_hp(battler) {
                                if nfs(self) {
                                    self.bu_goto("BattleScript_MonMadeMoveUseless");
                                } else {
                                    self.bu_goto("BattleScript_MonMadeMoveUseless_PPLoss");
                                }
                            } else {
                                self.bu_dmg(self.bu_max_hp(battler) as i32 / 4);
                                if self.bu_get_dmg() == 0 {
                                    self.bu_dmg(1);
                                }
                                let d = self.bu_get_dmg().wrapping_mul(-1);
                                self.bu_dmg(d);
                            }
                        }
                    }
                }
                ABILITYEFFECT_ON_DAMAGE => {
                    // Contact abilities and Color Change
                    let l = lua(self);
                    if l == em::ABILITY_MUMMY && self.e.stp && self.emerald() {
                        // The stp build's addition (pret's build has no such case).
                        let att = self.bu_att();
                        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                            && self.bu_hp(att) != 0
                            && self.bu_target_turn_damaged()
                            && self.get(self.battle_moves(move_ as usize).flags()) as u32 & FLAG_MAKES_CONTACT != 0
                            && self.bu_ability(att) != em::ABILITY_MUMMY
                        {
                            let ab = self.get(self.bu_mon(self.bu_tgt()).ability());
                            self.set(self.bu_mon(att).ability(), ab);
                            let ab = self.get(self.bu_mon(att).ability());
                            self.record_ability_battle(att, ab);
                            let tgt = self.bu_tgt();
                            self.record_ability_battle(tgt, ab);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_MummyActivates");
                            effect += 1;
                        }
                    } else if l == ABILITY_COLOR_CHANGE {
                        if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                            && move_ as u32 != MOVE_STRUGGLE
                            && self.get(self.battle_moves(move_ as usize).power()) != 0
                            && self.bu_target_turn_damaged()
                            && !self.bu_is_of_type(battler, move_type as u32)
                            && self.bu_hp(battler) != 0
                        {
                            self.bu_set_type(battler, move_type);
                            // PREPARE_TYPE_BUFFER (text buffer)
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_ColorChangeActivates");
                            effect += 1;
                        }
                    } else if l == ABILITY_ROUGH_SKIN {
                        if self.bu_contact_hit(move_) {
                            let att = self.bu_att();
                            self.bu_dmg(self.bu_max_hp(att) as i32 / 16);
                            if self.bu_get_dmg() == 0 {
                                self.bu_dmg(1);
                            }
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_RoughSkinActivates");
                            effect += 1;
                        }
                    } else if l == ABILITY_EFFECT_SPORE {
                        if self.bu_contact_hit(move_) && self.random(CALLER) % 10 == 0 {
                            loop {
                                // Pick either MOVE_EFFECT_SLEEP, MOVE_EFFECT_POISON or MOVE_EFFECT_BURN
                                let r = (self.random(CALLER) & 3) as u8;
                                self.bu_comm(MOVE_EFFECT_BYTE, r);
                                if r != 0 {
                                    break;
                                }
                            }
                            // Replace MOVE_EFFECT_BURN with MOVE_EFFECT_PARALYSIS
                            let meb = self.battle_communication(MOVE_EFFECT_BYTE as usize);
                            if self.get(meb) as u32 == MOVE_EFFECT_BURN {
                                self.update(meb, |v| v.wrapping_add((MOVE_EFFECT_PARALYSIS - MOVE_EFFECT_BURN) as u8));
                            }

                            self.update(meb, |v| v.wrapping_add(MOVE_EFFECT_AFFECTS_USER as u8));
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_ApplySecondaryEffect");
                            self.bu_hm_or(HITMARKER_IGNORE_SAFEGUARD);
                            effect += 1;
                        }
                    } else if l == ABILITY_POISON_POINT {
                        if self.bu_contact_hit(move_) && self.random(CALLER) % 3 == 0 {
                            self.bu_comm(MOVE_EFFECT_BYTE, (MOVE_EFFECT_AFFECTS_USER | MOVE_EFFECT_POISON) as u8);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_ApplySecondaryEffect");
                            self.bu_hm_or(HITMARKER_IGNORE_SAFEGUARD);
                            effect += 1;
                        }
                    } else if l == ABILITY_STATIC {
                        if self.bu_contact_hit(move_) && self.random(CALLER) % 3 == 0 {
                            self.bu_comm(MOVE_EFFECT_BYTE, (MOVE_EFFECT_AFFECTS_USER | MOVE_EFFECT_PARALYSIS) as u8);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_ApplySecondaryEffect");
                            self.bu_hm_or(HITMARKER_IGNORE_SAFEGUARD);
                            effect += 1;
                        }
                    } else if l == ABILITY_FLAME_BODY {
                        // (the same conditions as bu_contact_hit, with the contact check before
                        // TARGET_TURN_DAMAGED: neither has side effects)
                        if self.bu_contact_hit(move_) && self.random(CALLER) % 3 == 0 {
                            self.bu_comm(MOVE_EFFECT_BYTE, (MOVE_EFFECT_AFFECTS_USER | MOVE_EFFECT_BURN) as u8);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_ApplySecondaryEffect");
                            self.bu_hm_or(HITMARKER_IGNORE_SAFEGUARD);
                            effect += 1;
                        }
                    } else if l == ABILITY_CUTE_CHARM {
                        let att = self.bu_att();
                        let tgt = self.bu_tgt();
                        if self.bu_contact_hit(move_)
                            && self.bu_hp(tgt) != 0
                            && self.random(CALLER) % 3 == 0
                            && self.bu_ability(att) != ABILITY_OBLIVIOUS
                            && self.get_gender_from_species_and_personality(species_atk, pid_atk) != self.get_gender_from_species_and_personality(species_def, pid_def)
                            && self.bu_s2(att) & STATUS2_INFATUATION == 0
                            && self.get_gender_from_species_and_personality(species_atk, pid_atk) as u32 != MON_GENDERLESS
                            && self.get_gender_from_species_and_personality(species_def, pid_def) as u32 != MON_GENDERLESS
                        {
                            let m = status2_infatuated_with(tgt as u32);
                            self.update(self.bu_mon(att).status2(), |v| v | m);
                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_CuteCharmActivates");
                            effect += 1;
                        }
                    }
                }
                ABILITYEFFECT_IMMUNITY => {
                    // 5
                    battler = 0;
                    while battler < self.bu_count() {
                        let s1 = self.bu_s1(battler);
                        let s2 = self.bu_s2(battler);
                        match self.bu_ability(battler) {
                            ABILITY_IMMUNITY => {
                                if s1 & (STATUS1_POISON | STATUS1_TOXIC_POISON | STATUS1_TOXIC_COUNTER) != 0 {
                                    effect = 1;
                                }
                            }
                            ABILITY_OWN_TEMPO => {
                                if s2 & STATUS2_CONFUSION != 0 {
                                    effect = 2;
                                }
                            }
                            ABILITY_LIMBER => {
                                if s1 & STATUS1_PARALYSIS != 0 {
                                    effect = 1;
                                }
                            }
                            ABILITY_INSOMNIA | ABILITY_VITAL_SPIRIT => {
                                if s1 & STATUS1_SLEEP != 0 {
                                    self.update(self.bu_mon(battler).status2(), |v| v & !STATUS2_NIGHTMARE);
                                    effect = 1;
                                }
                            }
                            ABILITY_WATER_VEIL => {
                                if s1 & STATUS1_BURN != 0 {
                                    effect = 1;
                                }
                            }
                            ABILITY_MAGMA_ARMOR => {
                                if s1 & STATUS1_FREEZE != 0 {
                                    effect = 1;
                                }
                            }
                            ABILITY_OBLIVIOUS => {
                                if s2 & STATUS2_INFATUATION != 0 {
                                    effect = 3;
                                }
                            }
                            _ => {}
                        }
                        // (StringCopy(gBattleTextBuff1, the status name) in each case: text buffer)
                        if effect != 0 {
                            match effect {
                                1 => self.bu_set_s1(battler, 0), // status cleared
                                2 => self.update(self.bu_mon(battler).status2(), |v| v & !STATUS2_CONFUSION), // get rid of confusion
                                3 => self.update(self.bu_mon(battler).status2(), |v| v & !STATUS2_INFATUATION), // get rid of infatuation
                                _ => {}
                            }

                            self.battle_script_push_cursor();
                            self.bu_goto("BattleScript_AbilityCuredStatus");
                            self.set(self.battle_scripting().battler(), battler);
                            self.bu_set_act(battler);
                            self.bu_emit_status1(battler);
                            self.mark_battler_for_controller_exec(battler);
                            return effect as u8;
                        }
                        battler = battler.wrapping_add(1);
                    }
                }
                ABILITYEFFECT_FORECAST => {
                    // 6
                    battler = 0;
                    while battler < self.bu_count() {
                        if self.bu_ability(battler) == ABILITY_FORECAST {
                            effect = self.castform_data_type_change(battler) as u32;
                            if effect != 0 {
                                self.bu_push_cb("BattleScript_CastformChange");
                                self.set(self.battle_scripting().battler(), battler);
                                self.set(self.battle_struct().form_to_change_into(), (effect - 1) as u8);
                                return effect as u8;
                            }
                        }
                        battler = battler.wrapping_add(1);
                    }
                }
                ABILITYEFFECT_SYNCHRONIZE | ABILITYEFFECT_ATK_SYNCHRONIZE => {
                    // 7, 8
                    if lua(self) == ABILITY_SYNCHRONIZE && self.get(self.hit_marker()) & HITMARKER_SYNCHRONISE_EFFECT != 0 {
                        self.bu_hm_clr(HITMARKER_SYNCHRONISE_EFFECT);
                        let sme = self.battle_struct().synchronize_move_effect();
                        self.update(sme, |v| v & !((MOVE_EFFECT_AFFECTS_USER | MOVE_EFFECT_CERTAIN) as u8));
                        if self.get(sme) as u32 == MOVE_EFFECT_TOXIC {
                            self.set(sme, MOVE_EFFECT_POISON as u8);
                        }

                        if case_id as u32 == ABILITYEFFECT_SYNCHRONIZE {
                            let v = self.get(sme).wrapping_add(MOVE_EFFECT_AFFECTS_USER as u8);
                            self.bu_comm(MOVE_EFFECT_BYTE, v);
                            let t = self.bu_tgt();
                            self.set(self.battle_scripting().battler(), t);
                        } else {
                            let v = self.get(sme);
                            self.bu_comm(MOVE_EFFECT_BYTE, v);
                            let a = self.bu_att();
                            self.set(self.battle_scripting().battler(), a);
                        }
                        self.battle_script_push_cursor();
                        self.bu_goto("BattleScript_SynchronizeActivates");
                        self.bu_hm_or(HITMARKER_IGNORE_SAFEGUARD);
                        effect += 1;
                    }
                }
                ABILITYEFFECT_INTIMIDATE1 | ABILITYEFFECT_INTIMIDATE2 => {
                    // 9, 10
                    for i in 0..self.bu_count() {
                        if self.bu_ability(i) == ABILITY_INTIMIDATE && self.bu_s3(i) & STATUS3_INTIMIDATE_POKES != 0 {
                            self.set(self.last_used_ability(), ABILITY_INTIMIDATE as u8);
                            self.update(self.statuses3(i as usize), |v| v & !STATUS3_INTIMIDATE_POKES);
                            if case_id as u32 == ABILITYEFFECT_INTIMIDATE1 {
                                self.bu_push_cb("BattleScript_IntimidateActivatesEnd3");
                            } else {
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_IntimidateActivates");
                            }
                            self.set(self.battle_struct().intimidate_battler(), i);
                            effect += 1;
                            break;
                        }
                    }
                }
                ABILITYEFFECT_TRACE => {
                    // 11
                    for i in 0..self.bu_count() {
                        if self.bu_ability(i) == ABILITY_TRACE && self.bu_s3(i) & STATUS3_TRACE != 0 {
                            let side = (self.get_battler_position(i) ^ BIT_SIDE as u8) & BIT_SIDE as u8; // side of the opposing pokemon
                            let target1 = self.get_battler_at_position(side);
                            let target2 = self.get_battler_at_position(side + BIT_FLANK as u8);
                            let has = |b: &Self, t: u8| b.bu_ability(t) != ABILITY_NONE && b.bu_hp(t) != 0;
                            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
                                if has(self, target1) && has(self, target2) {
                                    let r = (self.random(CALLER) & 1) as u8;
                                    let a = self.get_battler_at_position((r * 2) | side);
                                    self.bu_set_act(a);
                                    let ab = self.get(self.bu_mon(a).ability());
                                    self.set(self.bu_mon(i).ability(), ab);
                                    self.set(self.last_used_ability(), ab);
                                    effect += 1;
                                } else if has(self, target1) {
                                    self.bu_set_act(target1);
                                    let ab = self.get(self.bu_mon(target1).ability());
                                    self.set(self.bu_mon(i).ability(), ab);
                                    self.set(self.last_used_ability(), ab);
                                    effect += 1;
                                } else if has(self, target2) {
                                    self.bu_set_act(target2);
                                    let ab = self.get(self.bu_mon(target2).ability());
                                    self.set(self.bu_mon(i).ability(), ab);
                                    self.set(self.last_used_ability(), ab);
                                    effect += 1;
                                }
                            } else {
                                self.bu_set_act(target1);
                                if self.bu_ability(target1) != 0 && self.bu_hp(target1) != 0 {
                                    let ab = self.get(self.bu_mon(target1).ability());
                                    self.set(self.bu_mon(i).ability(), ab);
                                    self.set(self.last_used_ability(), ab);
                                    effect += 1;
                                }
                            }
                            if effect != 0 {
                                self.bu_push_cb("BattleScript_TraceActivates");
                                self.update(self.statuses3(i as usize), |v| v & !STATUS3_TRACE);
                                self.set(self.battle_scripting().battler(), i);

                                // PREPARE_MON_NICK_WITH_PREFIX_BUFFER, PREPARE_ABILITY_BUFFER (text buffers)
                                break;
                            }
                        }
                    }
                }
                ABILITYEFFECT_CHECK_OTHER_SIDE => {
                    // 12
                    side = self.get_battler_side(battler);
                    for i in 0..self.bu_count() {
                        if self.get_battler_side(i) != side && self.bu_ability(i) == ability as u32 {
                            self.set(self.last_used_ability(), ability);
                            effect = i as u32 + 1;
                        }
                    }
                }
                ABILITYEFFECT_CHECK_BATTLER_SIDE => {
                    // 13
                    side = self.get_battler_side(battler);
                    for i in 0..self.bu_count() {
                        if self.get_battler_side(i) == side && self.bu_ability(i) == ability as u32 {
                            self.set(self.last_used_ability(), ability);
                            effect = i as u32 + 1;
                        }
                    }
                }
                ABILITYEFFECT_FIELD_SPORT => {
                    // 14
                    match lua(self) {
                        ABILITYEFFECT_MUD_SPORT => {
                            for i in 0..self.bu_count() {
                                if self.bu_s3(i) & STATUS3_MUDSPORT != 0 {
                                    effect = i as u32 + 1;
                                }
                            }
                        }
                        ABILITYEFFECT_WATER_SPORT => {
                            for i in 0..self.bu_count() {
                                if self.bu_s3(i) & STATUS3_WATERSPORT != 0 {
                                    effect = i as u32 + 1;
                                }
                            }
                        }
                        _ => {
                            for i in 0..self.bu_count() {
                                if self.bu_ability(i) == ability as u32 {
                                    self.set(self.last_used_ability(), ability);
                                    effect = i as u32 + 1;
                                }
                            }
                        }
                    }
                }
                ABILITYEFFECT_CHECK_ON_FIELD => {
                    // 19
                    for i in 0..self.bu_count() {
                        if self.bu_ability(i) == ability as u32 && self.bu_hp(i) != 0 {
                            self.set(self.last_used_ability(), ability);
                            effect = i as u32 + 1;
                        }
                    }
                }
                ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER if self.firered() => {
                    // 15, FireRed's: the first opposing battler, else the last other one of the
                    // battler's side (FR battle_util.c:2364).
                    let side = self.get_battler_side(battler);
                    for i in 0..self.bu_count() {
                        if self.get_battler_side(i) != side && self.bu_ability(i) == ability as u32 {
                            self.set(self.last_used_ability(), ability);
                            effect = i as u32 + 1;
                            break;
                        }
                    }
                    if effect == 0 {
                        for i in 0..self.bu_count() {
                            if self.bu_ability(i) == ability as u32 && self.get_battler_side(i) == side && i != battler {
                                self.set(self.last_used_ability(), ability);
                                effect = i as u32 + 1;
                            }
                        }
                    }
                }
                ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER => {
                    // 15
                    for i in 0..self.bu_count() {
                        if self.bu_ability(i) == ability as u32 && i != battler {
                            self.set(self.last_used_ability(), ability);
                            effect = i as u32 + 1;
                        }
                    }
                }
                ABILITYEFFECT_COUNT_OTHER_SIDE => {
                    // 16
                    side = self.get_battler_side(battler);
                    for i in 0..self.bu_count() {
                        if self.get_battler_side(i) != side && self.bu_ability(i) == ability as u32 {
                            self.set(self.last_used_ability(), ability);
                            effect += 1;
                        }
                    }
                }
                ABILITYEFFECT_COUNT_BATTLER_SIDE => {
                    // 17
                    side = self.get_battler_side(battler);
                    for i in 0..self.bu_count() {
                        if self.get_battler_side(i) == side && self.bu_ability(i) == ability as u32 {
                            self.set(self.last_used_ability(), ability);
                            effect += 1;
                        }
                    }
                }
                ABILITYEFFECT_COUNT_ON_FIELD => {
                    // 18
                    for i in 0..self.bu_count() {
                        if self.bu_ability(i) == ability as u32 && i != battler {
                            self.set(self.last_used_ability(), ability);
                            effect += 1;
                        }
                    }
                }
                _ => {}
            }

            if effect != 0 && (case_id as u32) < ABILITYEFFECT_CHECK_OTHER_SIDE && lua(self) != 0xFF {
                let l = lua(self) as u8;
                self.record_ability_battle(battler, l);
            }
        }

        effect as u8
    }

    /// `void BattleScriptExecute(const u8 *BS_ptr)` (battle_util.c:3246)
    pub fn battle_script_execute(&mut self, bs_ptr: u32 /* u8 *BS_ptr (an address) */) {
        self.set_instr(bs_ptr);
        let cs = self.bu_callback_stack();
        let n = self.get(cs.size());
        self.set(cs.size(), n.wrapping_add(1));
        let main = self.get(self.battle_main_func());
        self.set(cs.function(n as usize), main);
        self.set_main_func("RunBattleScriptCommands_PopCallbacksStack");
        self.set(self.current_action_func_id(), 0);
    }

    /// `void BattleScriptPushCursorAndCallback(const u8 *BS_ptr)` (battle_util.c:3254)
    pub fn battle_script_push_cursor_and_callback(&mut self, bs_ptr: u32 /* u8 *BS_ptr (an address) */) {
        self.battle_script_push_cursor();
        self.set_instr(bs_ptr);
        let cs = self.bu_callback_stack();
        let n = self.get(cs.size());
        self.set(cs.size(), n.wrapping_add(1));
        let main = self.get(self.battle_main_func());
        self.set(cs.function(n as usize), main);
        self.set_main_func("RunBattleScriptCommands");
    }

    /// TRY_EAT_CONFUSE_BERRY(flavor) (ItemBattleEffects' macro).
    fn bu_try_eat_confuse_berry(&mut self, battler_id: u8, move_turn: bool, param: u8, flavor: u8, effect: &mut u8) {
        let hp = self.bu_hp(battler_id) as i32;
        let max_hp = self.bu_max_hp(battler_id) as i32;
        if hp <= max_hp / 2 && !move_turn {
            // PREPARE_FLAVOR_BUFFER (text buffer)
            let d = self.bu_div(max_hp, param as i32, "ItemBattleEffects");
            self.bu_dmg(d);
            if self.bu_get_dmg() == 0 {
                self.bu_dmg(1);
            }
            if hp.wrapping_add(self.bu_get_dmg()) > max_hp {
                self.bu_dmg(max_hp - hp);
            }
            let d = self.bu_get_dmg().wrapping_mul(-1);
            self.bu_dmg(d);
            let pers = self.get(self.bu_mon(battler_id).personality());
            if self.get_flavor_relation_by_personality(pers, flavor) < 0 {
                self.bu_execute("BattleScript_BerryConfuseHealEnd2");
            } else {
                self.bu_execute("BattleScript_ItemHealHP_RemoveItem");
            }
            *effect = ITEM_HP_CHANGE;
        }
    }

    /// TRY_EAT_STAT_UP_BERRY(stat) (ItemBattleEffects' macro; HOLD_EFFECT_ATTACK_UP's case is the
    /// same with a text buffer more).
    fn bu_try_eat_stat_up_berry(&mut self, battler_id: u8, move_turn: bool, param: u8, stat: u32, effect: &mut u8) {
        let hp = self.bu_hp(battler_id) as i32;
        let max_hp = self.bu_max_hp(battler_id) as i32;
        if hp <= self.bu_div(max_hp, param as i32, "ItemBattleEffects")
            && !move_turn
            && (self.get(self.bu_mon(battler_id).stat_stages(stat as usize)) as i32) < MAX_STAT_STAGE as i32
        {
            // PREPARE_STAT_BUFFER (text buffer)
            self.set(self.effect_battler(), battler_id);
            self.set(self.battle_scripting().stat_changer(), (stat + (1 << 4)) as u8);
            self.set(self.battle_scripting().anim_arg1(), (em::STAT_ANIM_PLUS1 + stat) as u8);
            self.set(self.battle_scripting().anim_arg2(), 0);
            self.bu_execute("BattleScript_BerryStatRaiseEnd2");
            *effect = ITEM_STATS_CHANGE;
        }
    }

    /// `u8 ItemBattleEffects(u8 caseID, u8 battlerId, bool8 moveTurn)` (battle_util.c:3302)
    pub fn item_battle_effects(&mut self, case_id: u8, battler_id: u8, move_turn: bool) -> u8 {
        let mut battler_id = battler_id;
        let mut i: i32 = 0;
        let mut effect: u8 = ITEM_NO_EFFECT;
        let mut changed_pp: u8 = 0;
        let mut battler_hold_effect: u8;
        let mut battler_hold_effect_param: u8;
        const CALLER: &str = "ItemBattleEffects";

        let it = self.get(self.bu_mon(battler_id).item());
        self.set(self.last_used_item(), it);
        if it as u32 == ITEM_ENIGMA_BERRY {
            battler_hold_effect = self.get(self.enigma_berries(battler_id as usize).hold_effect());
            battler_hold_effect_param = self.get(self.enigma_berries(battler_id as usize).hold_effect_param());
        } else {
            battler_hold_effect = self.item_id_get_hold_effect(it);
            battler_hold_effect_param = self.item_id_get_hold_effect_param(it);
        }

        let att = self.bu_att();
        let atk_item = self.get(self.bu_mon(att).item());
        let atk_hold_effect: u8;
        let atk_hold_effect_param: u8;
        if atk_item as u32 == ITEM_ENIGMA_BERRY {
            atk_hold_effect = self.get(self.enigma_berries(att as usize).hold_effect());
            atk_hold_effect_param = self.get(self.enigma_berries(att as usize).hold_effect_param());
        } else {
            atk_hold_effect = self.item_id_get_hold_effect(atk_item);
            atk_hold_effect_param = self.item_id_get_hold_effect_param(atk_item);
        }

        // def variables are unused (the calls are kept)
        let tgt = self.bu_tgt();
        let def_item = self.get(self.bu_mon(tgt).item());
        if def_item as u32 != ITEM_ENIGMA_BERRY {
            self.item_id_get_hold_effect(def_item);
            self.item_id_get_hold_effect_param(def_item);
        }

        match case_id as u32 {
            ITEMEFFECT_ON_SWITCH_IN => match battler_hold_effect as u32 {
                HOLD_EFFECT_DOUBLE_PRIZE => {
                    // FireRed: either side's Amulet Coin.
                    if self.firered() || self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 {
                        self.set(self.battle_struct().money_multiplier(), 2);
                    }
                }
                HOLD_EFFECT_RESTORE_STATS => {
                    i = 0;
                    while i < NUM_BATTLE_STATS as i32 {
                        let st = self.bu_mon(battler_id).stat_stages(i as usize);
                        if (self.get(st) as i32) < DEFAULT_STAT_STAGE as i32 {
                            self.set(st, DEFAULT_STAT_STAGE as i8);
                            effect = ITEM_STATS_CHANGE;
                        }
                        i += 1;
                    }
                    if effect != 0 {
                        self.set(self.battle_scripting().battler(), battler_id);
                        self.set(self.potential_item_effect_battler(), battler_id);
                        self.bu_set_att(battler_id);
                        self.bu_set_act(battler_id);
                        self.bu_execute("BattleScript_WhiteHerbEnd2");
                    }
                }
                _ => {}
            },
            ITEMEFFECT_NORMAL => {
                if self.bu_hp(battler_id) != 0 {
                    let hp = self.bu_hp(battler_id) as i32;
                    let max_hp = self.bu_max_hp(battler_id) as i32;
                    let mon = self.bu_mon(battler_id);
                    let param = battler_hold_effect_param;
                    match battler_hold_effect as u32 {
                        HOLD_EFFECT_RESTORE_HP => {
                            if hp <= max_hp / 2 && !move_turn {
                                self.bu_dmg(param as i32);
                                if hp + param as i32 > max_hp {
                                    self.bu_dmg(max_hp - hp);
                                }
                                let d = self.bu_get_dmg().wrapping_mul(-1);
                                self.bu_dmg(d);
                                self.bu_execute("BattleScript_ItemHealHP_RemoveItem");
                                effect = ITEM_HP_CHANGE;
                            }
                        }
                        HOLD_EFFECT_RESTORE_PP => {
                            if !move_turn {
                                let mut pp_bonuses: u8 = 0;
                                let mut move_: u16 = 0;

                                let pm = if self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 {
                                    self.player_party(self.get(self.battler_party_indexes(battler_id as usize)) as usize).addr
                                } else {
                                    self.enemy_party(self.get(self.battler_party_indexes(battler_id as usize)) as usize).addr
                                };
                                i = 0;
                                while i < MAX_MON_MOVES as i32 {
                                    move_ = self.get_mon_data(pm, MON_DATA_MOVE1 + i as u32) as u16;
                                    changed_pp = self.get_mon_data(pm, MON_DATA_PP1 + i as u32) as u8;
                                    pp_bonuses = self.get_mon_data(pm, MON_DATA_PP_BONUSES) as u8;
                                    if move_ != 0 && changed_pp == 0 {
                                        break;
                                    }
                                    i += 1;
                                }
                                if i != MAX_MON_MOVES as i32 {
                                    let max_pp = self.calculate_pp_with_bonus(move_, pp_bonuses, i as u8);
                                    if changed_pp as i32 + param as i32 > max_pp as i32 {
                                        changed_pp = max_pp;
                                    } else {
                                        changed_pp = changed_pp.wrapping_add(param);
                                    }

                                    // PREPARE_MOVE_BUFFER (text buffer)

                                    self.bu_execute("BattleScript_BerryPPHealEnd2");
                                    let p = self.tmp_u8(changed_pp);
                                    self.btl_controller_emit_set_mon_data(BUFFER_A as u8, (i as u32 + REQUEST_PPMOVE1_BATTLE) as u8, 0, 1, p);
                                    let a = self.bu_act();
                                    self.mark_battler_for_controller_exec(a);
                                    effect = ITEM_PP_CHANGE;
                                }
                            }
                        }
                        HOLD_EFFECT_RESTORE_STATS => {
                            i = 0;
                            while i < NUM_BATTLE_STATS as i32 {
                                let st = mon.stat_stages(i as usize);
                                if (self.get(st) as i32) < DEFAULT_STAT_STAGE as i32 {
                                    self.set(st, DEFAULT_STAT_STAGE as i8);
                                    effect = ITEM_STATS_CHANGE;
                                }
                                i += 1;
                            }
                            if effect != 0 {
                                self.set(self.battle_scripting().battler(), battler_id);
                                self.set(self.potential_item_effect_battler(), battler_id);
                                self.bu_set_att(battler_id);
                                self.bu_set_act(battler_id);
                                self.bu_execute("BattleScript_WhiteHerbEnd2");
                            }
                        }
                        HOLD_EFFECT_LEFTOVERS => {
                            if hp < max_hp && !move_turn {
                                self.bu_dmg(max_hp / 16);
                                if self.bu_get_dmg() == 0 {
                                    self.bu_dmg(1);
                                }
                                if hp.wrapping_add(self.bu_get_dmg()) > max_hp {
                                    self.bu_dmg(max_hp - hp);
                                }
                                let d = self.bu_get_dmg().wrapping_mul(-1);
                                self.bu_dmg(d);
                                self.bu_execute("BattleScript_ItemHealHP_End2");
                                effect = ITEM_HP_CHANGE;
                                self.record_item_effect_battle(battler_id, battler_hold_effect);
                            }
                        }
                        HOLD_EFFECT_CONFUSE_SPICY => self.bu_try_eat_confuse_berry(battler_id, move_turn, param, FLAVOR_SPICY, &mut effect),
                        HOLD_EFFECT_CONFUSE_DRY => self.bu_try_eat_confuse_berry(battler_id, move_turn, param, FLAVOR_DRY, &mut effect),
                        HOLD_EFFECT_CONFUSE_SWEET => self.bu_try_eat_confuse_berry(battler_id, move_turn, param, FLAVOR_SWEET, &mut effect),
                        HOLD_EFFECT_CONFUSE_BITTER => self.bu_try_eat_confuse_berry(battler_id, move_turn, param, FLAVOR_BITTER, &mut effect),
                        HOLD_EFFECT_CONFUSE_SOUR => self.bu_try_eat_confuse_berry(battler_id, move_turn, param, FLAVOR_SOUR, &mut effect),
                        HOLD_EFFECT_ATTACK_UP => {
                            // (PREPARE_STRING_BUFFER(gBattleTextBuff2, STRINGID_STATROSE) more: text buffer)
                            self.bu_try_eat_stat_up_berry(battler_id, move_turn, param, STAT_ATK, &mut effect);
                        }
                        HOLD_EFFECT_DEFENSE_UP => self.bu_try_eat_stat_up_berry(battler_id, move_turn, param, STAT_DEF, &mut effect),
                        HOLD_EFFECT_SPEED_UP => self.bu_try_eat_stat_up_berry(battler_id, move_turn, param, STAT_SPEED, &mut effect),
                        HOLD_EFFECT_SP_ATTACK_UP => self.bu_try_eat_stat_up_berry(battler_id, move_turn, param, STAT_SPATK, &mut effect),
                        HOLD_EFFECT_SP_DEFENSE_UP => self.bu_try_eat_stat_up_berry(battler_id, move_turn, param, STAT_SPDEF, &mut effect),
                        HOLD_EFFECT_CRITICAL_UP => {
                            if hp <= self.bu_div(max_hp, param as i32, CALLER) && !move_turn && self.bu_s2(battler_id) & STATUS2_FOCUS_ENERGY == 0 {
                                self.update(mon.status2(), |v| v | STATUS2_FOCUS_ENERGY);
                                self.bu_execute("BattleScript_BerryFocusEnergyEnd2");
                                effect = ITEM_EFFECT_OTHER;
                            }
                        }
                        HOLD_EFFECT_RANDOM_STAT_UP => {
                            if !move_turn && hp <= self.bu_div(max_hp, param as i32, CALLER) {
                                i = 0;
                                while i < NUM_STATS as i32 - 1 {
                                    if (self.get(mon.stat_stages((STAT_ATK as i32 + i) as usize)) as i32) < MAX_STAT_STAGE as i32 {
                                        break;
                                    }
                                    i += 1;
                                }
                                if i != NUM_STATS as i32 - 1 {
                                    loop {
                                        i = (self.random(CALLER) % (NUM_STATS as u16 - 1)) as i32;
                                        if self.get(mon.stat_stages((STAT_ATK as i32 + i) as usize)) as i32 != MAX_STAT_STAGE as i32 {
                                            break;
                                        }
                                    }

                                    // PREPARE_STAT_BUFFER, gBattleTextBuff2 (text buffers)

                                    self.set(self.effect_battler(), battler_id);
                                    self.set(self.battle_scripting().stat_changer(), ((i + 1) + (2 << 4)) as u8);
                                    self.set(self.battle_scripting().anim_arg1(), (em::STAT_ANIM_PLUS2 as i32 + (i + 1)) as u8);
                                    self.set(self.battle_scripting().anim_arg2(), 0);
                                    self.bu_execute("BattleScript_BerryStatRaiseEnd2");
                                    effect = ITEM_STATS_CHANGE;
                                }
                            }
                        }
                        HOLD_EFFECT_CURE_PAR => {
                            if self.bu_s1(battler_id) & STATUS1_PARALYSIS != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_PARALYSIS);
                                self.bu_execute("BattleScript_BerryCurePrlzEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_PSN => {
                            if self.bu_s1(battler_id) & STATUS1_PSN_ANY != 0 {
                                self.update(mon.status1(), |v| v & !(STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER));
                                self.bu_execute("BattleScript_BerryCurePsnEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_BRN => {
                            if self.bu_s1(battler_id) & STATUS1_BURN != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_BURN);
                                self.bu_execute("BattleScript_BerryCureBrnEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_FRZ => {
                            if self.bu_s1(battler_id) & STATUS1_FREEZE != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_FREEZE);
                                self.bu_execute("BattleScript_BerryCureFrzEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_SLP => {
                            if self.bu_s1(battler_id) & STATUS1_SLEEP != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_SLEEP);
                                self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                                self.bu_execute("BattleScript_BerryCureSlpEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_CONFUSION => {
                            if self.bu_s2(battler_id) & STATUS2_CONFUSION != 0 {
                                self.update(mon.status2(), |v| v & !STATUS2_CONFUSION);
                                self.bu_execute("BattleScript_BerryCureConfusionEnd2");
                                effect = ITEM_EFFECT_OTHER;
                            }
                        }
                        HOLD_EFFECT_CURE_STATUS => {
                            if self.bu_s1(battler_id) & STATUS1_ANY != 0 || self.bu_s2(battler_id) & STATUS2_CONFUSION != 0 {
                                i = 0;
                                if self.bu_s1(battler_id) & STATUS1_PSN_ANY != 0 {
                                    i += 1;
                                }
                                if self.bu_s1(battler_id) & STATUS1_SLEEP != 0 {
                                    self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                                    i += 1;
                                }
                                if self.bu_s1(battler_id) & STATUS1_PARALYSIS != 0 {
                                    i += 1;
                                }
                                if self.bu_s1(battler_id) & STATUS1_BURN != 0 {
                                    i += 1;
                                }
                                if self.bu_s1(battler_id) & STATUS1_FREEZE != 0 {
                                    i += 1;
                                }
                                if self.bu_s2(battler_id) & STATUS2_CONFUSION != 0 {
                                    i += 1;
                                }
                                // (StringCopy(gBattleTextBuff1, the status name) in each: text buffer)
                                if i <= 1 {
                                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_CURED_PROBLEM as u8);
                                } else {
                                    self.bu_comm(MULTISTRING_CHOOSER, B_MSG_NORMALIZED_STATUS as u8);
                                }
                                self.set(mon.status1(), 0);
                                self.update(mon.status2(), |v| v & !STATUS2_CONFUSION);
                                self.bu_execute("BattleScript_BerryCureChosenStatusEnd2");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_ATTRACT => {
                            if self.bu_s2(battler_id) & STATUS2_INFATUATION != 0 {
                                self.update(mon.status2(), |v| v & !STATUS2_INFATUATION);
                                // StringCopy(gBattleTextBuff1, gStatusConditionString_LoveJpn) (text buffer)
                                self.bu_execute("BattleScript_BerryCureChosenStatusEnd2");
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_CURED_PROBLEM as u8);
                                effect = ITEM_EFFECT_OTHER;
                            }
                        }
                        _ => {}
                    }
                    if effect != 0 {
                        self.set(self.battle_scripting().battler(), battler_id);
                        self.set(self.potential_item_effect_battler(), battler_id);
                        self.bu_set_att(battler_id);
                        self.bu_set_act(battler_id);
                        match effect {
                            ITEM_STATUS_CHANGE => {
                                self.bu_emit_status1(battler_id);
                                self.mark_battler_for_controller_exec(battler_id);
                            }
                            ITEM_PP_CHANGE => {
                                if self.bu_move_is_permanent(battler_id, i as u32) {
                                    self.set(mon.pp(i as usize), changed_pp);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            ITEMEFFECT_DUMMY => {}
            ITEMEFFECT_MOVE_END => {
                battler_id = 0;
                while battler_id < self.bu_count() {
                    let mon = self.bu_mon(battler_id);
                    let it = self.get(mon.item());
                    self.set(self.last_used_item(), it);
                    if it as u32 == ITEM_ENIGMA_BERRY {
                        battler_hold_effect = self.get(self.enigma_berries(battler_id as usize).hold_effect());
                        battler_hold_effect_param = self.get(self.enigma_berries(battler_id as usize).hold_effect_param());
                    } else {
                        battler_hold_effect = self.item_id_get_hold_effect(it);
                        battler_hold_effect_param = self.item_id_get_hold_effect_param(it);
                    }
                    let _ = battler_hold_effect_param;
                    match battler_hold_effect as u32 {
                        HOLD_EFFECT_CURE_PAR => {
                            if self.bu_s1(battler_id) & STATUS1_PARALYSIS != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_PARALYSIS);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCureParRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_PSN => {
                            if self.bu_s1(battler_id) & STATUS1_PSN_ANY != 0 {
                                self.update(mon.status1(), |v| v & !(STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER));
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCurePsnRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_BRN => {
                            if self.bu_s1(battler_id) & STATUS1_BURN != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_BURN);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCureBrnRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_FRZ => {
                            if self.bu_s1(battler_id) & STATUS1_FREEZE != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_FREEZE);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCureFrzRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_SLP => {
                            if self.bu_s1(battler_id) & STATUS1_SLEEP != 0 {
                                self.update(mon.status1(), |v| v & !STATUS1_SLEEP);
                                self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCureSlpRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_CURE_CONFUSION => {
                            if self.bu_s2(battler_id) & STATUS2_CONFUSION != 0 {
                                self.update(mon.status2(), |v| v & !STATUS2_CONFUSION);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_BerryCureConfusionRet");
                                effect = ITEM_EFFECT_OTHER;
                            }
                        }
                        HOLD_EFFECT_CURE_ATTRACT => {
                            if self.bu_s2(battler_id) & STATUS2_INFATUATION != 0 {
                                self.update(mon.status2(), |v| v & !STATUS2_INFATUATION);
                                // StringCopy(gBattleTextBuff1, gStatusConditionString_LoveJpn) (text buffer)
                                self.battle_script_push_cursor();
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_CURED_PROBLEM as u8);
                                self.bu_goto("BattleScript_BerryCureChosenStatusRet");
                                effect = ITEM_EFFECT_OTHER;
                            }
                        }
                        HOLD_EFFECT_CURE_STATUS => {
                            if self.bu_s1(battler_id) & STATUS1_ANY != 0 || self.bu_s2(battler_id) & STATUS2_CONFUSION != 0 {
                                if self.bu_s1(battler_id) & STATUS1_SLEEP != 0 {
                                    self.update(mon.status2(), |v| v & !STATUS2_NIGHTMARE);
                                }
                                // (StringCopy(gBattleTextBuff1, the status name): text buffer)

                                self.set(mon.status1(), 0);
                                self.update(mon.status2(), |v| v & !STATUS2_CONFUSION);
                                self.battle_script_push_cursor();
                                self.bu_comm(MULTISTRING_CHOOSER, B_MSG_CURED_PROBLEM as u8);
                                self.bu_goto("BattleScript_BerryCureChosenStatusRet");
                                effect = ITEM_STATUS_CHANGE;
                            }
                        }
                        HOLD_EFFECT_RESTORE_STATS => {
                            i = 0;
                            while i < NUM_BATTLE_STATS as i32 {
                                let st = mon.stat_stages(i as usize);
                                if (self.get(st) as i32) < DEFAULT_STAT_STAGE as i32 {
                                    self.set(st, DEFAULT_STAT_STAGE as i8);
                                    effect = ITEM_STATS_CHANGE;
                                }
                                i += 1;
                            }
                            if effect != 0 {
                                self.set(self.battle_scripting().battler(), battler_id);
                                self.set(self.potential_item_effect_battler(), battler_id);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_WhiteHerbRet");
                                return effect;
                            }
                        }
                        _ => {}
                    }
                    if effect != 0 {
                        self.set(self.battle_scripting().battler(), battler_id);
                        self.set(self.potential_item_effect_battler(), battler_id);
                        self.bu_set_act(battler_id);
                        self.bu_emit_status1(battler_id);
                        self.mark_battler_for_controller_exec(battler_id);
                        break;
                    }
                    battler_id = battler_id.wrapping_add(1);
                }
            }
            ITEMEFFECT_KINGSROCK_SHELLBELL => {
                if self.bu_get_dmg() != 0 {
                    match atk_hold_effect as u32 {
                        HOLD_EFFECT_FLINCH => {
                            let cm = self.get(self.current_move()) as usize;
                            if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                                && self.bu_target_turn_damaged()
                                && (self.random(CALLER) % 100)
                                    < (if self.firered() { battler_hold_effect_param } else { atk_hold_effect_param }) as u16
                                && self.get(self.battle_moves(cm).flags()) as u32 & FLAG_KINGS_ROCK_AFFECTED != 0
                                && self.bu_hp(self.bu_tgt()) != 0
                            {
                                self.bu_comm(MOVE_EFFECT_BYTE, MOVE_EFFECT_FLINCH as u8);
                                self.battle_script_push_cursor();
                                self.set_move_effect(false, 0);
                                self.battle_script_pop();
                            }
                        }
                        HOLD_EFFECT_SHELL_BELL => {
                            let att = self.bu_att();
                            let tgt = self.bu_tgt();
                            let sd = self.special_statuses(tgt as usize).dmg();
                            if self.get(self.move_result_flags()) as u32 & MOVE_RESULT_NO_EFFECT == 0
                                && self.get(sd) != 0
                                && self.get(sd) != 0xFFFF
                                && att != tgt
                                && self.bu_hp(att) != self.bu_max_hp(att)
                                && self.bu_hp(att) != 0
                            {
                                self.set(self.last_used_item(), atk_item);
                                self.set(self.potential_item_effect_battler(), att);
                                self.set(self.battle_scripting().battler(), att);
                                let d = self.bu_div(self.get(sd), atk_hold_effect_param as i32, CALLER).wrapping_mul(-1);
                                self.bu_dmg(d);
                                if self.bu_get_dmg() == 0 {
                                    self.bu_dmg(-1);
                                }
                                self.set(sd, 0);
                                self.battle_script_push_cursor();
                                self.bu_goto("BattleScript_ItemHealHP_Ret");
                                effect = effect.wrapping_add(1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        effect
    }

    /// `void ClearFuryCutterDestinyBondGrudge(u8 battlerId)` (battle_util.c:3860)
    pub fn clear_fury_cutter_destiny_bond_grudge(&mut self, battler_id: u8) {
        self.set(self.disable_structs(battler_id as usize).fury_cutter_counter(), 0);
        self.update(self.bu_mon(battler_id).status2(), |v| v & !STATUS2_DESTINY_BOND);
        self.update(self.statuses3(battler_id as usize), |v| v & !STATUS3_GRUDGE);
    }

    /// `u8 GetMoveTarget(u16 move, u8 setTarget)` (battle_util.c:3873)
    pub fn get_move_target(&mut self, move_: u16, set_target: u8) -> u8 {
        let mut target_battler: u8 = 0;
        let move_target: u8;
        let mut side: u8;
        const CALLER: &str = "GetMoveTarget";

        if set_target as u32 != NO_TARGET_OVERRIDE {
            move_target = set_target.wrapping_sub(1);
        } else {
            move_target = self.get(self.battle_moves(move_ as usize).target());
        }

        let att = self.bu_att();
        match move_target as u32 {
            MOVE_TARGET_SELECTED => {
                side = self.get_battler_side(att) ^ BIT_SIDE as u8;
                let st = self.side_timers(side as usize);
                if self.get(st.followme_timer()) != 0 && self.bu_hp(self.get(st.followme_target())) != 0 {
                    target_battler = self.get(st.followme_target());
                } else {
                    side = self.get_battler_side(att);
                    loop {
                        let n = self.bu_count();
                        if n == 0 {
                            self.unsupported("division by zero in GetMoveTarget");
                        }
                        target_battler = (self.random(CALLER) % n as u16) as u8;
                        if !(target_battler == att || side == self.get_battler_side(target_battler) || self.bu_absent(target_battler)) {
                            break;
                        }
                    }
                    if self.get(self.battle_moves(move_ as usize).type_()) as u32 == TYPE_ELECTRIC
                        && self.ability_battle_effects(ABILITYEFFECT_COUNT_OTHER_SIDE as u8, att, ABILITY_LIGHTNING_ROD as u8, 0, 0) != 0
                        && self.bu_ability(target_battler) != ABILITY_LIGHTNING_ROD
                    {
                        target_battler ^= BIT_FLANK as u8;
                        let ab = self.bu_ability(target_battler) as u8;
                        self.record_ability_battle(target_battler, ab);
                        self.set(self.special_statuses(target_battler as usize).lightning_rod_redirected(), 1);
                    }
                }
            }
            MOVE_TARGET_DEPENDS | MOVE_TARGET_BOTH | MOVE_TARGET_FOES_AND_ALLY | MOVE_TARGET_OPPONENTS_FIELD => {
                let s = self.get_battler_position(att) & BIT_SIDE as u8;
                target_battler = self.get_battler_at_position(s ^ BIT_SIDE as u8);
                if self.bu_absent(target_battler) {
                    target_battler ^= BIT_FLANK as u8;
                }
            }
            MOVE_TARGET_RANDOM => {
                side = self.get_battler_side(att) ^ BIT_SIDE as u8;
                let st = self.side_timers(side as usize);
                if self.get(st.followme_timer()) != 0 && self.bu_hp(self.get(st.followme_target())) != 0 {
                    target_battler = self.get(st.followme_target());
                } else if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && move_target as u32 & MOVE_TARGET_RANDOM != 0 {
                    if self.get_battler_side(att) == B_SIDE_PLAYER as u8 {
                        if self.random(CALLER) & 1 != 0 {
                            target_battler = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
                        } else {
                            target_battler = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);
                        }
                    } else if self.random(CALLER) & 1 != 0 {
                        target_battler = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
                    } else {
                        target_battler = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
                    }
                    if self.bu_absent(target_battler) {
                        target_battler ^= BIT_FLANK as u8;
                    }
                } else {
                    let s = self.get_battler_position(att) & BIT_SIDE as u8;
                    target_battler = self.get_battler_at_position(s ^ BIT_SIDE as u8);
                }
            }
            MOVE_TARGET_USER_OR_SELECTED | MOVE_TARGET_USER => {
                target_battler = att;
            }
            _ => {}
        }

        self.set(self.battle_struct().move_target(att as usize), target_battler);

        target_battler
    }

    /// `static bool32 IsBattlerModernFatefulEncounter(u8 battlerId)` (battle_util.c:3952)
    pub fn is_battler_modern_fateful_encounter(&mut self, battler_id: u8) -> bool {
        if self.get_battler_side(battler_id) == B_SIDE_OPPONENT as u8 {
            return true;
        }
        let m = self.player_party(self.get(self.battler_party_indexes(battler_id as usize)) as usize).addr;
        if self.get_mon_data(m, MON_DATA_SPECIES) != SPECIES_DEOXYS && self.get_mon_data(m, MON_DATA_SPECIES) != SPECIES_MEW {
            return true;
        }
        self.get_mon_data(m, MON_DATA_MODERN_FATEFUL_ENCOUNTER) != 0
    }

    /// `u8 IsMonDisobedient(void)` (battle_util.c:3962)
    pub fn is_mon_disobedient(&mut self) -> u8 {
        let mut rnd: i32;
        let mut calc: i32;
        let mut obedience_level: u8 = 0;
        const CALLER: &str = "IsMonDisobedient";

        let early = if self.firered() { BATTLE_TYPE_LINK | fr::BATTLE_TYPE_POKEDUDE } else { BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK };
        if self.get(self.battle_type_flags()) & early != 0 {
            return 0;
        }
        let att = self.bu_att();
        if self.get_battler_side(att) == B_SIDE_OPPONENT as u8 {
            return 0;
        }

        let mon = self.bu_mon(att);
        if self.is_battler_modern_fateful_encounter(att) {
            // only false if illegal Mew or Deoxys
            let flags = self.get(self.battle_type_flags());
            if flags & self.bu_em(em::BATTLE_TYPE_INGAME_PARTNER) != 0 && self.get_battler_position(att) == 2 {
                return 0;
            }
            if flags & self.bu_em(em::BATTLE_TYPE_FRONTIER) != 0 {
                return 0;
            }
            if flags & self.bu_em(em::BATTLE_TYPE_RECORDED) != 0 {
                return 0;
            }
            let ot_id = self.get(mon.ot_id());
            if !self.is_other_trainer(ot_id, mon.ot_name(0).addr) {
                return 0;
            }
            if self.flag_get(self.bu_badge(8)) {
                return 0;
            }

            obedience_level = 10;

            if self.flag_get(self.bu_badge(2)) {
                obedience_level = 30;
            }
            if self.flag_get(self.bu_badge(4)) {
                obedience_level = 50;
            }
            if self.flag_get(self.bu_badge(6)) {
                obedience_level = 70;
            }
        }

        let level = self.get(mon.level());
        if level <= obedience_level {
            return 0;
        }
        rnd = (self.random(CALLER) & 255) as i32;
        calc = ((level as i32 + obedience_level as i32) * rnd) >> 8;
        if calc < obedience_level as i32 {
            return 0;
        }

        // is not obedient
        let cm = self.get(self.current_move()) as u32;
        if cm == MOVE_RAGE {
            self.update(mon.status2(), |v| v & !STATUS2_RAGE);
        }
        if self.bu_s1(att) & STATUS1_SLEEP != 0 && (cm == MOVE_SNORE || cm == MOVE_SLEEP_TALK) {
            self.bu_goto("BattleScript_IgnoresWhileAsleep");
            return 1;
        }

        rnd = (self.random(CALLER) & 255) as i32;
        calc = ((level as i32 + obedience_level as i32) * rnd) >> 8;
        // FireRed's additional check for Focus Punch.
        if calc < obedience_level as i32 && (self.emerald() || self.get(self.current_move()) as u32 != MOVE_FOCUS_PUNCH) {
            let pos = self.get(self.curr_move_pos()) as u32;
            calc = self.check_move_limitations(att, bit(pos) as u8, MOVE_LIMITATIONS_ALL as u8) as i32;
            if calc as u32 == em::ALL_MOVES_MASK {
                // all moves cannot be used
                // Randomly select, then print a disobedient string
                // B_MSG_LOAFING, B_MSG_WONT_OBEY, B_MSG_TURNED_AWAY, or B_MSG_PRETEND_NOT_NOTICE
                let r = (self.random(CALLER) as u32 & (NUM_LOAF_STRINGS - 1)) as u8;
                self.bu_comm(MULTISTRING_CHOOSER, r);
                self.bu_goto("BattleScript_MoveUsedLoafingAround");
                1
            } else {
                // use a random move
                loop {
                    let p = (self.random(CALLER) as u32 & (MAX_MON_MOVES - 1)) as u8;
                    self.set(self.chosen_move_pos(), p);
                    self.set(self.curr_move_pos(), p);
                    if bit(p as u32) as i32 & calc == 0 {
                        break;
                    }
                }

                let m = self.get(mon.moves(self.get(self.curr_move_pos()) as usize));
                self.set(self.called_move(), m);
                self.bu_goto("BattleScript_IgnoresAndUsesRandomMove");
                let t = self.get_move_target(m, NO_TARGET_OVERRIDE as u8);
                self.bu_set_tgt(t);
                self.bu_hm_or(HITMARKER_DISOBEDIENT_MOVE);
                2
            }
        } else {
            obedience_level = level.wrapping_sub(obedience_level);

            calc = (self.random(CALLER) & 255) as i32;
            if calc < obedience_level as i32
                && self.bu_s1(att) & STATUS1_ANY == 0
                && self.bu_ability(att) != ABILITY_VITAL_SPIRIT
                && self.bu_ability(att) != ABILITY_INSOMNIA
            {
                // try putting asleep
                let mut i: u8 = 0;
                while i < self.bu_count() {
                    if self.bu_s2(i) & STATUS2_UPROAR != 0 {
                        break;
                    }
                    i += 1;
                }
                if i == self.bu_count() {
                    self.bu_goto("BattleScript_IgnoresAndFallsAsleep");
                    return 1;
                }
            }
            calc -= obedience_level as i32;
            if calc < obedience_level as i32 {
                let d = self.calculate_base_damage(mon.addr, mon.addr, MOVE_POUND, 0, 40, 0, att, att);
                self.bu_dmg(d);
                self.bu_set_tgt(att);
                self.bu_goto("BattleScript_IgnoresAndHitsItself");
                self.bu_hm_or(HITMARKER_UNABLE_TO_USE_MOVE);
                2
            } else {
                // Randomly select, then print a disobedient string
                // B_MSG_LOAFING, B_MSG_WONT_OBEY, B_MSG_TURNED_AWAY, or B_MSG_PRETEND_NOT_NOTICE
                let r = (self.random(CALLER) as u32 & (NUM_LOAF_STRINGS - 1)) as u8;
                self.bu_comm(MULTISTRING_CHOOSER, r);
                self.bu_goto("BattleScript_MoveUsedLoafingAround");
                1
            }
        }
    }
}

// --- FireRed's differences: helpers of this file -------------------------------------------------
impl<'e> Battle<'e> {
    /// An Emerald-only `BATTLE_TYPE_*` mask: itself in Emerald, 0 in FireRed (which reuses some of
    /// those bits for its own battle types and has none of those battles).
    #[inline]
    fn bu_em(&self, mask: u32) -> u32 {
        if self.firered() { 0 } else { mask }
    }

    /// FireRed's `IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(gBattleTypeFlags)` (the Pokémon Tower's
    /// Marowak without the Silph Scope).
    fn bu_ghost_without_scope(&self) -> bool {
        let f = self.get(self.battle_type_flags());
        f & fr::BATTLE_TYPE_GHOST != 0 && f & fr::BATTLE_TYPE_GHOST_UNVEILED == 0
    }

    /// `FLAG_BADGE0n_GET` of the game.
    fn bu_badge(&self, n: u32) -> u16 {
        let base = if self.firered() { fr::FLAG_BADGE01_GET } else { em::FLAG_BADGE01_GET };
        (base + n - 1) as u16
    }

    /// `gBattleStruct->atkCancellerTracker` (FireRed's layout names it `atkCancelerTracker`).
    fn bu_canceller_tracker(&self) -> F<u8> {
        if self.firered() {
            self.battle_struct().atk_canceler_tracker()
        } else {
            self.battle_struct().atk_canceller_tracker()
        }
    }

    /// The AtkCanceller_UnableToUseMove stage of a tracker value, on Emerald's numbering (FireRed's
    /// CANCELLER_GHOST is [`CANCELLER_GHOST`]); 0xFF for a value past the game's CANCELLER_END.
    fn bu_canceller_stage(&self, t: u8) -> u8 {
        if self.firered() {
            match t {
                0..=CANCELLER_PARALYSED => t,
                FR_CANCELLER_GHOST => CANCELLER_GHOST,
                12..=FR_CANCELLER_END => t - 1,
                _ => 0xFF,
            }
        } else {
            match t {
                0..=CANCELLER_END => t,
                _ => 0xFF,
            }
        }
    }
}
