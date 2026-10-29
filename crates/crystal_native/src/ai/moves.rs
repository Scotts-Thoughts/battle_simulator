//! `engine/battle/ai/move.asm`: `AIChooseMove`.
//!
//! Not ported yet.

use crate::Battle;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.ai`. RAM symbols are used
    /// through their `.addr`.
    AiSyms: crystal::Sym, |s| s;
}


impl Battle<'_> {
    /// `AIChooseMove`: score the enemy's moves and pick one into `wCurEnemyMove` and
    /// `wCurEnemyMoveNum`.
    pub(crate) fn ai_choose_move(&mut self) {
        self.unsupported("AIChooseMove");
    }
}
