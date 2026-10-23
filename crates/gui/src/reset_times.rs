//! Each battle's reset time, for accurate time accounting's expected time to win
//! (`sim::reset`): measured once from its save state, or typed in where it cannot be (a state
//! saved in battle). Kept by the save state's contents in `reset-times.json` next to the prefs.

use crate::prefs;
use serde::{Deserialize, Serialize};
use sim::reset::{PLAY_SPEED, ResetTiming};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResetTime {
    pub measured: Option<ResetTiming>,
    /// Seconds typed in: a reset as the player times it (power on to the battle's first turn).
    pub typed: Option<f64>,
    /// Why it could not be measured.
    pub error: Option<String>,
}

impl ResetTime {
    /// Seconds a reset takes: the typed time if there is one, else the measured one at the play
    /// speed.
    pub fn seconds(&self) -> Option<f64> {
        self.typed.or_else(|| self.measured.as_ref().map(|m| m.reset_frames as f64 / m.fps / PLAY_SPEED))
    }
}

fn file() -> Option<PathBuf> {
    Some(prefs::dir()?.join("reset-times.json"))
}

fn all() -> BTreeMap<String, ResetTime> {
    file().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The reset time kept for the save state with this SHA-1.
pub fn get(hash: &str) -> Option<ResetTime> {
    all().remove(hash)
}

/// Keep `time` for the save state with this SHA-1.
pub fn put(hash: &str, time: &ResetTime) {
    let Some(path) = file() else { return };
    let mut all = all();
    all.insert(hash.to_owned(), time.clone());
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(&all) {
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_wins_over_measured() {
        let measured = ResetTiming { reset_frames: 1200, continue_frames: 500, talk_frames: 700, opening_frames: 700, fps: 60.0 };
        let mut t = ResetTime { measured: Some(measured), ..Default::default() };
        assert_eq!(t.seconds(), Some(5.0));
        t.typed = Some(12.5);
        assert_eq!(t.seconds(), Some(12.5));
        assert_eq!(ResetTime::default().seconds(), None);
    }

    #[test]
    fn kept_by_hash() {
        prefs::use_temp_dir();
        let t = ResetTime { typed: Some(30.0), ..Default::default() };
        put("abc", &t);
        assert_eq!(get("abc"), Some(t));
        assert_eq!(get("other"), None);
    }
}
