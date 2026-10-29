//! `core.asm`: an enemy Pokémon fainting (`HandleEnemyMonFaint` and what it calls): experience
//! and level-ups, the trainer's next Pokémon coming in (`EnemySwitch`, `LoadEnemyMon`), and the
//! stat routines that go with a switch (badge boosts, status effects on stats).
//!
//! Not ported yet: each entry point stops the battle as unsupported.

use crate::Battle;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.faint`. RAM symbols are used
    /// through their `.addr`.
    FaintSyms: crystal::Sym, |s| s;
}


impl Battle<'_> {
    /// `HandleEnemyMonFaint`.
    pub(crate) fn handle_enemy_mon_faint(&mut self) {
        self.unsupported("HandleEnemyMonFaint");
    }
}
