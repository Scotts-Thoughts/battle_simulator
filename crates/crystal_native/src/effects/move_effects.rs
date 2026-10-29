//! `engine/battle/move_effects/*.asm`: the commands of individual moves.
//!
//! Not ported yet.

use super::Command;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.move_effects`. RAM symbols are used
    /// through their `.addr`.
    MoveEffectSyms: crystal::Sym, |s| s;
}


pub(super) fn lookup(_name: &str) -> Option<Command> {
    None
}
