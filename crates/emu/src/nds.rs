//! melonDS (Nintendo DS), through Super Shuckie's own wrapper (`melonds-rs`), linked against the
//! same `libcore.a`, so the core is created exactly as Super Shuckie creates its DS core (FreeBIOS,
//! generated firmware, direct boot, JIT off) and its `.save_state` files load as they are.

use crate::{Buttons, Machine};
use anyhow::{Result, bail};
use melonds_rs::Core;

pub const MAIN_RAM_START: u32 = 0x0200_0000;
pub const MAIN_RAM_SIZE: usize = 0x40_0000;

/// The core name Super Shuckie writes into its Nintendo DS replays.
pub const CORE_NAME: &str = "melonDS 1.1 [SUPERSHUCKIE-EXPERIMENTAL-0]";

/// Where direct boot leaves a copy of the cartridge header (title, game code, version).
const HEADER_COPY: u32 = 0x027F_FE00;

/// What a melonDS save state says about itself: the game it was made with (from the copy of the
/// cartridge header direct boot leaves in main RAM).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateInfo {
    /// `POKEMON PL`
    pub title: String,
    /// `CPUE`
    pub code: String,
    pub version: u8,
}

/// Read a melonDS save state's game, or `None` if `state` is not one (or not a DS one).
pub fn state_info(state: &[u8]) -> Option<StateInfo> {
    // The header copy sits in the 4 MiB mirror's last page.
    let ram = main_ram_of(state)?;
    let h = (HEADER_COPY - MAIN_RAM_START) as usize & (MAIN_RAM_SIZE - 1);
    let text = |b: &[u8]| b.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect::<String>();
    let hdr = ram.get(h..h + 0x20)?;
    Some(StateInfo { title: text(&hdr[0..12]), code: text(&hdr[12..16]), version: hdr[0x1E] })
}

/// Main RAM as a melonDS save state holds it (without loading the state), or `None` if `state` is
/// not a DS one.
pub fn main_ram_of(state: &[u8]) -> Option<&[u8]> {
    if state.get(0..4)? != b"MELN" {
        return None;
    }
    // Sections after the 16-byte header: [magic, length including this 16-byte header, 8 bytes].
    let mut at = 16usize;
    while at + 16 <= state.len() {
        let len = u32::from_le_bytes(state[at + 4..at + 8].try_into().ok()?) as usize;
        if &state[at..at + 4] == b"NDSG" {
            // The section starts with the console type (0 = DS), then main RAM.
            let ram = at + 16 + 4;
            return state.get(ram..ram + MAIN_RAM_SIZE);
        }
        if len < 16 {
            return None;
        }
        at += len;
    }
    None
}

/// One emulated Nintendo DS.
pub struct Nds {
    core: Core,
    frames: u64,
    buttons: Buttons,
    rendering: bool,
    /// Both screens, top above bottom, as ARGB.
    pixels: Vec<u32>,
    /// The game code of the inserted cartridge.
    code: String,
    state_buffer: std::cell::RefCell<Vec<u8>>,
}

impl Nds {
    /// A fresh DS with `rom` inserted and `sav` (may be empty) as its save memory, powered on the
    /// way Super Shuckie does it (its date setting cleans to 2000-01-01 00:00:00).
    pub fn new(rom: &[u8], sav: &[u8]) -> Result<Nds> {
        let mut core = match Core::new(rom, sav, false) {
            Ok(c) => c,
            Err(e) => bail!("melonDS rejected the ROM ({e})"),
        };
        core.set_date(2000, 1, 1, 0, 0, 0);
        core.set_skip_drawing(true);
        core.set_input(0);
        let code = rom.get(0x0C..0x10).map(|b| b.iter().map(|&c| c as char).collect()).unwrap_or_default();
        Ok(Nds {
            core,
            frames: 0,
            buttons: Buttons::NONE,
            rendering: false,
            pixels: vec![0; 256 * 384],
            code,
            state_buffer: std::cell::RefCell::new(Vec::new()),
        })
    }

    /// Load a melonDS save state (a Super Shuckie Nintendo DS `.save_state` file).
    pub fn load_state(&mut self, state: &[u8]) -> Result<()> {
        let Some(info) = state_info(state) else {
            bail!("not a Nintendo DS save state (or one from an incompatible melonDS version)");
        };
        if info.code != self.code {
            bail!("the save state is for {} ({}), but the ROM is {}", info.title, info.code, self.code);
        }
        if !self.core.load_save_state(state) {
            bail!("melonDS refused to load the save state");
        }
        // Held buttons and the touch point are not in a melonDS state.
        self.core.set_input(self.buttons.to_nds_input());
        Ok(())
    }

    /// Load a Super Shuckie replay keyframe whose transient output buffers are stale (a masked
    /// delta keyframe), as Super Shuckie loads one.
    pub fn load_keyframe_with_stale_output(&mut self, state: &[u8]) -> Result<()> {
        if !self.core.load_save_state_discarding_geometry(state) {
            bail!("melonDS refused to load the replay keyframe");
        }
        self.core.set_input(self.buttons.to_nds_input());
        Ok(())
    }

    /// Hold `buttons` and run one frame.
    pub fn run_frame(&mut self, buttons: Buttons) {
        if buttons != self.buttons {
            self.core.set_input(buttons.to_nds_input());
            self.buttons = buttons;
        }
        self.core.run_frame();
        self.frames += 1;
        if self.rendering {
            for s in 0..2 {
                if let Some(px) = self.core.get_pixels(s) {
                    self.pixels[s * 256 * 192..(s + 1) * 256 * 192].copy_from_slice(&px[..]);
                }
            }
        }
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn save_state(&self) -> Vec<u8> {
        let mut buf = self.state_buffer.borrow_mut();
        assert!(self.core.create_save_state_into(&mut buf), "melonDS failed to make a save state");
        buf.clone()
    }

    pub fn restore(&mut self, state: &[u8]) {
        assert!(self.core.load_save_state(state), "restoring a snapshot taken by this emulator");
        self.core.set_input(self.buttons.to_nds_input());
    }

    pub fn set_rendering(&mut self, on: bool) {
        self.rendering = on;
        self.core.set_skip_drawing(!on);
    }

    pub fn frame_pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Main RAM, `0200_0000-023F_FFFF`.
    pub fn main_ram(&self) -> &[u8] {
        &self.core.get_main_ram()[..MAIN_RAM_SIZE]
    }

    pub fn main_ram_mut(&mut self) -> &mut [u8] {
        &mut self.core.get_main_ram_mut()[..MAIN_RAM_SIZE]
    }

    /// The save memory as the game last wrote it (what a `.sav` file holds).
    pub fn sram(&self) -> Vec<u8> {
        self.core.get_sram().to_vec()
    }

    /// Write bytes into main RAM.
    pub fn write(&mut self, addr: u32, bytes: &[u8]) {
        let off = addr.wrapping_sub(MAIN_RAM_START) as usize;
        assert!(off + bytes.len() <= MAIN_RAM_SIZE, "write outside main RAM at {addr:08X}");
        self.main_ram_mut()[off..off + bytes.len()].copy_from_slice(bytes);
    }

    /// Write bytes anywhere Super Shuckie's RAM tools can (its replays' `WriteMemory`): main RAM,
    /// shared WRAM (0x0300_0000, raw) or ARM7 WRAM (0x0380_0000).
    pub fn write_any(&mut self, addr: u32, bytes: &[u8]) -> Result<()> {
        let (mem, base): (&mut [u8], u32) = match addr {
            0x0200_0000..=0x023F_FFFF => (self.main_ram_mut(), MAIN_RAM_START),
            0x0300_0000..=0x0300_7FFF => (self.core.get_shared_wram_mut(), 0x0300_0000),
            0x0380_0000..=0x0380_FFFF => (self.core.get_arm7_wram_mut(), 0x0380_0000),
            _ => bail!("cannot write to {addr:08X}"),
        };
        let off = (addr - base) as usize;
        match mem.get_mut(off..off + bytes.len()) {
            Some(d) => d.copy_from_slice(bytes),
            None => bail!("write past the end of a memory region at {addr:08X}"),
        }
        Ok(())
    }

    pub fn write_u8(&mut self, addr: u32, v: u8) {
        self.write(addr, &[v]);
    }

    pub fn write_u16(&mut self, addr: u32, v: u16) {
        self.write(addr, &v.to_le_bytes());
    }

    pub fn write_u32(&mut self, addr: u32, v: u32) {
        self.write(addr, &v.to_le_bytes());
    }
}

/// Little-endian reads of main RAM by ARM9 address (mirrors folded in, as the DS does).
pub trait NdsMem {
    fn ram(&self) -> &[u8];

    fn read_u8(&self, addr: u32) -> u8 {
        self.ram()[(addr as usize) & (MAIN_RAM_SIZE - 1)]
    }

    fn read_u16(&self, addr: u32) -> u16 {
        u16::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1))])
    }

    fn read_u32(&self, addr: u32) -> u32 {
        u32::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1)), self.read_u8(addr.wrapping_add(2)), self.read_u8(addr.wrapping_add(3))])
    }

    fn read_bytes(&self, addr: u32, len: usize) -> Vec<u8> {
        let off = (addr as usize) & (MAIN_RAM_SIZE - 1);
        match self.ram().get(off..off + len) {
            Some(s) => s.to_vec(),
            None => (0..len).map(|i| self.read_u8(addr.wrapping_add(i as u32))).collect(),
        }
    }

    /// Whether `p` points into main RAM.
    fn is_ram(&self, p: u32) -> bool {
        (MAIN_RAM_START..MAIN_RAM_START + MAIN_RAM_SIZE as u32).contains(&p)
    }
}

impl NdsMem for Nds {
    fn ram(&self) -> &[u8] {
        self.main_ram()
    }
}

/// A copy of main RAM taken at one instant.
#[derive(Clone, Debug, Default)]
pub struct NdsRamCopy(pub Vec<u8>);

impl NdsMem for NdsRamCopy {
    fn ram(&self) -> &[u8] {
        &self.0
    }
}

/// Main RAM borrowed from elsewhere, such as a save state's bytes ([`main_ram_of`]).
#[derive(Clone, Copy, Debug)]
pub struct NdsRamRef<'a>(pub &'a [u8]);

impl NdsMem for NdsRamRef<'_> {
    fn ram(&self) -> &[u8] {
        self.0
    }
}

impl Machine for Nds {
    fn run_frame(&mut self, buttons: Buttons) {
        Nds::run_frame(self, buttons)
    }

    fn frames(&self) -> u64 {
        Nds::frames(self)
    }

    fn save_state(&self) -> Vec<u8> {
        Nds::save_state(self)
    }

    fn restore(&mut self, state: &[u8]) {
        Nds::restore(self, state)
    }

    fn set_rendering(&mut self, on: bool) {
        Nds::set_rendering(self, on)
    }

    fn frame_pixels(&self) -> &[u32] {
        Nds::frame_pixels(self)
    }

    fn frame_dimensions(&self) -> (u16, u16) {
        (256, 384)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_states_by_the_header_copy() {
        // MELN header, then one NDSG section holding the console type and main RAM.
        let mut s = vec![0u8; 16];
        s[0..4].copy_from_slice(b"MELN");
        let len = 16 + 4 + MAIN_RAM_SIZE;
        s.extend_from_slice(b"NDSG");
        s.extend_from_slice(&(len as u32).to_le_bytes());
        s.extend_from_slice(&[0; 8]);
        s.extend_from_slice(&[0; 4]);
        let mut ram = vec![0u8; MAIN_RAM_SIZE];
        let h = (HEADER_COPY - MAIN_RAM_START) as usize & (MAIN_RAM_SIZE - 1);
        ram[h..h + 10].copy_from_slice(b"POKEMON PL");
        ram[h + 12..h + 16].copy_from_slice(b"CPUE");
        s.extend_from_slice(&ram);
        assert_eq!(state_info(&s), Some(StateInfo { title: "POKEMON PL".into(), code: "CPUE".into(), version: 0 }));
        assert_eq!(state_info(b"not a state at all"), None);
    }
}
