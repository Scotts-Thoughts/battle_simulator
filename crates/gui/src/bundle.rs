//! A bundle: one file with everything a test needs to be run again or looked at elsewhere, made on
//! the Save tab and opened on the Load tab (or by dropping it on the window).
//!
//! It is a zip (`.battlesim`; rename it to `.zip` to look inside):
//! - `bundle.json`: the test (`TestSpec`: the strategy text, your Pokémon's changes, the run
//!   settings), the game and the battle as the tool saw it;
//! - `battle.save_state`: the save state, as it was loaded (changes to your Pokémon are applied on
//!   loading, as for any test);
//! - `strategy.strat`: the strategy, readable on its own;
//! - `result.json`, `records.json`, `summary.txt`: the results, when there are any (in History's
//!   format; the result carries the test it came from).
//!
//! Saved bundles go in one folder by default, `%APPDATA%\battlesim\Battle bundles\` (`saved_dir`),
//! which the Load tab lists; Save as… puts one anywhere else. Opening one (Load tab, dropping it on
//! the window, or double-clicking it: `file_assoc`) unpacks the save state next to the prefs
//! (`bundles\`, the app's own copy), loads the test and, with results, adds them to History and
//! shows them.

use crate::library::{ResultMeta, TestSpec};
use crate::prefs;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sim::driver::RunRecord;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const EXTENSION: &str = "battlesim";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    made: String,
    game: String,
    /// "Nidorina L78 vs Pkmn Trainer Red".
    battle: String,
    /// The battle as the tool saw it (`BattleInfo`), for reading.
    #[serde(default)]
    battle_info: serde_json::Value,
    spec: TestSpec,
}

/// The folder bundles are saved to unless the user picks another place.
pub fn saved_dir() -> Option<PathBuf> {
    Some(prefs::dir()?.join("Battle bundles"))
}

/// `<dir>\<name>.battlesim`, or `<name> (2).battlesim` and so on if that's taken: saving never
/// replaces a bundle saved before.
pub fn free_path(dir: &Path, name: &str) -> PathBuf {
    let name: String = name.chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).collect();
    let name = match name.trim() {
        "" => "bundle",
        n => n,
    };
    (1..)
        .map(|i| dir.join(if i == 1 { format!("{name}.{EXTENSION}") } else { format!("{name} ({i}).{EXTENSION}") }))
        .find(|p| !p.exists())
        .expect("some name is free")
}

/// The bundles in `saved_dir`, newest first.
pub fn saved() -> Vec<(PathBuf, std::time::SystemTime)> {
    let Some(dir) = saved_dir() else { return Vec::new() };
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION)))
        .filter_map(|p| Some((p.clone(), std::fs::metadata(&p).ok()?.modified().ok()?)))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

/// What goes into a bundle.
pub struct Contents<'a> {
    pub spec: &'a TestSpec,
    pub game: &'a str,
    pub battle_info: serde_json::Value,
    pub result: Option<(&'a ResultMeta, &'a [RunRecord])>,
    pub summary: String,
}

pub fn write(path: &Path, c: &Contents) -> Result<()> {
    let state = std::fs::read(c.spec.state.trim()).with_context(|| format!("reading the save state {}", c.spec.state))?;
    let file = std::fs::File::create(path).with_context(|| format!("creating {}", path.display()))?;
    let mut z = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(state.len() > u32::MAX as usize / 2);
    let manifest = Manifest { version: VERSION, made: crate::issues::now(), game: c.game.to_owned(), battle: c.spec.battle.clone(), battle_info: c.battle_info.clone(), spec: c.spec.clone() };
    let mut put = |name: &str, bytes: &[u8]| -> Result<()> {
        z.start_file(name, opts)?;
        z.write_all(bytes)?;
        Ok(())
    };
    put("bundle.json", &serde_json::to_vec_pretty(&manifest)?)?;
    put("battle.save_state", &state)?;
    put("strategy.strat", c.spec.strategy.as_bytes())?;
    if let Some((meta, records)) = c.result {
        put("result.json", &serde_json::to_vec_pretty(meta)?)?;
        put("records.json", &serde_json::to_vec(records)?)?;
        put("summary.txt", c.summary.as_bytes())?;
    }
    z.finish()?;
    Ok(())
}

/// An opened bundle: the test (its save state unpacked, the path pointing at it) and its results.
pub struct Opened {
    pub spec: TestSpec,
    pub result: Option<(ResultMeta, Vec<RunRecord>)>,
}

/// Where a bundle's save state is unpacked: `bundles\<name>-<hash of its path>\`.
fn unpack_dir(bundle: &Path) -> Result<PathBuf> {
    let base = prefs::dir().context("no folder for the app's files (APPDATA)")?;
    let name: String = bundle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(60).collect();
    let hash = bundle.display().to_string().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    Ok(base.join("bundles").join(format!("{name}-{:08x}", hash as u32)))
}

pub fn open(path: &Path) -> Result<Opened> {
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut z = zip::ZipArchive::new(file).with_context(|| format!("{} is not a bundle", path.display()))?;
    let mut read = |name: &str| -> Result<Option<Vec<u8>>> {
        match z.by_name(name) {
            Ok(mut f) => {
                let mut b = Vec::new();
                f.read_to_end(&mut b)?;
                Ok(Some(b))
            }
            Err(zip::result::ZipError::FileNotFound) => Ok(None),
            Err(e) => Err(e.into()),
        }
    };
    let Some(manifest) = read("bundle.json")? else { bail!("{} is not a bundle (no bundle.json)", path.display()) };
    let manifest: Manifest = serde_json::from_slice(&manifest).context("reading bundle.json")?;
    if manifest.version > VERSION {
        bail!("the bundle is from a newer version of the app");
    }
    let state = read("battle.save_state")?.context("the bundle has no save state")?;
    let dir = unpack_dir(path)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let state_path = dir.join("battle.save_state");
    std::fs::write(&state_path, state).with_context(|| format!("writing {}", state_path.display()))?;
    let mut spec = manifest.spec;
    spec.state = state_path.display().to_string();
    // The strategy file it came from is on another computer, or may have changed since.
    spec.strategy_path = None;
    let result = match (read("result.json")?, read("records.json")?) {
        (Some(m), Some(r)) => {
            let mut meta: ResultMeta = serde_json::from_slice(&m).context("reading result.json")?;
            meta.spec.state = spec.state.clone();
            meta.spec.strategy_path = None;
            Some((meta, serde_json::from_slice(&r).context("reading records.json")?))
        }
        _ => None,
    };
    Ok(Opened { spec, result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundles_round_trip() {
        let tmp = prefs::use_temp_dir().join("bundle");
        std::fs::create_dir_all(&tmp).unwrap();
        let state = tmp.join("my.save_state");
        std::fs::write(&state, b"state bytes").unwrap();
        let spec = TestSpec { name: "t".into(), state: state.display().to_string(), strategy: "default: Surf\n".into(), runs: 500, seed: 7, strategy_path: Some("C:/x.strat".into()), ..Default::default() };
        let meta = ResultMeta {
            finished: "2026-10-06T10:00:00Z".into(),
            source: "run".into(),
            spec: spec.clone(),
            battles: 0,
            wins: 0,
            losses: 0,
            draws: 0,
            stalled: 0,
            win_rate: 0.0,
            ci_low: 0.0,
            ci_high: 0.0,
            elapsed: 1.0,
            opening_frames: 0,
            dir: PathBuf::new(),
            records_size: None,
        };
        let path = tmp.join("x.battlesim");
        let c = Contents { spec: &spec, game: "Pokémon Red", battle_info: serde_json::json!({}), result: Some((&meta, &[])), summary: "s".into() };
        write(&path, &c).unwrap();
        let o = open(&path).unwrap();
        assert_eq!((o.spec.strategy.as_str(), o.spec.runs, o.spec.seed, o.spec.strategy_path.clone()), ("default: Surf\n", 500, 7, None));
        assert_eq!(std::fs::read(&o.spec.state).unwrap(), b"state bytes");
        let (m, r) = o.result.unwrap();
        assert_eq!((m.spec.state, r.len()), (o.spec.state, 0));
    }

    #[test]
    fn saving_never_replaces_a_bundle() {
        let tmp = prefs::use_temp_dir().join("free_path");
        std::fs::create_dir_all(&tmp).unwrap();
        assert_eq!(free_path(&tmp, "Misty: test?"), tmp.join("Misty test.battlesim"));
        std::fs::write(tmp.join("Misty test.battlesim"), b"").unwrap();
        assert_eq!(free_path(&tmp, "Misty: test?"), tmp.join("Misty test (2).battlesim"));
        assert_eq!(free_path(&tmp, " "), tmp.join("bundle.battlesim"));
    }
}
