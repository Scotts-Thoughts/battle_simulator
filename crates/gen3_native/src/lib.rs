//! Pokémon Emerald's and FireRed's battle engine in Rust (PLAN-native-gen1-4.md, Generation 3): a
//! port of the decomp's battle main loop (`battle_main.c`), battle library (`battle_util.c`,
//! `battle_util2.c`), battle script commands (`battle_script_commands.c`), AI
//! (`battle_ai_script_commands.c`, `battle_ai_switch_items.c`), the controllers' logic
//! (`battle_controllers.c`, `battle_controller_player.c`, `battle_controller_opponent.c`) and the
//! parts of `pokemon.c` a battle uses, on a byte image of the game's own memory, with the battle
//! and AI scripts read from the ROM.
//!
//! A battle starts from the emulator's snapshot at the top of turn 1 and draws its random numbers
//! from the parity stream the emulator's parity mode gives the battle logic for the same run (see
//! `emu::gba::HookKind::Parity`), so the two play the same battle. Anything the port does not
//! cover stops the battle with [`Stop::Unsupported`]; the simulator then plays it on the emulator.
//! See [`battle`] for the conventions of the ported code.

pub mod battle;
pub mod callers;
pub mod consts;
pub mod ctrl;
pub mod layout;
pub mod mem;
pub mod registry;
pub mod registry_fr_ai;
pub mod registry_fr_cmds;
pub mod registry_fr_ctrl;
pub mod registry_fr_main;
pub mod rom;

pub mod ai;
pub mod ai_switch;
pub mod battle_main;
pub mod battle_util;
pub mod cmds1;
pub mod cmds2;
pub mod cmds3;
pub mod controller_opponent;
pub mod controller_player;
pub mod controllers;
pub mod misc;
pub mod pokemon;

pub use battle::Battle;
pub use native_core::{Choice, Controller, Event, Stop};
pub use rom::{Engine, Game};

use std::sync::atomic::AtomicU32;

/// How often each battle script command ran (natively), for the sweep's coverage list.
pub static COVERAGE: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];
/// How often each AI script command ran.
pub static AI_COVERAGE: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];

/// What every ported file uses.
pub mod prelude {
    pub use crate::battle::Battle;
    pub use crate::consts::*;
    pub use crate::layout::*;
    pub use crate::mem::{Bf, F, NONE};
    pub use crate::rom::Game;
}

#[cfg(test)]
mod tests {
    use crate::layout::{EMERALD, FIRERED};

    /// The generated offsets against the ones the simulator's emulator backend has used all along
    /// (`gen3::addrs`, the decomps' comments).
    #[test]
    fn layout_matches_known_offsets() {
        for l in [&EMERALD, &FIRERED] {
            assert_eq!(l.battle_struct.dynamic_move_type, 0x13);
            assert_eq!(l.battle_struct.choiced_move, 0xC8);
            assert_eq!(l.battle_scripting.dmg_multiplier, 0x0E);
            assert_eq!(l.battle_scripting.battle_style, 0x1D);
            assert_eq!(l.battle_results.battle_turn_counter, 0x13);
            let bp = &l.battle_pokemon;
            assert_eq!((bp.moves, bp.ability, bp.pp, bp.hp, bp.level, bp.max_hp, bp.item, bp.experience), (0x0C, 0x20, 0x24, 0x28, 0x2A, 0x2C, 0x2E, 0x44));
            assert_eq!(bp.sizeof, 0x58);
            assert_eq!(l.disable_struct.sizeof, 0x1C);
            assert_eq!(l.protect_struct.sizeof, 0x10);
            assert_eq!(l.pokemon.sizeof, 100);
            assert_eq!(l.battle_move.sizeof, 12);
            assert_eq!(l.species_info.sizeof, 28);
        }
        assert_eq!(EMERALD.battle_struct.sizeof, 0x2A4);
        assert_eq!(FIRERED.battle_struct.sizeof, 0x200);
    }
}
