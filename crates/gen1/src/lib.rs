//! Pokémon Red, Blue and Yellow knowledge: symbols, ROM tables, the battle state in RAM, menu
//! detection, the damage calculator, and test fixtures. The `.sym` format, the text encoding and the
//! battle menus are close enough to Crystal's that those parts come from the `crystal` crate.

pub mod addrs;
pub mod damage;
pub mod fixture;
pub mod rom;
pub mod screen;
pub mod state;

pub use addrs::Addrs;
pub use crystal::{Sym, Symbols};
pub use rom::RomData;
pub use state::BattleState;
