//! Tests, the queue and past results, kept as JSON next to the prefs (%APPDATA%\battlesim).
//!
//! A test is everything a run needs, copied: the save state's path, the strategy's text (not just
//! its file, so later edits do not change a queued test), the run settings and the game files.
//! Saved tests live in `tests/`, the queue in `queue.json`, and every finished run in
//! `results/<when>-<name>/` (`result.json` with the numbers, `records.json` with every battle,
//! which `storage.rs` clears: a run without one keeps only its numbers).

use crate::issues::{now, slug};
use crate::prefs;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sim::driver::{RngMode, RunRecord};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TestSpec {
    pub name: String,
    /// "Nidorina L78 vs Pkmn Trainer Red", for lists.
    pub battle: String,
    pub state: String,
    /// The file the strategy came from, if it was saved; the text below is what runs.
    pub strategy_path: Option<String>,
    pub strategy: String,
    pub runs: u64,
    pub use_ci: bool,
    pub ci: f64,
    pub ideal: bool,
    /// The native engine (parity RNG mode; see `RunConfig::native`).
    pub native: bool,
    pub seed: u64,
    pub turbo: bool,
    pub threads: usize,
    pub fast: bool,
    /// Accurate time accounting: battles timed as played, and the expected time to win shown.
    pub accurate_time: bool,
    pub opener: String,
    pub rom: String,
    pub sym: String,
    pub boot_rom: String,
    /// Changes to your Pokémon, written into the save state before the test (`sim::edit`).
    pub mon: Option<sim::edit::MonConfig>,
}

impl TestSpec {
    pub fn mode(&self) -> RngMode {
        if self.native {
            RngMode::Parity
        } else if self.ideal {
            RngMode::Ideal
        } else {
            RngMode::Authentic
        }
    }

    /// Instant text and no animations: never with accurate time accounting, which plays the
    /// game's own.
    pub fn fast_text(&self) -> bool {
        self.fast && !self.accurate_time
    }

    /// The settings each battle of this test plays with, on `game`.
    pub fn run_config(&self, game: &sim::game::Game) -> sim::RunConfig {
        sim::RunConfig {
            rng: self.mode(),
            keep_log: true,
            turbo: self.turbo && !self.accurate_time && game.backend.turbo_supported(),
            accurate_time: self.accurate_time,
            native: self.native && !self.accurate_time && sim::native::Native::supports(game),
            ..Default::default()
        }
    }

    /// "5,000 battles · authentic · seed 1"
    pub fn settings_text(&self) -> String {
        let n = if self.use_ci { format!("until ±{} pt (at most {})", self.ci, group(self.runs)) } else { format!("{} battles", group(self.runs)) };
        let extra = if self.accurate_time {
            " · accurate time"
        } else if self.turbo {
            " · turbo"
        } else {
            ""
        };
        format!("{n} · {} · seed {}{extra}", mode_name(self.mode()), self.seed)
    }
}

/// How a run mode is named in the app: "native" is the native engine (parity mode).
pub fn mode_name(mode: RngMode) -> &'static str {
    match mode {
        RngMode::Authentic => "authentic",
        RngMode::Ideal => "ideal",
        RngMode::Parity => "native",
    }
}

/// A count with its thousands apart: 20000 -> "20,000". Every count the app shows is written
/// so, except in the strips of choices ([`short_count`]).
pub fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// [`group`] for a number with `decimals` places: 38321.64 at 1 -> "38,321.6".
pub fn group_decimal(x: f64, decimals: usize) -> String {
    let s = format!("{x:.decimals$}");
    let (sign, s) = s.strip_prefix('-').map_or(("", s.as_str()), |rest| ("-", rest));
    let (int, frac) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    let int = int.parse().map_or_else(|_| int.to_string(), group);
    match frac {
        Some(f) => format!("{sign}{int}.{f}"),
        None => format!("{sign}{int}"),
    }
}

/// A count short, for the strips of choices (segmented toggles), where room is tight:
/// 500 -> "500", 5000 -> "5k", 3305 -> "3.3k", 12345 -> "12k", 1000000 -> "1m". Under ten
/// thousand (or ten million) one decimal is kept, unless it is 0.
pub fn short_count(n: u64) -> String {
    fn short(v: f64, unit: &str) -> String {
        let s = if v < 9.95 { format!("{v:.1}") } else { format!("{v:.0}") };
        format!("{}{unit}", s.strip_suffix(".0").unwrap_or(&s))
    }
    match n {
        n if n < 1000 => n.to_string(),
        // 999,500 and up would round to "1000k".
        n if n < 999_500 => short(n as f64 / 1e3, "k"),
        n => short(n as f64 / 1e6, "m"),
    }
}

fn root(sub: &str) -> Option<PathBuf> {
    let d = prefs::dir()?.join(sub);
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    write_bytes(path, &serde_json::to_vec_pretty(value)?)
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// "2026-10-03T14:05:09Z" -> "20261003-140509", for folder names that sort by time.
fn stamp(t: &str) -> String {
    t.chars().filter(|c| c.is_ascii_digit() || *c == 'T').collect::<String>().replace('T', "-")
}

// -------------------------------------------------------------------------------------------------
// Saved tests

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedTest {
    pub saved: String,
    pub spec: TestSpec,
    #[serde(skip)]
    pub path: PathBuf,
}

pub fn tests() -> Vec<SavedTest> {
    let Some(dir) = root("tests") else { return vec![] };
    let mut out: Vec<SavedTest> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| {
            let mut t: SavedTest = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
            t.path = e.path();
            Some(t)
        })
        .collect();
    out.sort_by(|a, b| b.saved.cmp(&a.saved));
    out
}

/// Save a test under its name, replacing one saved under the same name.
pub fn save_test(spec: &TestSpec) -> Result<PathBuf> {
    let dir = root("tests").context("no folder for saved tests")?;
    let name = slug(&spec.name);
    let path = dir.join(format!("{}.json", if name == "issue" { "test".into() } else { name }));
    write_json(&path, &SavedTest { saved: now(), spec: spec.clone(), path: PathBuf::new() })?;
    Ok(path)
}

pub fn delete(path: &Path) -> Result<()> {
    if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) }.with_context(|| format!("deleting {}", path.display()))
}

// -------------------------------------------------------------------------------------------------
// The queue

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QueueStatus {
    Waiting,
    Running,
    Done,
    Failed,
    Stopped,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: u64,
    pub added: String,
    pub spec: TestSpec,
    pub status: QueueStatus,
    #[serde(default)]
    pub note: String,
    /// The result's folder once it has run.
    #[serde(default)]
    pub result: Option<PathBuf>,
}

fn queue_file() -> Option<PathBuf> {
    Some(root("")?.join("queue.json"))
}

pub fn load_queue() -> Vec<QueueItem> {
    let Some(f) = queue_file() else { return vec![] };
    let mut q: Vec<QueueItem> = std::fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    // The app closed mid-run: that item starts over.
    for i in &mut q {
        if i.status == QueueStatus::Running {
            i.status = QueueStatus::Waiting;
        }
    }
    q
}

pub fn save_queue(q: &[QueueItem]) -> Result<()> {
    write_json(&queue_file().context("no folder for the queue")?, &q)
}

// -------------------------------------------------------------------------------------------------
// Results

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResultMeta {
    pub finished: String,
    /// "run" (Run pressed) or "queue".
    pub source: String,
    pub spec: TestSpec,
    pub battles: u64,
    pub wins: u64,
    pub losses: u64,
    pub draws: u64,
    pub stalled: u64,
    pub win_rate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub elapsed: f64,
    /// Frames from the save state to the top of turn 1 (the first attempt's opening), as the
    /// battle was prepared for the run; 0 in results saved before it was kept.
    #[serde(default)]
    pub opening_frames: u64,
    #[serde(skip)]
    pub dir: PathBuf,
    /// What its battles take on disk, as `results` found it; `None` once they are cleared.
    #[serde(skip)]
    pub records_size: Option<u64>,
}

pub fn results() -> Vec<ResultMeta> {
    let Some(dir) = root("results") else { return vec![] };
    let mut out: Vec<ResultMeta> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| result_at(&e.path())).collect();
    for m in &mut out {
        m.records_size = std::fs::metadata(m.dir.join("records.json")).ok().map(|f| f.len());
    }
    out.sort_by(|a, b| b.finished.cmp(&a.finished));
    out
}

/// The result saved in `dir`; read again only when its `result.json` has changed since.
pub fn result_at(dir: &Path) -> Option<ResultMeta> {
    type Seen = std::collections::HashMap<PathBuf, (std::time::SystemTime, u64, ResultMeta)>;
    static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);
    let file = dir.join("result.json");
    let stat = std::fs::metadata(&file).ok()?;
    let (modified, len) = (stat.modified().ok()?, stat.len());
    if let Some((t, n, m)) = SEEN.lock().unwrap().as_ref().and_then(|s| s.get(&file))
        && (*t, *n) == (modified, len)
    {
        return Some(m.clone());
    }
    let mut m: ResultMeta = serde_json::from_slice(&std::fs::read(&file).ok()?).ok()?;
    m.dir = dir.to_owned();
    SEEN.lock().unwrap().get_or_insert_default().insert(file, (modified, len, m.clone()));
    Some(m)
}

/// Write a finished run (on the calling thread; the records can be large).
pub fn save_result(meta: &ResultMeta, records: &[RunRecord]) -> Result<PathBuf> {
    let dir = new_result_dir(meta)?;
    write_result(&dir, meta, records)?;
    Ok(dir)
}

/// The folder a result goes in, made now (so where it is is known before it is written).
pub fn new_result_dir(meta: &ResultMeta) -> Result<PathBuf> {
    let root = root("results").context("no folder for results")?;
    let name = slug(&meta.spec.name);
    let base = format!("{}-{}", stamp(&meta.finished), if name == "issue" { "run".into() } else { name });
    let dir = (1..).map(|n| if n == 1 { root.join(&base) } else { root.join(format!("{base}-{n}")) }).find(|p| !p.exists()).unwrap();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Write a result into its folder (`new_result_dir`).
pub fn write_result(dir: &Path, meta: &ResultMeta, records: &[RunRecord]) -> Result<()> {
    write_bytes(&dir.join("records.json"), &records_json(records, LOGS_KEPT.load(Ordering::Relaxed))?)?;
    let written = write_json(&dir.join("result.json"), meta);
    SAVES.fetch_add(1, Ordering::Relaxed);
    written
}

/// How many battles of a result are saved with their turn log (Settings, Disk space).
static LOGS_KEPT: AtomicU64 = AtomicU64::new(crate::storage::ALL_LOGS);
/// Results written since the app opened.
static SAVES: AtomicU64 = AtomicU64::new(0);

pub fn keep_logs(battles: u64) {
    LOGS_KEPT.store(battles, Ordering::Relaxed);
}

/// Goes up as each result is written, so the disk space is measured again.
pub fn saves() -> u64 {
    SAVES.load(Ordering::Relaxed)
}

/// The battles as JSON, the first `logs` of them with their turn log. Not indented, unlike the
/// small files: 100,000 battles were 1.4 GB, most of it spaces.
fn records_json(records: &[RunRecord], logs: u64) -> Result<Vec<u8>> {
    let mut out = vec![b'['];
    for (i, r) in records.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        if (i as u64) < logs || r.log.is_empty() {
            serde_json::to_writer(&mut out, r)?;
        } else {
            let mut short = r.clone();
            short.log = vec![];
            serde_json::to_writer(&mut out, &short)?;
        }
    }
    out.push(b']');
    Ok(out)
}

/// Whether a finished result's battles were cleared: its numbers are written last, so one that
/// has them and no battles had them deleted.
pub fn battles_cleared(dir: &Path) -> bool {
    dir.join("result.json").is_file() && !dir.join("records.json").exists()
}

/// One result's numbers, from its folder.
pub fn read_meta(dir: &Path) -> Option<ResultMeta> {
    let mut m: ResultMeta = serde_json::from_slice(&std::fs::read(dir.join("result.json")).ok()?).ok()?;
    m.dir = dir.to_owned();
    Some(m)
}

pub fn load_records(dir: &Path) -> Result<Vec<RunRecord>> {
    let bytes = std::fs::read(dir.join("records.json")).with_context(|| format!("reading {}", dir.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Past the first few battles the turn logs are left out, and nothing else.
    #[test]
    fn turn_logs_are_kept_for_the_first_battles() {
        let record: RunRecord = serde_json::from_str(
            r#"{"run":0,"outcome":"Loss","stall_reason":null,"turns":1,"frames":7,"my_hp":0,"my_max_hp":200,"foe_slot":1,"foe_species":196,"foes_left":5,"ko":null,"interrupts":[[1,0]],"fallbacks":3,
            "log":[{"turn":1,"foe_slot":0,"foe_species":25,"my_move":174,"reason":"x","foe_move":204,"my_hp":196,"foe_hp":170,"my_status":"none","foe_status":"none","my_stages":[0,0,0,0,0,0,0],"hits":[]}]}"#,
        )
        .unwrap();
        let records: Vec<RunRecord> = (0..3).map(|run| RunRecord { run, ..record.clone() }).collect();
        for (logs, want) in [(0, [0, 0, 0]), (2, [1, 1, 0]), (u64::MAX, [1, 1, 1])] {
            let got: Vec<RunRecord> = serde_json::from_slice(&records_json(&records, logs).unwrap()).unwrap();
            assert_eq!(got.iter().map(|r| r.log.len()).collect::<Vec<_>>(), want);
            assert!(got.iter().enumerate().all(|(i, r)| (r.run, r.frames, r.fallbacks) == (i as u64, 7, 3)));
        }
        assert_eq!(records_json(&records, u64::MAX).unwrap(), serde_json::to_vec(&records).unwrap());
        assert_eq!(records_json(&[], 5).unwrap(), b"[]");
    }

    #[test]
    fn helpers() {
        assert_eq!(group(20000), "20,000");
        assert_eq!(group(50), "50");
        assert_eq!(group(999), "999");
        assert_eq!(group(1000), "1,000");
        assert_eq!(group(177_172), "177,172");
        assert_eq!(group(1000000), "1,000,000");
        assert_eq!(group_decimal(38321.64, 1), "38,321.6");
        assert_eq!(group_decimal(999.96, 1), "1,000.0");
        assert_eq!(group_decimal(0.3, 1), "0.3");
        assert_eq!(group_decimal(-1234.5, 1), "-1,234.5");
        assert_eq!(group_decimal(1234.4, 0), "1,234");
        assert_eq!(stamp("2026-10-03T14:05:09Z"), "20261003-140509");
        assert_eq!([50, 500, 1000, 5000, 100_000, 1_000_000, 1500].map(short_count), ["50", "500", "1k", "5k", "100k", "1m", "1.5k"]);
        // Counts in a strip of choices: one decimal under ten of the unit, none above.
        assert_eq!([0, 999, 3305, 6695, 9949, 9950, 12_345, 177_172, 999_499, 999_500, 1_234_567, 12_345_678].map(short_count), ["0", "999", "3.3k", "6.7k", "9.9k", "10k", "12k", "177k", "999k", "1m", "1.2m", "12m"]);
        let spec = TestSpec { runs: 5000, seed: 3, ..Default::default() };
        assert_eq!(spec.settings_text(), "5,000 battles · authentic · seed 3");
        // An old queue file without the newer fields still loads.
        let item: QueueItem = serde_json::from_str(r#"{"id":1,"added":"x","spec":{"name":"a"},"status":"waiting"}"#).unwrap();
        assert_eq!(item.status, QueueStatus::Waiting);
    }
}
