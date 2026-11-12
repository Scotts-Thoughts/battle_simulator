//! Fainting (`HandleEnemyMonFainted`, `FaintEnemyPokemon`, `HandlePlayerMonFainted`), the next
//! enemy coming in (`ReplaceFaintedEnemyMon`, `EnemySendOut`, `LoadEnemyMonData`), and
//! experience, level-ups and move learning (`engine/battle/experience.asm`).

use crate::Battle;
use crate::core::Flow;

syms! {
    /// The symbols these routines use.
    FaintSyms: crystal::Sym, |s| s;
    wLoadedMon, wLoadedMonLevel, wCurPartySpecies = "wCurPartySpecies" | "wcf91",
}

impl Battle<'_> {
    /// `HandleEnemyMonFainted`.
    pub(crate) fn handle_enemy_mon_fainted(&mut self) -> Flow {
        self.unsupported("an enemy fainted");
        Flow::End
    }

    /// `HandlePlayerMonFainted`: the run is lost once the player's Pokémon faints (the simulator
    /// stops there, as the emulator's driver does).
    pub(crate) fn handle_player_mon_fainted(&mut self) -> Flow {
        self.flush();
        if !self.halted() {
            self.unsupported("the player's Pokémon fainted and the controller went on");
        }
        Flow::End
    }
}
