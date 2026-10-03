//! Pokémon Crystal knowledge: symbols, ROM tables, the text encoding, the battle state in RAM,
//! menu detection, the damage calculator, and test fixtures.

pub mod addrs;
pub mod charmap;
pub mod damage;
pub mod fixture;
pub mod rom;
pub mod screen;
pub mod state;
pub mod symbols;

pub use addrs::Addrs;
pub use rom::RomData;
pub use state::BattleState;
pub use symbols::{Sym, Symbols};
