//! The game under test: which one it is, where its ROM and symbols are, and its backend. Loaded once
//! per job and shared by all worker threads.

use crate::backend::{Backend, Dex, MachineKind};
use anyhow::{Context, Result, anyhow, bail};
use emu::Machine;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The games the simulator knows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameKind {
    Red,
    Blue,
    Yellow,
    Crystal,
    Emerald,
    FireRed,
    Platinum,
    HeartGold,
    SoulSilver,
}

impl GameKind {
    pub const ALL: [GameKind; 9] = [
        GameKind::Red,
        GameKind::Blue,
        GameKind::Yellow,
        GameKind::Crystal,
        GameKind::Emerald,
        GameKind::FireRed,
        GameKind::Platinum,
        GameKind::HeartGold,
        GameKind::SoulSilver,
    ];

    pub fn generation(self) -> u8 {
        match self {
            GameKind::Red | GameKind::Blue | GameKind::Yellow => 1,
            GameKind::Crystal => 2,
            GameKind::Emerald | GameKind::FireRed => 3,
            GameKind::Platinum | GameKind::HeartGold | GameKind::SoulSilver => 4,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            GameKind::Red => "Pokémon Red",
            GameKind::Blue => "Pokémon Blue",
            GameKind::Yellow => "Pokémon Yellow",
            GameKind::Crystal => "Pokémon Crystal",
            GameKind::Emerald => "Pokémon Emerald",
            GameKind::FireRed => "Pokémon FireRed",
            GameKind::Platinum => "Pokémon Platinum",
            GameKind::HeartGold => "Pokémon HeartGold",
            GameKind::SoulSilver => "Pokémon SoulSilver",
        }
    }

    /// Short lowercase name, as `--game` takes it.
    pub fn id(self) -> &'static str {
        match self {
            GameKind::Red => "red",
            GameKind::Blue => "blue",
            GameKind::Yellow => "yellow",
            GameKind::Crystal => "crystal",
            GameKind::Emerald => "emerald",
            GameKind::FireRed => "firered",
            GameKind::Platinum => "platinum",
            GameKind::HeartGold => "heartgold",
            GameKind::SoulSilver => "soulsilver",
        }
    }

    pub fn parse(s: &str) -> Option<GameKind> {
        let norm = |s: &str| -> String {
            s.chars().filter(|c| c.is_alphanumeric()).map(|c| if c == 'é' || c == 'É' { 'e' } else { c.to_ascii_lowercase() }).collect()
        };
        let s = norm(s);
        GameKind::ALL.into_iter().find(|g| g.id() == s || norm(g.title()) == s || norm(g.title()).strip_prefix("pokemon") == Some(&s))
    }

    pub fn is_gba(self) -> bool {
        self.generation() == 3
    }

    pub fn is_nds(self) -> bool {
        self.generation() == 4
    }

    /// A Nintendo DS game by its 4-character game code (`CPUE`).
    fn of_nds_code(code: &str) -> Option<GameKind> {
        match code.get(..3)? {
            "CPU" => Some(GameKind::Platinum),
            "IPK" => Some(GameKind::HeartGold),
            "IPG" => Some(GameKind::SoulSilver),
            _ => None,
        }
    }

    /// Which game a ROM is, from its cartridge header.
    pub fn of_rom(rom: &[u8]) -> Option<GameKind> {
        // Nintendo DS header: the logo's CRC16 (0xCF56) at 0x15C, the game code at 0x0C.
        if rom.len() >= 0x200 && rom[0x15C..0x15E] == [0x56, 0xCF] {
            return Self::of_nds_code(&String::from_utf8_lossy(&rom[0x0C..0x10]));
        }
        if rom.len() >= 0xB0 && rom.get(0xB2) == Some(&0x96) {
            // Game Boy Advance header: title at A0, game code at AC.
            return match &rom[0xAC..0xAF] {
                b"BPE" => Some(GameKind::Emerald),
                b"BPR" => Some(GameKind::FireRed),
                _ => None,
            };
        }
        Self::of_gb_title(rom.get(0x134..0x144)?)
    }

    fn of_gb_title(title: &[u8]) -> Option<GameKind> {
        let t: String = title.iter().take_while(|&&c| c != 0 && c < 0x80).map(|&c| c as char).collect();
        Some(match t.trim() {
            "POKEMON RED" => GameKind::Red,
            "POKEMON BLUE" => GameKind::Blue,
            "POKEMON YELLOW" => GameKind::Yellow,
            t if t.starts_with("PM_CRYSTAL") => GameKind::Crystal,
            _ => return None,
        })
    }

    /// Which game a save state belongs to, from the state's own record of its ROM (SameBoy's
    /// `INFO` block, mGBA's header).
    pub fn of_state(state: &[u8]) -> Option<GameKind> {
        if let Some(info) = emu::nds::state_info(state) {
            return Self::of_nds_code(&info.code);
        }
        if let Some(info) = emu::gba::state_info(state) {
            return match info.code.get(..3) {
                Some("BPE") => Some(GameKind::Emerald),
                Some("BPR") => Some(GameKind::FireRed),
                _ => None,
            };
        }
        let (title, _) = emu::state_rom_info(state)?;
        Self::of_gb_title(&title)
    }
}

/// A ROM whose symbols ship with the simulator (in `syms/`).
pub struct KnownRom {
    pub game: GameKind,
    pub version: &'static str,
    pub sha1: &'static str,
    /// The file name in [`ROMS_DIR`].
    pub file: &'static str,
    /// The symbol file in `syms/`.
    pub sym: &'static str,
}

/// The ROMs played on this PC, and the decomp builds that reproduce them byte for byte.
pub const KNOWN_ROMS: &[KnownRom] = &[
    // stp-pokered, branch 2026 (dfefb21): `make red blue`.
    KnownRom { game: GameKind::Red, version: "v2", sha1: "0be73e8ff3f270f0640ad0f1182e57d3bd9cf9e6", file: "1-Red v2.gbc", sym: "red-v2.sym" },
    KnownRom { game: GameKind::Blue, version: "v2", sha1: "183e43ce3405cc5c23a88998b486a11e32f41ba3", file: "1-Blue v2.gbc", sym: "blue-v2.sym" },
    // stp-pokered e2a265f, the release before.
    KnownRom { game: GameKind::Red, version: "v1.0.1", sha1: "be7e481efdfcb34d2c58c3e8fc844e59695ce792", file: "archives/1-Red v1.0.1.gb", sym: "red-v1.0.1.sym" },
    KnownRom { game: GameKind::Blue, version: "v1.0.1", sha1: "8796b92963c66ad71be1d6a7db2e68d5b6e47051", file: "archives/1-Blue v1.0.1.gb", sym: "blue-v1.0.1.sym" },
    // stp-pokeyellow 7f946233 (branch v2): `make yellow` with rgbds 0.7.0.
    KnownRom { game: GameKind::Yellow, version: "v2", sha1: "1c9838c4ac538dc283ecd955128e84c32004abc1", file: "1-Yellow v2.gbc", sym: "yellow-v2.sym" },
    // stp-pokeyellow 5908b44a: `make yellow`.
    KnownRom { game: GameKind::Yellow, version: "v1.0.1", sha1: "9687f73de590bfc90ca677238a6632ce9a63bdd8", file: "archives/1-Yellow v1.0.1.gbc", sym: "yellow-v1.0.1.sym" },
    // stp-pokecrystal 26e7e82ad.
    KnownRom { game: GameKind::Crystal, version: "v2.2.1", sha1: "57debaef0830775674faa7150522d28623c1cbb2", file: "2-Crystal v2.2.1.gbc", sym: "crystal-v2.2.1.sym" },
    // stp-pokecrystal e4a21dd88 and fbc0b493d, the releases before. fbc0b493d's scan_includes
    // crashes, so its graphics have to be made by name before `make`.
    KnownRom { game: GameKind::Crystal, version: "v2.2.0", sha1: "bce3729e25237097404671c9570334c9674b1f97", file: "2026 desktop backups/Crystal-2026 v2.2.0.gbc", sym: "crystal-v2.2.0.sym" },
    KnownRom { game: GameKind::Crystal, version: "v2.0.0", sha1: "7a44f19b4d74668c40e438d812f90f5d1cb3f38a", file: "2026 desktop backups/Crystal-2026 v2.0.0.gbc", sym: "crystal-v2.0.0.sym" },
    // stp-pokeemerald d965f82a1 (agbcc build); symbols: `readelf -sW pokeemerald.elf` through
    // `syms/elf_syms.py` (likewise FireRed).
    KnownRom { game: GameKind::Emerald, version: "v1.6.0", sha1: "d0a6a4df592a43ab75215649bb5f2d693510d3be", file: "3-Emerald v1.6.0.gba", sym: "emerald-v1.6.0.syms" },
    // stp-pokefirered a57e77555.
    KnownRom { game: GameKind::FireRed, version: "v1.6.0", sha1: "f168cd06a2a5dd464b095f1d7eea2f0dd2a71b97", file: "3-FireRed v1.6.0.gba", sym: "firered-v1.6.0.syms" },
    // stp-pokeplatinum fe8acf6fe (the release embeds patch version 5; HEAD makes a different ROM);
    // symbols: `syms/nds_syms.py` on build/main.nef.xMAP (likewise HeartGold).
    KnownRom { game: GameKind::Platinum, version: "v6", sha1: "0f9af20791aaee73a7b70d3edc1ef12b74e99648", file: "4-Platinum v6.nds", sym: "platinum-v6.syms" },
    // stp-pokeheartgold 2026-05-30 build (build/heartgold.us/main.elf.xMAP).
    KnownRom { game: GameKind::HeartGold, version: "v6", sha1: "bcff2568156694db0b19b09d96ec286b66aee0c6", file: "4-HeartGold v6.nds", sym: "heartgold-v6.syms" },
    // stp-pokeheartgold db0b589, the release before (older replays): builds byte for byte.
    KnownRom { game: GameKind::HeartGold, version: "v5", sha1: "3305956a38f000f9ef1b2adbc24700387b248aa0", file: "2026 desktop backups/HeartGold-2026 v5.nds", sym: "heartgold-v5.syms" },
    // The original cartridges. SoulSilver: pret pokeheartgold's soulsilver.us build has the same
    // ARM9, ARM7, overlays and files (the ROM files differ outside them). Platinum (revision 0):
    // pret pokeplatinum builds revision 1, which differs only in overlay 94 (the GTS), so its
    // symbols hold for everything else.
    KnownRom { game: GameKind::SoulSilver, version: "original", sha1: "0959fe9e64dc749382460f1ccf90996f5ef4088d", file: "originals/4-SoulSilver.nds", sym: "soulsilver.syms" },
    KnownRom { game: GameKind::Platinum, version: "original", sha1: "c5072bf51a5ecc51ade99d3506c023f5bac3eeb3", file: "originals/4-Platinum.nds", sym: "platinum.syms" },
    // pret pokeemerald c925b8482 and pokefirered 037335f4c (`make firered_rev1`), byte for byte
    // the cartridges; symbols: `battlesim syms` on the .elf.
    KnownRom { game: GameKind::Emerald, version: "original", sha1: "f3ae088181bf583e55daf962a92bb46f4f1d07b7", file: "originals/3-Emerald.gba", sym: "emerald.syms" },
    KnownRom { game: GameKind::FireRed, version: "original", sha1: "dd5945db9b930750cb39d00c84da8571feebf417", file: "originals/3-FireRed.gba", sym: "firered.syms" },
    // pret pokered and pokeyellow (the builds of 2026-01-06), byte for byte the cartridges.
    KnownRom { game: GameKind::Red, version: "original", sha1: "ea9bcae617fdf159b045185467ae58b2e4a48b9a", file: "originals/1-Red.gb", sym: "red.sym" },
    KnownRom { game: GameKind::Blue, version: "original", sha1: "d7037c83e1ae5b39bde3c30787637ba1d4c48ce2", file: "originals/1-Blue.gb", sym: "blue.sym" },
    KnownRom { game: GameKind::Yellow, version: "original", sha1: "cc7d03262ebfaf2f06772c1a480c7d9d5f4a38e1", file: "originals/1-Yellow.gbc", sym: "yellow.sym" },
    // Crystal 1.0 (US), byte for byte pret pokecrystal c01409be5, which stp-pokecrystal forked
    // from; symbols: pret's `symbols` branch for that commit (7dc520118), labels as stp's.
    KnownRom { game: GameKind::Crystal, version: "original", sha1: "f4cd194bdee0d04ca4eac29e09b8e4e9d818c133", file: "originals/2-Crystal.gbc", sym: "crystal.sym" },
];

/// Where the ROMs are on this PC.
pub const ROMS_DIR: &str = "A:/Dropbox/stp-projects/programs/roms";

/// The defaults the tool used when it only knew Crystal.
pub const DEFAULT_ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";
pub const DEFAULT_SYM: &str = "A:/Cygwin/home/scott/stp-pokecrystal/pokecrystal.sym";

/// The directory with the shipped symbol files: `BATTLESIM_SYMS`, `syms` next to the program, the
/// source tree's, or (away from a checkout) the copies built into the program, unpacked under
/// %LOCALAPPDATA%\battlesim.
pub fn syms_dir() -> PathBuf {
    if let Ok(d) = std::env::var("BATTLESIM_SYMS") {
        return d.into();
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let d = dir.join("syms");
        if d.is_dir() {
            return d;
        }
    }
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../syms");
    if tree.is_dir() {
        return tree;
    }
    static UNPACKED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    UNPACKED
        .get_or_init(|| {
            let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")).map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
            let dir = base.join("battlesim").join("syms");
            if unpack_syms(&dir).is_some() { dir } else { tree }
        })
        .clone()
}

/// Every symbol file in [`KNOWN_ROMS`], built into the program.
const BUILT_IN_SYMS: &[(&str, &[u8])] = &[
    ("red-v2.sym", include_bytes!("../../../syms/red-v2.sym")),
    ("blue-v2.sym", include_bytes!("../../../syms/blue-v2.sym")),
    ("red-v1.0.1.sym", include_bytes!("../../../syms/red-v1.0.1.sym")),
    ("blue-v1.0.1.sym", include_bytes!("../../../syms/blue-v1.0.1.sym")),
    ("yellow-v2.sym", include_bytes!("../../../syms/yellow-v2.sym")),
    ("yellow-v1.0.1.sym", include_bytes!("../../../syms/yellow-v1.0.1.sym")),
    ("crystal-v2.2.1.sym", include_bytes!("../../../syms/crystal-v2.2.1.sym")),
    ("crystal-v2.2.0.sym", include_bytes!("../../../syms/crystal-v2.2.0.sym")),
    ("crystal-v2.0.0.sym", include_bytes!("../../../syms/crystal-v2.0.0.sym")),
    ("emerald-v1.6.0.syms", include_bytes!("../../../syms/emerald-v1.6.0.syms")),
    ("firered-v1.6.0.syms", include_bytes!("../../../syms/firered-v1.6.0.syms")),
    ("platinum-v6.syms", include_bytes!("../../../syms/platinum-v6.syms")),
    ("heartgold-v6.syms", include_bytes!("../../../syms/heartgold-v6.syms")),
    ("heartgold-v5.syms", include_bytes!("../../../syms/heartgold-v5.syms")),
    ("soulsilver.syms", include_bytes!("../../../syms/soulsilver.syms")),
    ("platinum.syms", include_bytes!("../../../syms/platinum.syms")),
    ("emerald.syms", include_bytes!("../../../syms/emerald.syms")),
    ("firered.syms", include_bytes!("../../../syms/firered.syms")),
    ("red.sym", include_bytes!("../../../syms/red.sym")),
    ("blue.sym", include_bytes!("../../../syms/blue.sym")),
    ("yellow.sym", include_bytes!("../../../syms/yellow.sym")),
    ("crystal.sym", include_bytes!("../../../syms/crystal.sym")),
];

/// Write the built-in symbol files into `dir` (each one only if it is missing or different, so a
/// newer program replaces an older one's).
fn unpack_syms(dir: &Path) -> Option<()> {
    std::fs::create_dir_all(dir).ok()?;
    for (name, bytes) in BUILT_IN_SYMS {
        let path = dir.join(name);
        if std::fs::read(&path).ok().as_deref() != Some(*bytes) {
            std::fs::write(&path, bytes).ok()?;
        }
    }
    Some(())
}

pub fn known_rom(game: GameKind) -> Option<&'static KnownRom> {
    KNOWN_ROMS.iter().find(|k| k.game == game)
}

#[derive(Clone, Debug)]
pub struct GamePaths {
    pub rom: PathBuf,
    /// The `.sym` (Game Boy) or symbol list (Game Boy Advance) of the build that made the ROM.
    pub sym: PathBuf,
    /// The Game Boy Color boot ROM (Game Boy games only).
    pub boot_rom: PathBuf,
}

impl Default for GamePaths {
    fn default() -> Self {
        GamePaths::for_game(GameKind::Crystal)
    }
}

impl GamePaths {
    /// The ROM and symbols for a game: this PC's copy of its main build, else the newest ROM of
    /// it in the library that has symbols.
    pub fn for_game(game: GameKind) -> GamePaths {
        let none = || GamePaths { rom: PathBuf::new(), sym: PathBuf::new(), boot_rom: emu::DEFAULT_BOOT_ROM_PATH.into() };
        let known = known_rom(game).map(GamePaths::for_known);
        if let Some(k) = known.as_ref().filter(|k| k.rom.is_file()) {
            return k.clone();
        }
        crate::roms::current().and_then(|lib| lib.for_game(game).into_iter().find_map(|e| e.paths())).or(known).unwrap_or_else(none)
    }

    pub fn for_known(k: &KnownRom) -> GamePaths {
        GamePaths { rom: Path::new(ROMS_DIR).join(k.file), sym: syms_dir().join(k.sym), boot_rom: emu::DEFAULT_BOOT_ROM_PATH.into() }
    }

    /// The ROM and symbols a save state was made with: for a Nintendo DS game with several known
    /// ROMs (your build and the original cartridge), the one whose cartridge header is the copy in
    /// the state's RAM; otherwise the game's default.
    pub fn for_state(game: GameKind, state: &[u8]) -> GamePaths {
        let header = emu::nds::main_ram_of(state).map(|ram| &ram[0x3F_FE00..0x3F_FE00 + 0x160]);
        let candidates: Vec<&KnownRom> = KNOWN_ROMS.iter().filter(|k| k.game == game).collect();
        if let (Some(header), true) = (header, candidates.len() > 1) {
            for k in &candidates {
                let path = Path::new(ROMS_DIR).join(k.file);
                let mut start = [0u8; 0x160];
                let read = std::fs::File::open(&path).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut start));
                if read.is_ok() && start[..] == header[..] {
                    return GamePaths::for_known(k);
                }
            }
        }
        GamePaths::for_game(game)
    }

    /// Work out the paths from whatever was given: the ROM if given, else the save state's own
    /// ROM out of the ROM library ([`crate::roms`]), else this PC's copy of the game; and the
    /// symbols for that ROM (shipped, your hack's, or borrowed; or `sym` if given).
    pub fn resolve(
        game: Option<GameKind>,
        rom: Option<PathBuf>,
        sym: Option<PathBuf>,
        boot_rom: Option<PathBuf>,
        state: Option<&[u8]>,
    ) -> Result<GamePaths> {
        let boot_rom = boot_rom.unwrap_or_else(|| emu::DEFAULT_BOOT_ROM_PATH.into());
        let rom = match rom {
            Some(r) => r,
            None => {
                let game = match game.or_else(|| state.and_then(GameKind::of_state)) {
                    Some(g) => g,
                    None if state.is_some() => bail!(
                        "cannot tell which game this save state is for; pass --game (red, blue, yellow, crystal, emerald, firered, platinum, heartgold, soulsilver) or --rom"
                    ),
                    None => GameKind::Crystal,
                };
                let lib = state.is_some().then(crate::roms::ensure_current).or_else(crate::roms::current);
                // The exact ROM the state was made on, out of the library.
                if let (Some(st), Some(lib)) = (state, lib.as_ref())
                    && let Some(e) = lib.for_state(st).first()
                {
                    return match (sym, e.symbols.path()) {
                        (Some(sym), _) => Ok(GamePaths { rom: e.file.path.clone(), sym, boot_rom }),
                        (None, Some(path)) => Ok(GamePaths { rom: e.file.path.clone(), sym: path.to_owned(), boot_rom }),
                        (None, None) => bail!("the save state was made on {}: {}", e.file.path.display(), e.symbols.describe()),
                    };
                }
                let r = match state {
                    Some(st) if state.and_then(GameKind::of_state) == Some(game) => GamePaths::for_state(game, st).rom,
                    _ => GamePaths::for_game(game).rom,
                };
                if !r.is_file() {
                    let looked = lib.map(|l| l.folders.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                    bail!(
                        "no ROM of {} {}was found{}; add the folder with your ROMs (Settings → ROMs, or --roms)",
                        game.title(),
                        if state.is_some() { "that this save state was made on " } else { "" },
                        if looked.is_empty() { String::new() } else { format!(" in {looked}") }
                    );
                }
                r
            }
        };
        let sym = match sym {
            Some(s) => s,
            None => {
                let bytes = emu::read_file(&rom).context("loading the ROM")?;
                match crate::roms::symbols_for_rom(&rom, &bytes) {
                    crate::roms::Symbols::Missing(why) => bail!("{}: {why}", rom.display()),
                    s => s.path().expect("symbols").to_owned(),
                }
            }
        };
        Ok(GamePaths { rom, sym, boot_rom })
    }
}

pub struct Game {
    pub kind: GameKind,
    pub paths: GamePaths,
    pub rom: Vec<u8>,
    pub data: Dex,
    pub backend: Box<dyn Backend>,
}

impl Game {
    pub fn load(paths: &GamePaths) -> Result<Game> {
        let rom = emu::read_file(&paths.rom).context("loading the ROM")?;
        let kind = GameKind::of_rom(&rom).ok_or_else(|| {
            anyhow!("{} is not a ROM the simulator knows (Red, Blue, Yellow, Crystal, Emerald, FireRed, Platinum, HeartGold or SoulSilver)", paths.rom.display())
        })?;
        let backend: Box<dyn Backend> = match kind.generation() {
            1 => Box::new(crate::gen1::Gen1::load(kind, &rom, paths)?),
            2 => Box::new(crate::gen2::Gen2::load(&rom, paths)?),
            3 => Box::new(crate::gen3::Gen3::load(kind, &rom, paths)?),
            _ => Box::new(crate::gen4::Gen4::load(kind, &rom, paths)?),
        };
        let data = backend.dex().clone();
        Ok(Game { kind, paths: paths.clone(), rom, data, backend })
    }

    pub fn generation(&self) -> u8 {
        self.kind.generation()
    }

    /// A fresh machine of this kind with the ROM inserted.
    pub fn machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>> {
        self.backend.new_machine(kind)
    }

    /// The machine a new game (or a fixture) starts on: what Super Shuckie uses on this PC.
    pub fn default_machine_kind(&self) -> MachineKind {
        if self.kind.is_nds() {
            MachineKind::Nds
        } else if self.kind.is_gba() {
            MachineKind::Gba
        } else {
            MachineKind::Cgb
        }
    }
}

/// Read a boot ROM for a Game Boy model (the CGB one from `paths`, the DMG one from Super Shuckie).
/// A default path that isn't on this PC falls back to the copy built into the program.
pub fn boot_rom_for(kind: MachineKind, paths: &GamePaths) -> Result<Vec<u8>> {
    let (path, built_in): (PathBuf, &[u8]) = match kind {
        MachineKind::Cgb => (paths.boot_rom.clone(), emu::DEFAULT_BOOT_ROM),
        MachineKind::Dmg | MachineKind::Sgb2 => (emu::DMG_BOOT_ROM_PATH.into(), emu::DMG_BOOT_ROM),
        MachineKind::Gba | MachineKind::Nds => return Ok(Vec::new()),
    };
    let is_default = path == Path::new(emu::DEFAULT_BOOT_ROM_PATH) || path == Path::new(emu::DMG_BOOT_ROM_PATH);
    if is_default && !path.is_file() {
        return Ok(built_in.to_vec());
    }
    emu::read_file(&path).with_context(|| format!("loading the boot ROM for {kind:?}"))
}

pub fn read_state(path: &Path) -> Result<Vec<u8>> {
    emu::read_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_known_sym_is_built_in() {
        for k in KNOWN_ROMS {
            assert!(BUILT_IN_SYMS.iter().any(|(name, _)| *name == k.sym), "{} is not in BUILT_IN_SYMS", k.sym);
        }
    }

    #[test]
    fn built_in_syms_unpack_and_load() {
        let dir = std::env::temp_dir().join(format!("battlesim-syms-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        unpack_syms(&dir).unwrap();
        // A stale copy is replaced.
        std::fs::write(dir.join("crystal-v2.2.1.sym"), b"old").unwrap();
        unpack_syms(&dir).unwrap();
        for (name, bytes) in BUILT_IN_SYMS {
            assert_eq!(std::fs::read(dir.join(name)).unwrap(), *bytes, "{name}");
        }
        crystal::symbols::Symbols::load(&dir.join("crystal-v2.2.1.sym")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn parse_names() {
        assert_eq!(GameKind::parse("FireRed"), Some(GameKind::FireRed));
        assert_eq!(GameKind::parse("fire-red"), Some(GameKind::FireRed));
        assert_eq!(GameKind::parse("Pokémon Emerald"), Some(GameKind::Emerald));
        assert_eq!(GameKind::parse("yellow"), Some(GameKind::Yellow));
        assert_eq!(GameKind::parse("gold"), None);
    }

    #[test]
    fn gb_titles() {
        let mut rom = vec![0u8; 0x200];
        rom[0x134..0x134 + 11].copy_from_slice(b"POKEMON RED");
        assert_eq!(GameKind::of_rom(&rom), Some(GameKind::Red));
        rom[0x134..0x144].copy_from_slice(b"PM_CRYSTAL\0BYTE\x80");
        assert_eq!(GameKind::of_rom(&rom), Some(GameKind::Crystal));
    }
}
