//! The emulators, each constructed the way Super Shuckie constructs it so its `.save_state` files
//! load as they are:
//!
//! - [`Emulator`]: SameBoy (Game Boy and Game Boy Color), through the vendored `safeboy` crate.
//! - [`gba::Gba`]: mGBA (Game Boy Advance), the same static library Super Shuckie links.
//! - [`nds::Nds`]: melonDS (Nintendo DS), through Super Shuckie's own wrapper and library.
//!
//! Both implement [`Machine`], the part the battle driver and the viewer need regardless of console.

mod gb;
pub mod gba;
pub mod nds;

pub use gb::*;

use anyhow::{Context, Result};

/// Joypad state, one bit per button. The low byte is SameBoy's key order (what Super Shuckie's Game
/// Boy replays store); L and R exist only on the Game Boy Advance and the DS; X, Y and the touch
/// screen only on the DS, laid out as in Super Shuckie's DS input word (pen down at bit 12, the
/// bottom-screen point in bits 16-23 and 24-31).
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug, Hash)]
pub struct Buttons(pub u32);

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
    pub const X: Buttons = Buttons(1 << 10);
    pub const Y: Buttons = Buttons(1 << 11);
    /// The pen is on the touch screen (at [`Buttons::touch_point`]).
    pub const PEN: Buttons = Buttons(1 << 12);

    /// A touch at (x, y) on the bottom screen (0-255, 0-191).
    pub fn touch(x: u8, y: u8) -> Buttons {
        Buttons(Self::PEN.0 | (x as u32) << 16 | (y as u32) << 24)
    }

    /// Where the pen touches, if it does.
    pub fn touch_point(self) -> Option<(u8, u8)> {
        self.contains(Self::PEN).then_some(((self.0 >> 16) as u8, (self.0 >> 24) as u8))
    }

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
            "x" => Self::X,
            "y" => Self::Y,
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

    /// Super Shuckie's Nintendo DS input word (`melonds-rs`'s `set_input`, the replays'
    /// `ChangeInput32`): the GBA's bits 0-9, X, Y, pen down, and the touch point.
    pub fn to_nds_input(self) -> u32 {
        self.to_gba_keys() as u32 | (self.0 & 0xFFFF_1C00)
    }

    /// The buttons of a Game Boy Advance KEYINPUT word (the inverse of [`Buttons::to_gba_keys`]).
    pub fn from_gba_keys(keys: u16) -> Buttons {
        let order = [Self::A, Self::B, Self::SELECT, Self::START, Self::RIGHT, Self::LEFT, Self::UP, Self::DOWN, Self::R, Self::L];
        Buttons(order.iter().enumerate().filter(|(k, _)| keys & (1 << k) != 0).fold(0, |acc, (_, b)| acc | b.0))
    }

    /// The buttons of a Nintendo DS input word (the inverse of [`Buttons::to_nds_input`]).
    pub fn from_nds_input(word: u32) -> Buttons {
        Buttons(Self::from_gba_keys(word as u16 & 0x3FF).0 | (word & 0xFFFF_1C00))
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
    /// Where the host random stream this machine feeds the game stands (parity and ideal modes),
    /// for machines that keep one outside the save state: a restored state needs it put back
    /// with [`Machine::set_host_rng`], or the game draws different numbers from there.
    fn host_rng(&self) -> Option<u64> {
        None
    }
    fn set_host_rng(&mut self, _state: u64) {}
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

    #[test]
    fn nds_input_word() {
        assert_eq!((Buttons::A | Buttons::Y).to_nds_input(), 1 | 1 << 11);
        assert_eq!(Buttons::X.to_nds_input(), 1 << 10);
        let t = Buttons::touch(0x80, 0x34);
        assert_eq!(t.to_nds_input(), 1 << 12 | 0x80 << 16 | 0x34 << 24);
        assert_eq!(t.touch_point(), Some((0x80, 0x34)));
        assert_eq!(Buttons::B.touch_point(), None);
        for b in [Buttons::A | Buttons::Y, Buttons::touch(3, 191), Buttons::DOWN | Buttons::L | Buttons::X] {
            assert_eq!(Buttons::from_nds_input(b.to_nds_input()), b);
            assert_eq!(Buttons::from_gba_keys(b.to_gba_keys()).0, b.0 & 0x3FF);
        }
    }
}
