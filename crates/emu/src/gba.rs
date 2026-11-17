//! mGBA (Game Boy Advance), through the C shim in `shim/gba_shim.c`, linked against the same
//! `libmgba.a` Super Shuckie builds, and set up the same way (see the shim), so Super Shuckie's
//! Game Boy Advance `.save_state` files load as they are.

use crate::{Buttons, Machine};
use anyhow::{Result, bail};

#[repr(C)]
struct SimGbaRaw(());

unsafe extern "C" {
    fn simgba_new(rom: *const u8, rom_size: usize, error: *mut u32) -> *mut SimGbaRaw;
    fn simgba_free(g: *mut SimGbaRaw);
    fn simgba_run_frame(g: *mut SimGbaRaw);
    fn simgba_set_keys(g: *mut SimGbaRaw, keys: u16);
    fn simgba_set_rendering(g: *mut SimGbaRaw, on: i32);
    fn simgba_pixels(g: *mut SimGbaRaw) -> *const u32;
    fn simgba_save_state(g: *mut SimGbaRaw, out: *mut u8, capacity: usize) -> usize;
    fn simgba_load_state(g: *mut SimGbaRaw, data: *const u8, size: usize) -> i32;
    fn simgba_ewram(g: *mut SimGbaRaw) -> *mut u8;
    fn simgba_iwram(g: *mut SimGbaRaw) -> *mut u8;
    fn simgba_io(g: *mut SimGbaRaw) -> *mut u8;
    fn simgba_rom(g: *mut SimGbaRaw, size: *mut usize) -> *const u8;
    fn simgba_patch_rom(g: *mut SimGbaRaw, offset: u32, data: *const u8, length: usize);
    fn simgba_registers(g: *mut SimGbaRaw, out17: *mut u32);
    fn simgba_add_hook(g: *mut SimGbaRaw, address: u32, kind: u32, arg: u32) -> i32;
    fn simgba_clear_hooks(g: *mut SimGbaRaw);
    fn simgba_seed_hooks(g: *mut SimGbaRaw, seed: u64);
    fn simgba_hook_rng(g: *mut SimGbaRaw) -> u64;
    fn simgba_set_parity_ranges(g: *mut SimGbaRaw, pairs: *const u32, count: usize);
    fn simgba_set_parity_edges(g: *mut SimGbaRaw, edges: *const u16, count: usize);
    fn simgba_set_parity_log(g: *mut SimGbaRaw, on: i32);
    fn simgba_take_parity_calls(g: *mut SimGbaRaw, out4: *mut u32, capacity: usize) -> usize;
    fn simgba_parity_noise(g: *mut SimGbaRaw) -> u64;
    fn simgba_hit_count(g: *mut SimGbaRaw) -> usize;
    fn simgba_hit(g: *mut SimGbaRaw, index: usize, registers17: *mut u32, ram: *mut u8) -> i32;
    fn simgba_clear_hits(g: *mut SimGbaRaw);
    fn simgba_boot_with_savedata(g: *mut SimGbaRaw, data: *const u8, size: usize) -> i32;
    fn simgba_savedata(g: *mut SimGbaRaw, out: *mut u8, capacity: usize) -> usize;
}

pub const EWRAM_START: u32 = 0x0200_0000;
pub const EWRAM_SIZE: usize = 0x4_0000;
pub const IWRAM_START: u32 = 0x0300_0000;
pub const IWRAM_SIZE: usize = 0x8000;
pub const IO_START: u32 = 0x0400_0000;
pub const IO_SIZE: usize = 0x400;
pub const ROM_START: u32 = 0x0800_0000;

/// What mGBA's GBA save states start with (`GBASavestateMagic`), plus the version in the low byte.
pub const STATE_MAGIC: u32 = 0x0100_0000;

/// The core name Super Shuckie writes into its Game Boy Advance replays.
pub const CORE_NAME: &str = "mGBA 0.10.5-76d93515629031047ca2b7bcb6237089adcb36d7 with BIOS skipped";

/// What a Game Boy Advance save state says about itself: the ROM it was made with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateInfo {
    pub rom_crc32: u32,
    /// The 12-byte title from the cartridge header (`POKEMON EMER`).
    pub title: String,
    /// The game code (`BPEE`).
    pub code: String,
}

/// Read the header of an mGBA Game Boy Advance save state, or `None` if `state` is not one.
pub fn state_info(state: &[u8]) -> Option<StateInfo> {
    if state.len() < 0x20 {
        return None;
    }
    let magic = u32::from_le_bytes(state[0..4].try_into().ok()?);
    if !(STATE_MAGIC..STATE_MAGIC + 0x100).contains(&magic) {
        return None;
    }
    let text = |b: &[u8]| b.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect::<String>();
    Some(StateInfo {
        rom_crc32: u32::from_le_bytes(state[8..12].try_into().ok()?),
        title: text(&state[16..28]),
        code: text(&state[28..32]),
    })
}

/// CRC-32 (IEEE), as mGBA computes `romCrc32`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut crc = !0u32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

/// Little-endian reads by bus address.
pub trait GbaMem {
    fn read_u8(&self, addr: u32) -> u8;

    fn read_u16(&self, addr: u32) -> u16 {
        u16::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1))])
    }

    fn read_u32(&self, addr: u32) -> u32 {
        u32::from_le_bytes([
            self.read_u8(addr),
            self.read_u8(addr.wrapping_add(1)),
            self.read_u8(addr.wrapping_add(2)),
            self.read_u8(addr.wrapping_add(3)),
        ])
    }

    fn read_bytes(&self, addr: u32, len: usize) -> Vec<u8> {
        (0..len).map(|i| self.read_u8(addr.wrapping_add(i as u32))).collect()
    }
}

fn read_regions(rom: &[u8], ewram: &[u8], iwram: &[u8], io: &[u8], addr: u32) -> u8 {
    let get = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(0);
    match addr >> 24 {
        0x02 => get(ewram, (addr as usize) & (EWRAM_SIZE - 1)),
        0x03 => get(iwram, (addr as usize) & (IWRAM_SIZE - 1)),
        0x04 => get(io, (addr - IO_START) as usize),
        0x08..=0x0D => get(rom, (addr & 0x01FF_FFFF) as usize),
        _ => 0,
    }
}

/// A borrowed view of the memory (pointers looked up once).
pub struct GbaView<'a> {
    pub rom: &'a [u8],
    pub ewram: &'a [u8],
    pub iwram: &'a [u8],
    pub io: &'a [u8],
}

impl GbaMem for GbaView<'_> {
    fn read_u8(&self, addr: u32) -> u8 {
        read_regions(self.rom, self.ewram, self.iwram, self.io, addr)
    }

    fn read_bytes(&self, addr: u32, len: usize) -> Vec<u8> {
        let off = (addr & 0x00FF_FFFF) as usize;
        let slice = match addr >> 24 {
            0x02 => self.ewram.get(off..off + len),
            0x03 => self.iwram.get(off..off + len),
            0x08..=0x0D => self.rom.get((addr & 0x01FF_FFFF) as usize..(addr & 0x01FF_FFFF) as usize + len),
            _ => None,
        };
        match slice {
            Some(s) => s.to_vec(),
            None => (0..len).map(|i| self.read_u8(addr.wrapping_add(i as u32))).collect(),
        }
    }
}

/// A copy of RAM taken at one instant (ROM and I/O read as zero unless given).
#[derive(Clone, Debug, Default)]
pub struct GbaRamCopy {
    pub ewram: Vec<u8>,
    pub iwram: Vec<u8>,
    pub io: Vec<u8>,
}

/// What a code hook does when the CPU reaches its instruction (see [`Gba::add_hook`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HookKind {
    /// Copy RAM and the registers at that instant (collected with [`Gba::take_hits`]).
    Record,
    /// Overwrite the 32-bit variable at this address with the next value of the hooks' own RNG
    /// (seeded with [`Gba::seed_hooks`]).
    Reseed(u32),
    /// The parity RNG mode, on the instruction of `Random` that loads its state: when the caller
    /// (the link register) lies in one of the [`Gba::set_parity_ranges`] (the battle logic),
    /// overwrite the 32-bit state at this address with the next [`parity_state`] of the hooks'
    /// RNG; any other caller (VBlank, animations) is left alone.
    Parity(u32),
}

/// `Random`'s LCG step (`gRngValue = 1103515245 * gRngValue + 24691`).
#[inline]
pub fn lcg(v: u32) -> u32 {
    v.wrapping_mul(1_103_515_245).wrapping_add(24_691)
}

/// The modular inverse of the LCG's multiplier.
const LCG_INV: u32 = 0xEEB9_EB65;

/// The state a parity hook writes for the hooks' RNG output `z` (SplitMix64, as
/// `native_core::splitmix64`): its top 32 bits, or, with boundary `edges` and `z` even, the state
/// whose `Random` returns one of the edges (`edges[(z >> 1) % n]`, the low half from `z`). The
/// shim does the same arithmetic.
#[inline]
pub fn parity_state(z: u64, edges: &[u16]) -> u32 {
    if !edges.is_empty() && z & 1 == 0 {
        let r = edges[((z >> 1) as u32 as usize) % edges.len()] as u32;
        let x = (r << 16) | ((z >> 16) as u32 & 0xFFFF);
        return x.wrapping_sub(24_691).wrapping_mul(LCG_INV);
    }
    (z >> 32) as u32
}

/// One call of the game's `Random` seen by a [`HookKind::Parity`] hook (when logging).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ParityCall {
    /// The return address (Thumb bit cleared): the caller.
    pub lr: u32,
    /// The state written (`taken`), or the state found (left alone).
    pub value: u32,
    /// mGBA's frame counter at the call.
    pub frame: u32,
    /// Whether the call took the stream's next value (a battle-logic caller).
    pub taken: bool,
}

/// One time the CPU reached a [`HookKind::Record`] hook.
#[derive(Clone, Debug)]
pub struct Hit {
    /// The hook's index (in the order added).
    pub hook: usize,
    /// r0-r15 and CPSR; r15 is the hooked instruction's address.
    pub registers: [u32; 17],
    pub ram: GbaRamCopy,
}

impl GbaMem for GbaRamCopy {
    fn read_u8(&self, addr: u32) -> u8 {
        read_regions(&[], &self.ewram, &self.iwram, &self.io, addr)
    }
}

/// One emulated Game Boy Advance.
pub struct Gba {
    raw: *mut SimGbaRaw,
    frames: u64,
    buttons: Buttons,
    rendering: bool,
    /// The last frame converted to ARGB (mGBA renders ABGR).
    pixels: Vec<u32>,
    state_capacity: std::cell::Cell<usize>,
}

// The core is only ever used from the thread that owns this value.
unsafe impl Send for Gba {}

impl Gba {
    /// A fresh Game Boy Advance with `rom` inserted, configured like Super Shuckie's.
    pub fn new(rom: &[u8]) -> Result<Gba> {
        let mut error = 0u32;
        let raw = unsafe { simgba_new(rom.as_ptr(), rom.len(), &mut error) };
        if raw.is_null() {
            bail!(
                "mGBA rejected the ROM ({})",
                match error {
                    1 => "could not create the core",
                    2 => "could not initialize the core",
                    3 => "not a Game Boy Advance ROM",
                    _ => "unknown error",
                }
            );
        }
        let mut gba = Gba {
            raw,
            frames: 0,
            buttons: Buttons::NONE,
            rendering: true,
            pixels: vec![0; 240 * 160],
            state_capacity: std::cell::Cell::new(1 << 20),
        };
        gba.set_rendering(false);
        Ok(gba)
    }

    /// Insert battery save data (a `.sav` file) and power on again with it.
    pub fn boot_with_savedata(&mut self, sav: &[u8]) -> Result<()> {
        if unsafe { simgba_boot_with_savedata(self.raw, sav.as_ptr(), sav.len()) } == 0 {
            bail!("mGBA refused the save data");
        }
        self.frames = 0;
        self.buttons = Buttons::NONE;
        unsafe { simgba_set_keys(self.raw, Buttons::NONE.to_gba_keys()) };
        Ok(())
    }

    /// The cartridge's save data as the game last wrote it (what a `.sav` file holds).
    pub fn savedata(&self) -> Vec<u8> {
        let size = unsafe { simgba_savedata(self.raw, std::ptr::null_mut(), 0) };
        let mut out = vec![0u8; size];
        let got = unsafe { simgba_savedata(self.raw, out.as_mut_ptr(), size) };
        out.truncate(got.min(size));
        out
    }

    /// Load an mGBA save state (a Super Shuckie Game Boy Advance `.save_state` file).
    pub fn load_state(&mut self, state: &[u8]) -> Result<()> {
        let Some(info) = state_info(state) else {
            bail!("not a Game Boy Advance save state (or one from an incompatible mGBA version)");
        };
        let rom_title: String = self.rom()[0xA0..0xAC].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
        if info.title != rom_title {
            bail!("the save state is for {}, but the ROM is {}", info.title, rom_title);
        }
        if unsafe { simgba_load_state(self.raw, state.as_ptr(), state.len()) } == 0 {
            bail!("mGBA refused to load the save state");
        }
        Ok(())
    }

    /// Hold `buttons` and run one frame.
    pub fn run_frame(&mut self, buttons: Buttons) {
        if buttons != self.buttons {
            unsafe { simgba_set_keys(self.raw, buttons.to_gba_keys()) };
            self.buttons = buttons;
        }
        unsafe { simgba_run_frame(self.raw) };
        self.frames += 1;
        if self.rendering {
            let src = unsafe { std::slice::from_raw_parts(simgba_pixels(self.raw), 240 * 160) };
            for (dst, &p) in self.pixels.iter_mut().zip(src) {
                *dst = 0xFF00_0000 | ((p & 0xFF) << 16) | (p & 0xFF00) | ((p >> 16) & 0xFF);
            }
        }
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn save_state(&self) -> Vec<u8> {
        loop {
            let cap = self.state_capacity.get();
            let mut v = vec![0u8; cap];
            let n = unsafe { simgba_save_state(self.raw, v.as_mut_ptr(), cap) };
            assert!(n != 0, "mGBA failed to make a save state");
            if n <= cap {
                v.truncate(n);
                return v;
            }
            self.state_capacity.set(n.next_power_of_two());
        }
    }

    pub fn restore(&mut self, state: &[u8]) {
        let ok = unsafe { simgba_load_state(self.raw, state.as_ptr(), state.len()) };
        assert!(ok != 0, "restoring a snapshot taken by this emulator");
    }

    pub fn set_rendering(&mut self, on: bool) {
        self.rendering = on;
        unsafe { simgba_set_rendering(self.raw, on as i32) };
    }

    pub fn frame_pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// External work RAM, `0200_0000-0203_FFFF`.
    pub fn ewram(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(simgba_ewram(self.raw), EWRAM_SIZE) }
    }

    /// Internal work RAM, `0300_0000-0300_7FFF`.
    pub fn iwram(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(simgba_iwram(self.raw), IWRAM_SIZE) }
    }

    /// I/O registers, `0400_0000-0400_03FF`.
    pub fn io(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(simgba_io(self.raw), IO_SIZE) }
    }

    /// The cartridge ROM as the emulator sees it.
    pub fn rom(&self) -> &[u8] {
        let mut size = 0usize;
        let p = unsafe { simgba_rom(self.raw, &mut size) };
        unsafe { std::slice::from_raw_parts(p, size) }
    }

    pub fn view(&self) -> GbaView<'_> {
        GbaView { rom: self.rom(), ewram: self.ewram(), iwram: self.iwram(), io: self.io() }
    }

    pub fn ram_copy(&self) -> GbaRamCopy {
        GbaRamCopy { ewram: self.ewram().to_vec(), iwram: self.iwram().to_vec(), io: self.io().to_vec() }
    }

    /// Write bytes into EWRAM or IWRAM.
    pub fn write(&mut self, addr: u32, bytes: &[u8]) {
        let (base, size, ptr) = match addr >> 24 {
            0x02 => (EWRAM_START, EWRAM_SIZE, unsafe { simgba_ewram(self.raw) }),
            0x03 => (IWRAM_START, IWRAM_SIZE, unsafe { simgba_iwram(self.raw) }),
            _ => panic!("write to {addr:08X} is not supported"),
        };
        let off = (addr - base) as usize;
        assert!(off + bytes.len() <= size, "write past the end of RAM at {addr:08X}");
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(off), bytes.len()) };
    }

    /// Write bytes where Super Shuckie's RAM tools can (its replays' `WriteMemory`), as far as
    /// the game's logic goes: EWRAM and IWRAM. Palette, VRAM, OAM and save data are refused.
    pub fn write_any(&mut self, addr: u32, bytes: &[u8]) -> Result<()> {
        let (base, size) = match addr >> 24 {
            0x02 => (EWRAM_START, EWRAM_SIZE),
            0x03 => (IWRAM_START, IWRAM_SIZE),
            _ => bail!("cannot write to {addr:08X}"),
        };
        if (addr - base) as usize + bytes.len() > size {
            bail!("write past the end of RAM at {addr:08X}");
        }
        self.write(addr, bytes);
        Ok(())
    }

    pub fn write_u32(&mut self, addr: u32, v: u32) {
        self.write(addr, &v.to_le_bytes());
    }

    pub fn write_u16(&mut self, addr: u32, v: u16) {
        self.write(addr, &v.to_le_bytes());
    }

    /// Patch the in-memory copy of the ROM (never the file).
    pub fn patch_rom(&mut self, offset: usize, bytes: &[u8]) {
        unsafe { simgba_patch_rom(self.raw, offset as u32, bytes.as_ptr(), bytes.len()) };
    }

    /// r0-r15 and CPSR.
    pub fn registers(&self) -> [u32; 17] {
        let mut r = [0u32; 17];
        unsafe { simgba_registers(self.raw, r.as_mut_ptr()) };
        r
    }

    /// Hook the Thumb instruction at `address` (in ROM, Thumb bit ignored): a `BKPT` takes its
    /// place, and when the CPU reaches it the hook runs and then the original instruction, with
    /// the same registers, pipeline and cycle count as without the hook. Hooks stay through
    /// [`Gba::restore`]; a state saved while the CPU is about to reach one should only be loaded
    /// into a machine with the same hooks. Returns the hook's index.
    pub fn add_hook(&mut self, address: u32, kind: HookKind) -> Result<usize> {
        let (k, arg) = match kind {
            HookKind::Record => (0, 0),
            HookKind::Reseed(at) => {
                if !matches!(at >> 24, 0x02 | 0x03) {
                    bail!("a reseed hook writes to EWRAM or IWRAM, not {at:08X}");
                }
                (1, at)
            }
            HookKind::Parity(at) => {
                if !matches!(at >> 24, 0x02 | 0x03) {
                    bail!("a parity hook writes to EWRAM or IWRAM, not {at:08X}");
                }
                (2, at)
            }
        };
        let i = unsafe { simgba_add_hook(self.raw, address, k, arg) };
        if i < 0 {
            bail!("cannot hook {address:08X} (not in ROM, already hooked, or too many hooks)");
        }
        Ok(i as usize)
    }

    /// Remove every hook (the original instructions go back).
    pub fn clear_hooks(&mut self) {
        unsafe { simgba_clear_hooks(self.raw) };
    }

    /// Seed the RNG of the [`HookKind::Reseed`] hooks.
    pub fn seed_hooks(&mut self, seed: u64) {
        unsafe { simgba_seed_hooks(self.raw, seed) };
    }

    /// The callers (return addresses) that take the parity stream: sorted, disjoint
    /// `[start, end)` ranges.
    pub fn set_parity_ranges(&mut self, ranges: &[(u32, u32)]) {
        let flat: Vec<u32> = ranges.iter().flat_map(|&(a, b)| [a, b]).collect();
        unsafe { simgba_set_parity_ranges(self.raw, flat.as_ptr(), ranges.len()) };
    }

    /// Boundary values for test streams (see [`parity_state`]); empty for the plain stream.
    pub fn set_parity_edges(&mut self, edges: &[u16]) {
        unsafe { simgba_set_parity_edges(self.raw, edges.as_ptr(), edges.len()) };
    }

    /// Log every call the parity hooks see (taken or not).
    pub fn set_parity_log(&mut self, on: bool) {
        unsafe { simgba_set_parity_log(self.raw, on as i32) };
    }

    /// The parity calls logged since the last call.
    pub fn take_parity_calls(&mut self) -> Vec<ParityCall> {
        loop {
            let n = unsafe { simgba_take_parity_calls(self.raw, std::ptr::null_mut(), 0) };
            let mut buf = vec![0u32; 4 * n];
            let got = unsafe { simgba_take_parity_calls(self.raw, buf.as_mut_ptr(), n) };
            if got <= n {
                return buf[..4 * got]
                    .chunks_exact(4)
                    .map(|c| ParityCall { lr: c[0], value: c[1], frame: c[2], taken: c[3] != 0 })
                    .collect();
            }
        }
    }

    /// Calls the parity hooks left alone (not battle logic) since the machine was made.
    pub fn parity_noise(&self) -> u64 {
        unsafe { simgba_parity_noise(self.raw) }
    }

    /// The hits of the [`HookKind::Record`] hooks since the last call, in order.
    pub fn take_hits(&mut self) -> Vec<Hit> {
        let n = unsafe { simgba_hit_count(self.raw) };
        let mut out = Vec::with_capacity(n);
        let mut ram = vec![0u8; EWRAM_SIZE + IWRAM_SIZE];
        for i in 0..n {
            let mut registers = [0u32; 17];
            let hook = unsafe { simgba_hit(self.raw, i, registers.as_mut_ptr(), ram.as_mut_ptr()) };
            if hook < 0 {
                break;
            }
            out.push(Hit {
                hook: hook as usize,
                registers,
                ram: GbaRamCopy { ewram: ram[..EWRAM_SIZE].to_vec(), iwram: ram[EWRAM_SIZE..].to_vec(), io: vec![] },
            });
        }
        unsafe { simgba_clear_hits(self.raw) };
        out
    }
}

impl Drop for Gba {
    fn drop(&mut self) {
        unsafe { simgba_free(self.raw) }
    }
}

impl GbaMem for Gba {
    fn read_u8(&self, addr: u32) -> u8 {
        self.view().read_u8(addr)
    }

    fn read_bytes(&self, addr: u32, len: usize) -> Vec<u8> {
        self.view().read_bytes(addr, len)
    }
}

impl Machine for Gba {
    fn run_frame(&mut self, buttons: Buttons) {
        Gba::run_frame(self, buttons)
    }

    fn frames(&self) -> u64 {
        Gba::frames(self)
    }

    fn save_state(&self) -> Vec<u8> {
        Gba::save_state(self)
    }

    fn restore(&mut self, state: &[u8]) {
        Gba::restore(self, state)
    }

    fn set_rendering(&mut self, on: bool) {
        Gba::set_rendering(self, on)
    }

    fn frame_pixels(&self) -> &[u32] {
        Gba::frame_pixels(self)
    }

    fn frame_dimensions(&self) -> (u16, u16) {
        (240, 160)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// The parity and reseed hooks' RNG, which the shim keeps outside the save state.
    fn host_rng(&self) -> Option<u64> {
        Some(unsafe { simgba_hook_rng(self.raw) })
    }

    fn set_host_rng(&mut self, state: u64) {
        self.seed_hooks(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn state_header() {
        let mut s = vec![0u8; 64];
        s[0..4].copy_from_slice(&(STATE_MAGIC + 9).to_le_bytes());
        s[8..12].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        s[16..28].copy_from_slice(b"POKEMON EMER");
        s[28..32].copy_from_slice(b"BPEE");
        let i = state_info(&s).unwrap();
        assert_eq!(i, StateInfo { rom_crc32: 0x1234_5678, title: "POKEMON EMER".into(), code: "BPEE".into() });
        assert!(state_info(&[0u8; 64]).is_none());
    }
}
