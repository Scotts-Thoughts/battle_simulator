//! Everything loaded once per job and shared by all worker threads.

use anyhow::{Context, Result};
use crystal::damage::KnownIds;
use crystal::{Addrs, RomData, Symbols};
use emu::Emulator;
use std::path::{Path, PathBuf};

/// Default locations on this machine (overridable on the command line).
pub const DEFAULT_ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";
pub const DEFAULT_SYM: &str = "A:/Cygwin/home/scott/stp-pokecrystal/pokecrystal.sym";

#[derive(Clone, Debug)]
pub struct GamePaths {
    pub rom: PathBuf,
    pub sym: PathBuf,
    pub boot_rom: PathBuf,
}

impl Default for GamePaths {
    fn default() -> Self {
        GamePaths { rom: DEFAULT_ROM.into(), sym: DEFAULT_SYM.into(), boot_rom: emu::DEFAULT_BOOT_ROM_PATH.into() }
    }
}

pub struct Game {
    pub rom: Vec<u8>,
    pub boot_rom: Vec<u8>,
    pub syms: Symbols,
    pub addrs: Addrs,
    pub data: RomData,
    pub ids: KnownIds,
}

impl Game {
    pub fn load(paths: &GamePaths) -> Result<Game> {
        let rom = emu::read_file(&paths.rom).context("loading the ROM")?;
        let boot_rom = emu::read_file(&paths.boot_rom).context("loading the Game Boy Color boot ROM")?;
        let syms = Symbols::load(&paths.sym)?;
        let addrs = Addrs::resolve(&syms).with_context(|| format!("{} is missing a symbol the simulator needs", paths.sym.display()))?;
        let data = RomData::load(&rom, &syms)?;
        let ids = KnownIds::resolve(&data);
        Ok(Game { rom, boot_rom, syms, addrs, data, ids })
    }

    pub fn emulator(&self) -> Emulator {
        Emulator::new(&self.rom, &self.boot_rom)
    }

    /// The game's `Random` routine, for the "ideal" RNG mode.
    pub fn random_range(&self) -> emu::DivOverride {
        emu::DivOverride { pc_start: self.addrs.Random.addr, pc_end: self.addrs.Random_end.addr }
    }
}

pub fn read_state(path: &Path) -> Result<Vec<u8>> {
    emu::read_file(path)
}
