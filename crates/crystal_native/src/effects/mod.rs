//! `engine/battle/effect_commands.asm` and `engine/battle/move_effects/*.asm`: running a move.
//!
//! A move is a script of battle commands in the ROM (`MoveEffects`, found through
//! `MoveEffectsPointers`), copied into `wBattleScriptBuffer` and run one command at a time, as
//! `DoMove` does; commands that jump around in the script (`SkipToBattleCommand`, the loops) move
//! `wBattleScriptBufferAddress` exactly as they do in the game.
//!
//! The command table is built from the ROM's `BattleCommandPointers`: each entry's routine is
//! named through the `.sym` file and matched to a handler here by that name.

mod commands;
mod commands2;
mod move_effects;

pub(crate) use commands2::Commands2Syms;
pub(crate) use move_effects::MoveEffectSyms;

use crate::consts::*;
use crate::{Battle, Engine};
use anyhow::Result;

pub(crate) type Command = for<'a, 'b> fn(&'a mut Battle<'b>);

/// The handler for a battle command routine, by its name in the `.sym` file.
fn handler(name: &str) -> Option<Command> {
    commands::lookup(name).or_else(|| commands2::lookup(name)).or_else(|| move_effects::lookup(name))
}

impl Engine {
    pub(crate) fn build_command_table(&mut self) -> Result<()> {
        let table = self.romsym.BattleCommandPointers;
        // The pointers are read from the table's bank, but the handlers run in the bank `DoMove`
        // runs in (`jp hl` without a bank switch), so they are named there.
        let bank = self.romsym.DoMove.bank;
        self.commands = vec![None; 256];
        self.command_names = vec![String::new(); 256];
        // The table runs to the next symbol (`NUM_EFFECT_COMMANDS` entries).
        let end = self.syms.next_after(table).map_or(table.addr + 2 * 0xaf, |s| s.addr);
        let count = ((end - table.addr) / 2).min(255) as usize;
        for id in 1..=count {
            let ptr = self.rom_word(table.bank, table.addr + 2 * (id as u16 - 1));
            let name = self.syms.name_at(bank, ptr).unwrap_or("?").to_string();
            self.commands[id] = handler(&name);
            self.command_names[id] = name;
        }
        Ok(())
    }
}

impl Battle<'_> {
    /// `DoPlayerTurn`.
    pub(crate) fn do_player_turn(&mut self) {
        self.set_player_turn();
        if self.r(self.e.ram.wBattlePlayerAction) != 0 {
            return;
        }
        self.do_turn();
    }

    /// `DoEnemyTurn` (link battles are not supported, so straight to `DoTurn`).
    pub(crate) fn do_enemy_turn(&mut self) {
        self.set_enemy_turn();
        self.do_turn();
    }

    /// `DoTurn`: `CheckTurn`, then the move's script.
    pub(crate) fn do_turn(&mut self) {
        let r = &self.e.ram;
        self.w(r.wTurnEnded, 0);
        self.check_turn();
        if self.r(self.e.ram.wTurnEnded) != 0 || self.halted() {
            return;
        }
        self.update_move_data();
        self.do_move();
    }

    /// `DoMove`: copy the user's move script into `wBattleScriptBuffer` and run it.
    pub(crate) fn do_move(&mut self) {
        let e = self.e;
        let effect = self.var(BATTLE_VARS_MOVE_EFFECT);
        let ptrs = e.romsym.MoveEffectsPointers;
        let mut src = e.rom_word(ptrs.bank, ptrs.addr + 2 * effect as u16);
        let bank = e.romsym.MoveEffects.bank;
        let mut dst = e.ram.wBattleScriptBuffer;
        loop {
            let b = e.rom_byte(bank, src);
            src = src.wrapping_add(1);
            self.w(dst, b);
            dst += 1;
            if b == ENDMOVE {
                break;
            }
        }
        let buf = e.ram.wBattleScriptBuffer;
        self.set_script_ptr(buf);
        self.run_script();
    }

    fn script_ptr(&self) -> u16 {
        let a = self.e.ram.wBattleScriptBufferAddress;
        u16::from_le_bytes([self.r(a), self.r(a + 1)])
    }

    pub(crate) fn set_script_ptr(&mut self, p: u16) {
        let a = self.e.ram.wBattleScriptBufferAddress;
        let [lo, hi] = p.to_le_bytes();
        self.w(a, lo);
        self.w(a + 1, hi);
    }

    /// `DoMove.ReadMoveEffectCommand`: run commands until `endmove` or `endturn`.
    pub(crate) fn run_script(&mut self) {
        loop {
            if self.halted() {
                return;
            }
            let p = self.script_ptr();
            let cmd = self.r(p);
            self.set_script_ptr(p.wrapping_add(1));
            if cmd >= ENDTURN {
                return;
            }
            match self.e.commands[cmd as usize] {
                Some(f) => {
                    f(self);
                    self.flush();
                }
                None => {
                    let name = self.e.command_names[cmd as usize].clone();
                    self.unsupported(format!("battle command {name}"));
                    return;
                }
            }
        }
    }

    /// `SkipToBattleCommand`: move the script pointer just past the next command `b`.
    pub(crate) fn skip_to_battle_command(&mut self, b: u8) {
        let mut p = self.script_ptr();
        loop {
            let c = self.r(p);
            p = p.wrapping_add(1);
            if c == b {
                break;
            }
        }
        self.set_script_ptr(p);
    }

    /// `EndMoveEffect`: overwrite the next three script bytes with `endmove`, so the script
    /// stops after the current command.
    pub(crate) fn end_move_effect(&mut self) {
        let p = self.script_ptr();
        self.w(p, ENDMOVE);
        self.w(p + 1, ENDMOVE);
        self.w(p + 2, ENDMOVE);
    }
}

/// `endmove` and `endturn` (`const_def -1, -1` in `macros/scripts/battle_commands.asm`).
pub const ENDMOVE: u8 = 0xff;
pub const ENDTURN: u8 = 0xfe;
