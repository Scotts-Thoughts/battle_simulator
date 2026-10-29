//! `engine/battle/ai/move.asm`: `AIChooseMove`.
//!
//! Not ported yet.

use crate::Battle;

impl Battle<'_> {
    /// `AIChooseMove`: score the enemy's moves and pick one into `wCurEnemyMove` and
    /// `wCurEnemyMoveNum`.
    pub(crate) fn ai_choose_move(&mut self) {
        self.unsupported("AIChooseMove");
    }
}
