//! How much room the app's files take, and clearing the battles of past runs.
//!
//! Nearly all of it is `results\<run>\records.json`, every battle of a run with its turns: a run
//! of 100,000 battles with every turn log is about 1.5 GB, its numbers (`result.json`) under 2 KB.
//! So clearing a run deletes its battles and keeps its numbers under History, unless the whole run
//! is to go. Only folders directly in `results` that hold a finished run are ever touched.

use crate::prefs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// One GB as Explorer counts it.
pub const GB: u64 = 1 << 30;

/// The limits one click away, in GB (0: no limit).
pub const LIMITS: [u32; 6] = [5, 10, 25, 50, 100, 0];

/// How many battles of a run keep their turn log, one click away ([`ALL_LOGS`]: every battle).
pub const LOGS: [u64; 4] = [0, 1_000, 10_000, ALL_LOGS];
pub const ALL_LOGS: u64 = u64::MAX;

/// One finished run on disk.
#[derive(Clone, Debug)]
pub struct Run {
    pub dir: PathBuf,
    /// When it was saved.
    pub saved: SystemTime,
    /// What its battles take; 0 once they are cleared.
    pub battles: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Usage {
    /// Finished runs, oldest first.
    pub runs: Vec<Run>,
    /// Everything in `results`.
    pub results: u64,
    /// Save states made from replays.
    pub replays: u64,
    /// The whole folder.
    pub total: u64,
}

impl Usage {
    /// The runs whose battles to clear, oldest first, for `results` to fit in `limit` bytes. The
    /// newest run is always kept, however big.
    pub fn to_fit(&self, limit: u64) -> Vec<Run> {
        let mut left = self.results;
        let older = &self.runs[..self.runs.len().saturating_sub(1)];
        let mut out = vec![];
        for r in older.iter().filter(|r| r.battles > 0) {
            if left <= limit {
                break;
            }
            left = left.saturating_sub(r.battles);
            out.push(r.clone());
        }
        out
    }

    /// The runs saved longer than `age` ago (`None`: all of them): those that still have battles,
    /// or with `whole` every one.
    pub fn older(&self, age: Option<Duration>, whole: bool) -> Vec<Run> {
        let now = SystemTime::now();
        let old = |r: &&Run| age.is_none_or(|a| now.duration_since(r.saved).is_ok_and(|d| d > a));
        self.runs.iter().filter(old).filter(|r| whole || r.battles > 0).cloned().collect()
    }
}

pub fn bytes_of(runs: &[Run]) -> u64 {
    runs.iter().map(|r| r.battles).sum()
}

/// "242 GB", "1.4 GB", "88 MB", "under 1 MB".
pub fn size(bytes: u64) -> String {
    let gb = bytes as f64 / GB as f64;
    let mb = gb * 1024.0;
    if gb >= 9.95 {
        format!("{gb:.0} GB")
    } else if mb >= 999.5 {
        format!("{gb:.1} GB")
    } else if mb >= 1.0 {
        format!("{mb:.0} MB")
    } else if bytes == 0 {
        "0 MB".into()
    } else {
        "under 1 MB".into()
    }
}

/// Everything under `dir`, not following links.
fn folder_size(dir: &Path) -> u64 {
    let mut total = 0;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            total += folder_size(&e.path());
        } else if kind.is_file() {
            total += e.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    total
}

/// Measure the app's folder (a moment, with thousands of runs: not on the UI's thread).
pub fn measure() -> Usage {
    prefs::dir().map(|d| measure_in(&d)).unwrap_or_default()
}

fn measure_in(root: &Path) -> Usage {
    let mut u = Usage::default();
    for e in std::fs::read_dir(root.join("results")).into_iter().flatten().flatten() {
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let dir = e.path();
        u.results += folder_size(&dir);
        // Written last, so a run still being saved has none yet.
        let Some(saved) = std::fs::metadata(dir.join("result.json")).ok().and_then(|m| m.modified().ok()) else { continue };
        let battles = std::fs::metadata(dir.join("records.json")).map(|m| m.len()).unwrap_or(0);
        u.runs.push(Run { dir, saved, battles });
    }
    u.runs.sort_by(|a, b| (a.saved, &a.dir).cmp(&(b.saved, &b.dir)));
    u.replays = folder_size(&root.join("replays"));
    let rest: u64 = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name() != "results" && e.file_name() != "replays")
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => folder_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum();
    u.total = u.results + u.replays + rest;
    u
}

/// What clearing did.
#[derive(Clone, Debug, Default)]
pub struct Cleared {
    pub runs: usize,
    pub bytes: u64,
    /// Runs that could not be cleared, and why the first one could not.
    pub failed: usize,
    pub error: String,
}

/// Delete the battles of `runs` for good, or with `whole` the runs altogether.
pub fn clear(runs: &[Run], whole: bool) -> Cleared {
    prefs::dir().map(|d| clear_in(&d, runs, whole)).unwrap_or_default()
}

fn clear_in(root: &Path, runs: &[Run], whole: bool) -> Cleared {
    let results = root.join("results");
    let mut done = Cleared::default();
    for r in runs {
        if r.dir.parent() != Some(results.as_path()) || !r.dir.join("result.json").is_file() {
            continue;
        }
        let gone = if whole { std::fs::remove_dir_all(&r.dir) } else { std::fs::remove_file(r.dir.join("records.json")) };
        match gone {
            Ok(()) => {
                done.runs += 1;
                done.bytes += r.battles;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                if done.failed == 0 {
                    done.error = format!("{}: {e}", r.dir.display());
                }
                done.failed += 1;
            }
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of three runs, oldest first, with 100, 200 and 300 bytes of battles, beside a run
    /// still being saved and a replay's state.
    fn folder(name: &str) -> PathBuf {
        let root = prefs::use_temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        for (i, n) in [100usize, 200, 300].into_iter().enumerate() {
            let dir = root.join("results").join(format!("run-{i}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("records.json"), vec![b' '; n]).unwrap();
            std::fs::write(dir.join("result.json"), b"{}").unwrap();
            let age = Duration::from_secs(86_400 * (40 - 15 * i as u64));
            std::fs::File::options().write(true).open(dir.join("result.json")).unwrap().set_modified(SystemTime::now() - age).unwrap();
        }
        std::fs::create_dir_all(root.join("results").join("saving")).unwrap();
        std::fs::write(root.join("results").join("saving").join("records.tmp"), [0; 50]).unwrap();
        std::fs::create_dir_all(root.join("replays").join("a")).unwrap();
        std::fs::write(root.join("replays").join("a").join("x.save_state"), [0; 70]).unwrap();
        std::fs::write(root.join("gui.prefs"), [0; 5]).unwrap();
        root
    }

    #[test]
    fn measures_and_picks_the_oldest() {
        let u = measure_in(&folder("storage-measure"));
        assert_eq!((u.results, u.replays, u.total), (656, 70, 731));
        let sizes = |runs: Vec<Run>| runs.iter().map(|r| r.battles).collect::<Vec<_>>();
        assert_eq!(sizes(u.runs.clone()), [100, 200, 300]);
        assert!(u.to_fit(656).is_empty());
        assert_eq!(sizes(u.to_fit(600)), [100]);
        assert_eq!(sizes(u.to_fit(500)), [100, 200]);
        assert_eq!(sizes(u.to_fit(0)), [100, 200], "the newest run stays");
        assert!(Usage::default().to_fit(0).is_empty());
        // Saved 40, 25 and 10 days ago.
        let days = |n: u64| Some(Duration::from_secs(86_400 * n));
        assert_eq!(sizes(u.older(days(30), false)), [100]);
        assert_eq!(sizes(u.older(days(20), false)), [100, 200]);
        assert_eq!(sizes(u.older(None, false)), [100, 200, 300]);
    }

    /// Clearing keeps a run's numbers; removing it takes the folder; nothing outside `results`
    /// and no run still being saved is touched.
    #[test]
    fn clears_battles_and_keeps_the_numbers() {
        let root = folder("storage-clear");
        let results = root.join("results");
        let state = root.join("replays").join("a");
        let saving = Run { dir: results.join("saving"), saved: SystemTime::now(), battles: 50 };
        let outside = Run { dir: state.clone(), saved: SystemTime::now(), battles: 70 };
        let mut runs = measure_in(&root).runs[..2].to_vec();
        runs.extend([outside.clone(), saving.clone()]);
        let done = clear_in(&root, &runs, false);
        assert_eq!((done.runs, done.bytes, done.failed), (2, 300, 0));
        assert!(results.join("run-0").join("result.json").is_file() && !results.join("run-0").join("records.json").exists());
        assert!(results.join("run-2").join("records.json").is_file());
        let u = measure_in(&root);
        assert_eq!((u.runs.len(), u.older(None, false).len(), u.older(None, true).len()), (3, 1, 3));
        let mut all = u.older(None, true);
        all.extend([outside, saving]);
        assert_eq!(clear_in(&root, &all, true).runs, 3);
        assert!(!results.join("run-0").exists());
        assert!(results.join("saving").join("records.tmp").is_file() && state.join("x.save_state").is_file());
    }

    #[test]
    fn sizes_read_as_explorer_has_them() {
        assert_eq!([0u64, 500, 88 << 20, 3 * GB / 2, 242 * GB].map(size), ["0 MB", "under 1 MB", "88 MB", "1.5 GB", "242 GB"]);
    }
}
