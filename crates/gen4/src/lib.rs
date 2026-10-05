//! Pokémon Platinum and HeartGold/SoulSilver knowledge: the DS ROM's file system, the symbol list
//! of the build (overlay-aware), ROM tables, the text encoding, and the battle state in RAM. The
//! games share their battle engine; where they differ, the difference is read from the ROM or the
//! symbols.

pub mod addrs;
pub mod charmap;
pub mod damage;
pub mod fixture;
pub mod mon;
pub mod msg;
pub mod nitro;
pub mod rom;
pub mod state;
pub mod syms;

pub use addrs::Addrs;
pub use rom::{RomData, Version};
pub use syms::Syms;
