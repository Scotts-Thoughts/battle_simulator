//! The ROM library: every ROM in the folders you point the app at, each with the symbols that
//! let the simulator read it, so a save state or a replay finds its own ROM without being told.
//!
//! A save state records which ROM it was made on (SameBoy: the cartridge title and global
//! checksum; mGBA: the ROM's CRC-32; melonDS: the copy of the cartridge header in RAM) and a
//! replay keeps the ROM's BLAKE3 hash, so the library picks the exact build out of many.
//!
//! A ROM's symbols, in order:
//! 1. **shipped**: a ROM in [`KNOWN_ROMS`], by SHA-1 (the symbols are built into the program, so
//!    the ROM is all anyone needs);
//! 2. **your hack**: a build added with [`add_hack`] (its `.sym`, `.elf` or linker map turned into
//!    a symbol list, kept under the app's folder);
//! 3. **borrowed**: another build's symbols, when the ROM has the same code at every routine the
//!    simulator hooks (a [`fingerprint`] match) — a hack that left the battle code alone;
//! 4. otherwise none, with the reason.

use crate::game::{Game, GameKind, GamePaths, KNOWN_ROMS, KnownRom, syms_dir};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

/// Where the app keeps its own files: %APPDATA%\battlesim (or ~/.config/battlesim).
pub fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("battlesim"))
}

/// The file extensions of the ROMs the simulator plays.
pub const ROM_EXTENSIONS: [&str; 4] = ["gb", "gbc", "gba", "nds"];

fn is_rom_file(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| ROM_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// What a save state records about its ROM, and the same read from a ROM, to match them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ident {
    /// The cartridge title (0x134-0x143, as hex) and the global checksum bytes (0x14E-0x14F).
    Gb { title: String, checksum: u16 },
    /// CRC-32 of the whole ROM.
    Gba { crc32: u32 },
    /// BLAKE3 of the cartridge header's first 0x160 bytes.
    Nds { header: String },
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

impl Ident {
    pub fn of_rom(kind: GameKind, rom: &[u8]) -> Ident {
        if kind.is_nds() {
            Ident::Nds { header: blake3::hash(&rom[..0x160.min(rom.len())]).to_hex().to_string() }
        } else if kind.is_gba() {
            Ident::Gba { crc32: emu::gba::crc32(rom) }
        } else {
            let at = |r: std::ops::Range<usize>| rom.get(r).unwrap_or(&[]);
            let c = at(0x14E..0x150);
            Ident::Gb { title: hex(at(0x134..0x144)), checksum: if c.len() == 2 { u16::from_le_bytes([c[0], c[1]]) } else { 0 } }
        }
    }

    pub fn of_state(state: &[u8]) -> Option<Ident> {
        if let Some(ram) = emu::nds::main_ram_of(state) {
            let header = ram.get(0x3F_FE00..0x3F_FE00 + 0x160)?;
            return Some(Ident::Nds { header: blake3::hash(header).to_hex().to_string() });
        }
        if let Some(info) = emu::gba::state_info(state) {
            return Some(Ident::Gba { crc32: info.rom_crc32 });
        }
        let (title, checksum) = emu::state_rom_info(state)?;
        Some(Ident::Gb { title: hex(&title), checksum })
    }
}

/// One ROM file: what it is, read once and remembered by path, size and time.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RomFile {
    pub path: PathBuf,
    pub size: u64,
    pub modified: u64,
    pub game: GameKind,
    pub sha1: String,
    pub blake3: String,
    pub ident: Ident,
}

/// Which game the ROM file at `path` is, from its cartridge header alone (the first 0x200 bytes
/// hold everything [`GameKind::of_rom`] looks at).
fn game_of_file(path: &Path) -> Result<Option<GameKind>> {
    use std::io::Read;
    let mut head = Vec::with_capacity(0x200);
    std::fs::File::open(path).and_then(|f| f.take(0x200).read_to_end(&mut head)).with_context(|| format!("reading {}", path.display()))?;
    Ok(GameKind::of_rom(&head))
}

impl RomFile {
    fn read(path: &Path, size: u64, modified: u64) -> Result<Option<RomFile>> {
        // A ROM of another game (hundreds of megabytes each on the Nintendo DS) is not read
        // past its header.
        if game_of_file(path)?.is_none() {
            return Ok(None);
        }
        let rom = emu::read_file(path).with_context(|| format!("reading {}", path.display()))?;
        let Some(game) = GameKind::of_rom(&rom) else { return Ok(None) };
        Ok(Some(RomFile {
            path: path.to_owned(),
            size,
            modified,
            game,
            sha1: crate::sha1::sha1_hex(&rom),
            blake3: blake3::hash(&rom).to_hex().to_string(),
            ident: Ident::of_rom(game, &rom),
        }))
    }

    /// The file name without its extension.
    pub fn name(&self) -> String {
        self.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

/// Where a ROM's symbols come from.
#[derive(Clone, Debug)]
pub enum Symbols {
    /// Built into the program (a ROM in [`KNOWN_ROMS`]).
    Shipped { label: String, path: PathBuf },
    /// Added with [`add_hack`].
    Hack { name: String, path: PathBuf },
    /// Another build's, whose code matches this ROM's at every hooked routine.
    Borrowed { from: String, path: PathBuf },
    /// None: why not, and what to do.
    Missing(String),
}

impl Symbols {
    pub fn path(&self) -> Option<&Path> {
        match self {
            Symbols::Shipped { path, .. } | Symbols::Hack { path, .. } | Symbols::Borrowed { path, .. } => Some(path),
            Symbols::Missing(_) => None,
        }
    }

    /// A few words for a list of ROMs.
    pub fn describe(&self) -> String {
        match self {
            Symbols::Shipped { label, .. } => format!("built in ({label})"),
            Symbols::Hack { name, .. } => format!("your hack ({name})"),
            Symbols::Borrowed { from, .. } => format!("borrowed from {from}"),
            Symbols::Missing(why) => why.clone(),
        }
    }
}

/// A ROM in the library and its symbols.
#[derive(Clone, Debug)]
pub struct Entry {
    pub file: RomFile,
    pub symbols: Symbols,
}

impl Entry {
    pub fn usable(&self) -> bool {
        self.symbols.path().is_some()
    }

    /// The paths to load the game with.
    pub fn paths(&self) -> Option<GamePaths> {
        Some(GamePaths { rom: self.file.path.clone(), sym: self.symbols.path()?.to_owned(), boot_rom: emu::DEFAULT_BOOT_ROM_PATH.into() })
    }
}

/// Every ROM found in the folders, and the hacks added wherever their ROMs are.
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub folders: Vec<PathBuf>,
    pub entries: Vec<Entry>,
    /// Files that could not be read, with why.
    pub errors: Vec<String>,
    /// ROM files of games the simulator does not play.
    pub other_games: usize,
}

fn folders_path() -> Option<PathBuf> {
    Some(data_dir()?.join("rom-folders.txt"))
}

/// The folders the library looks in, one per line in the app's folder (shared by the app and
/// the command line). Until any are set: this PC's ROM folder, if there is one.
pub fn folders() -> Vec<PathBuf> {
    match folders_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(t) => t.lines().map(str::trim).filter(|l| !l.is_empty()).map(PathBuf::from).collect(),
        None => Some(PathBuf::from(crate::game::ROMS_DIR)).filter(|d| d.is_dir()).into_iter().collect(),
    }
}

pub fn set_folders(folders: &[PathBuf]) -> Result<()> {
    let p = folders_path().ok_or_else(|| anyhow!("no folder for the app's files"))?;
    std::fs::create_dir_all(p.parent().unwrap())?;
    let text: String = folders.iter().map(|f| format!("{}\n", f.display())).collect();
    std::fs::write(&p, text).with_context(|| format!("writing {}", p.display()))
}

static SCANNING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Scan [`folders`] again and make that the current library.
pub fn rescan() -> Arc<Library> {
    let _one = SCANNING.lock();
    let lib = Arc::new(Library::scan(&folders(), |_, _, _| {}));
    set_current(lib.clone());
    lib
}

/// The current library, scanning [`folders`] first if nothing has (one scan at a time; callers
/// meanwhile wait for it).
pub fn ensure_current() -> Arc<Library> {
    if let Some(l) = current() {
        return l;
    }
    let _one = SCANNING.lock();
    if let Some(l) = current() {
        return l;
    }
    let lib = Arc::new(Library::scan(&folders(), |_, _, _| {}));
    set_current(lib.clone());
    lib
}

static CURRENT: RwLock<Option<Arc<Library>>> = RwLock::new(None);

/// The library the app scanned last (what [`GamePaths::resolve`] looks in).
pub fn current() -> Option<Arc<Library>> {
    CURRENT.read().ok()?.clone()
}

pub fn set_current(lib: Arc<Library>) {
    if let Ok(mut c) = CURRENT.write() {
        *c = Some(lib);
    }
}

fn index_path() -> Option<PathBuf> {
    Some(data_dir()?.join("rom-index.json"))
}

fn modified_secs(meta: &std::fs::Metadata) -> u64 {
    meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

/// Every ROM file under `dir` (and its subfolders, a few deep).
fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut items: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    items.sort();
    for p in items {
        if p.is_dir() {
            if depth > 0 {
                walk(&p, depth - 1, out);
            }
        } else if is_rom_file(&p) {
            out.push(p);
        }
    }
}

/// Every ROM file in `folders` (subfolders included) and `extra`, each once: a folder listed
/// along with one it is inside is walked twice.
fn rom_files(folders: &[PathBuf], extra: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for f in folders {
        walk(f, 4, &mut files);
    }
    files.extend(extra);
    let mut seen = std::collections::HashSet::new();
    files.retain(|p| seen.insert(p.clone()));
    files
}

/// A file with a ROM's extension that is not a ROM of a game the simulator plays.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct OtherFile {
    path: PathBuf,
    size: u64,
    modified: u64,
}

/// What a scan read (`rom-index.json`), each file by its path, size and time, so the next scan
/// reads only the files new or changed since. The other games' files are kept too: unremembered,
/// every one of them was read again by every scan.
#[derive(Default, Serialize, Deserialize)]
struct Index {
    roms: Vec<RomFile>,
    #[serde(default)]
    others: Vec<OtherFile>,
}

impl Index {
    fn load() -> Index {
        index_path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Index::parse(&t)).unwrap_or_default()
    }

    fn parse(text: &str) -> Index {
        // Before the other games' files were kept, the file was the list of ROMs alone.
        serde_json::from_str(text).ok().or_else(|| Some(Index { roms: serde_json::from_str(text).ok()?, others: Vec::new() })).unwrap_or_default()
    }

    fn save(&self) {
        if let Some(p) = index_path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, serde_json::to_string(self).unwrap_or_default());
        }
    }

    /// The index of `files` as they are now, reading only those `self` does not have as they
    /// are (`progress` is told each one read); and the files that could not be read, with why.
    fn refresh(&self, files: &[PathBuf], progress: impl Fn(usize, usize, &Path)) -> (Index, Vec<String>) {
        let roms: HashMap<&Path, &RomFile> = self.roms.iter().map(|r| (r.path.as_path(), r)).collect();
        let others: HashMap<&Path, &OtherFile> = self.others.iter().map(|o| (o.path.as_path(), o)).collect();
        let (mut now, mut errors) = (Index::default(), Vec::new());
        for (i, path) in files.iter().enumerate() {
            let Ok(meta) = std::fs::metadata(path) else { continue };
            let (size, modified) = (meta.len(), modified_secs(&meta));
            if let Some(r) = roms.get(path.as_path()).filter(|r| r.size == size && r.modified == modified) {
                now.roms.push((*r).clone());
            } else if let Some(o) = others.get(path.as_path()).filter(|o| o.size == size && o.modified == modified) {
                now.others.push((*o).clone());
            } else {
                progress(i, files.len(), path);
                match RomFile::read(path, size, modified) {
                    Ok(Some(r)) => now.roms.push(r),
                    Ok(None) => now.others.push(OtherFile { path: path.clone(), size, modified }),
                    Err(e) => errors.push(format!("{e:#}")),
                }
            }
        }
        (now, errors)
    }
}

impl Library {
    /// Look through `folders` (subfolders included) and the added hacks. A file read before and
    /// unchanged since is not read again. `progress` is told each file as it is read.
    pub fn scan(folders: &[PathBuf], progress: impl Fn(usize, usize, &Path)) -> Library {
        let hacks = hacks();
        let files = rom_files(folders, hacks.iter().map(|h| h.rom.clone()).filter(|r| r.is_file()));
        let (index, errors) = Index::load().refresh(&files, progress);
        index.save();
        let mut cache = BorrowCache::load(&hacks);
        let other_games = index.others.len();
        let entries = index.roms.into_iter().map(|file| Entry { symbols: symbols_for(&file, &hacks, None, Some(&mut cache)), file }).collect();
        cache.save();
        Library { folders: folders.to_vec(), entries, errors, other_games }
    }

    /// The ROMs a save state could have been made on, best first ([`preference`]).
    pub fn for_state(&self, state: &[u8]) -> Vec<&Entry> {
        let Some(ident) = Ident::of_state(state) else { return Vec::new() };
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.file.ident == ident).collect();
        v.sort_by_key(|e| preference(e));
        v
    }

    /// The ROM with this BLAKE3 hash (what a Super Shuckie replay records).
    pub fn by_blake3(&self, hash: &[u8; 32]) -> Option<&Entry> {
        let h = hex(hash);
        self.entries.iter().find(|e| e.file.blake3 == h)
    }

    pub fn by_path(&self, path: &Path) -> Option<&Entry> {
        self.entries.iter().find(|e| e.file.path == path)
    }

    /// The ROMs of one game, best first ([`preference`]).
    pub fn for_game(&self, game: GameKind) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.file.game == game).collect();
        v.sort_by_key(|e| preference(e));
        v
    }
}

/// Which of several matching ROMs to use: one with symbols; this PC's own copy of a shipped ROM
/// over a backup of it; the one least deep in its folder; the newest.
fn preference(e: &Entry) -> (bool, bool, usize, std::cmp::Reverse<u64>) {
    let own_copy = KNOWN_ROMS.iter().any(|k| k.sha1 == e.file.sha1 && e.file.path == Path::new(crate::game::ROMS_DIR).join(k.file));
    (!e.usable(), !own_copy, e.file.path.components().count(), std::cmp::Reverse(e.file.modified))
}

/// ROMs known not to work yet, by SHA-1, and why.
const UNSUPPORTED: &[(&str, &str)] = &[
    ("ea9bcae617fdf159b045185467ae58b2e4a48b9a", "the original Red: not supported yet (it has no battle turn counter, which the simulator reads)"),
    ("d7037c83e1ae5b39bde3c30787637ba1d4c48ce2", "the original Blue: not supported yet (it has no battle turn counter, which the simulator reads)"),
    ("cc7d03262ebfaf2f06772c1a480c7d9d5f4a38e1", "the original Yellow: not supported yet (it has no battle turn counter, which the simulator reads)"),
];

/// What borrowing found for each ROM (by SHA-1), kept while the symbols it could borrow from
/// stay the same, so a scan does not read every unknown ROM again.
struct BorrowCache {
    key: String,
    map: HashMap<String, Option<(String, PathBuf)>>,
    changed: bool,
}

#[derive(Serialize, Deserialize)]
struct BorrowCacheFile {
    key: String,
    map: HashMap<String, Option<(String, PathBuf)>>,
}

impl BorrowCache {
    fn path() -> Option<PathBuf> {
        Some(data_dir()?.join("rom-borrow.json"))
    }

    fn load(hacks: &[Hack]) -> BorrowCache {
        let mut h = blake3::Hasher::new();
        h.update(SHIPPED_FINGERPRINTS.as_bytes());
        h.update(syms_dir().to_string_lossy().as_bytes());
        for x in hacks {
            h.update(x.sha1.as_bytes());
            for (n, v) in &x.fingerprint {
                h.update(n.as_bytes());
                h.update(v.as_bytes());
            }
        }
        let key = h.finalize().to_hex().to_string();
        let map = Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<BorrowCacheFile>(&t).ok())
            .filter(|f| f.key == key)
            .map(|f| f.map)
            .unwrap_or_default();
        BorrowCache { key, map, changed: false }
    }

    fn save(&self) {
        if let (true, Some(p)) = (self.changed, Self::path()) {
            let f = BorrowCacheFile { key: self.key.clone(), map: self.map.clone() };
            let _ = std::fs::write(p, serde_json::to_string(&f).unwrap_or_default());
        }
    }
}

/// The symbols for a ROM (see the module notes). `rom` is the ROM's bytes when already read.
fn symbols_for(file: &RomFile, hacks: &[Hack], rom: Option<&[u8]>, mut cache: Option<&mut BorrowCache>) -> Symbols {
    if let Some(k) = KNOWN_ROMS.iter().find(|k| k.sha1 == file.sha1) {
        return Symbols::Shipped { label: known_label(k), path: syms_dir().join(k.sym) };
    }
    if let Some(h) = hacks.iter().find(|h| h.sha1 == file.sha1) {
        return Symbols::Hack { name: h.name.clone(), path: h.symbols_path() };
    }
    if let Some((_, why)) = UNSUPPORTED.iter().find(|(s, _)| *s == file.sha1) {
        return Symbols::Missing(why.to_string());
    }
    let missing = || {
        Symbols::Missing(format!(
            "no symbols for this build of {} — if it is your hack, add it with \"Add your own hack\"",
            file.game.title().trim_start_matches("Pokémon ")
        ))
    };
    if let Some(hit) = cache.as_ref().and_then(|c| c.map.get(&file.sha1)) {
        return match hit {
            Some((from, path)) => Symbols::Borrowed { from: from.clone(), path: path.clone() },
            None => missing(),
        };
    }
    let owned;
    let rom = match rom {
        Some(r) => r,
        None => match emu::read_file(&file.path) {
            Ok(r) => {
                owned = r;
                &owned
            }
            Err(e) => return Symbols::Missing(format!("could not be read: {e:#}")),
        },
    };
    let found = borrow(file.game, rom, hacks);
    if let Some(c) = cache.as_mut() {
        let hit = match &found {
            Some(Symbols::Borrowed { from, path }) => Some((from.clone(), path.clone())),
            _ => None,
        };
        c.map.insert(file.sha1.clone(), hit);
        c.changed = true;
    }
    found.unwrap_or_else(missing)
}

pub fn known_label(k: &KnownRom) -> String {
    let game = k.game.title().trim_start_matches("Pokémon ");
    if k.version == "original" { format!("original {game}") } else { format!("{game} {}", k.version) }
}

/// Another build's symbols that fit `rom`: the first shipped set or added hack of the same game
/// whose fingerprint `rom` matches.
fn borrow(game: GameKind, rom: &[u8], hacks: &[Hack]) -> Option<Symbols> {
    let shipped = shipped_fingerprints();
    for k in KNOWN_ROMS.iter().filter(|k| k.game == game) {
        let Some(want) = shipped.get(k.sym) else { continue };
        let path = syms_dir().join(k.sym);
        if fingerprint(game, rom, &path).is_ok_and(|got| !got.is_empty() && &got == want) {
            return Some(Symbols::Borrowed { from: known_label(k), path });
        }
    }
    for h in hacks.iter().filter(|h| h.game == game && !h.fingerprint.is_empty()) {
        let path = h.symbols_path();
        if fingerprint(game, rom, &path).is_ok_and(|got| got == h.fingerprint) {
            return Some(Symbols::Borrowed { from: h.name.clone(), path });
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Fingerprints

/// The code every Generation 1 build is hooked at besides the address table's.
const GEN1_CODE: &[&[&str]] = &[&["DelayFrame"], &["DelayFrames"]];
const GEN2_CODE: &[&[&str]] = &[&["BattleCommand_CheckHit"], &["BattleCommand_DamageVariation"]];
/// Generation 3 statics, by the file that defines them.
const GEN3_STATIC: &[(&str, &str)] = &[
    ("HandleTurnActionSelectionState", "battle_main.o"),
    ("HandleInputChooseAction", "battle_controller_player.o"),
    ("HandleInputChooseMove", "battle_controller_player.o"),
    ("Cmd_adjustnormaldamage", "battle_script_commands.o"),
    ("Cmd_adjustsetdamage", "battle_script_commands.o"),
    ("Cmd_attackanimation", "battle_script_commands.o"),
];
const GEN4_CODE: &[&[&str]] = &[&["BattleSystem_RandNext", "BattleSystem_Random"], &["Pokemon_EncryptData", "MonEncryptSegment"], &["RunTextPrinter", "SysTask_RunTextPrinter"]];

fn short_hash(b: &[u8]) -> String {
    blake3::hash(b).to_hex()[..16].to_string()
}

/// The code the simulator relies on in `rom`, located with the symbols at `sym_path`: (what,
/// hash of its bytes). Two ROMs with the same fingerprint under one symbol list run the same
/// code there, and since that code names the RAM it uses, keep the same RAM layout for it:
/// - Game Boy: every ROM bank holding a hooked routine, whole (the home bank too; instructions
///   carry their RAM addresses);
/// - Game Boy Advance: every hooked function, whole (its literal pool holds its RAM addresses);
/// - Nintendo DS: the ARM9 binary (whose size places the RAM after it) and every overlay holding
///   a hooked function, whole.
pub fn fingerprint(game: GameKind, rom: &[u8], sym_path: &Path) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    match game.generation() {
        1 | 2 => {
            let syms = crystal::symbols::Symbols::load(sym_path)?;
            let names: Vec<&[&str]> = if game.generation() == 1 {
                gen1::addrs::Addrs::NAMES.iter().chain(GEN1_CODE).copied().collect()
            } else {
                crystal::addrs::Addrs::NAMES.iter().chain(GEN2_CODE).copied().collect()
            };
            let mut banks = std::collections::BTreeSet::new();
            for alts in names {
                // Code and data in ROM only.
                if let Some(sym) = alts.iter().find_map(|n| syms.get(n)).filter(|s| s.addr < 0x8000) {
                    banks.insert(if sym.addr < 0x4000 { 0 } else { sym.bank as usize });
                }
            }
            for bank in banks {
                let bytes = rom.get(bank * 0x4000..(bank + 1) * 0x4000).ok_or_else(|| anyhow!("bank {bank:02X} lies outside the ROM"))?;
                out.push((format!("bank:{bank:02X}"), short_hash(bytes)));
            }
        }
        3 => {
            let syms = gen3::syms::Syms::load(sym_path)?;
            let mut push = |name: &str, sym: gen3::syms::Sym| -> Result<()> {
                if !sym.function || !(0x0800_0000..0x0A00_0000).contains(&sym.start()) {
                    return Ok(());
                }
                let start = sym.rom_offset();
                let bytes = rom.get(start..start + (sym.size as usize).max(4)).ok_or_else(|| anyhow!("{name} lies outside the ROM"))?;
                out.push((name.to_string(), short_hash(bytes)));
                Ok(())
            };
            for alts in gen3::addrs::Addrs::NAMES {
                if let Some((name, sym)) = alts.iter().find_map(|n| syms.get(n).map(|s| (*n, s))) {
                    push(name, sym)?;
                }
            }
            for (name, file) in GEN3_STATIC {
                if let Some(sym) = syms.get_in(name, file) {
                    push(name, sym)?;
                }
            }
        }
        _ => {
            let syms = gen4::syms::Syms::load(sym_path)?;
            let nds = gen4::nitro::NdsRom::parse(rom)?;
            let mut overlays = std::collections::BTreeSet::new();
            for alts in GEN4_CODE {
                if let Some(id) = alts.iter().find_map(|n| syms.get(n)).filter(|s| s.function).and_then(|s| s.overlay) {
                    overlays.insert(id);
                }
            }
            out.push(("arm9".into(), short_hash(&nds.arm9()?)));
            for id in overlays {
                out.push((format!("overlay:{id}"), short_hash(&nds.overlay(id as u32)?.1)));
            }
        }
    }
    Ok(out)
}

/// The fingerprints of the shipped symbol files, made from their ROMs by
/// [`write_shipped_fingerprints`]: `SYMFILE WHAT HASH` per line.
const SHIPPED_FINGERPRINTS: &str = include_str!("../../../syms/fingerprints.txt");

fn shipped_fingerprints() -> HashMap<&'static str, Vec<(String, String)>> {
    let mut m: HashMap<&str, Vec<(String, String)>> = HashMap::new();
    for line in SHIPPED_FINGERPRINTS.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.split_whitespace();
        if let (Some(file), Some(name), Some(hash)) = (parts.next(), parts.next(), parts.next()) {
            m.entry(file).or_default().push((name.to_string(), hash.to_string()));
        }
    }
    m
}

/// Make `syms/fingerprints.txt` from the shipped ROMs found in `lib` (each by its SHA-1).
/// Returns the symbol files done, and the ones whose ROM was not found.
pub fn write_shipped_fingerprints(lib: &Library, out: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let mut text = String::from("# symbol-file symbol hash: the code at each routine the simulator hooks, in the ROM those symbols are for (battlesim fingerprints)\n");
    let (mut done, mut missing) = (Vec::new(), Vec::new());
    for k in KNOWN_ROMS {
        let Some(e) = lib.entries.iter().find(|e| e.file.sha1 == k.sha1) else {
            missing.push(k.sym.to_string());
            continue;
        };
        let rom = emu::read_file(&e.file.path)?;
        for (name, hash) in fingerprint(k.game, &rom, &syms_dir().join(k.sym)).with_context(|| k.sym.to_string())? {
            text.push_str(&format!("{} {name} {hash}\n", k.sym));
        }
        done.push(k.sym.to_string());
    }
    std::fs::write(out, text).with_context(|| format!("writing {}", out.display()))?;
    Ok((done, missing))
}

// ---------------------------------------------------------------------------------------------
// Your hacks

/// A build of your own, added with [`add_hack`]: its symbol list is kept in the app's folder,
/// found again by the ROM's SHA-1 wherever the ROM is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hack {
    pub name: String,
    pub game: GameKind,
    pub sha1: String,
    /// Where the ROM was when it was added.
    pub rom: PathBuf,
    /// The decomp file the symbols were made from.
    pub source: PathBuf,
    /// Seconds since 1970 when it was added.
    pub added: u64,
    /// The code at the hooked routines, so later builds that kept them can borrow these symbols.
    pub fingerprint: Vec<(String, String)>,
}

impl Hack {
    pub fn symbols_path(&self) -> PathBuf {
        hacks_dir().unwrap_or_default().join(format!("{}.{}", self.sha1, if self.game.generation() <= 2 { "sym" } else { "syms" }))
    }
}

fn hacks_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("hacks"))
}

/// Every hack added so far, newest first.
pub fn hacks() -> Vec<Hack> {
    let Some(dir) = hacks_dir() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<Hack> = rd
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    v.sort_by_key(|h: &Hack| std::cmp::Reverse(h.added));
    v
}

pub fn remove_hack(sha1: &str) -> Result<()> {
    let dir = hacks_dir().ok_or_else(|| anyhow!("no folder for the app's files"))?;
    for ext in ["json", "sym", "syms"] {
        let p = dir.join(format!("{sha1}.{ext}"));
        if p.exists() {
            std::fs::remove_file(&p).with_context(|| format!("removing {}", p.display()))?;
        }
    }
    Ok(())
}

/// What a decomp build of each generation leaves behind for its symbols.
pub fn build_file_kind(game: GameKind) -> &'static str {
    match game.generation() {
        1 | 2 => ".sym (made by rgblink next to the ROM)",
        3 => ".elf (made next to the ROM)",
        _ => "linker map, main.nef.xMAP or main.elf.xMAP (in build/)",
    }
}

/// Add a build of your own: `rom`, and `build_file` from the same build (the `.sym` of a Game
/// Boy build, the `.elf` of a Game Boy Advance one, the `.xMAP` linker map of a Nintendo DS one;
/// a symbol list already made works too). The symbols are checked against the ROM by loading
/// the game with them.
pub fn add_hack(rom_path: &Path, build_file: &Path, name: &str) -> Result<Hack> {
    let rom = emu::read_file(rom_path).with_context(|| format!("reading {}", rom_path.display()))?;
    let game = GameKind::of_rom(&rom).ok_or_else(|| {
        anyhow!("{} is not a ROM of a game the simulator plays (Red, Blue, Yellow, Crystal, Emerald, FireRed, Platinum, HeartGold, SoulSilver)", rom_path.display())
    })?;
    let sha1 = crate::sha1::sha1_hex(&rom);
    if let Some(k) = KNOWN_ROMS.iter().find(|k| k.sha1 == sha1) {
        bail!("this ROM is {}, whose symbols are built in: nothing to add", known_label(k));
    }
    let ext = build_file.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let input = std::fs::read(build_file).with_context(|| format!("reading {}", build_file.display()))?;
    let text = match (game.generation(), ext.as_str()) {
        (1 | 2, "sym") => {
            let t = String::from_utf8_lossy(&input).into_owned();
            crystal::symbols::Symbols::parse(&t).context("reading the .sym file")?;
            t
        }
        (1 | 2, _) => bail!("for {} pick the .sym file rgblink wrote next to the ROM", game.title()),
        (3, "elf") => {
            crate::symconv::elf_matches_rom(&input, &rom)?;
            crate::symconv::elf_to_syms(&input)?
        }
        (4, "xmap") => crate::symconv::xmap_to_syms(&String::from_utf8_lossy(&input))?,
        (3 | 4, "syms" | "txt") => String::from_utf8_lossy(&input).into_owned(),
        (3, _) => bail!("for {} pick the .elf the build wrote next to the ROM", game.title()),
        _ => bail!("for {} pick the linker map the build wrote in build/ (main.nef.xMAP, or main.elf.xMAP for HeartGold/SoulSilver)", game.title()),
    };
    let dir = hacks_dir().ok_or_else(|| anyhow!("no folder for the app's files"))?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut hack = Hack {
        name: if name.trim().is_empty() { rom_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() } else { name.trim().to_string() },
        game,
        sha1: sha1.clone(),
        rom: rom_path.to_owned(),
        source: build_file.to_owned(),
        added: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        fingerprint: Vec::new(),
    };
    // Checked under a name of its own first: adding the same ROM again must not lose the symbols
    // it already has if the new files are wrong.
    let sym_path = hack.symbols_path();
    let trial = sym_path.with_extension(format!("new.{}", sym_path.extension().and_then(|e| e.to_str()).unwrap_or("syms")));
    std::fs::write(&trial, &text).with_context(|| format!("writing {}", trial.display()))?;
    // The real check: the simulator reads the game's tables and finds every symbol it needs.
    let paths = GamePaths { rom: rom_path.to_owned(), sym: trial.clone(), boot_rom: emu::DEFAULT_BOOT_ROM_PATH.into() };
    if let Err(e) = Game::load(&paths) {
        let _ = std::fs::remove_file(&trial);
        return Err(e.context("the symbols do not fit the ROM; pick the files from the same build (rebuild if unsure)"));
    }
    std::fs::rename(&trial, &sym_path).with_context(|| format!("writing {}", sym_path.display()))?;
    hack.fingerprint = fingerprint(game, &rom, &sym_path).unwrap_or_default();
    let json = dir.join(format!("{sha1}.json"));
    std::fs::write(&json, serde_json::to_string_pretty(&hack)?).with_context(|| format!("writing {}", json.display()))?;
    Ok(hack)
}

/// In a decomp folder: each ROM the build made, with the file its symbols come from (the newest
/// ROM first). For the hack wizard's "find them for me".
pub fn find_build_files(decomp: &Path) -> Vec<(PathBuf, Option<PathBuf>)> {
    let mut roms = Vec::new();
    for dir in [decomp.to_path_buf(), decomp.join("build")] {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() && is_rom_file(&p) {
                roms.push(p);
            } else if p.is_dir() && dir.ends_with("build") {
                // pokeheartgold: build/heartgold.us/pokeheartgold.us.nds
                if let Ok(sub) = std::fs::read_dir(&p) {
                    roms.extend(sub.flatten().map(|e| e.path()).filter(|p| p.is_file() && is_rom_file(p)));
                }
            }
        }
    }
    let mtime = |p: &Path| std::fs::metadata(p).ok().map(|m| modified_secs(&m)).unwrap_or(0);
    roms.sort_by_key(|p| std::cmp::Reverse(mtime(p)));
    roms.into_iter()
        .map(|rom| {
            let ext = rom.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let beside = |x: &str| Some(rom.with_extension(x)).filter(|p| p.is_file());
            let build = match ext.as_str() {
                "gb" | "gbc" => beside("sym"),
                "gba" => beside("elf"),
                _ => {
                    let dir = rom.parent().unwrap_or(decomp);
                    ["main.nef.xMAP", "main.elf.xMAP"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
                }
            };
            (rom, build)
        })
        .collect()
}

/// The symbols for a ROM given by hand (its bytes): shipped, your hack, or borrowed.
pub fn symbols_for_rom(path: &Path, rom: &[u8]) -> Symbols {
    let Some(game) = GameKind::of_rom(rom) else { return Symbols::Missing("not a ROM of a game the simulator plays".into()) };
    let sha1 = crate::sha1::sha1_hex(rom);
    let file = RomFile { path: path.to_owned(), size: rom.len() as u64, modified: 0, game, sha1, blake3: String::new(), ident: Ident::of_rom(game, rom) };
    symbols_for(&file, &hacks(), Some(rom), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures").join(name)
    }

    /// A save state names the ROM it was made on: the Mt. Silver fixture (Crystal, against Red)
    /// matches Crystal v2.2.1 and not another game (on this PC).
    #[test]
    fn a_state_matches_its_rom() {
        let read = |sym: &str| std::fs::read(Path::new(crate::game::ROMS_DIR).join(KNOWN_ROMS.iter().find(|k| k.sym == sym).unwrap().file)).ok();
        let Some(crystal) = read("crystal-v2.2.1.sym") else { return };
        let state = std::fs::read(fixture("nidorina-red.save_state")).unwrap();
        assert_eq!(Ident::of_state(&state), Some(Ident::of_rom(GameKind::Crystal, &crystal)));
        if let Some(red) = read("red-v2.sym") {
            assert_ne!(Ident::of_state(&state), Some(Ident::of_rom(GameKind::Red, &red)));
        }
    }

    /// A shipped ROM's fingerprint is the shipped one, and a build changed in its battle code is
    /// not; nothing borrows from a list that does not fit.
    #[test]
    fn fingerprints_tell_builds_apart() {
        let k = KNOWN_ROMS.iter().find(|k| k.sym == "red-v2.sym").unwrap();
        let Ok(mut rom) = std::fs::read(Path::new(crate::game::ROMS_DIR).join(k.file)) else { return };
        let path = syms_dir().join(k.sym);
        let got = fingerprint(GameKind::Red, &rom, &path).unwrap();
        assert_eq!(Some(&got), shipped_fingerprints().get(k.sym), "run `battlesim fingerprints`");
        assert!(matches!(borrow(GameKind::Red, &rom, &[]), Some(Symbols::Borrowed { .. })));
        // One byte of the battle engine's bank changed.
        let main_loop = crystal::symbols::Symbols::load(&path).unwrap().get("MainInBattleLoop").unwrap().rom_offset();
        rom[main_loop + 1] ^= 0xFF;
        assert_ne!(fingerprint(GameKind::Red, &rom, &path).unwrap(), got);
        assert!(borrow(GameKind::Red, &rom, &[]).is_none());
    }

    /// A scan reads a file once: the next one reads nothing, a ROM of another game included
    /// (those were read whole by every scan), and a folder listed inside another gives each
    /// file once.
    #[test]
    fn a_scan_reads_each_file_once() {
        let dir = std::env::temp_dir().join(format!("battlesim-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("backups")).unwrap();
        let mut red = vec![0u8; 0x8000];
        red[0x134..0x134 + 11].copy_from_slice(b"POKEMON RED");
        // Pokémon Black: a Nintendo DS header (the logo's CRC16) with a game code that is no
        // game of the simulator's.
        let mut black = vec![0u8; 0x4000];
        black[0x0C..0x10].copy_from_slice(b"IRBO");
        black[0x15C..0x15E].copy_from_slice(&[0x56, 0xCF]);
        std::fs::write(dir.join("red.gb"), &red).unwrap();
        std::fs::write(dir.join("backups/black.nds"), &black).unwrap();
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();

        // The inner folder again, spelled with the other separator as the app's folder list had it.
        let folders = [dir.clone(), PathBuf::from(format!("{}/backups", dir.display()))];
        let files = rom_files(&folders, [dir.join("red.gb")]);
        assert_eq!(files.len(), 2, "{files:?}");
        assert_eq!(game_of_file(&dir.join("backups/black.nds")).unwrap(), None);

        let read = std::cell::Cell::new(0);
        let count = |_: usize, _: usize, _: &Path| read.set(read.get() + 1);
        let (index, errors) = Index::default().refresh(&files, count);
        assert_eq!((index.roms.len(), index.others.len(), errors.len(), read.get()), (1, 1, 0, 2));
        assert_eq!(index.roms[0].game, GameKind::Red);
        // As the file holds it: written and read back.
        let index = Index::parse(&serde_json::to_string(&index).unwrap());
        let (again, _) = index.refresh(&files, count);
        assert_eq!((again.roms.len(), again.others.len(), read.get()), (1, 1, 2), "nothing read again");
        // A file changed since is read again.
        black.push(0);
        std::fs::write(dir.join("backups/black.nds"), &black).unwrap();
        let (changed, _) = again.refresh(&files, count);
        assert_eq!((changed.others.len(), read.get()), (1, 3));
        // The index as it was before the other games' files were kept: the ROMs still count.
        let old = Index::parse(&serde_json::to_string(&changed.roms).unwrap());
        assert_eq!((old.roms.len(), old.others.len()), (1, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn decomp_build_files_are_found() {
        let dir = std::env::temp_dir().join(format!("battlesim-decomp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("build/heartgold.us")).unwrap();
        for f in ["pokered.gbc", "pokered.sym", "pokeblue.gbc", "pokeemerald.gba", "pokeemerald.elf", "build/heartgold.us/pokeheartgold.us.nds", "build/heartgold.us/main.elf.xMAP"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let found = find_build_files(&dir);
        let get = |name: &str| found.iter().find(|(r, _)| r.file_name().unwrap() == name).map(|(_, b)| b.clone()).unwrap();
        assert_eq!(get("pokered.gbc"), Some(dir.join("pokered.sym")));
        assert_eq!(get("pokeblue.gbc"), None);
        assert_eq!(get("pokeemerald.gba"), Some(dir.join("pokeemerald.elf")));
        assert_eq!(get("pokeheartgold.us.nds"), Some(dir.join("build/heartgold.us/main.elf.xMAP")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
