//! A thin wrapper over SameBoy (through the `safeboy` crate Super Shuckie vendors), constructed the
//! way Super Shuckie constructs its Game Boy Color core, so its `.save_state` files load as they are.

use anyhow::{Context, Result, bail};
use safeboy::{
    BorderMode, DirectAccessRegion, Gameboy, GameboyCallbacks, Model, RtcMode, RunnableInstanceFunctions,
    RunningGameboy, TurboMode, VBlankType,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// The model Super Shuckie emulates Game Boy Color games with.
pub const MODEL: Model = Model::Cgb0;

/// The boot ROM Super Shuckie uses for Game Boy Color games.
pub const DEFAULT_BOOT_ROM_PATH: &str = "A:/Programs/supershuckie/bootrom/cgb/cgb_boot/cgb_boot_fast.bin";

/// The SameBoy core version, as Super Shuckie writes it into its replay files.
pub const CORE_VERSION: &str = safeboy::GB_VERSION;

/// Joypad state, one bit per button (SameBoy's key order).
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug, Hash)]
pub struct Buttons(pub u8);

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
            "none" | "wait" | "-" => Self::NONE,
            _ => return None,
        })
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, rhs: Buttons) -> Buttons {
        Buttons(self.0 | rhs.0)
    }
}

/// Read access to Game Boy memory by (bank, address) as given in a `.sym` file. The bank
/// selects the WRAM bank for `D000-DFFF` and the ROM bank for `4000-7FFF`; it is ignored elsewhere.
pub trait Mem {
    fn read(&self, bank: u8, addr: u16) -> u8;

    fn read_bytes(&self, bank: u8, addr: u16, len: usize) -> Vec<u8> {
        (0..len).map(|i| self.read(bank, addr.wrapping_add(i as u16))).collect()
    }

    fn read_u16_be(&self, bank: u8, addr: u16) -> u16 {
        u16::from_be_bytes([self.read(bank, addr), self.read(bank, addr.wrapping_add(1))])
    }
}

fn read_regions(rom: &[u8], wram: &[u8], hram: &[u8], io: &[u8], bank: u8, addr: u16) -> u8 {
    let get = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(0xff);
    match addr {
        0x0000..=0x3FFF => get(rom, addr as usize),
        0x4000..=0x7FFF => get(rom, bank as usize * 0x4000 + (addr as usize - 0x4000)),
        0xC000..=0xCFFF => get(wram, addr as usize - 0xC000),
        0xD000..=0xDFFF => get(wram, bank.max(1) as usize * 0x1000 + (addr as usize - 0xD000)),
        0xFF00..=0xFF7F => get(io, addr as usize - 0xFF00),
        0xFF80..=0xFFFE => get(hram, addr as usize - 0xFF80),
        _ => 0xff,
    }
}

/// A borrowed view of an emulator's memory (four lookups up front, then plain slice reads).
pub struct MemView<'a> {
    pub rom: &'a [u8],
    pub wram: &'a [u8],
    pub hram: &'a [u8],
    pub io: &'a [u8],
}

impl Mem for MemView<'_> {
    fn read(&self, bank: u8, addr: u16) -> u8 {
        read_regions(self.rom, self.wram, self.hram, self.io, bank, addr)
    }
}

/// A copy of RAM taken at one instant (from a breakpoint). ROM reads come back as `FF`.
#[derive(Clone, Debug)]
pub struct RamCopy {
    pub wram: Vec<u8>,
    pub hram: Vec<u8>,
    pub io: Vec<u8>,
    pub pc: u16,
    /// AF, BC, DE, HL, SP at the moment of the copy.
    pub regs: [u16; 5],
}

impl Mem for RamCopy {
    fn read(&self, bank: u8, addr: u16) -> u8 {
        read_regions(&[], &self.wram, &self.hram, &self.io, bank, addr)
    }
}

/// CPU registers.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Registers {
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,
    pub sp: u16,
    pub pc: u16,
}

/// Replaces the value the CPU reads from `rDIV` while the program counter is inside a given range
/// (the game's `Random` routine) with bytes from a host PRNG: the "ideal" RNG mode.
#[derive(Clone, Debug)]
pub struct DivOverride {
    /// Inclusive start and exclusive end of the code range, in bank-0 ROM (`0000-3FFF`).
    pub pc_start: u16,
    pub pc_end: u16,
}

/// Stop-and-copy points: when the CPU is about to execute `addr` with ROM bank `bank` mapped
/// (bank is ignored below `4000`), RAM is copied for the host to inspect afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakpoint {
    pub bank: u8,
    pub addr: u16,
}

struct Shared {
    frames: AtomicU64,
    vblank: AtomicBool,
    rng_state: AtomicU64,
    div_overrides: AtomicU64,
    hits: std::sync::Mutex<Vec<(usize, RamCopy)>>,
}

struct Callbacks {
    shared: Arc<Shared>,
    div_override: Option<DivOverride>,
    breakpoints: Vec<Breakpoint>,
    /// HRAM offset of the game's current-ROM-bank variable.
    rom_bank_hram: usize,
}

impl GameboyCallbacks for Callbacks {
    fn vblank(&mut self, _instance: &mut RunningGameboy, _vblank_type: VBlankType) {
        self.shared.frames.fetch_add(1, Ordering::Relaxed);
        self.shared.vblank.store(true, Ordering::Relaxed);
    }

    fn executing_instruction(&mut self, instance: &mut RunningGameboy, address: u16, _opcode: u8) {
        for (i, bp) in self.breakpoints.iter().enumerate() {
            if bp.addr != address {
                continue;
            }
            let hram = instance.direct_access(DirectAccessRegion::HRAM).data;
            if address >= 0x4000 && hram.get(self.rom_bank_hram).copied() != Some(bp.bank) {
                continue;
            }
            let copy = RamCopy {
                wram: instance.direct_access(DirectAccessRegion::RAM).data.to_vec(),
                hram: hram.to_vec(),
                io: instance.direct_access(DirectAccessRegion::IO).data.to_vec(),
                pc: address,
                regs: {
                    let r = instance.get_registers();
                    [r.af, r.bc, r.de, r.hl, r.sp]
                },
            };
            self.shared.hits.lock().unwrap().push((i, copy));
        }
    }

    fn read_memory(&mut self, instance: &mut RunningGameboy, address: u16, original_data: u8) -> u8 {
        if address != 0xFF04 {
            return original_data;
        }
        let Some(range) = &self.div_override else { return original_data };
        let pc = instance.get_registers().pc;
        if pc < range.pc_start || pc >= range.pc_end {
            return original_data;
        }
        // SplitMix64 step.
        let state = self.shared.rng_state.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
            .wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        self.shared.div_overrides.fetch_add(1, Ordering::Relaxed);
        (z >> 56) as u8
    }
}

/// One emulated Game Boy Color.
pub struct Emulator {
    gb: Gameboy,
    shared: Arc<Shared>,
    buttons: Buttons,
    rendering: bool,
    div_override: Option<DivOverride>,
    breakpoints: Vec<Breakpoint>,
    rom_bank_hram: usize,
}

/// Per-frame tick budget used when stepping instruction by instruction (a little over one frame
/// in 8 MiHz ticks, so a lost vblank cannot hang the caller).
const TICKS_PER_FRAME: u64 = 70224 * 2;

impl Emulator {
    /// A fresh emulator with `rom` inserted, configured like Super Shuckie's Game Boy Color core.
    pub fn new(rom: &[u8], boot_rom: &[u8]) -> Emulator {
        let mut gb = Gameboy::new(MODEL);
        gb.set_rtc_mode(RtcMode::Accurate);
        gb.load_boot_rom(boot_rom);
        gb.load_rom(rom);
        gb.set_rendering_enabled(false);
        gb.set_border_mode(BorderMode::Never);
        gb.set_turbo_mode(TurboMode::Enabled);
        let shared = Arc::new(Shared {
            frames: AtomicU64::new(0),
            vblank: AtomicBool::new(false),
            rng_state: AtomicU64::new(0),
            div_overrides: AtomicU64::new(0),
            hits: std::sync::Mutex::new(Vec::new()),
        });
        let mut emu = Emulator {
            gb,
            shared,
            buttons: Buttons::NONE,
            rendering: false,
            div_override: None,
            breakpoints: Vec::new(),
            rom_bank_hram: 0x1d,
        };
        emu.install_callbacks();
        emu
    }

    fn install_callbacks(&mut self) {
        let callbacks = Callbacks {
            shared: self.shared.clone(),
            div_override: self.div_override.clone(),
            breakpoints: self.breakpoints.clone(),
            rom_bank_hram: self.rom_bank_hram,
        };
        self.gb.set_callbacks(Some(Box::new(callbacks)));
        self.gb.set_memory_callbacks_enabled(self.div_override.is_some() || !self.breakpoints.is_empty());
    }

    /// Set the breakpoints (empty turns them off). `rom_bank_hram` is the HRAM offset of the
    /// game's current-ROM-bank variable.
    pub fn set_breakpoints(&mut self, breakpoints: Vec<Breakpoint>, rom_bank_hram: usize) {
        self.breakpoints = breakpoints;
        self.rom_bank_hram = rom_bank_hram;
        self.install_callbacks();
    }

    /// Take the RAM copies made at breakpoints since the last call: (breakpoint index, copy).
    pub fn take_hits(&mut self) -> Vec<(usize, RamCopy)> {
        std::mem::take(&mut *self.shared.hits.lock().unwrap())
    }

    /// Turn the "ideal" RNG mode on (with the code range of the game's `Random`) or off.
    pub fn set_div_override(&mut self, div_override: Option<DivOverride>) {
        self.div_override = div_override;
        self.install_callbacks();
    }

    /// Seed the PRNG behind [`Emulator::set_div_override`].
    pub fn seed_div_override(&mut self, seed: u64) {
        self.shared.rng_state.store(seed, Ordering::Relaxed);
    }

    /// How many `rDIV` reads have been replaced so far.
    pub fn div_overrides(&self) -> u64 {
        self.shared.div_overrides.load(Ordering::Relaxed)
    }

    /// Load battery save data (SameBoy's `.sav` format, which is what Super Shuckie writes).
    pub fn load_sram(&mut self, sram: &[u8]) {
        self.gb.load_sram(sram);
    }

    /// Load a SameBoy save state (a Super Shuckie `.save_state` file).
    pub fn load_state(&mut self, state: &[u8]) -> Result<()> {
        let model = safeboy::model_for_save_state(state)
            .map_err(|_| anyhow::anyhow!("not a SameBoy save state (or one from an incompatible SameBoy version)"))?;
        if model != MODEL {
            bail!("save state is for {model:?}, but Super Shuckie runs Game Boy Color games as {MODEL:?}");
        }
        self.gb.load_save_state(state).map_err(|_| anyhow::anyhow!("SameBoy refused to load the save state"))?;
        Ok(())
    }

    /// Load a state without the model check (for snapshots this process made itself).
    pub fn restore(&mut self, state: &[u8]) {
        self.gb.load_save_state(state).expect("restoring a snapshot taken by this emulator");
    }

    pub fn save_state(&self) -> Vec<u8> {
        self.gb.create_save_state()
    }

    /// Hold `buttons` and run until the next vblank.
    pub fn run_frame(&mut self, buttons: Buttons) {
        self.set_buttons(buttons);
        self.gb.run_frame();
    }

    pub fn set_buttons(&mut self, buttons: Buttons) {
        if buttons != self.buttons {
            self.gb.set_input_button_mask(buttons.0);
            self.buttons = buttons;
        }
    }

    /// Frames emulated since this emulator was created (counted on vblank).
    pub fn frames(&self) -> u64 {
        self.shared.frames.load(Ordering::Relaxed)
    }

    /// Run one instruction (SameBoy's smallest unit of work). Returns true if a vblank happened.
    pub fn step(&mut self) -> bool {
        self.shared.vblank.store(false, Ordering::Relaxed);
        self.gb.run();
        self.shared.vblank.load(Ordering::Relaxed)
    }

    /// Step instruction by instruction until `pred` holds, holding the current buttons, for at
    /// most `max_frames` frames. Returns false if the budget ran out first.
    pub fn run_until(&mut self, max_frames: u64, mut pred: impl FnMut(&Emulator) -> bool) -> bool {
        let budget = max_frames * TICKS_PER_FRAME;
        let mut ticks = 0u64;
        while ticks < budget {
            if pred(self) {
                return true;
            }
            self.shared.vblank.store(false, Ordering::Relaxed);
            ticks += self.gb.run() as u64;
        }
        pred(self)
    }

    pub fn registers(&self) -> Registers {
        let r = self.gb.get_registers();
        Registers { af: r.af, bc: r.bc, de: r.de, hl: r.hl, sp: r.sp, pc: r.pc }
    }

    /// The whole cartridge ROM.
    pub fn rom(&self) -> &[u8] {
        self.gb.direct_access(DirectAccessRegion::ROM).data
    }

    /// All 32 KiB of work RAM (eight 4 KiB banks; bank 0 first).
    pub fn wram(&self) -> &[u8] {
        self.gb.direct_access(DirectAccessRegion::RAM).data
    }

    /// High RAM, `FF80-FFFE`.
    pub fn hram(&self) -> &[u8] {
        self.gb.direct_access(DirectAccessRegion::HRAM).data
    }

    /// I/O registers, `FF00-FF7F`.
    pub fn io(&self) -> &[u8] {
        self.gb.direct_access(DirectAccessRegion::IO).data
    }

    /// A view for many reads in a row.
    pub fn view(&self) -> MemView<'_> {
        MemView { rom: self.rom(), wram: self.wram(), hram: self.hram(), io: self.io() }
    }

    /// Copy all of RAM.
    pub fn ram_copy(&self) -> RamCopy {
        let r = self.registers();
        RamCopy {
            wram: self.wram().to_vec(),
            hram: self.hram().to_vec(),
            io: self.io().to_vec(),
            pc: r.pc,
            regs: [r.af, r.bc, r.de, r.hl, r.sp],
        }
    }

    /// Write bytes at a (bank, address) in WRAM or HRAM.
    pub fn write(&mut self, bank: u8, addr: u16, bytes: &[u8]) {
        for (i, &b) in bytes.iter().enumerate() {
            let a = addr.wrapping_add(i as u16);
            match a {
                0xC000..=0xCFFF => {
                    self.gb.direct_access_mut(DirectAccessRegion::RAM).data[a as usize - 0xC000] = b
                }
                0xD000..=0xDFFF => {
                    self.gb.direct_access_mut(DirectAccessRegion::RAM).data
                        [bank.max(1) as usize * 0x1000 + (a as usize - 0xD000)] = b
                }
                0xFF80..=0xFFFE => self.gb.direct_access_mut(DirectAccessRegion::HRAM).data[a as usize - 0xFF80] = b,
                _ => panic!("write to {a:04X} is not supported"),
            }
        }
    }

    /// Patch the in-memory copy of the ROM (never the file).
    pub fn patch_rom(&mut self, offset: usize, bytes: &[u8]) {
        self.gb.direct_access_mut(DirectAccessRegion::ROM).data[offset..offset + bytes.len()].copy_from_slice(bytes);
    }

    pub fn set_rendering(&mut self, on: bool) {
        self.rendering = on;
        self.gb.set_rendering_enabled(on);
    }

    /// The last rendered frame (160x144 ARGB), when rendering is on.
    pub fn frame_pixels(&self) -> &[u32] {
        self.gb.get_pixel_buffer_pixels()
    }

    pub fn frame_dimensions(&self) -> (u16, u16) {
        self.gb.get_pixel_buffer_dimensions()
    }
}

impl Mem for Emulator {
    fn read(&self, bank: u8, addr: u16) -> u8 {
        self.view().read(bank, addr)
    }

    fn read_bytes(&self, bank: u8, addr: u16, len: usize) -> Vec<u8> {
        let v = self.view();
        (0..len).map(|i| v.read(bank, addr.wrapping_add(i as u16))).collect()
    }
}

/// Read a file with a helpful error.
pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Vec<u8>> {
    let path = path.as_ref();
    std::fs::read(path).with_context(|| format!("reading {}", path.display()))
}
