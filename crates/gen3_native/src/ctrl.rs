//! The controllers, natively: what `BattleMainCB1` does after `gBattleMainFunc()`, and what each
//! battler's controller does with the command the battle sent it (`gBattleBufferA[battler][0]`).
//!
//! In the game a controller works through its command over frames (animations, text, the player's
//! menus) and then clears its bit of `gBattleControllerExecFlags`. Here it does at once only what
//! the battle logic sees: party data in and out (`GETMONDATA`, `SETMONDATA`...), the replies in
//! `gBattleBufferB` (the player's choices from the strategy, the AI's), experience and level-ups,
//! and the bit cleared.

#![allow(unused_imports)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// The controllers' turn of the frame: `for (gActiveBattler = 0; gActiveBattler <
    /// gBattlersCount; gActiveBattler++) gBattlerControllerFuncs[gActiveBattler]();` for the
    /// battlers whose command is waiting.
    pub fn run_controllers(&mut self) {
        let count = self.get(self.battlers_count());
        for b in 0..count {
            self.set(self.active_battler(), b);
            if self.get(self.battle_controller_exec_flags()) & (1 << b) != 0 {
                self.controller_exec(b);
            }
        }
        self.set(self.active_battler(), count);
    }

    /// Battler `battler`'s controller runs the command in `gBattleBufferA[battler]` to the end.
    pub fn controller_exec(&mut self, battler: u8) {
        let cmd = self.get(self.battle_buffer_a(battler as usize, 0));
        self.unsupported(format!("controller command {cmd} for battler {battler} is not ported"))
    }
}
