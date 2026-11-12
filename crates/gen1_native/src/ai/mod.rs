//! `engine/battle/trainer_ai.asm`: the trainer AI's move choice (`AIEnemyTrainerChooseMoves`)
//! and its item use and switching (`TrainerAI`).

use crate::Battle;

syms! {
    /// The symbols the AI uses.
    AiSyms: crystal::Sym, |s| s;
    TrainerAI,
}

impl Battle<'_> {
    /// `AIEnemyTrainerChooseMoves`: the address of the list of moves the enemy picks among
    /// (`hl`).
    pub(crate) fn ai_enemy_trainer_choose_moves(&mut self) -> u16 {
        self.unsupported("AIEnemyTrainerChooseMoves");
        self.e.ram.wEnemyMonMoves
    }

    /// `TrainerAI`: true (carry) when the AI used its turn on an item or a switch.
    pub(crate) fn trainer_ai(&mut self) -> bool {
        self.unsupported("TrainerAI");
        false
    }
}
