//! `effect_commands.asm` from `BattleCommand_SleepTarget` on: status, stat changes and the
//! other commands (the move effect files are in `move_effects.rs`).
//!
//! Not ported yet.

use super::Command;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.commands2`. RAM symbols are used
    /// through their `.addr`.
    Commands2Syms: crystal::Sym, |s| s;
}


pub(super) fn lookup(_name: &str) -> Option<Command> {
    None
}
