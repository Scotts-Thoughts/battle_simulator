//! The emulators, each constructed the way Super Shuckie constructs it so its `.save_state` files
//! load as they are:
//!
//! - [`Emulator`]: SameBoy (Game Boy and Game Boy Color), through the vendored `safeboy` crate.
//! - [`gba::Gba`]: mGBA (Game Boy Advance), the same static library Super Shuckie links.
//!
//! Both implement [`Machine`], the part the battle driver and the viewer need regardless of console.

mod gb;
pub mod gba;

pub use gb::*;

use anyhow::{Context, Result};

/// Joypad state, one bit per button. The low byte is SameBoy's key order (what Super Shuckie's Game
/// Boy replays store); L and R exist only on the Game Boy Advance.
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug, Hash)]
pub struct Buttons(pub u16);

impl Buttons {
    pub const NONE: Buttons = Buttons(0);
    pub const RIGHT: Buttons = Buttons(1 << 0);
    pub const LEFT: Buttons = Buttons(1 << 1);
    pub const UP: Buttons = Buttons(1 << 2);
    pub const DOWN: Buttons = Buttons(1 << 3);
    pub const A: Buttons = Buttons(1 << 4);
    pub const B: Buttons = Buttons(1 << 5);
    pub const SELECT: Buttons = Buttons(1 << 6);
    pub const START: Buttons = Buttons(1 << 7);
    pub const L: Buttons = Buttons(1 << 8);
    pub const R: Buttons = Buttons(1 << 9);

    pub fn contains(self, other: Buttons) -> bool {
        self.0 & other.0 == other.0 && other.0 != 0
    }

    pub fn parse(name: &str) -> Option<Buttons> {
        Some(match name.to_ascii_lowercase().as_str() {
            "a" => Self::A,
            "b" => Self::B,
            "start" => Self::START,
            "select" => Self::SELECT,
            "up" => Self::UP,
            "down" => Self::DOWN,
            "left" => Self::LEFT,
            "right" => Self::RIGHT,
            "l" => Self::L,
            "r" => Self::R,
            "none" | "wait" | "-" => Self::NONE,
            _ => return None,
        })
    }

    /// The Game Boy Advance's KEYINPUT bit order (what mGBA and Super Shuckie's GBA replays use).
    pub fn to_gba_keys(self) -> u16 {
        let map = [
            (Self::A, 0),
            (Self::B, 1),
            (Self::SELECT, 2),
            (Self::START, 3),
            (Self::RIGHT, 4),
            (Self::LEFT, 5),
            (Self::UP, 6),
            (Self::DOWN, 7),
            (Self::R, 8),
            (Self::L, 9),
        ];
        map.iter().filter(|(b, _)| self.contains(*b)).fold(0, |acc, (_, bit)| acc | 1 << bit)
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, rhs: Buttons) -> Buttons {
        Buttons(self.0 | rhs.0)
    }
}

/// What every emulated console offers the driver and the viewer.
pub trait Machine: Send {
    /// Hold `buttons` and run until the next frame boundary.
    fn run_frame(&mut self, buttons: Buttons);
    /// Frames emulated since this machine was created.
    fn frames(&self) -> u64;
    fn save_state(&self) -> Vec<u8>;
    /// Load a state this process made itself (no checks).
    fn restore(&mut self, state: &[u8]);
    fn set_rendering(&mut self, on: bool);
    /// The last rendered frame as ARGB, when rendering is on.
    fn frame_pixels(&self) -> &[u32];
    fn frame_dimensions(&self) -> (u16, u16);
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// Read a file with a helpful error.
pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Vec<u8>> {
    let path = path.as_ref();
    std::fs::read(path).with_context(|| format!("reading {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gba_key_order() {
        assert_eq!(Buttons::A.to_gba_keys(), 1);
        assert_eq!((Buttons::B | Buttons::START).to_gba_keys(), 0b1010);
        assert_eq!(Buttons::DOWN.to_gba_keys(), 1 << 7);
        assert_eq!(Buttons::L.to_gba_keys(), 1 << 9);
        assert_eq!(Buttons::R.to_gba_keys(), 1 << 8);
        assert_eq!(Buttons::NONE.to_gba_keys(), 0);
    }
}
