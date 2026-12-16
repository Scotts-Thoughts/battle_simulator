//! Remembered between launches: the last files, recent files and run settings, in a small
//! key=value file under %APPDATA%\battlesim (or ~/.config/battlesim).

use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Prefs {
    pub state: String,
    pub strategy: String,
    pub recent_states: Vec<String>,
    pub recent_strategies: Vec<String>,
    pub runs: u64,
    pub use_ci: bool,
    pub ci: f64,
    pub ideal: bool,
    /// Battles on the native engine: the default, so a fresh install starts on it; a saved
    /// choice of authentic or ideal is kept.
    pub native: bool,
    pub turbo: bool,
    pub fast: bool,
    /// Time battles as played and show the expected time to win (see `RunConfig::accurate_time`).
    pub accurate_time: bool,
    pub threads: usize,
    pub seed: u64,
    pub rom: String,
    pub sym: String,
    pub boot_rom: String,
    /// Show the strategy's text beside the cards.
    pub show_text: bool,
    /// Comparing variants: until a clear winner (else a fixed number of battles each).
    pub compare_until_clear: bool,
    /// Battles each, for a fixed comparison.
    pub compare_runs: u64,
    /// The most battles each, until a clear winner.
    pub compare_cap: u64,
    /// Battles at each level, testing across levels.
    pub levels_runs: u64,
    /// The win rate (%) a test across levels aims for: its graphic picks out the first level
    /// that reaches it.
    pub levels_target: u8,
    /// Battles at each EV value, testing across EVs.
    pub evs_runs: u64,
    /// The stat tested across EVs (0-5: HP, Atk, Def, Spe, SpA, SpD; 4 is Special in
    /// Generations 1 and 2).
    pub ev_stat: u8,
    /// Battles at each PP value, testing across PP.
    pub pps_runs: u64,
    /// Graphics: win rate axes always 0-100% (else zoomed to the data).
    pub graphics_full_axis: bool,
    /// The XP router route last opened (reopened on launch).
    pub route: String,
    /// The replay whose battles were listed on 2 Configure (listed again on launch): blank once
    /// it was closed, `None` in prefs from before it was kept.
    pub replay: Option<String>,
    /// Battles for each of the route's battles, testing a route.
    pub route_runs: u64,
    /// ScottsThoughtsData's `win_rate_graphic.py`, which draws a test across levels as a graphic.
    pub graphic_script: String,
    /// The app takes on the loaded Pokémon's colour, as the STP graphics take each run's.
    pub run_colour: bool,
    /// Where graphics were last exported to.
    pub graphics_dir: String,
    /// The most past runs should take on disk, in GB (0: no limit).
    pub storage_limit: u32,
    /// Over the limit, clear the oldest runs' battles without asking (else only warn).
    pub storage_auto: bool,
    /// How many battles of a run are saved with their turn log (`storage::ALL_LOGS`: every one).
    pub logs_kept: u64,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            state: String::new(),
            strategy: String::new(),
            recent_states: vec![],
            recent_strategies: vec![],
            // Native's 10K, as long as authentic's 250 (see `app::run_presets`).
            runs: 10_000,
            use_ci: false,
            ci: 1.0,
            ideal: false,
            native: true,
            turbo: false,
            fast: true,
            accurate_time: false,
            threads: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4),
            seed: 1,
            rom: String::new(),
            sym: String::new(),
            boot_rom: String::new(),
            show_text: false,
            compare_until_clear: true,
            compare_runs: 1000,
            compare_cap: 5000,
            levels_runs: 500,
            levels_target: 50,
            evs_runs: 500,
            ev_stat: 1,
            pps_runs: 500,
            graphics_full_axis: false,
            route: String::new(),
            replay: None,
            route_runs: 300,
            graphic_script: String::new(),
            run_colour: true,
            graphics_dir: String::new(),
            storage_limit: 10,
            storage_auto: false,
            logs_kept: 10_000,
        }
    }
}

const RECENT: usize = 6;

/// Where the app keeps its own files: prefs, saved tests, the queue, past results.
pub fn dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("battlesim"))
}

fn file() -> Option<PathBuf> {
    Some(dir()?.join("gui.prefs"))
}

fn list(s: &str) -> Vec<String> {
    s.split('\t').filter(|p| !p.is_empty() && Path::new(p).exists()).map(str::to_owned).collect()
}

impl Prefs {
    pub fn load() -> Prefs {
        file().and_then(|path| std::fs::read_to_string(path).ok()).map(|text| Prefs::parse(&text)).unwrap_or_default()
    }

    fn parse(text: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "state" => p.state = v.into(),
                "strategy" => p.strategy = v.into(),
                "recent_states" => p.recent_states = list(v),
                "recent_strategies" => p.recent_strategies = list(v),
                "runs" => p.runs = v.parse().unwrap_or(p.runs),
                "use_ci" => p.use_ci = v == "1",
                "ci" => p.ci = v.parse().unwrap_or(p.ci),
                "ideal" => p.ideal = v == "1",
                "native" => p.native = v == "1",
                "turbo" => p.turbo = v == "1",
                "fast" => p.fast = v != "0",
                "accurate_time" => p.accurate_time = v == "1",
                "threads" => p.threads = v.parse().unwrap_or(p.threads),
                "seed" => p.seed = v.parse().unwrap_or(p.seed),
                "rom" => p.rom = v.into(),
                "sym" => p.sym = v.into(),
                "boot_rom" => p.boot_rom = v.into(),
                "show_text" => p.show_text = v == "1",
                "compare_until_clear" => p.compare_until_clear = v == "1",
                "compare_runs" => p.compare_runs = v.parse().unwrap_or(p.compare_runs),
                "compare_cap" => p.compare_cap = v.parse().unwrap_or(p.compare_cap),
                "levels_runs" => p.levels_runs = v.parse().unwrap_or(p.levels_runs),
                "evs_runs" => p.evs_runs = v.parse().unwrap_or(p.evs_runs),
                "ev_stat" => p.ev_stat = v.parse::<u8>().map(|t| t.min(5)).unwrap_or(p.ev_stat),
                "pps_runs" => p.pps_runs = v.parse().unwrap_or(p.pps_runs),
                "graphics_full_axis" => p.graphics_full_axis = v == "1",
                "levels_target" => p.levels_target = v.parse::<u8>().map(|t| t.clamp(1, 100)).unwrap_or(p.levels_target),
                "route" => p.route = v.into(),
                "replay" => p.replay = Some(v.into()),
                "route_runs" => p.route_runs = v.parse().unwrap_or(p.route_runs),
                "graphic_script" => p.graphic_script = v.into(),
                "run_colour" => p.run_colour = v != "0",
                "graphics_dir" => p.graphics_dir = v.into(),
                "storage_limit" => p.storage_limit = v.parse().unwrap_or(p.storage_limit),
                "storage_auto" => p.storage_auto = v == "1",
                "logs_kept" => p.logs_kept = v.parse().unwrap_or(p.logs_kept),
                _ => {}
            }
        }
        if !p.state.is_empty() && !Path::new(&p.state).exists() {
            p.state.clear();
        }
        if !p.strategy.is_empty() && !Path::new(&p.strategy).exists() {
            p.strategy.clear();
        }
        if !p.route.is_empty() && !Path::new(&p.route).exists() {
            p.route.clear();
        }
        if let Some(r) = p.replay.as_mut().filter(|r| !Path::new(r.as_str()).exists()) {
            r.clear();
        }
        p
    }

    pub fn save(&self) {
        let Some(path) = file() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, self.text());
    }

    fn text(&self) -> String {
        let b = |x: bool| if x { "1" } else { "0" };
        format!(
            "state={}\nstrategy={}\nrecent_states={}\nrecent_strategies={}\nruns={}\nuse_ci={}\nci={}\nideal={}\nturbo={}\nfast={}\naccurate_time={}\nthreads={}\nseed={}\nrom={}\nsym={}\nboot_rom={}\nshow_text={}\ncompare_until_clear={}\ncompare_runs={}\ncompare_cap={}\nlevels_runs={}\nlevels_target={}\ngraphics_full_axis={}\nroute={}\nroute_runs={}\nnative={}\ngraphic_script={}\nrun_colour={}\ngraphics_dir={}\nevs_runs={}\nev_stat={}\npps_runs={}\nstorage_limit={}\nstorage_auto={}\nlogs_kept={}\n{}",
            self.state,
            self.strategy,
            self.recent_states.join("\t"),
            self.recent_strategies.join("\t"),
            self.runs,
            b(self.use_ci),
            self.ci,
            b(self.ideal),
            b(self.turbo),
            b(self.fast),
            b(self.accurate_time),
            self.threads,
            self.seed,
            self.rom,
            self.sym,
            self.boot_rom,
            b(self.show_text),
            b(self.compare_until_clear),
            self.compare_runs,
            self.compare_cap,
            self.levels_runs,
            self.levels_target,
            b(self.graphics_full_axis),
            self.route,
            self.route_runs,
            b(self.native),
            self.graphic_script,
            b(self.run_colour),
            self.graphics_dir,
            self.evs_runs,
            self.ev_stat,
            self.pps_runs,
            self.storage_limit,
            b(self.storage_auto),
            self.logs_kept,
            self.replay.as_ref().map(|r| format!("replay={r}\n")).unwrap_or_default()
        )
    }

    pub fn touch_state(&mut self, p: &str) {
        self.state = p.to_owned();
        push_recent(&mut self.recent_states, p);
    }

    pub fn touch_strategy(&mut self, p: &str) {
        self.strategy = p.to_owned();
        push_recent(&mut self.recent_strategies, p);
    }
}

fn push_recent(list: &mut Vec<String>, p: &str) {
    list.retain(|x| x != p);
    list.insert(0, p.to_owned());
    list.truncate(RECENT);
}

/// The file name part of a path, for compact display.
pub fn file_name(p: &str) -> String {
    Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_owned())
}

/// The directory part of a path, shortened to its first and last two components.
pub fn short_dir(p: &str) -> String {
    let Some(dir) = Path::new(p).parent() else { return String::new() };
    let parts: Vec<String> = dir.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).filter(|c| c != "\\" && c != "/").collect();
    if parts.len() <= 3 {
        return dir.display().to_string();
    }
    format!("{}\\…\\{}\\{}", parts[0], parts[parts.len() - 2], parts[parts.len() - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh install starts on the native engine; a saved authentic or ideal choice is kept.
    #[test]
    fn native_is_the_default_engine() {
        let p = Prefs::default();
        assert!(p.native && !p.ideal);
        assert_eq!(Prefs::parse("").runs, 10_000);
        let authentic = Prefs { native: false, runs: 250, ..Prefs::default() };
        let back = Prefs::parse(&authentic.text());
        assert!(!back.native && !back.ideal);
        assert_eq!(back.runs, 250);
        let ideal = Prefs::parse(&Prefs { native: false, ideal: true, ..Prefs::default() }.text());
        assert!(!ideal.native && ideal.ideal);
    }

    /// The disk space settings come back; prefs from before them only warn.
    #[test]
    fn disk_space_settings_are_kept() {
        let old = Prefs::parse("runs=5");
        assert!(old.storage_limit == 10 && !old.storage_auto && old.logs_kept == 10_000);
        let p = Prefs { storage_limit: 0, storage_auto: true, logs_kept: u64::MAX, ..Prefs::default() };
        let back = Prefs::parse(&p.text());
        assert_eq!((back.storage_limit, back.storage_auto, back.logs_kept), (0, true, u64::MAX));
    }

    /// The replay comes back with the prefs while its file is there, and one that was closed
    /// stays apart from prefs that never kept one.
    #[test]
    fn the_replay_is_kept() {
        let dir = use_temp_dir();
        let replay = dir.join("kept.replay");
        std::fs::write(&replay, b"x").unwrap();
        let mut p = Prefs::default();
        assert_eq!(Prefs::parse(&p.text()).replay, None);
        p.replay = Some(replay.display().to_string());
        p.graphics_dir = "somewhere".into();
        let back = Prefs::parse(&p.text());
        assert_eq!((back.replay, back.graphics_dir), (p.replay.clone(), p.graphics_dir.clone()));
        p.replay = Some(String::new());
        assert_eq!(Prefs::parse(&p.text()).replay, Some(String::new()));
        p.replay = Some(dir.join("gone.replay").display().to_string());
        assert_eq!(Prefs::parse(&p.text()).replay, Some(String::new()), "its file is gone");
    }
}

/// For tests that write the app's files: one temporary folder for the whole test run, set as
/// APPDATA once (tests run in parallel, so they share it rather than each setting their own).
#[cfg(test)]
pub fn use_temp_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = std::env::temp_dir().join(format!("battlesim-gui-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        unsafe { std::env::set_var("APPDATA", &d) };
        d
    })
    .clone()
}
