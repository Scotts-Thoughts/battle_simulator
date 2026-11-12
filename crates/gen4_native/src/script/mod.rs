//! The battle script interpreter (`battle_script.c`): `BattleScript_Exec`, the cursor helpers and
//! the script variables. The commands themselves are in `cmds1.rs`-`cmds3.rs`, one method each,
//! dispatched through the ROM's command table by name (`table.rs`).

pub mod cmds1;
pub mod cmds2;
pub mod cmds3;
pub mod table;

use crate::battle::Battle;
use crate::consts::*;

/// A command, as an index into [`table::PLATINUM`] (the Rust function that runs it).
pub type CmdFn = u16;

/// HeartGold/SoulSilver's two commands Platinum lacks (inserted before End), as indices after
/// [`table::PLATINUM`]'s.
pub const HGSS_EXTRA: [&str; 2] = ["BtlCmd_222", "BtlCmd_223"];

/// HeartGold/SoulSilver's command table: Platinum's 222 commands before End, the two of its
/// own, then End.
pub fn hgss_command_names() -> Vec<String> {
    let p = table::PLATINUM;
    let mut v: Vec<String> = p[..p.len() - 1].iter().map(|s| s.to_string()).collect();
    v.extend(HGSS_EXTRA.iter().map(|s| s.to_string()));
    v.push(p[p.len() - 1].to_string());
    v
}

/// The dispatch table for a ROM: opcode -> command index.
pub fn dispatch_table(names: &[String]) -> Result<Vec<CmdFn>, String> {
    names
        .iter()
        .map(|n| {
            table::index_of(n)
                .or_else(|| HGSS_EXTRA.iter().position(|x| x == n).map(|i| (table::PLATINUM.len() + i) as u16))
                .ok_or_else(|| format!("the port has no battle command {n}"))
        })
        .collect()
}

/// How often each battle command (by index, see [`dispatch_table`]) and each AI command ran, while
/// [`COVERAGE_ON`] is set (for the sweep's list of commands no battle reached).
pub static COVERAGE: [std::sync::atomic::AtomicU64; 256] = [const { std::sync::atomic::AtomicU64::new(0) }; 256];
pub static AI_COVERAGE: [std::sync::atomic::AtomicU64; 128] = [const { std::sync::atomic::AtomicU64::new(0) }; 128];
pub static COVERAGE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Run command `i` (an index from [`dispatch_table`]).
fn exec(b: &mut Battle, i: CmdFn) -> bool {
    if COVERAGE_ON.load(std::sync::atomic::Ordering::Relaxed) {
        COVERAGE[i as usize & 255].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    match i as usize {
        n if n < table::PLATINUM.len() => table::exec(b, i),
        n if n == table::PLATINUM.len() => b.hgss_btl_cmd_222(),
        _ => b.hgss_btl_cmd_223(),
    }
}

impl<'e> Battle<'e> {
    /// `BattleScript_Exec`: run commands until one ends the step (`battleProgressFlag`). Returns
    /// the last command's result (TRUE: the script is over).
    pub fn battle_script_exec(&mut self) -> bool {
        let mut result;
        loop {
            let op = self.ctx.battle_script[self.ctx.script_cursor.clamp(0, 399) as usize];
            let Some(&cmd) = self.engine.battle_commands.get(op as usize) else {
                self.unsupported(format!("battle script opcode {op}"));
            };
            result = exec(self, cmd);
            self.watch_hp();
            if self.ctx.battle_progress_flag() != 0 || self.bs.battle_type & u::BATTLE_TYPE_LINK != 0 {
                break;
            }
        }
        self.ctx.set_battle_progress_flag(0);
        result
    }

    /// HeartGold/SoulSilver's `BtlCmd_222`: `msgTemp` is the message id if the battler's trainer
    /// has that mid-battle message, else 0.
    pub(crate) fn hgss_btl_cmd_222(&mut self) -> bool {
        self.battle_script_iter(1);
        let side = self.battle_script_read();
        let msg = self.battle_script_read();
        let battler = self.battle_script_battler(side);
        let trainer = self.battler_get_trainer_id(battler);
        self.ctx.msg_temp = if self.engine.rom.trainer_messages.contains(&(trainer, msg as u16)) { msg } else { 0 };
        false
    }

    /// HeartGold/SoulSilver's `BtlCmd_223`: a screen and music fade (display).
    pub(crate) fn hgss_btl_cmd_223(&mut self) -> bool {
        self.battle_script_iter(1);
        let _ = self.battle_script_read();
        false
    }

    /// `BattleScript_Read`.
    #[inline]
    pub(crate) fn battle_script_read(&mut self) -> i32 {
        let d = self.ctx.battle_script[self.ctx.script_cursor.clamp(0, 399) as usize];
        self.ctx.script_cursor += 1;
        d
    }

    /// `BattleScript_Iter`.
    #[inline]
    pub(crate) fn battle_script_iter(&mut self, i: i32) {
        self.ctx.script_cursor += i;
    }

    /// `BattleScript_Jump`.
    pub(crate) fn battle_script_jump(&mut self, narc_id: i32, file: i32) {
        self.battle_system_load_script(narc_id, file);
    }

    /// `BattleScript_Call`.
    pub(crate) fn battle_script_call(&mut self, narc_id: i32, file: i32) {
        self.battle_system_call_script(narc_id, file);
    }

    /// `*(int *)BattleScript_VarAddress(var)`: a script variable's value (every variable is 32
    /// bits wide, as the commands read them; `BTLVAR_RESULT_MASK` reads the u8 and the bytes after
    /// it, as the game does).
    pub(crate) fn script_var(&mut self, var: i32) -> i32 {
        let c = &self.ctx;
        let atk = c.attacker as usize & 3;
        let def = c.defender as usize & 3;
        match var {
            BTLVAR_BATTLE_TYPE => self.bs.battle_type as i32,
            BTLVAR_CRITICAL_BOOSTS => c.critical_boosts,
            BTLVAR_SIDE_EFFECT_FLAGS_DIRECT => c.side_effect_direct_flags as i32,
            BTLVAR_SIDE_EFFECT_FLAGS_INDIRECT => c.side_effect_indirect_flags as i32,
            BTLVAR_SIDE_EFFECT_FLAGS_ABILITY => c.side_effect_ability_flags as i32,
            BTLVAR_SIDE_EFFECT_TYPE => c.side_effect_type,
            BTLVAR_BATTLE_CTX_STATUS => c.battle_status_mask as i32,
            BTLVAR_FIELD_CONDITIONS => c.field_conditions_mask as i32,
            BTLVAR_POWER_MULTI => c.power_mul,
            BTLVAR_CALC_TEMP => c.calc_temp,
            BTLVAR_MOVE_STATUS_FLAGS => c.move_status_flags as i32,
            BTLVAR_SIDE_CONDITIONS_ATTACKER => c.side_conditions_mask[self.battle_system_get_battler_side(c.attacker) as usize] as i32,
            BTLVAR_SIDE_CONDITIONS_DEFENDER => c.side_conditions_mask[self.battle_system_get_battler_side(c.defender) as usize] as i32,
            BTLVAR_SIDE_CONDITIONS_EFFECT_MON => c.side_conditions_mask[self.battle_system_get_battler_side(c.side_effect_mon) as usize] as i32,
            BTLVAR_DAMAGE => c.damage,
            BTLVAR_ATTACKER => c.attacker,
            BTLVAR_DEFENDER => c.defender,
            BTLVAR_SIDE_EFFECT_MON => c.side_effect_mon,
            BTLVAR_FAINTED_MON => c.fainted_mon,
            BTLVAR_SWITCHED_MON => c.switched_mon,
            BTLVAR_MSG_BATTLER_TEMP => c.msg_battler_temp,
            BTLVAR_ATTACKER_STORED_DAMAGE => c.stored_damage[atk],
            BTLVAR_MSG_TEMP => c.msg_temp,
            BTLVAR_PAY_DAY_COUNT => c.pay_day_count as i32,
            BTLVAR_CURRENT_MOVE => c.move_cur as i32,
            BTLVAR_TOTAL_TURNS => c.total_turns,
            BTLVAR_MSG_ATTACKER => c.msg_attacker,
            BTLVAR_MSG_DEFENDER => c.msg_defender,
            BTLVAR_MOVE_TEMP => c.move_temp as i32,
            BTLVAR_LAST_BATTLER_ID => c.last_battler_id,
            BTLVAR_MOVE_POWER => c.move_power,
            BTLVAR_AFTER_MOVE_MESSAGE_TYPE => c.after_move_message_type,
            BTLVAR_HP_CALC_TEMP => c.hp_calc_temp,
            BTLVAR_RESULT_MASK => {
                let t = &self.bs.tail;
                i32::from_le_bytes([t.result_mask, t.catching_tutorial_low_hp, t.balls_thrown as u8, (t.balls_thrown >> 8) as u8])
            }
            BTLVAR_SIDE_EFFECT_PARAM => c.side_effect_param,
            BTLVAR_MSG_MOVE_TEMP => c.msg_move_temp,
            BTLVAR_MSG_ITEM_TEMP => c.msg_item_temp,
            BTLVAR_MSG_ABILITY_TEMP => c.msg_ability_temp,
            BTLVAR_WEATHER_TURNS => c.field_conditions.weather_turns as i32,
            BTLVAR_BATTLER_SPEED_TEMP => c.battler_speed_temp,
            BTLVAR_MULTI_HIT_LOOP => c.multi_hit_loop,
            BTLVAR_ATTACKER_PHYSICAL_DAMAGE_MASK => c.turn_flags[atk].physical_damage_attacker_mask,
            BTLVAR_ATTACKER_SPECIAL_DAMAGE_MASK => c.turn_flags[atk].special_damage_attacker_mask,
            BTLVAR_SCRIPT_TEMP => c.script_temp,
            BTLVAR_CRITICAL_MUL => c.critical_mul,
            BTLVAR_ATTACKER_LAST_DAMAGE_TAKEN => c.turn_flags[atk].last_damage_taken,
            BTLVAR_DEFENDER_LAST_DAMAGE_TAKEN => c.turn_flags[def].last_damage_taken,
            BTLVAR_ATTACKER_SELF_TURN_STATUS_FLAGS => c.self_turn_flags[atk].status_flags,
            BTLVAR_DEFENDER_SELF_TURN_STATUS_FLAGS => c.self_turn_flags[def].status_flags,
            BTLVAR_SIDE_EFFECT_MON_SELF_TURN_STATUS_FLAGS => c.self_turn_flags[c.side_effect_mon as usize & 3].status_flags,
            BTLVAR_FLING_TEMP => c.fling_temp,
            BTLVAR_FLING_SCRIPT => c.fling_script,
            BTLVAR_BATTLE_SYS_STATUS => self.bs.tail.battle_status_mask as i32,
            BTLVAR_ATTACKER_LOCKED_MOVE => c.move_locked_into[atk] as i32,
            BTLVAR_HIT_DAMAGE => c.hit_damage,
            BTLVAR_NUM_SAFARI_BALLS => self.bs.tail.safari_balls,
            BTLVAR_SWITCHED_MON_TEMP => c.switched_mon_temp,
            BTLVAR_MOVE_TYPE => c.move_type,
            BTLVAR_MOVE_EFFECT_CHANCE => c.move_effect_chance,
            BTLVAR_REGULATION_FLAG => self.bs.tail.ruleset_mask as i32,
            BTLVAR_BATTLE_CTX_STATUS_2 => c.battle_status_mask2 as i32,
            BTLVAR_TURN_ORDER_COUNTER => c.turn_order_counter,
            BTLVAR_MAX_BATTLERS => self.bs.max_battlers,
            BTLVAR_ATTACKER_TEMP => c.attacker_temp,
            BTLVAR_DEFENDER_TEMP => c.defender_temp,
            BTLVAR_DEFENDER_PHYSICAL_DAMAGE_TAKEN => c.self_turn_flags[def].physical_damage_taken,
            BTLVAR_MSG_BATTLER_TEMP_ASSURANCE_DAMAGE_MASK => c.turn_flags[c.msg_battler_temp as usize & 3].assurance_damage_mask,
            BTLVAR_DEFENDER_ASSURANCE_DAMAGE_MASK => c.turn_flags[def].assurance_damage_mask,
            BTLVAR_ATTACKER_SHELL_BELL_DAMAGE_DEALT => c.self_turn_flags[atk].shell_bell_damage_dealt,
            BTLVAR_WAITING_BATTLERS => c.waiting_battlers,
            _ => self.unsupported(format!("battle script variable {var}")),
        }
    }

    /// `*(int *)BattleScript_VarAddress(var) = v`.
    pub(crate) fn set_script_var(&mut self, var: i32, v: i32) {
        let side = |b: &Battle, x: i32| b.battle_system_get_battler_side(x) as usize;
        let atk = self.ctx.attacker as usize & 3;
        let def = self.ctx.defender as usize & 3;
        let (sa, sd, se) = (side(self, self.ctx.attacker), side(self, self.ctx.defender), side(self, self.ctx.side_effect_mon));
        let c = &mut self.ctx;
        match var {
            BTLVAR_BATTLE_TYPE => self.bs.battle_type = v as u32,
            BTLVAR_CRITICAL_BOOSTS => c.critical_boosts = v,
            BTLVAR_SIDE_EFFECT_FLAGS_DIRECT => c.side_effect_direct_flags = v as u32,
            BTLVAR_SIDE_EFFECT_FLAGS_INDIRECT => c.side_effect_indirect_flags = v as u32,
            BTLVAR_SIDE_EFFECT_FLAGS_ABILITY => c.side_effect_ability_flags = v as u32,
            BTLVAR_SIDE_EFFECT_TYPE => c.side_effect_type = v,
            BTLVAR_BATTLE_CTX_STATUS => c.battle_status_mask = v as u32,
            BTLVAR_FIELD_CONDITIONS => c.field_conditions_mask = v as u32,
            BTLVAR_POWER_MULTI => c.power_mul = v,
            BTLVAR_CALC_TEMP => c.calc_temp = v,
            BTLVAR_MOVE_STATUS_FLAGS => c.move_status_flags = v as u32,
            BTLVAR_SIDE_CONDITIONS_ATTACKER => c.side_conditions_mask[sa] = v as u32,
            BTLVAR_SIDE_CONDITIONS_DEFENDER => c.side_conditions_mask[sd] = v as u32,
            BTLVAR_SIDE_CONDITIONS_EFFECT_MON => c.side_conditions_mask[se] = v as u32,
            BTLVAR_DAMAGE => c.damage = v,
            BTLVAR_ATTACKER => c.attacker = v,
            BTLVAR_DEFENDER => c.defender = v,
            BTLVAR_SIDE_EFFECT_MON => c.side_effect_mon = v,
            BTLVAR_FAINTED_MON => c.fainted_mon = v,
            BTLVAR_SWITCHED_MON => c.switched_mon = v,
            BTLVAR_MSG_BATTLER_TEMP => c.msg_battler_temp = v,
            BTLVAR_ATTACKER_STORED_DAMAGE => c.stored_damage[atk] = v,
            BTLVAR_MSG_TEMP => c.msg_temp = v,
            BTLVAR_PAY_DAY_COUNT => c.pay_day_count = v as u32,
            BTLVAR_CURRENT_MOVE => c.move_cur = v as u32,
            BTLVAR_TOTAL_TURNS => c.total_turns = v,
            BTLVAR_MSG_ATTACKER => c.msg_attacker = v,
            BTLVAR_MSG_DEFENDER => c.msg_defender = v,
            BTLVAR_MOVE_TEMP => c.move_temp = v as u32,
            BTLVAR_LAST_BATTLER_ID => c.last_battler_id = v,
            BTLVAR_MOVE_POWER => c.move_power = v,
            BTLVAR_AFTER_MOVE_MESSAGE_TYPE => c.after_move_message_type = v,
            BTLVAR_HP_CALC_TEMP => c.hp_calc_temp = v,
            BTLVAR_RESULT_MASK => {
                let b = v.to_le_bytes();
                let t = &mut self.bs.tail;
                t.result_mask = b[0];
                t.catching_tutorial_low_hp = b[1];
                t.balls_thrown = u16::from_le_bytes([b[2], b[3]]);
            }
            BTLVAR_SIDE_EFFECT_PARAM => c.side_effect_param = v,
            BTLVAR_MSG_MOVE_TEMP => c.msg_move_temp = v,
            BTLVAR_MSG_ITEM_TEMP => c.msg_item_temp = v,
            BTLVAR_MSG_ABILITY_TEMP => c.msg_ability_temp = v,
            BTLVAR_WEATHER_TURNS => c.field_conditions.weather_turns = v as u32,
            BTLVAR_BATTLER_SPEED_TEMP => c.battler_speed_temp = v,
            BTLVAR_MULTI_HIT_LOOP => c.multi_hit_loop = v,
            BTLVAR_ATTACKER_PHYSICAL_DAMAGE_MASK => c.turn_flags[atk].physical_damage_attacker_mask = v,
            BTLVAR_ATTACKER_SPECIAL_DAMAGE_MASK => c.turn_flags[atk].special_damage_attacker_mask = v,
            BTLVAR_SCRIPT_TEMP => c.script_temp = v,
            BTLVAR_CRITICAL_MUL => c.critical_mul = v,
            BTLVAR_ATTACKER_LAST_DAMAGE_TAKEN => c.turn_flags[atk].last_damage_taken = v,
            BTLVAR_DEFENDER_LAST_DAMAGE_TAKEN => c.turn_flags[def].last_damage_taken = v,
            BTLVAR_ATTACKER_SELF_TURN_STATUS_FLAGS => c.self_turn_flags[atk].status_flags = v,
            BTLVAR_DEFENDER_SELF_TURN_STATUS_FLAGS => c.self_turn_flags[def].status_flags = v,
            BTLVAR_SIDE_EFFECT_MON_SELF_TURN_STATUS_FLAGS => {
                let m = c.side_effect_mon as usize & 3;
                c.self_turn_flags[m].status_flags = v
            }
            BTLVAR_FLING_TEMP => c.fling_temp = v,
            BTLVAR_FLING_SCRIPT => c.fling_script = v,
            BTLVAR_BATTLE_SYS_STATUS => self.bs.tail.battle_status_mask = v as u32,
            BTLVAR_ATTACKER_LOCKED_MOVE => c.move_locked_into[atk] = v as u32,
            BTLVAR_HIT_DAMAGE => c.hit_damage = v,
            BTLVAR_NUM_SAFARI_BALLS => self.bs.tail.safari_balls = v,
            BTLVAR_SWITCHED_MON_TEMP => c.switched_mon_temp = v,
            BTLVAR_MOVE_TYPE => c.move_type = v,
            BTLVAR_MOVE_EFFECT_CHANCE => c.move_effect_chance = v,
            BTLVAR_REGULATION_FLAG => self.bs.tail.ruleset_mask = v as u32,
            BTLVAR_BATTLE_CTX_STATUS_2 => c.battle_status_mask2 = v as u32,
            BTLVAR_TURN_ORDER_COUNTER => c.turn_order_counter = v,
            BTLVAR_MAX_BATTLERS => self.bs.max_battlers = v,
            BTLVAR_ATTACKER_TEMP => c.attacker_temp = v,
            BTLVAR_DEFENDER_TEMP => c.defender_temp = v,
            BTLVAR_DEFENDER_PHYSICAL_DAMAGE_TAKEN => c.self_turn_flags[def].physical_damage_taken = v,
            BTLVAR_MSG_BATTLER_TEMP_ASSURANCE_DAMAGE_MASK => {
                let m = c.msg_battler_temp as usize & 3;
                c.turn_flags[m].assurance_damage_mask = v
            }
            BTLVAR_DEFENDER_ASSURANCE_DAMAGE_MASK => c.turn_flags[def].assurance_damage_mask = v,
            BTLVAR_ATTACKER_SHELL_BELL_DAMAGE_DEALT => c.self_turn_flags[atk].shell_bell_damage_dealt = v,
            BTLVAR_WAITING_BATTLERS => c.waiting_battlers = v,
            _ => self.unsupported(format!("battle script variable {var}")),
        }
    }
}
