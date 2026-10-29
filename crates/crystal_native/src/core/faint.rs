//! `core.asm`: an enemy Pokémon fainting (`HandleEnemyMonFaint` and what it calls): experience
//! and level-ups, the trainer's next Pokémon coming in (`EnemySwitch`, `LoadEnemyMon`), and the
//! stat routines that go with a switch (badge boosts, status effects on stats).
//!
//! Not ported yet: each entry point stops the battle as unsupported.

use crate::Battle;

impl Battle<'_> {
    /// `HandleEnemyMonFaint`.
    pub(crate) fn handle_enemy_mon_faint(&mut self) {
        self.unsupported("HandleEnemyMonFaint");
    }
}
