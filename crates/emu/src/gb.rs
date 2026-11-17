//! A thin wrapper over SameBoy (through the `safeboy` crate Super Shuckie vendors), constructed the
//! way Super Shuckie constructs its Game Boy cores, so its `.save_state` files load as they are.

use crate::{Buttons, Machine};
use anyhow::{Result, bail};
pub use safeboy::Model;
use safeboy::{
    BorderMode, DirectAccessRegion, Gameboy, GameboyCallbacks, RtcMode, RunnableInstanceFunctions,
    RunningGameboy, TurboMode, VBlankType,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// The model Super Shuckie emulates Game Boy Color games with (and every Game Boy game with its
/// "always Game Boy Color" setting, which is how this PC is set up).
pub const MODEL: Model = Model::Cgb0;

/// The boot ROM Super Shuckie uses for Game Boy Color games.
pub const DEFAULT_BOOT_ROM_PATH: &str = "A:/Programs/supershuckie/bootrom/cgb/cgb_boot/cgb_boot_fast.bin";

/// The boot ROM Super Shuckie uses when it runs a game as a Game Boy or Super Game Boy 2.
pub const DMG_BOOT_ROM_PATH: &str = "A:/Programs/supershuckie/bootrom/dmg/dmg.bin";

/// Copies of both, built into the program for a PC without Super Shuckie's checkout: SameBoy's
/// fast CGB boot ROM (MIT) and Super Shuckie's own DMG stub (GPL-3.0).
pub const DEFAULT_BOOT_ROM: &[u8] = include_bytes!("A:/Programs/supershuckie/bootrom/cgb/cgb_boot/cgb_boot_fast.bin");
pub const DMG_BOOT_ROM: &[u8] = include_bytes!("A:/Programs/supershuckie/bootrom/dmg/dmg.bin");

/// The models Super Shuckie creates Game Boy cores with.
pub const SUPPORTED_MODELS: [Model; 3] = [Model::Cgb0, Model::DmgB, Model::Sgb2];

/// The boot ROM Super Shuckie pairs with `model`.
pub fn boot_rom_path_for(model: Model) -> &'static str {
    match model {
        Model::DmgB | Model::Sgb2 => DMG_BOOT_ROM_PATH,
        _ => DEFAULT_BOOT_ROM_PATH,
    }
}

/// The model a SameBoy save state was made with, or an error if it is not one.
pub fn state_model(state: &[u8]) -> Result<Model> {
    let model = safeboy::model_for_save_state(state)
        .map_err(|_| anyhow::anyhow!("not a SameBoy save state (or one from an incompatible SameBoy version)"))?;
    if !SUPPORTED_MODELS.contains(&model) {
        bail!("the save state is for {model:?}, a model Super Shuckie never uses");
    }
    Ok(model)
}

/// The ROM title and global checksum a SameBoy save state records (its BESS `INFO` block), when it
/// has one: enough to tell which game it belongs to.
pub fn state_rom_info(state: &[u8]) -> Option<([u8; 16], u16)> {
    // BESS footer: the blocks, then a u32 offset to the first block, then "BESS".
    if state.len() < 8 || &state[state.len() - 4..] != b"BESS" {
        return None;
    }
    let first = u32::from_le_bytes(state[state.len() - 8..state.len() - 4].try_into().ok()?) as usize;
    let mut at = first;
    while at + 8 <= state.len() - 8 {
        let id = &state[at..at + 4];
        let len = u32::from_le_bytes(state[at + 4..at + 8].try_into().ok()?) as usize;
        let body = state.get(at + 8..at + 8 + len)?;
        if id == b"INFO" && len >= 18 {
            let mut title = [0u8; 16];
            title.copy_from_slice(&body[..16]);
            return Some((title, u16::from_le_bytes([body[16], body[17]])));
        }
        if id == b"END " {
            break;
        }
        at += 8 + len;
    }
    None
}

/// The SameBoy core version, as Super Shuckie writes it into its replay files.
pub const CORE_VERSION: &str = safeboy::GB_VERSION;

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
    /// Inclusive start and exclusive end of the code range.
    pub pc_start: u16,
    pub pc_end: u16,
    /// For a range in switchable ROM (`4000-7FFF`): the bank it is in, and the HRAM offset of the
    /// game's current-ROM-bank variable.
    pub bank: Option<(u8, usize)>,
}

/// Stop-and-copy points: when the CPU is about to execute `addr` with ROM bank `bank` mapped
/// (bank is ignored below `4000`), RAM is copied for the host to inspect afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakpoint {
    pub bank: u8,
    pub addr: u16,
}

/// Makes the game's `Random` return values from a host stream instead of the divider: the
/// "parity" RNG mode, which a native battle engine drawing from the same stream can follow call
/// for call. When the CPU reaches `ret` (the routine's last instruction, in ROM bank 0), A and the
/// two RNG bytes are replaced with the next [`parity_draw`].
#[derive(Clone, Debug)]
pub struct RandomOverride {
    pub ret: u16,
    /// HRAM offsets of `hRandomAdd` and `hRandomSub`.
    pub hram_add: usize,
    pub hram_sub: usize,
    /// Keep a [`RandomCall`] for every call (for `native-check`).
    pub log: bool,
}

/// How a game's `Random` differs from Crystal's, for [`RandomOverride`] (set with
/// [`Emulator::set_random_options`]; the default is Crystal's).
#[derive(Clone, Debug, Default)]
pub struct RandomOptions {
    /// `Random` returns `hRandomAdd` in A (Generation 1), not `hRandomSub`: the stream's value
    /// (the first byte of [`parity_draw`]) then goes in `hRandomAdd`, and the second byte in
    /// `hRandomSub`.
    pub returns_add: bool,
    /// Return addresses (in ROM bank 0) of calls to leave alone: they draw nothing from the
    /// stream and are not logged (Generation 1's VBlank calls `Random` every frame).
    pub skip_callers: Vec<u16>,
    /// Pass the value `Random` returns (the first byte) through this, with the second byte:
    /// test streams that favour boundary values (a native engine applies the same map).
    pub roll_map: Option<fn(u8, u8) -> u8>,
}

/// One call of the game's `Random` in parity mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RandomCall {
    /// Where it returns to, and the ROM bank mapped then: the caller.
    pub caller: u16,
    pub bank: u8,
    /// The two words below the return address on the stack (a wrapper's saved bank and its own
    /// caller, as for Crystal's `BattleRandom`).
    pub deeper: [u16; 2],
    pub value: u8,
    /// Frames emulated before the call.
    pub frame: u64,
}

/// The next value of the parity stream: (`hRandomSub`, which `Random` returns in A,
/// `hRandomAdd`). The stream is SplitMix64 from the run's seed.
pub fn parity_draw(state: &mut u64) -> (u8, u8) {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 56) as u8, (z >> 48) as u8)
}

/// Instructions executed, by ROM offset (`0000-3FFF` as is, `4000-7FFF` by the bank mapped then),
/// and after the ROM, `8000-FFFF` (code run from RAM).
pub type Profile = Vec<u32>;

/// Size of a [`Profile`] for a ROM of `rom_len` bytes.
pub fn profile_len(rom_len: usize) -> usize {
    rom_len.max(0x8000) + 0x8000
}

struct Shared {
    frames: AtomicU64,
    vblank: AtomicBool,
    rng_state: AtomicU64,
    div_overrides: AtomicU64,
    hits: std::sync::Mutex<Vec<(usize, RamCopy)>>,
    random_calls: std::sync::Mutex<Vec<RandomCall>>,
    /// Times the CPU has reached the [`Emulator::set_pc_counter`] instruction.
    pc_count: AtomicU64,
}

struct Callbacks {
    shared: Arc<Shared>,
    div_override: Option<DivOverride>,
    random_override: Option<RandomOverride>,
    breakpoints: Vec<Breakpoint>,
    pc_counter: Option<Breakpoint>,
    profile: Option<Arc<std::sync::Mutex<Profile>>>,
    /// HRAM offset of the game's current-ROM-bank variable.
    rom_bank_hram: usize,
    random_options: RandomOptions,
}

impl GameboyCallbacks for Callbacks {
    fn vblank(&mut self, _instance: &mut RunningGameboy, _vblank_type: VBlankType) {
        self.shared.frames.fetch_add(1, Ordering::Relaxed);
        self.shared.vblank.store(true, Ordering::Relaxed);
    }

    fn executing_instruction(&mut self, instance: &mut RunningGameboy, address: u16, _opcode: u8) {
        if let Some(p) = &self.profile {
            let i = match address {
                0x0000..=0x3FFF => address as usize,
                0x4000..=0x7FFF => {
                    let bank = instance.direct_access(DirectAccessRegion::HRAM).data.get(self.rom_bank_hram).copied().unwrap_or(1);
                    bank as usize * 0x4000 + (address as usize - 0x4000)
                }
                _ => usize::MAX,
            };
            let mut p = p.lock().unwrap();
            let len = p.len();
            let i = if i == usize::MAX { len - 0x8000 + (address as usize - 0x8000) } else { i };
            if let Some(c) = p.get_mut(i) {
                *c += 1;
            }
        }
        if let Some(ro) = &self.random_override
            && address == ro.ret
        {
            let mut r = instance.get_registers();
            // The return address is on top of the stack (in WRAM bank 0 for Crystal, in
            // `D000-DFFF`, bank 1, for Generation 1).
            let sp = r.sp as usize;
            let ram = instance.direct_access(DirectAccessRegion::RAM).data;
            let word = |at: usize| match at {
                0xC000..=0xDFFE => u16::from_le_bytes([ram[at - 0xC000], ram[at - 0xC000 + 1]]),
                _ => 0,
            };
            let caller = word(sp);
            let deeper = [word(sp + 2), word(sp + 4)];
            if !self.random_options.skip_callers.contains(&caller) {
                let mut state = self.shared.rng_state.load(Ordering::Relaxed);
                let (mut first, second) = parity_draw(&mut state);
                if let Some(f) = self.random_options.roll_map {
                    first = f(first, second);
                }
                self.shared.rng_state.store(state, Ordering::Relaxed);
                r.af = (first as u16) << 8 | (r.af & 0xff);
                instance.set_registers(&r);
                let hram = instance.direct_access_mut(DirectAccessRegion::HRAM).data;
                let bank = hram.get(self.rom_bank_hram).copied().unwrap_or(0);
                let (add, sub) = if self.random_options.returns_add { (first, second) } else { (second, first) };
                hram[ro.hram_add] = add;
                hram[ro.hram_sub] = sub;
                self.shared.div_overrides.fetch_add(1, Ordering::Relaxed);
                if ro.log {
                    let call = RandomCall { caller, bank, deeper, value: first, frame: self.shared.frames.load(Ordering::Relaxed) };
                    self.shared.random_calls.lock().unwrap().push(call);
                }
            }
        }
        if let Some(pc) = &self.pc_counter
            && pc.addr == address
            && (address < 0x4000
                || instance.direct_access(DirectAccessRegion::HRAM).data.get(self.rom_bank_hram).copied() == Some(pc.bank))
        {
            self.shared.pc_count.fetch_add(1, Ordering::Relaxed);
        }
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
        if let Some((bank, hram_offset)) = range.bank
            && pc >= 0x4000
            && instance.direct_access(DirectAccessRegion::HRAM).data.get(hram_offset).copied() != Some(bank)
        {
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

/// One emulated Game Boy (Color).
pub struct Emulator {
    gb: Gameboy,
    model: Model,
    shared: Arc<Shared>,
    buttons: Buttons,
    rendering: bool,
    div_override: Option<DivOverride>,
    random_override: Option<RandomOverride>,
    random_options: RandomOptions,
    breakpoints: Vec<Breakpoint>,
    pc_counter: Option<Breakpoint>,
    profile: Option<Arc<std::sync::Mutex<Profile>>>,
    rom_bank_hram: usize,
}

/// Per-frame tick budget used when stepping instruction by instruction (a little over one frame
/// in 8 MiHz ticks, so a lost vblank cannot hang the caller).
const TICKS_PER_FRAME: u64 = 70224 * 2;

/// The value Super Shuckie seeds SameBoy's random generator with right before every hard reset
/// (`RESET_RANDOM_SEED` in `supershuckie-core/src/emulator/game_boy_color.rs`), so a reset fills
/// RAM with the same garbage live, in a replay's `ResetConsole`, and here.
pub const RESET_RANDOM_SEED: u64 = 0x5375_7065_7253_6875;

/// SameBoy keeps one random generator for the whole process, and creating or resetting a console
/// draws from it. Seeding and drawing must not interleave between threads.
static SAMEBOY_RANDOM: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl Emulator {
    /// A fresh emulator with `rom` inserted, configured like Super Shuckie's Game Boy Color core.
    pub fn new(rom: &[u8], boot_rom: &[u8]) -> Emulator {
        Self::with_model(rom, boot_rom, MODEL)
    }

    /// [`Emulator::with_model`] with the power-on RAM filled from [`RESET_RANDOM_SEED`], so every
    /// console switched on this way starts identically whatever other threads are doing (plain
    /// construction draws from whatever state the process-wide generator is in).
    pub fn power_on(rom: &[u8], boot_rom: &[u8], model: Model) -> Emulator {
        let _random = SAMEBOY_RANDOM.lock().unwrap_or_else(|e| e.into_inner());
        safeboy::seed_random(RESET_RANDOM_SEED);
        Self::with_model(rom, boot_rom, model)
    }

    /// Turn the console off and on as Super Shuckie's hard reset does (and as its replays'
    /// `ResetConsole` packet is played back).
    pub fn hard_reset(&mut self) {
        let _random = SAMEBOY_RANDOM.lock().unwrap_or_else(|e| e.into_inner());
        safeboy::seed_random(RESET_RANDOM_SEED);
        self.gb.reset();
    }

    /// A fresh emulator of `model` (give it the boot ROM Super Shuckie pairs with that model, see
    /// [`boot_rom_path_for`]), configured like Super Shuckie's Game Boy cores.
    pub fn with_model(rom: &[u8], boot_rom: &[u8], model: Model) -> Emulator {
        let mut gb = Gameboy::new(model);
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
            random_calls: std::sync::Mutex::new(Vec::new()),
            pc_count: AtomicU64::new(0),
        });
        let mut emu = Emulator {
            gb,
            model,
            shared,
            buttons: Buttons::NONE,
            rendering: false,
            div_override: None,
            random_override: None,
            random_options: RandomOptions::default(),
            breakpoints: Vec::new(),
            pc_counter: None,
            profile: None,
            rom_bank_hram: 0x1d,
        };
        emu.install_callbacks();
        emu
    }

    fn install_callbacks(&mut self) {
        let callbacks = Callbacks {
            shared: self.shared.clone(),
            div_override: self.div_override.clone(),
            random_override: self.random_override.clone(),
            breakpoints: self.breakpoints.clone(),
            pc_counter: self.pc_counter.clone(),
            profile: self.profile.clone(),
            rom_bank_hram: self.rom_bank_hram,
            random_options: self.random_options.clone(),
        };
        self.gb.set_callbacks(Some(Box::new(callbacks)));
        let any = self.div_override.is_some() || self.random_override.is_some() || !self.breakpoints.is_empty() || self.pc_counter.is_some() || self.profile.is_some();
        self.gb.set_memory_callbacks_enabled(any);
    }

    /// Turn the "parity" RNG mode on (see [`RandomOverride`]) or off. Seed it with
    /// [`Emulator::seed_div_override`] (the two modes share the host PRNG state).
    pub fn set_random_override(&mut self, random_override: Option<RandomOverride>) {
        self.random_override = random_override;
        self.install_callbacks();
    }

    /// The HRAM offset of the game's current-ROM-bank variable, which breakpoints, the PC counter
    /// and the `Random` log read (Crystal's by default).
    pub fn set_rom_bank_hram(&mut self, rom_bank_hram: usize) {
        self.rom_bank_hram = rom_bank_hram;
        self.install_callbacks();
    }

    /// How this game's `Random` differs from Crystal's (see [`RandomOptions`]).
    pub fn set_random_options(&mut self, options: RandomOptions) {
        self.random_options = options;
        self.install_callbacks();
    }

    /// The `Random` calls logged since the last call (parity mode with `log`).
    pub fn take_random_calls(&mut self) -> Vec<RandomCall> {
        std::mem::take(&mut *self.shared.random_calls.lock().unwrap())
    }

    /// Count instructions by address from now on (`None` stops counting). `rom_bank_hram` is
    /// the HRAM offset of the game's current-ROM-bank variable.
    pub fn set_profile(&mut self, profile: Option<Arc<std::sync::Mutex<Profile>>>, rom_bank_hram: usize) {
        self.profile = profile;
        self.rom_bank_hram = rom_bank_hram;
        self.install_callbacks();
    }

    /// Set the breakpoints (empty turns them off). `rom_bank_hram` is the HRAM offset of the
    /// game's current-ROM-bank variable.
    pub fn set_breakpoints(&mut self, breakpoints: Vec<Breakpoint>, rom_bank_hram: usize) {
        self.breakpoints = breakpoints;
        self.rom_bank_hram = rom_bank_hram;
        self.install_callbacks();
    }

    /// Count, on the host, every time the CPU reaches one instruction (`None` stops counting):
    /// for example a game's turn loop, in a build that keeps no turn counter in RAM. Nothing in
    /// the game changes (no ROM patch, no cycles), but the count is not part of a save state.
    /// `rom_bank_hram` is the HRAM offset of the game's current-ROM-bank variable.
    pub fn set_pc_counter(&mut self, at: Option<Breakpoint>, rom_bank_hram: usize) {
        self.pc_counter = at;
        self.rom_bank_hram = rom_bank_hram;
        self.install_callbacks();
    }

    /// How many times the [`Emulator::set_pc_counter`] instruction has run.
    pub fn pc_count(&self) -> u64 {
        self.shared.pc_count.load(Ordering::Relaxed)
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

    /// The battery save data as it stands (the cartridge RAM, then the clock where there is one).
    pub fn sram(&self) -> Vec<u8> {
        self.gb.save_sram()
    }

    pub fn model(&self) -> Model {
        self.model
    }

    /// Load a SameBoy save state (a Super Shuckie `.save_state` file).
    pub fn load_state(&mut self, state: &[u8]) -> Result<()> {
        let model = state_model(state)?;
        if model != self.model {
            bail!("the save state is for {model:?}, but this emulator is a {:?}", self.model);
        }
        self.gb.load_save_state(state).map_err(|_| anyhow::anyhow!("SameBoy refused to load the save state"))?;
        Ok(())
    }

    /// Load a state without the model check (for snapshots this process made itself).
    pub fn restore(&mut self, state: &[u8]) {
        self.gb.load_save_state(state).expect("restoring a snapshot taken by this emulator");
    }

    /// The internal 16-bit divider (what `rDIV` shows the top byte of).
    pub fn div_counter(&self) -> Option<u16> {
        let state = self.save_state();
        let off = div_counter_offset(self, &state)?;
        Some(u16::from_le_bytes([state[off], state[off + 1]]))
    }

    /// Set the internal 16-bit divider, as if the machine had been running for a different number
    /// of cycles. Only the timing of `rDIV` (and of what it clocks: the timer and the APU's frame
    /// sequencer) changes. Returns false if the divider could not be found in the save state.
    pub fn set_div_counter(&mut self, value: u16) -> bool {
        let mut state = self.save_state();
        let Some(off) = div_counter_offset(self, &state) else { return false };
        state[off..off + 2].copy_from_slice(&value.to_le_bytes());
        self.restore(&state);
        true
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
            self.gb.set_input_button_mask(buttons.0 as u8);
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

    /// Write bytes where Super Shuckie's RAM tools can (its replays' `WriteMemory`), at the
    /// addresses they use: VRAM at 0x8000, the first 8 KiB of WRAM at 0xC000 (banks 0 and 1 as
    /// stored, whatever bank is switched in) and the rest from 0x10000, OAM at 0xFE00, HRAM at 0xFF80
    /// and cartridge RAM from 0x20000. The I/O registers are read-only there too.
    pub fn write_any(&mut self, addr: u32, bytes: &[u8]) -> Result<()> {
        let (region, offset) = match addr {
            0x8000..=0x9FFF => (DirectAccessRegion::VRAM, addr - 0x8000),
            0xC000..=0xDFFF => (DirectAccessRegion::RAM, addr - 0xC000),
            0xFE00..=0xFE9F => (DirectAccessRegion::OAM, addr - 0xFE00),
            0xFF80..=0xFFFE => (DirectAccessRegion::HRAM, addr - 0xFF80),
            0x10000..=0x1FFFF => (DirectAccessRegion::RAM, addr - 0x10000 + 0x2000),
            0x20000..=0x11FFFF => (DirectAccessRegion::CartRAM, addr - 0x20000),
            _ => bail!("cannot write to {addr:X}"),
        };
        let data = self.gb.direct_access_mut(region).data;
        match data.get_mut(offset as usize..offset as usize + bytes.len()) {
            Some(d) => d.copy_from_slice(bytes),
            None => bail!("write past the end of a memory region at {addr:X}"),
        }
        Ok(())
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

/// Where SameBoy's save state keeps `div_counter`, found once per process: the one 16-bit field
/// that advances by one frame's worth of cycles (70224, or twice that in double speed, modulo
/// 65536, give or take the instruction a frame ends in) on each of several consecutive frames,
/// and by twice that over two. The search runs on a copy of `emu`'s state, so `emu` is left as it
/// was.
fn div_counter_offset(emu: &Emulator, state: &[u8]) -> Option<usize> {
    static OFFSET: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *OFFSET.get_or_init(|| {
        let mut probe = Emulator::with_model(emu.rom(), &[], emu.model);
        probe.gb.load_save_state(state).ok()?;
        // The state may be mid-frame: finish that frame before comparing whole ones.
        probe.run_frame(Buttons::NONE);
        let mut states = vec![probe.save_state()];
        for _ in 0..4 {
            probe.run_frame(Buttons::NONE);
            states.push(probe.save_state());
        }
        let len = states[0].len();
        if states.iter().any(|s| s.len() != len) {
            return None;
        }
        let word = |s: &[u8], i: usize| u16::from_le_bytes([s[i], s[i + 1]]);
        let near = |d: u16, step: u32| (d as i32 - (step % 65536) as i32).abs() <= 24;
        // Single speed first: SameBoy also keeps a counter in 8 MHz units, which steps like the
        // divider does in double speed.
        let double = probe.gb.is_cgb_in_cgb_mode() && probe.io()[0x4d] & 0x80 != 0;
        let step = if double { 2 * 70224u32 } else { 70224 };
        let found: Vec<usize> = (0..len - 1)
            .filter(|&i| states.windows(2).all(|w| near(word(&w[1], i).wrapping_sub(word(&w[0], i)), step)))
            .collect();
        found.first().copied()
    })
}

impl Machine for Emulator {
    fn run_frame(&mut self, buttons: Buttons) {
        Emulator::run_frame(self, buttons)
    }

    fn frames(&self) -> u64 {
        Emulator::frames(self)
    }

    fn save_state(&self) -> Vec<u8> {
        Emulator::save_state(self)
    }

    fn restore(&mut self, state: &[u8]) {
        Emulator::restore(self, state)
    }

    fn set_rendering(&mut self, on: bool) {
        Emulator::set_rendering(self, on)
    }

    fn frame_pixels(&self) -> &[u32] {
        Emulator::frame_pixels(self)
    }

    fn frame_dimensions(&self) -> (u16, u16) {
        Emulator::frame_dimensions(self)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn host_rng(&self) -> Option<u64> {
        (self.random_override.is_some() || self.div_override.is_some()).then(|| self.shared.rng_state.load(Ordering::Relaxed))
    }

    fn set_host_rng(&mut self, state: u64) {
        self.shared.rng_state.store(state, Ordering::Relaxed);
    }
}
