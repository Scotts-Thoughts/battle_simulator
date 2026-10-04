//! Pokémon Emerald and FireRed knowledge: the symbol list of the build, ROM tables, the text
//! encoding, the battle state in RAM (with the party's encrypted data), menu detection through the
//! battle controllers, the damage calculator, and test fixtures. The two games share their battle
//! engine; where they differ, the difference is read from the ROM or the symbols.

pub mod addrs;
pub mod charmap;
pub mod damage;
pub mod fixture;
pub mod mon;
pub mod rom;
pub mod screen;
pub mod state;
pub mod syms;

pub use addrs::Addrs;
pub use rom::RomData;
pub use state::BattleState;
pub use syms::Syms;
