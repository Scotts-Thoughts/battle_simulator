//! Pokémon Platinum's (and HeartGold/SoulSilver's) battle engine in Rust: a port of the decomp's
//! battle server (`battle_controller_player.c`), battle library (`battle_lib.c`), battle script
//! commands (`battle_script.c`) and trainer AI (`trainer_ai.c`), on the game's own memory layout
//! (`ctx.rs`), with the battle and AI scripts read from the ROM.
//!
//! A battle starts from the emulator's snapshot at the top of turn 1, with the battle LCG and Quick
//! Claw's rolls as the emulator seeded them, so a native battle and the emulator's battle from the
//! same snapshot and seed are the same battle, draw for draw. Anything the port does not cover
//! stops the battle with [`Stop::Unsupported`]; the simulator then plays it on the emulator.

pub mod ai;
pub mod ai_table;
pub mod battle;
pub mod client;
pub mod consts;
pub mod ctx;
pub mod lib1;
pub mod lib2;
pub mod pokemon;
pub mod rom;
pub mod script;
pub mod server;

pub use battle::{Battle, Bs, BsTail, Trainer, TrainerInfo};
pub use native_core::{Choice, Controller, Event, Stop};
pub use rom::{Engine, Game, Rom};

/// What every ported file uses.
pub mod prelude {
    pub use crate::battle::{BATTLER_THEM, BATTLER_US, Battle, MonRef, Trainer, TrainerInfo, flag_index};
    pub use crate::consts::*;
    pub use crate::ctx::*;
    pub use crate::pokemon::{Party, Pokemon};
    pub use crate::rom::Engine;
}

use battle::UnsupportedPanic;
use consts::*;

/// How many server steps one turn may take before the battle is taken as stuck.
const STEPS_PER_TURN: u32 = 200_000;

impl<'e> Battle<'e> {
    /// `BattleContext_Main`: one step of the battle server.
    pub fn battle_context_main(&mut self) {
        let result = self.bs.tail.result_mask as i32;
        if self.ctx.battle_end_flag == 0 && result != 0 && result & BATTLE_RESULT_TRY_FLEE_WAIT == 0 {
            self.ctx.command = BATTLE_CONTROL_RESULT;
        }
        match self.ctx.command {
            BATTLE_CONTROL_GET_BATTLE_MON => self.battle_controller_player_init_battle_mons(),
            BATTLE_CONTROL_START_ENCOUNTER => self.battle_controller_player_start_encounter(),
            BATTLE_CONTROL_TRAINER_MESSAGE => self.battle_controller_player_trainer_message(),
            BATTLE_CONTROL_SHOW_BATTLE_MON => self.battle_controller_player_show_battle_mon(),
            BATTLE_CONTROL_INIT_COMMAND_SELECTION => self.battle_controller_player_init_command_selection(),
            BATTLE_CONTROL_COMMAND_SELECTION_INPUT => self.battle_controller_player_command_selection_input(),
            BATTLE_CONTROL_CALC_TURN_ORDER => self.battle_controller_player_calc_turn_order(),
            BATTLE_CONTROL_CHECK_PRE_MOVE_ACTIONS => self.battle_controller_player_check_pre_move_actions(),
            BATTLE_CONTROL_BRANCH_ACTIONS => self.battle_controller_player_branch_actions(),
            BATTLE_CONTROL_CHECK_FIELD_CONDITIONS => self.battle_controller_player_check_field_conditions(),
            BATTLE_CONTROL_CHECK_MON_CONDITIONS => self.battle_controller_player_check_mon_conditions(),
            BATTLE_CONTROL_CHECK_SIDE_CONDITIONS => self.battle_controller_player_check_side_conditions(),
            BATTLE_CONTROL_TURN_END => self.battle_controller_player_turn_end(),
            BATTLE_CONTROL_FIGHT => self.battle_controller_player_fight_command(),
            BATTLE_CONTROL_ITEM => self.battle_controller_player_item_command(),
            BATTLE_CONTROL_PARTY => self.battle_controller_player_switch_command(),
            BATTLE_CONTROL_RUN => self.battle_controller_player_flee_command(),
            BATTLE_CONTROL_SAFARI_BALL => self.battle_controller_player_safari_ball_command(),
            BATTLE_CONTROL_SAFARI_BAIT => self.battle_controller_player_safari_bait_command(),
            BATTLE_CONTROL_SAFARI_ROCK => self.battle_controller_player_safari_rock_command(),
            BATTLE_CONTROL_SAFARI_WAIT => self.battle_controller_player_safari_flee_command(),
            BATTLE_CONTROL_EXEC_SCRIPT => self.battle_controller_player_exec_script(),
            BATTLE_CONTROL_BEFORE_MOVE => self.battle_controller_player_before_move(),
            BATTLE_CONTROL_TRY_MOVE => self.battle_controller_player_try_move(),
            BATTLE_CONTROL_PRIMARY_EFFECT => self.battle_controller_player_primary_effect(),
            BATTLE_CONTROL_MOVE_FAILED => self.battle_controller_player_check_move_failure(),
            BATTLE_CONTROL_USE_MOVE => self.battle_controller_player_use_move(),
            BATTLE_CONTROL_UPDATE_HP => self.battle_controller_player_update_hp(),
            BATTLE_CONTROL_AFTER_MOVE_MESSAGE => self.battle_controller_player_after_move_message(),
            BATTLE_CONTROL_UNUSED_29 => self.battle_controller_player_leftover_state29(),
            BATTLE_CONTROL_AFTER_MOVE_EFFECT => self.battle_controller_player_after_move_effects(),
            BATTLE_CONTROL_LOOP_MULTI_HIT => self.battle_controller_player_loop_multi_hit(),
            BATTLE_CONTROL_UNUSED_32 => self.battle_controller_player_leftover_state32(),
            BATTLE_CONTROL_LOOP_FAINTED => self.battle_controller_player_loop_while_fainted(),
            BATTLE_CONTROL_LOOP_SPREAD_MOVES => self.battle_controller_player_loop_spread_moves(),
            BATTLE_CONTROL_FAINT_AFTER_SELFDESTRUCT => self.battle_controller_player_faint_after_selfdestruct(),
            BATTLE_CONTROL_TRIGGER_AFTER_HIT_EFFECTS => self.battle_controller_player_trigger_after_hit_effects(),
            BATTLE_CONTROL_UNUSED_37 => self.battle_controller_player_leftover_state37(),
            BATTLE_CONTROL_UPDATE_MOVE_BUFFERS => self.battle_controller_player_update_move_buffers(),
            BATTLE_CONTROL_MOVE_END => self.battle_controller_player_move_end(),
            BATTLE_CONTROL_CHECK_ANY_FAINTED => self.battle_controller_player_check_any_fainted(),
            BATTLE_CONTROL_RESULT => self.battle_controller_player_handle_result(),
            BATTLE_CONTROL_SCREEN_WIPE => self.battle_controller_player_screen_wipe(),
            BATTLE_CONTROL_FIGHT_END => self.battle_controller_player_end_fight(),
            BATTLE_CONTROL_END_WAIT => self.battle_controller_player_end_wait(),
            c => self.unsupported(format!("battle server command {c}")),
        }
    }

    /// The battle is at the top of a turn: the server is about to start command selection (or has
    /// just started it, with nobody's selection begun).
    pub fn at_turn_start(&self) -> bool {
        let c = self.ctx.command;
        c == BATTLE_CONTROL_INIT_COMMAND_SELECTION
            || (c == BATTLE_CONTROL_COMMAND_SELECTION_INPUT && self.ctx.cur_command_state.iter().all(|&s| s == 0) && self.pending.iter().all(|p| p.is_none()))
    }

    /// Play the battle from the snapshot until it ends, the controller stops it, the turn cap, or
    /// something the port does not cover.
    pub fn run(&mut self, controller: Box<dyn Controller<Battle<'e>> + 'e>) -> Stop {
        self.controller = Some(controller);
        quiet_unsupported_panics();
        IN_NATIVE.with(|f| f.set(true));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run_inner()));
        IN_NATIVE.with(|f| f.set(false));
        match r {
            Ok(stop) => stop,
            Err(payload) => {
                // The controller may have been taken out when it unwound.
                Stop::Unsupported(match payload.downcast::<UnsupportedPanic>() {
                    Ok(u) => u.0,
                    Err(p) => match p.downcast::<String>() {
                        Ok(s) => format!("panic: {s}"),
                        Err(p) => match p.downcast::<&'static str>() {
                            Ok(s) => format!("panic: {s}"),
                            Err(_) => "panic".into(),
                        },
                    },
                })
            }
        }
    }

    fn run_inner(&mut self) -> Stop {
        let mut last_turn_counter = None;
        let mut steps = 0u32;
        let trace = std::env::var_os("GEN4_NATIVE_TRACE").is_some();
        let mut foe_seen = u32::MAX;
        let mut verdict_seen = false;
        loop {
            if let Some(s) = self.stop.take() {
                return s;
            }
            if self.at_turn_start() && last_turn_counter != Some(self.ctx.total_turns) {
                last_turn_counter = Some(self.ctx.total_turns);
                steps = 0;
                self.turns = self.ctx.total_turns as u32 + 1;
                if self.turns > self.max_turns {
                    return Stop::TurnCap;
                }
                if let Some(mut hook) = self.on_turn.take() {
                    hook(self);
                    self.on_turn = Some(hook);
                }
                if trace {
                    eprintln!("[native] turn {} starts (draws {})", self.turns, self.draws);
                }
                self.emit(native_core::Event::TurnStart);
                if let Some(s) = self.stop.take() {
                    return s;
                }
            }
            self.client_poll();
            if let Some(s) = self.stop.take() {
                return s;
            }
            let before = self.ctx.command;
            if trace && before == BATTLE_CONTROL_COMMAND_SELECTION_INPUT {
                eprintln!("[native]   selection states {:?} io {:?}/{:?} pending {:?}", self.ctx.cur_command_state, &self.ctx.io_buffer[0][..4], &self.ctx.io_buffer[1][..4], self.pending);
            }
            self.battle_context_main();
            self.watch_hp();
            // The game's verdict: the controller reads the result now.
            if self.bs.tail.result_mask != 0 && !verdict_seen {
                verdict_seen = true;
                self.emit(native_core::Event::Changed);
                if let Some(s) = self.stop.take() {
                    return s;
                }
            }
            // The enemy's controller has its command (FIGHT): its move, as the emulator's driver
            // reads it then.
            if foe_seen != self.turns
                && (13..=14).contains(&self.ctx.cur_command_state[1])
                && self.ctx.battler_actions[1][0] == BATTLE_CONTROL_FIGHT as u32
            {
                foe_seen = self.turns;
                let mv = self.ctx.move_selected[1];
                self.emit(native_core::Event::FoeChose { move_id: mv });
            }
            if trace && before != self.ctx.command {
                eprintln!("[native] command {before} -> {} (total turns {}, draws {})", self.ctx.command, self.ctx.total_turns, self.draws);
            }
            if self.ctx.command == BATTLE_CONTROL_END_WAIT || self.ctx.command == BATTLE_CONTROL_SCREEN_WIPE {
                return Stop::Ended;
            }
            steps += 1;
            if steps > STEPS_PER_TURN {
                self.unsupported(format!("the battle server is stuck at command {}", self.ctx.command));
            }
        }
    }
}

thread_local! {
    /// This thread is inside [`Battle::run`].
    static IN_NATIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Keep the panic hook quiet about panics inside [`Battle::run`] (they hand the battle over; set
/// `GEN4_NATIVE_PANICS` to see the ones that are port bugs); other panics are reported as before.
pub fn quiet_unsupported_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if IN_NATIVE.with(|f| f.get())
                && (info.payload().downcast_ref::<UnsupportedPanic>().is_some() || std::env::var_os("GEN4_NATIVE_PANICS").is_none())
            {
                return;
            }
            prev(info)
        }));
    });
}
