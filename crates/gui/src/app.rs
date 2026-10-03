//! The desktop app: Setup, Strategy and Results screens under one always-visible run bar, over
//! the same libraries as the CLI.
//!
//! Fewer clicks: files load the moment they are picked (or dropped on the window), the last
//! state and strategy reopen on launch, the run controls sit in the top bar on every screen
//! (Ctrl+Enter runs, Esc stops), Ctrl+S saves, and the summarizer's example runs are one-click
//! watch chips on the results screen.

use crate::form::{FormCtx, display_name, section_ui, summary as section_summary};
use crate::prefs::{self, Prefs};
use crate::theme;
use crate::viewer::{Viewer, ViewerJob, turn_log_ui};
use sim::driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
use sim::game::{Game, GamePaths};
use sim::prepare::{Prepared, SetupOptions};
use sim::runner::{Progress, Runner, StopRule};
use sim::stats::{ExampleKind, Summary};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};
use strategy::Strategy;
use strategy::ast::{MoveRef, Repeat, Section, Step, Target};

#[derive(Copy, Clone, PartialEq, Eq)]
enum Screen {
    Setup,
    Strategy,
    Results,
}

struct Job {
    progress: Arc<Mutex<Progress>>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<Vec<RunRecord>>>,
    max_runs: u64,
    strategy: Strategy,
    mode: RngMode,
    turbo: bool,
    seed: u64,
    started: Instant,
}

struct Results {
    records: Vec<RunRecord>,
    summary: Summary,
    strategy: Strategy,
    mode: RngMode,
    turbo: bool,
    seed: u64,
    elapsed: f64,
}

/// One finished run of this session, for comparing strategy changes.
struct HistoryEntry {
    finished: Instant,
    file: String,
    strategy: Strategy,
    decided: u64,
    wins: u64,
    win_rate: f64,
    ci_low: f64,
    ci_high: f64,
    mode: RngMode,
    seed: u64,
}

impl HistoryEntry {
    /// Whether two runs differ by more than chance: a two-proportion z-test at 95%.
    fn differs_from(&self, other: &HistoryEntry) -> bool {
        let (n1, n2) = (self.decided as f64, other.decided as f64);
        if n1 == 0.0 || n2 == 0.0 {
            return false;
        }
        let p = (self.wins + other.wins) as f64 / (n1 + n2);
        let se = (p * (1.0 - p) * (1.0 / n1 + 1.0 / n2)).sqrt();
        se > 0.0 && ((self.win_rate - other.win_rate) / se).abs() > 1.96
    }

    /// The enemy sections whose text changed since `before`, e.g. "Snorlax, default".
    fn changed_sections(&self, before: &HistoryEntry) -> String {
        let text = |s: &Strategy| s.sections.iter().map(|x| (x.target.to_string().to_lowercase(), x.to_string())).collect::<Vec<_>>();
        let (a, b) = (text(&before.strategy), text(&self.strategy));
        let mut names: Vec<String> = Vec::new();
        for (t, body) in b.iter() {
            if !a.iter().any(|(t2, body2)| t2 == t && body2 == body) {
                names.push(t.clone());
            }
        }
        for (t, _) in a.iter() {
            if !b.iter().any(|(t2, _)| t2 == t) {
                names.push(format!("−{t}"));
            }
        }
        names.iter().map(|n| display_name(n)).collect::<Vec<_>>().join(", ")
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Filter {
    All,
    Wins,
    Losses,
    Stalled,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum SortBy {
    Run,
    Turns,
    Foe,
    HpLeft,
}

type Loaded = anyhow::Result<(Arc<Game>, Arc<Prepared>)>;

/// A save state being loaded on a background thread (the ROM, the state, then the emulator
/// played up to the first turn).
struct Loading {
    handle: Option<JoinHandle<Loaded>>,
}

pub struct App {
    screen: Screen,
    prefs: Prefs,
    rom: String,
    sym: String,
    boot_rom: String,
    state: String,
    fast: bool,
    opener: String,
    game: Option<Arc<Game>>,
    /// The paths `game` was loaded from, so a changed ROM reloads it.
    game_paths: Option<GamePaths>,
    prepared: Option<Arc<Prepared>>,
    setup_error: Option<String>,
    loading: Option<Loading>,

    strategy_path: Option<PathBuf>,
    text: String,
    parsed: Option<Strategy>,
    problems: Vec<String>,
    validated: Option<Strategy>,
    dirty: bool,
    /// The strategy file's modification time when it was last read or written here.
    strategy_mtime: Option<SystemTime>,
    last_disk_check: Instant,
    /// The file changed on disk while there were unsaved edits here.
    disk_conflict: bool,
    /// A problem's line was clicked: put the editor's cursor there.
    goto_line: Option<usize>,
    /// Set for one frame by "Expand all" / "Collapse all".
    force_open: Option<bool>,

    runs: u64,
    use_ci: bool,
    ci: f64,
    threads: usize,
    seed: u64,
    mode: RngMode,
    turbo: bool,
    job: Option<Job>,
    results: Option<Results>,
    history: Vec<HistoryEntry>,
    filter: Filter,
    sort: SortBy,
    foe_filter: Option<u8>,
    selected: Option<u64>,
    viewer: Option<Viewer>,
    message: Option<(String, Instant)>,
    /// A replay export in progress; set to its result message when done.
    export: Option<Arc<Mutex<Option<String>>>>,
}

impl App {
    pub fn new(paths: GamePaths) -> App {
        let prefs = Prefs::load();
        let defaults = GamePaths::default();
        // Command-line paths win; otherwise the remembered ones; otherwise the defaults.
        let pick = |cli: &Path, saved: &str, default: &Path| {
            if cli != default {
                cli.display().to_string()
            } else if !saved.is_empty() {
                saved.to_owned()
            } else {
                default.display().to_string()
            }
        };
        App {
            screen: Screen::Setup,
            rom: pick(&paths.rom, &prefs.rom, &defaults.rom),
            sym: pick(&paths.sym, &prefs.sym, &defaults.sym),
            boot_rom: pick(&paths.boot_rom, &prefs.boot_rom, &defaults.boot_rom),
            state: String::new(),
            fast: prefs.fast,
            opener: "a".into(),
            game: None,
            game_paths: None,
            prepared: None,
            setup_error: None,
            loading: None,
            strategy_path: None,
            text: String::new(),
            parsed: None,
            problems: vec![],
            validated: None,
            dirty: false,
            strategy_mtime: None,
            last_disk_check: Instant::now(),
            disk_conflict: false,
            goto_line: None,
            force_open: None,
            runs: prefs.runs,
            use_ci: prefs.use_ci,
            ci: prefs.ci,
            threads: prefs.threads.max(1),
            seed: prefs.seed,
            mode: if prefs.ideal { RngMode::Ideal } else { RngMode::Authentic },
            turbo: prefs.turbo,
            job: None,
            results: None,
            history: Vec::new(),
            filter: Filter::Losses,
            sort: SortBy::Run,
            foe_filter: None,
            selected: None,
            viewer: None,
            message: None,
            export: None,
            prefs,
        }
    }

    /// Start with a save state and (optionally) a strategy already loaded; without arguments,
    /// the files from last time.
    pub fn with_files(paths: GamePaths, state: Option<PathBuf>, strategy: Option<PathBuf>) -> App {
        let mut app = App::new(paths);
        let strategy = strategy.or_else(|| (!app.prefs.strategy.is_empty()).then(|| PathBuf::from(&app.prefs.strategy)));
        let state = state.or_else(|| (!app.prefs.state.is_empty()).then(|| PathBuf::from(&app.prefs.state)));
        if let Some(st) = strategy {
            app.open_strategy(st);
        }
        if let Some(s) = state {
            app.state = s.display().to_string();
            app.load_setup();
            if app.strategy_path.is_some() {
                app.screen = Screen::Strategy;
            }
        }
        app.revalidate();
        app
    }

    /// Open straight into watching one run (`battlesim replay --watch`).
    #[allow(clippy::too_many_arguments)]
    pub fn watch(
        paths: GamePaths,
        state: PathBuf,
        strategy: PathBuf,
        seed: u64,
        index: u64,
        mode: RngMode,
        turbo: bool,
        start_at_turn: Option<u32>,
        ctx: &egui::Context,
    ) -> anyhow::Result<App> {
        let mut app = App::new(paths);
        app.state = state.display().to_string();
        let opener = app.parse_opener()?;
        let loaded = load_game_and_state(app.paths(), None, app.state.clone(), app.fast, opener);
        app.finish_load(loaded);
        if let Some(e) = &app.setup_error {
            anyhow::bail!("{e}");
        }
        app.text = std::fs::read_to_string(&strategy)?;
        app.strategy_path = Some(strategy);
        app.revalidate();
        app.seed = seed;
        app.mode = mode;
        app.turbo = turbo;
        let Some(s) = app.validated.clone() else { anyhow::bail!("the strategy has problems:\n{}", app.problems.join("\n")) };
        app.open_viewer(s, seed, mode, turbo, index, start_at_turn, ctx);
        app.screen = Screen::Results;
        Ok(app)
    }

    fn paths(&self) -> GamePaths {
        GamePaths { rom: self.rom.trim().into(), sym: self.sym.trim().into(), boot_rom: self.boot_rom.trim().into() }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), Instant::now()));
    }

    fn save_prefs(&mut self) {
        let defaults = GamePaths::default();
        let or_blank = |v: &str, d: &Path| if Path::new(v.trim()) == d { String::new() } else { v.trim().to_owned() };
        self.prefs.rom = or_blank(&self.rom, &defaults.rom);
        self.prefs.sym = or_blank(&self.sym, &defaults.sym);
        self.prefs.boot_rom = or_blank(&self.boot_rom, &defaults.boot_rom);
        self.prefs.runs = self.runs;
        self.prefs.use_ci = self.use_ci;
        self.prefs.ci = self.ci;
        self.prefs.ideal = self.mode == RngMode::Ideal;
        self.prefs.turbo = self.turbo;
        self.prefs.fast = self.fast;
        self.prefs.threads = self.threads;
        self.prefs.seed = self.seed;
        self.prefs.save();
    }

    fn parse_opener(&self) -> anyhow::Result<Vec<emu::Buttons>> {
        self.opener
            .split(',')
            .map(|b| emu::Buttons::parse(b.trim()).ok_or_else(|| anyhow::anyhow!("unknown opener button `{b}`")))
            .collect()
    }

    /// Load the state on a background thread; `poll_loading` picks up the result.
    fn load_setup(&mut self) {
        self.setup_error = None;
        if self.state.trim().is_empty() {
            self.setup_error = Some("choose a save state".into());
            return;
        }
        let opener = match self.parse_opener() {
            Ok(o) => o,
            Err(e) => {
                self.setup_error = Some(e.to_string());
                return;
            }
        };
        let paths = self.paths();
        let same_game = self.game_paths.as_ref().is_some_and(|p| p.rom == paths.rom && p.sym == paths.sym && p.boot_rom == paths.boot_rom);
        let game = if same_game { self.game.clone() } else { None };
        let (state, fast) = (self.state.trim().to_owned(), self.fast);
        let handle = std::thread::spawn(move || load_game_and_state(paths, game, state, fast, opener));
        self.loading = Some(Loading { handle: Some(handle) });
    }

    fn poll_loading(&mut self) {
        let done = self.loading.as_ref().is_some_and(|l| l.handle.as_ref().is_some_and(|h| h.is_finished()));
        if !done {
            return;
        }
        let mut l = self.loading.take().unwrap();
        let result = l.handle.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("loading crashed")));
        self.finish_load(result);
    }

    fn finish_load(&mut self, result: Loaded) {
        match result {
            Ok((game, p)) => {
                self.game = Some(game);
                self.game_paths = Some(self.paths());
                self.prepared = Some(p);
                self.setup_error = None;
                let state = self.state.trim().to_owned();
                self.prefs.touch_state(&state);
                self.save_prefs();
                if self.text.trim().is_empty() {
                    self.text = self.starter_strategy();
                }
                self.revalidate();
            }
            Err(e) => {
                self.prepared = None;
                self.setup_error = Some(format!("{e:#}"));
            }
        }
    }

    /// One section per enemy mon, each using my first damaging move.
    fn starter_strategy(&self) -> String {
        let (Some(game), Some(p)) = (&self.game, &self.prepared) else { return String::new() };
        let name = self.best_attack();
        let mut seen = std::collections::HashSet::new();
        let mut s = format!("# {} vs {}\n", display_name(&p.info.me.species_name), display_name(&p.info.trainer_name));
        for m in &p.info.foe_party {
            if seen.insert(m.species) {
                s += &format!("{}: {}\n", display_name(&m.species_name), name);
            }
        }
        let _ = game;
        s
    }

    /// My first damaging move (or first move), for quick-add buttons.
    fn best_attack(&self) -> String {
        let (Some(game), Some(p)) = (&self.game, &self.prepared) else { return String::new() };
        let attack = p
            .info
            .me
            .moves
            .iter()
            .copied()
            .find(|&m| m != 0 && game.data.moves[m as usize].power > 0)
            .or(p.info.me.moves.iter().copied().find(|&m| m != 0))
            .unwrap_or(0);
        display_name(game.data.move_name(attack))
    }

    fn revalidate(&mut self) {
        self.problems.clear();
        self.validated = None;
        if self.text.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with('#')) {
            // Nothing written yet: let the form start from scratch.
            self.parsed = Some(Strategy { sections: vec![] });
            self.problems.push("the strategy is empty; add a section".into());
            return;
        }
        match strategy::parse(&self.text) {
            Err(e) => {
                self.problems.push(e.to_string());
                self.parsed = None;
            }
            Ok(s) => {
                self.parsed = Some(s.clone());
                if let (Some(game), Some(p)) = (&self.game, &self.prepared) {
                    match sim::load_strategy(&self.text, game, &p.info) {
                        Ok((v, warnings)) => {
                            self.problems.extend(warnings.iter().map(|w| w.to_string()));
                            self.validated = Some(v);
                        }
                        Err(e) => self.problems.push(format!("{e:#}")),
                    }
                }
            }
        }
    }

    fn form_ctx(&self) -> Option<FormCtx> {
        let (game, p) = (self.game.as_ref()?, self.prepared.as_ref()?);
        let name = |id: u8| display_name(game.data.move_name(id));
        Some(FormCtx {
            my_moves: p.info.me.moves.iter().filter(|&&m| m != 0).map(|&m| name(m)).collect(),
            foes: p
                .info
                .foe_party
                .iter()
                .map(|m| (display_name(&m.species_name), m.moves.iter().filter(|&&x| x != 0).map(|&x| name(x)).collect()))
                .collect(),
        })
    }

    fn ready(&self) -> bool {
        self.validated.is_some() && self.prepared.is_some() && self.job.is_none()
    }

    /// Why Run is disabled, for its tooltip.
    fn not_ready_reason(&self) -> Option<&'static str> {
        if self.job.is_some() {
            Some("a run is in progress")
        } else if self.loading.is_some() {
            Some("the save state is still loading")
        } else if self.prepared.is_none() {
            Some("choose a save state first (Setup)")
        } else if self.validated.is_none() {
            Some("the strategy has problems (Strategy)")
        } else {
            None
        }
    }

    fn start_job(&mut self) {
        let (Some(game), Some(p), Some(s)) = (self.game.clone(), self.prepared.clone(), self.validated.clone()) else { return };
        // Save before running, so the file on disk is the strategy the results belong to. Never
        // over a version changed elsewhere, and never by asking for a file name.
        if self.dirty && self.strategy_path.is_some() && !self.disk_conflict {
            self.save_strategy(false);
        }
        self.save_prefs();
        let progress = Arc::new(Mutex::new(Progress::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let (pr, ca, st) = (progress.clone(), cancel.clone(), s.clone());
        let (runs, threads, seed, mode, turbo) = (self.runs, self.threads, self.seed, self.mode, self.turbo);
        let until_ci = self.use_ci.then_some(self.ci);
        let handle = std::thread::spawn(move || {
            let driver = Driver {
                game: &game,
                strategy: &st,
                snapshot: &p.snapshot,
                config: RunConfig { rng: mode, keep_log: true, turbo, ..Default::default() },
                master_seed: seed,
            };
            let runner = Runner { driver: &driver, threads, stop: StopRule { max_runs: runs, until_ci } };
            runner.run(&ca, &|p: &Progress| *pr.lock().unwrap() = p.clone())
        });
        self.job = Some(Job { progress, cancel, handle: Some(handle), max_runs: runs, strategy: s, mode, turbo, seed, started: Instant::now() });
    }

    fn stop_job(&mut self) {
        if let Some(j) = &self.job {
            j.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn poll_job(&mut self) {
        let finished = self.job.as_ref().is_some_and(|j| j.handle.as_ref().is_some_and(|h| h.is_finished()));
        if !finished {
            return;
        }
        let mut job = self.job.take().unwrap();
        let records = job.handle.take().unwrap().join().unwrap_or_default();
        if let Some(game) = &self.game {
            let summary = sim::stats::summarize(game, &job.strategy, &records);
            let decided = summary.wins + summary.losses + summary.draws;
            if decided > 0 {
                self.history.push(HistoryEntry {
                    finished: Instant::now(),
                    file: self.strategy_path.as_ref().map(|p| prefs::file_name(&p.display().to_string())).unwrap_or_else(|| "untitled".into()),
                    strategy: job.strategy.clone(),
                    decided,
                    wins: summary.wins,
                    win_rate: summary.win_rate,
                    ci_low: summary.ci_low,
                    ci_high: summary.ci_high,
                    mode: job.mode,
                    seed: job.seed,
                });
            }
            self.results = Some(Results {
                records,
                summary,
                strategy: job.strategy,
                mode: job.mode,
                turbo: job.turbo,
                seed: job.seed,
                elapsed: job.started.elapsed().as_secs_f64(),
            });
            self.selected = None;
            self.foe_filter = None;
            self.screen = Screen::Results;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn open_viewer(&mut self, strategy: Strategy, seed: u64, mode: RngMode, turbo: bool, index: u64, start_at_turn: Option<u32>, ctx: &egui::Context) {
        let (Some(game), Some(p)) = (self.game.clone(), self.prepared.clone()) else { return };
        if let Some(mut v) = self.viewer.take() {
            v.stop();
        }
        let job = ViewerJob {
            game,
            strategy,
            snapshot: Arc::new(p.snapshot.clone()),
            config: RunConfig { rng: mode, turbo, ..Default::default() },
            seed,
            index,
            rom_path: self.rom.trim().into(),
            state_path: self.state.trim().into(),
        };
        self.viewer = Some(Viewer::start(job, format!("Run {index} (seed {seed}, {mode:?})"), ctx.clone(), start_at_turn));
    }

    /// Write run `index` of the current results as a Super Shuckie replay, on a thread.
    fn export_replay(&mut self, index: u64) {
        let (Some(game), Some(p), Some(r)) = (self.game.clone(), self.prepared.clone(), self.results.as_ref()) else { return };
        let dir = sim::replay::replays_dir_for(Path::new(self.state.trim()))
            .filter(|d| d.is_dir())
            .or_else(|| Path::new(self.state.trim()).parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Super Shuckie replay", &["replay"])
            .set_directory(dir)
            .set_file_name(format!("run-{index}-seed-{}.replay", r.seed))
            .save_file()
        else {
            return;
        };
        let (strategy, seed, mode, turbo) = (r.strategy.clone(), r.seed, r.mode, r.turbo);
        let rom_path: PathBuf = self.rom.trim().into();
        let done = Arc::new(Mutex::new(None));
        let d2 = done.clone();
        std::thread::spawn(move || {
            let driver = Driver {
                game: &game,
                strategy: &strategy,
                snapshot: &p.snapshot,
                config: RunConfig { rng: mode, turbo, ..Default::default() },
                master_seed: seed,
            };
            let msg = match sim::replay::export_run(&driver, index, &rom_path, &path) {
                Ok(()) => format!("Wrote {}", path.display()),
                Err(e) => format!("Could not write the replay: {e:#}"),
            };
            *d2.lock().unwrap() = Some(msg);
        });
        self.say(format!("Exporting run {index}…"));
        self.export = Some(done);
    }

    fn export_json(&mut self) {
        let (Some(p), Some(r)) = (self.prepared.clone(), self.results.as_ref()) else { return };
        let name = self.strategy_path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "results".into());
        let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).set_file_name(format!("{name}-seed-{}.json", r.seed)).save_file() else { return };
        let out = serde_json::json!({
            "seed": r.seed,
            "mode": format!("{:?}", r.mode),
            "battle": p.info,
            "summary": r.summary,
            "runs": r.records,
        });
        let msg = match serde_json::to_vec_pretty(&out).map_err(anyhow::Error::from).and_then(|b| std::fs::write(&path, b).map_err(Into::into)) {
            Ok(()) => format!("Wrote {}", path.display()),
            Err(e) => format!("Could not write: {e:#}"),
        };
        self.say(msg);
    }

    /// The results as the CLI prints them, for pasting somewhere.
    fn summary_text(&self) -> String {
        use std::fmt::Write;
        let (Some(game), Some(r)) = (&self.game, &self.results) else { return String::new() };
        let s = &r.summary;
        let mut t = String::new();
        if let Some(p) = &self.prepared {
            let _ = writeln!(t, "{} vs {} {}", display_name(&p.info.me.species_name), p.info.class_name, p.info.trainer_name);
        }
        let _ = writeln!(
            t,
            "Win rate: {:.1}%  (95% CI {:.1}% – {:.1}%)  over {} decided battles",
            s.win_rate * 100.0,
            s.ci_low * 100.0,
            s.ci_high * 100.0,
            s.wins + s.losses + s.draws
        );
        let _ = writeln!(t, "  wins {}  losses {}  draws {}  stalled {}", s.wins, s.losses, s.draws, s.stalled);
        let _ = writeln!(t, "  RNG mode: {:?}   seed {}   {:.2} battles/s   ({:.0} s)", r.mode, r.seed, r.records.len() as f64 / r.elapsed.max(1e-9), r.elapsed);
        let _ = writeln!(t, "\nLosses by enemy Pokémon:");
        for c in &s.losses_by_foe {
            let _ = writeln!(t, "  {:<24} {:>6}  ({:.1}% of losses)", c.label, c.count, c.count as f64 * 100.0 / s.losses.max(1) as f64);
        }
        let _ = writeln!(t, "Losses by cause (the move that landed the KO):");
        for c in s.losses_by_cause.iter().take(12) {
            let _ = writeln!(t, "  {:<44} {:>6}", c.label, c.count);
        }
        if !s.interrupts.is_empty() {
            let _ = writeln!(t, "Interrupts fired (total over all runs):");
            for c in &s.interrupts {
                let _ = writeln!(t, "  {:<44} {:>6}", c.label, c.count);
            }
        }
        let _ = game;
        t
    }

    // ---------------------------------------------------------------------------------------------
    // Files

    fn open_strategy(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(t) => {
                self.text = t.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(t);
                self.prefs.touch_strategy(&path.display().to_string());
                self.strategy_mtime = mtime(&path);
                self.strategy_path = Some(path);
                self.dirty = false;
                self.disk_conflict = false;
                self.revalidate();
                self.save_prefs();
            }
            Err(e) => self.say(format!("Could not open {}: {e}", path.display())),
        }
    }

    /// Pick up edits made to the strategy file in another editor: reload it when there is
    /// nothing unsaved here, otherwise flag the conflict and let the user choose.
    fn check_disk(&mut self) {
        if self.last_disk_check.elapsed() < Duration::from_millis(800) {
            return;
        }
        self.last_disk_check = Instant::now();
        let Some(path) = self.strategy_path.clone() else { return };
        let Some(now) = mtime(&path) else { return };
        if self.strategy_mtime.is_none() {
            self.strategy_mtime = Some(now);
            return;
        }
        if self.strategy_mtime == Some(now) || self.disk_conflict {
            return;
        }
        if self.dirty {
            self.disk_conflict = true;
        } else {
            self.open_strategy(path.clone());
            self.say(format!("Reloaded {} (changed on disk)", prefs::file_name(&path.display().to_string())));
        }
    }

    fn open_strategy_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("strategy", &["strat"]);
        if let Some(dir) = self.strategy_path.as_ref().and_then(|p| p.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(path) = d.pick_file() {
            self.open_strategy(path);
            self.screen = Screen::Strategy;
        }
    }

    fn open_state_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("save state", &["save_state", "state"]);
        if let Some(dir) = Path::new(self.state.trim()).parent().filter(|p| p.is_dir()) {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.use_state(p);
        }
    }

    fn use_state(&mut self, p: PathBuf) {
        self.state = p.display().to_string();
        self.load_setup();
    }

    fn save_strategy(&mut self, as_new: bool) {
        let path = if as_new || self.strategy_path.is_none() {
            let mut d = rfd::FileDialog::new().add_filter("strategy", &["strat"]);
            let name = self.strategy_path.as_ref().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "strategy.strat".into());
            d = d.set_file_name(name);
            if let Some(dir) = self.strategy_path.as_ref().and_then(|p| p.parent()) {
                d = d.set_directory(dir);
            }
            d.save_file()
        } else {
            self.strategy_path.clone()
        };
        if let Some(path) = path {
            match std::fs::write(&path, &self.text) {
                Ok(()) => {
                    self.say(format!("Saved {}", path.display()));
                    self.prefs.touch_strategy(&path.display().to_string());
                    self.strategy_mtime = mtime(&path);
                    self.strategy_path = Some(path);
                    self.dirty = false;
                    self.disk_conflict = false;
                    self.save_prefs();
                }
                Err(e) => self.say(format!("Could not save: {e}")),
            }
        }
    }

    /// A file dropped on the window: a strategy or a save state, by extension.
    fn dropped(&mut self, path: PathBuf) {
        let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if ext == "strat" || ext == "txt" {
            self.open_strategy(path);
            self.screen = Screen::Strategy;
        } else {
            self.use_state(path);
            if self.strategy_path.is_none() {
                self.screen = Screen::Setup;
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Chrome: top bar, rail, status strip

    fn top_bar(&mut self, ctx: &egui::Context) {
        let mut go_setup = false;
        let mut run = false;
        let mut open_state = false;
        let prepared = self.prepared.clone();
        let loading = self.loading.is_some();
        let state_name = prefs::file_name(self.state.trim());
        let reason = self.not_ready_reason();
        let running = self.job.is_some();
        egui::TopBottomPanel::top("topbar")
            .exact_height(60.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Brand mark.
                    let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 7.0, theme::ACCENT);
                    let c = r.center();
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![c + egui::vec2(-4.0, -6.0), c + egui::vec2(6.0, 0.0), c + egui::vec2(-4.0, 6.0)],
                        theme::GROUND,
                        egui::Stroke::NONE,
                    ));
                    ui.label(egui::RichText::new("Battle Simulator").strong().size(15.0));
                    ui.add_space(10.0);

                    // Battle context chip.
                    match (&prepared, loading) {
                        (Some(p), _) => {
                            theme::well().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(display_name(&p.info.me.species_name)).strong());
                                    ui.label(egui::RichText::new(format!("L{}", p.info.me.level)).color(theme::MUTED));
                                    ui.label(egui::RichText::new("vs").color(theme::FAINT));
                                    ui.label(egui::RichText::new(format!("{} {}", display_name(&p.info.class_name), display_name(&p.info.trainer_name))).strong());
                                    ui.label(egui::RichText::new("·").color(theme::FAINT));
                                    ui.label(egui::RichText::new(&state_name).monospace().size(12.0).color(theme::MUTED));
                                    if ui.link(egui::RichText::new("Change").size(13.0)).on_hover_text("Setup (Ctrl+1)").clicked() {
                                        go_setup = true;
                                    }
                                });
                            });
                        }
                        (None, true) => {
                            ui.spinner();
                            ui.label(egui::RichText::new(format!("Loading {state_name}…")).color(theme::MUTED));
                        }
                        (None, false) => {
                            if ui.add(theme::ghost("Choose a save state…")).clicked() {
                                open_state = true;
                            }
                        }
                    }

                    // Run controls, right-aligned.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // One button in one place: Run, or Stop while running.
                        if running {
                            if ui.add(theme::danger("■  Stop").min_size(egui::vec2(0.0, 36.0)).corner_radius(8)).on_hover_text("Esc").clicked() {
                                self.stop_job();
                            }
                        } else {
                            let b = ui.add_enabled(reason.is_none(), theme::primary("▶  Run"));
                            let b = match reason {
                                Some(why) => b.on_disabled_hover_text(why),
                                None => b.on_hover_text(if self.dirty && self.strategy_path.is_some() {
                                    "Ctrl+Enter or F5 (saves the strategy first)"
                                } else {
                                    "Ctrl+Enter or F5"
                                }),
                            };
                            if b.clicked() {
                                run = true;
                            }
                        }
                        ui.menu_button("⚙", |ui| {
                            ui.set_min_width(300.0);
                            ui.label(egui::RichText::new("Run settings").strong());
                            egui::Grid::new("run-settings").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                                ui.label(if self.use_ci { "Battles (at most)" } else { "Battles" });
                                ui.add(egui::DragValue::new(&mut self.runs).range(1..=10_000_000).speed(10));
                                ui.end_row();
                                ui.label("Stop early");
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.use_ci, "when the 95% interval is within ±");
                                    ui.add_enabled(self.use_ci, egui::DragValue::new(&mut self.ci).range(0.1..=20.0).speed(0.1).suffix(" pt"));
                                });
                                ui.end_row();
                                ui.label("Threads");
                                ui.add(egui::DragValue::new(&mut self.threads).range(1..=256));
                                ui.end_row();
                                ui.label("Seed");
                                ui.horizontal(|ui| {
                                    ui.add(egui::DragValue::new(&mut self.seed));
                                    if ui.small_button("new").on_hover_text("pick a fresh seed").clicked() {
                                        self.seed = fresh_seed();
                                    }
                                });
                                ui.end_row();
                                ui.label("Turbo");
                                ui.checkbox(&mut self.turbo, "cut the game's fixed delays to one frame (experimental)");
                                ui.end_row();
                            });
                            ui.label(egui::RichText::new("Same seed and strategy give the same battles, bit for bit.").weak().size(12.0));
                        })
                        .response
                        .on_hover_text("More run settings: threads, seed, turbo, custom counts");

                        let mode_items = [("ideal".to_string(), self.mode == RngMode::Ideal), ("authentic".to_string(), self.mode == RngMode::Authentic)];
                        if let Some(i) = theme::segmented(ui, &mode_items, 30.0) {
                            self.mode = if i == 0 { RngMode::Ideal } else { RngMode::Authentic };
                        }

                        let preset = if self.use_ci { 3 } else { [100u64, 1000, 5000].iter().position(|&n| n == self.runs).unwrap_or(4) };
                        let mut items = vec![("until ±1 pt".to_string(), preset == 3), ("5 000".to_string(), preset == 2), ("1 000".to_string(), preset == 1), ("100".to_string(), preset == 0)];
                        if preset == 4 {
                            items.insert(0, (format!("{} custom", self.runs), true));
                        }
                        if let Some(i) = theme::segmented(ui, &items, 30.0) {
                            // Items are laid out right-to-left: undo that.
                            let i = if preset == 4 { i.checked_sub(1) } else { Some(i) };
                            match i {
                                Some(0) => {
                                    self.use_ci = true;
                                    self.ci = 1.0;
                                    if self.runs < 5000 {
                                        self.runs = 20_000;
                                    }
                                }
                                Some(1) => {
                                    self.use_ci = false;
                                    self.runs = 5000;
                                }
                                Some(2) => {
                                    self.use_ci = false;
                                    self.runs = 1000;
                                }
                                Some(3) => {
                                    self.use_ci = false;
                                    self.runs = 100;
                                }
                                _ => {}
                            }
                        }
                    });
                });
            });
        if go_setup {
            self.screen = Screen::Setup;
        }
        if open_state {
            self.open_state_dialog();
        }
        if run {
            self.start_job();
        }
    }

    fn rail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("rail")
            .exact_width(84.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 12)))
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(2.0, 5.0);
                ui.vertical_centered(|ui| {
                    for (screen, label, tip) in [
                        (Screen::Setup, "Setup", "Files and the battle (Ctrl+1)"),
                        (Screen::Strategy, "Strategy", "Edit the strategy (Ctrl+2)"),
                        (Screen::Results, "Results", "The last run (Ctrl+3)"),
                    ] {
                        let on = self.screen == screen;
                        let text = egui::RichText::new(label).size(12.0).color(if on { theme::TEXT } else { theme::MUTED });
                        let text = if on { text.strong() } else { text };
                        let b = egui::Button::new(text).fill(if on { theme::RAISED } else { egui::Color32::TRANSPARENT }).stroke(egui::Stroke::NONE).corner_radius(10).min_size(egui::vec2(70.0, 44.0));
                        if ui.add(b).on_hover_text(tip).clicked() {
                            self.screen = screen;
                        }
                    }
                });
            });
    }

    fn status_strip(&mut self, ctx: &egui::Context) {
        let message = self.message.clone().filter(|(_, at)| at.elapsed() < Duration::from_secs(8));
        if message.is_none() {
            self.message = None;
        }
        if self.job.is_none() && message.is_none() {
            return;
        }
        egui::TopBottomPanel::bottom("status")
            .exact_height(44.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(j) = &self.job {
                        let p = j.progress.lock().unwrap().clone();
                        let (lo, hi) = sim::stats::wilson(p.wins, p.decided);
                        ui.label(egui::RichText::new("Running").strong());
                        let frac = if self.use_ci { (p.done as f32 / j.max_runs.max(1) as f32).max(0.02) } else { p.done as f32 / j.max_runs.max(1) as f32 };
                        ui.add_sized([200.0, 8.0], egui::ProgressBar::new(frac).desired_height(8.0).fill(theme::ACCENT).corner_radius(255));
                        ui.label(egui::RichText::new(format!("{} / {}", p.done, j.max_runs)).monospace().size(13.0));
                        ui.label(egui::RichText::new(format!("Win rate {:.1}%", p.wins as f64 * 100.0 / p.decided.max(1) as f64)).strong());
                        ui.label(egui::RichText::new(format!("95% CI {:.1} – {:.1}", lo * 100.0, hi * 100.0)).color(theme::MUTED).size(13.0));
                        ui.label(egui::RichText::new(format!("{:.1} battles/s", p.done as f64 / j.started.elapsed().as_secs_f64().max(1e-9))).color(theme::MUTED).size(13.0));
                        if p.stalled > 0 {
                            ui.label(egui::RichText::new(format!("{} stalled", p.stalled)).color(theme::WARN).size(13.0));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("Esc stops · results so far are kept").size(12.0).color(theme::FAINT));
                        });
                        ui.ctx().request_repaint_after(Duration::from_millis(200));
                    } else if let Some((m, _)) = &message {
                        ui.label(m);
                        ui.ctx().request_repaint_after(Duration::from_secs(1));
                    }
                });
            });
    }

    // ---------------------------------------------------------------------------------------------
    // Setup

    fn setup_screen(&mut self, ui: &mut egui::Ui) {
        let mut pick_state: Option<PathBuf> = None;
        let mut pick_strategy: Option<PathBuf> = None;
        let mut browse_state = false;
        let mut browse_strategy = false;
        let mut new_strategy = false;
        let mut reload = false;
        let game = self.game.clone();
        let prepared = self.prepared.clone();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                // ------------------------------------------------------------------ Files
                let ui = &mut cols[0];
                ui.label(egui::RichText::new("Files").strong().size(16.0));
                egui::Frame::new().fill(theme::PANEL).stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(12).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Drop a save state or a strategy anywhere in the window").strong());
                        ui.label(egui::RichText::new(".save_state loads the battle; .strat opens in the editor. Browsing loads immediately too.").color(theme::MUTED).size(13.0));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let w = ui.available_width().max(60.0);
                            ui.add_space((w - 360.0).max(0.0) / 2.0);
                            if ui.add(egui::Button::new(egui::RichText::new("Browse for save state…").strong()).fill(theme::PANEL2).corner_radius(8).min_size(egui::vec2(0.0, 34.0))).clicked() {
                                browse_state = true;
                            }
                            if ui.add(theme::ghost("Open strategy…")).on_hover_text("Ctrl+O").clicked() {
                                browse_strategy = true;
                            }
                        });
                    });
                });
                if let Some(e) = &self.setup_error {
                    ui.colored_label(theme::BAD, e);
                }
                ui.add_space(4.0);
                ui.columns(2, |c| {
                    // Save state card
                    theme::card().show(&mut c[0], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Save state").strong().size(13.0));
                            if self.loading.is_some() {
                                ui.spinner();
                            } else if prepared.is_some() {
                                theme::pill(ui, "loaded", theme::GOOD, theme::GOOD_BG);
                            } else if self.setup_error.is_some() && !self.state.trim().is_empty() {
                                theme::pill(ui, "failed", theme::BAD, theme::BAD_BG);
                            }
                        });
                        if self.state.trim().is_empty() {
                            ui.label(egui::RichText::new("none yet").color(theme::FAINT));
                        } else {
                            ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(self.state.trim())).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(self.state.trim());
                            ui.add(egui::Label::new(egui::RichText::new(prefs::short_dir(self.state.trim())).size(12.0).color(theme::FAINT)).truncate());
                        }
                        let recent: Vec<String> = self.prefs.recent_states.iter().filter(|p| p.as_str() != self.state.trim()).cloned().collect();
                        if !recent.is_empty() {
                            ui.add_space(6.0);
                            theme::caption(ui, "Recent");
                            for p in recent {
                                let b = theme::ghost(&prefs::file_name(&p)).min_size(egui::vec2(ui.available_width(), 28.0));
                                if ui.add(b).on_hover_text(&p).clicked() {
                                    pick_state = Some(PathBuf::from(p));
                                }
                            }
                        }
                    });
                    // Strategy card
                    theme::card().show(&mut c[1], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Strategy").strong().size(13.0));
                            if self.validated.is_some() && self.problems.is_empty() {
                                theme::pill(ui, "valid", theme::GOOD, theme::GOOD_BG);
                            } else if self.validated.is_some() {
                                theme::pill(ui, "warnings", theme::WARN, theme::WARN_BG);
                            } else if !self.text.trim().is_empty() && prepared.is_some() {
                                theme::pill(ui, "problems", theme::BAD, theme::BAD_BG);
                            }
                            if self.dirty {
                                ui.label(egui::RichText::new("unsaved").size(12.0).color(theme::MUTED));
                            }
                        });
                        match &self.strategy_path {
                            Some(p) => {
                                let s = p.display().to_string();
                                ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&s)).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(&s);
                                ui.add(egui::Label::new(egui::RichText::new(prefs::short_dir(&s)).size(12.0).color(theme::FAINT)).truncate());
                            }
                            None if !self.text.trim().is_empty() => {
                                ui.label(egui::RichText::new("not saved yet").color(theme::FAINT));
                            }
                            None => {
                                ui.label(egui::RichText::new("none yet").color(theme::FAINT));
                            }
                        }
                        let recent: Vec<String> = self
                            .prefs
                            .recent_strategies
                            .iter()
                            .filter(|p| self.strategy_path.as_ref().map(|x| x.display().to_string()).as_deref() != Some(p.as_str()))
                            .cloned()
                            .collect();
                        ui.add_space(6.0);
                        if !recent.is_empty() {
                            theme::caption(ui, "Recent");
                        }
                        for p in recent {
                            let b = theme::ghost(&prefs::file_name(&p)).min_size(egui::vec2(ui.available_width(), 28.0));
                            if ui.add(b).on_hover_text(&p).clicked() {
                                pick_strategy = Some(PathBuf::from(p));
                            }
                        }
                        ui.add_enabled_ui(prepared.is_some(), |ui| {
                            let b = theme::dashed("New from this battle").min_size(egui::vec2(ui.available_width(), 28.0));
                            if ui.add(b).on_hover_text("One section per enemy Pokémon, each using your first damaging move").clicked() {
                                new_strategy = true;
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let defaults = GamePaths::default();
                    let all_default = Path::new(self.rom.trim()) == defaults.rom && Path::new(self.sym.trim()) == defaults.sym && Path::new(self.boot_rom.trim()) == defaults.boot_rom;
                    egui::CollapsingHeader::new(egui::RichText::new("Advanced").strong()).id_salt("advanced").show_unindented(ui, |ui| {
                        ui.label(egui::RichText::new("ROM, .sym and boot ROM are found at their default locations; change them only for another build.").color(theme::MUTED).size(12.5));
                        egui::Grid::new("paths").num_columns(3).spacing([8.0, 6.0]).show(ui, |ui| {
                            let pick = |ui: &mut egui::Ui, label: &str, value: &mut String, ext: &[&str]| {
                                ui.label(egui::RichText::new(label).color(theme::MUTED));
                                ui.add(egui::TextEdit::singleline(value).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                if ui.small_button("…").clicked()
                                    && let Some(p) = rfd::FileDialog::new().add_filter(label, ext).pick_file()
                                {
                                    *value = p.display().to_string();
                                }
                                ui.end_row();
                            };
                            pick(ui, "ROM", &mut self.rom, &["gbc", "gb"]);
                            pick(ui, ".sym", &mut self.sym, &["sym"]);
                            pick(ui, "Boot ROM", &mut self.boot_rom, &["bin"]);
                            ui.label(egui::RichText::new("Opener").color(theme::MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.opener).font(egui::TextStyle::Monospace).desired_width(80.0)).on_hover_text("Buttons pressed until the battle starts, e.g. a,a,b");
                            ui.end_row();
                        });
                        ui.checkbox(&mut self.fast, "Instant text, no animations (same outcomes, much faster)");
                        if ui.add(theme::ghost("Reload with these settings")).clicked() {
                            reload = true;
                        }
                    });
                    if all_default {
                        ui.horizontal(|ui| {
                            ui.add_space(4.0);
                            theme::pill(ui, "defaults found", theme::GOOD, theme::GOOD_BG);
                        });
                    }
                });

                // ------------------------------------------------------------------ Battle
                let ui = &mut cols[1];
                ui.label(egui::RichText::new("What the tool sees").strong().size(16.0));
                let (Some(game), Some(p)) = (&game, &prepared) else {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if self.loading.is_some() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Loading the ROM and playing the state up to the first turn…");
                            });
                        } else {
                            ui.label(egui::RichText::new("Load a save state taken in the overworld, facing the trainer. Your Pokémon, the trainer and their party show here.").color(theme::MUTED));
                        }
                    });
                    return;
                };
                let info = &p.info;
                let me = &info.me;
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        theme::caption(ui, "You");
                        ui.label(egui::RichText::new(format!("{} ({})", info.my_nickname, display_name(&me.species_name))).strong().size(16.0));
                        ui.label(egui::RichText::new(format!("L{} · {} · party of {}", me.level, display_name(game.data.item_name(me.item)), info.my_party_size)).color(theme::MUTED));
                    });
                    ui.horizontal_wrapped(|ui| {
                        let stat = |ui: &mut egui::Ui, k: &str, v: String| {
                            ui.label(egui::RichText::new(format!("{k} {v}")).monospace().size(12.5).color(theme::TEXT2));
                        };
                        stat(ui, "HP", format!("{}/{}", me.hp, me.max_hp));
                        stat(ui, "Atk", me.stats[0].to_string());
                        stat(ui, "Def", me.stats[1].to_string());
                        stat(ui, "Spe", me.stats[2].to_string());
                        stat(ui, "SpA", me.stats[3].to_string());
                        stat(ui, "SpD", me.stats[4].to_string());
                    });
                    ui.horizontal_wrapped(|ui| {
                        for s in 0..4 {
                            if me.moves[s] != 0 {
                                egui::Frame::new().fill(theme::PANEL2).stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(255).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        ui.label(egui::RichText::new(display_name(game.data.move_name(me.moves[s]))).size(12.5));
                                        ui.label(egui::RichText::new(me.pp[s].to_string()).size(12.5).color(theme::MUTED));
                                    });
                                });
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    theme::caption(ui, &format!("{} {}", info.class_name, info.trainer_name));
                    ui.label(egui::RichText::new(format!("{} Pokémon", info.foe_party.len())).color(theme::MUTED).size(13.0));
                });
                let w = ((ui.available_width() - 10.0) / 2.0).max(120.0);
                egui::Grid::new("foes").num_columns(2).spacing([10.0, 10.0]).show(ui, |ui| {
                    for (i, m) in info.foe_party.iter().enumerate() {
                        theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                            ui.set_width(w - 26.0);
                            ui.set_max_width(w - 26.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(format!("#{}", i + 1)).monospace().size(12.0).color(theme::FAINT));
                                ui.label(egui::RichText::new(display_name(&m.species_name)).strong());
                                let item = if m.item != 0 { format!(" · {}", display_name(game.data.item_name(m.item))) } else { String::new() };
                                ui.label(egui::RichText::new(format!("L{} · {} HP{item}", m.level, m.max_hp)).size(12.0).color(theme::MUTED));
                            });
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(m.moves.iter().filter(|&&x| x != 0).map(|&x| display_name(game.data.move_name(x))).collect::<Vec<_>>().join(" · ")).size(12.5).color(theme::TEXT2),
                                )
                                .wrap(),
                            );
                        });
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
                if p.started_mid_battle {
                    ui.add_space(4.0);
                    egui::Frame::new().fill(theme::WARN_BG).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("This state was saved mid-battle: the enemy's first move is the same in every run.").color(theme::WARN).size(13.0));
                    });
                }
            });
        });

        if browse_state {
            self.open_state_dialog();
        }
        if browse_strategy {
            self.open_strategy_dialog();
        }
        if let Some(p) = pick_state {
            self.use_state(p);
        }
        if let Some(p) = pick_strategy {
            self.open_strategy(p);
            self.screen = Screen::Strategy;
        }
        if new_strategy {
            self.text = self.starter_strategy();
            self.strategy_path = None;
            self.dirty = true;
            self.revalidate();
            self.screen = Screen::Strategy;
        }
        if reload {
            self.load_setup();
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Strategy

    fn strategy_screen(&mut self, ui: &mut egui::Ui) {
        let mut open = false;
        let mut save = false;
        let mut save_as = false;
        let mut reload = false;
        let mut keep_mine = false;
        let ctx = self.form_ctx();
        // Losses per enemy party slot in the last run, shown on each card.
        let losses_by_slot: Vec<u64> = match (&self.results, &self.prepared) {
            (Some(r), Some(p)) => (0..p.info.foe_party.len()).map(|i| r.records.iter().filter(|x| x.outcome == Outcome::Loss && x.foe_slot as usize == i).count() as u64).collect(),
            _ => Vec::new(),
        };
        let total_losses = self.results.as_ref().map(|r| r.summary.losses).unwrap_or(0);
        let foe_species: Vec<String> = self.prepared.as_ref().map(|p| p.info.foe_party.iter().map(|m| display_name(&m.species_name)).collect()).unwrap_or_default();
        let attack = self.best_attack();
        let mut form_changed = false;
        let force_open = self.force_open.take();

        egui::SidePanel::left("strategy-text")
            .resizable(true)
            .default_width(470.0)
            .frame(egui::Frame::new().fill(theme::GROUND))
            .show_inside(ui, |ui| {
                egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let name = self.strategy_path.as_ref().map(|p| prefs::file_name(&p.display().to_string())).unwrap_or_else(|| "untitled.strat".into());
                        let w = (ui.available_width() - 250.0).max(80.0);
                        let label = ui.add_sized([w, 20.0], egui::Label::new(egui::RichText::new(name).monospace().size(13.0)).truncate());
                        if let Some(p) = &self.strategy_path {
                            label.on_hover_text(p.display().to_string());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(theme::ghost("Save as…")).clicked() {
                                save_as = true;
                            }
                            if ui.add(theme::ghost("Save")).on_hover_text("Ctrl+S").clicked() {
                                save = true;
                            }
                            if ui.add(theme::ghost("Open")).on_hover_text("Ctrl+O").clicked() {
                                open = true;
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(if self.dirty { "unsaved changes" } else { "saved" }).size(12.0).color(theme::MUTED));
                        if self.validated.is_some() && self.problems.is_empty() {
                            theme::pill(ui, "✔ valid for this battle", theme::GOOD, theme::GOOD_BG);
                        } else if self.validated.is_some() {
                            theme::pill(ui, "valid, with warnings", theme::WARN, theme::WARN_BG);
                        } else if self.prepared.is_none() {
                            theme::pill(ui, "no battle loaded", theme::MUTED, theme::PANEL2);
                        } else {
                            theme::pill(ui, "problems", theme::BAD, theme::BAD_BG);
                        }
                    });
                    if self.disk_conflict {
                        egui::Frame::new().fill(theme::WARN_BG).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new("The file changed on disk.").size(12.5).color(theme::WARN));
                                if ui.add(theme::ghost("Load it").small()).on_hover_text("Discard the edits made here").clicked() {
                                    reload = true;
                                }
                                if ui.add(theme::ghost("Keep mine").small()).on_hover_text("Saving will overwrite the file").clicked() {
                                    keep_mine = true;
                                }
                            });
                        });
                    }
                    // One problem per line; those with a line number jump the editor there.
                    let warning = self.validated.is_some();
                    let lines: Vec<String> = self
                        .problems
                        .iter()
                        .flat_map(|p| p.lines())
                        .map(str::trim)
                        .filter(|l| !l.is_empty() && !l.ends_with("has problems:"))
                        .map(str::to_owned)
                        .collect();
                    if !lines.is_empty() {
                        egui::ScrollArea::vertical().id_salt("problems").max_height(110.0).show(ui, |ui| {
                            for p in &lines {
                                let text = egui::RichText::new(p).size(12.5).color(if warning { theme::WARN } else { theme::BAD });
                                match problem_line(p) {
                                    Some(n) => {
                                        let r = ui.add(egui::Label::new(text).sense(egui::Sense::click())).on_hover_text("Go to this line");
                                        if r.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if r.clicked() {
                                            self.goto_line = Some(n);
                                        }
                                    }
                                    None => {
                                        ui.label(text);
                                    }
                                }
                            }
                        });
                    }
                });
                egui::ScrollArea::vertical().id_salt("text-scroll").show(ui, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 8)).show(ui, |ui| {
                        let id = egui::Id::new("strategy-text-editor");
                        // Put the cursor at the start of the clicked problem's line, a frame after
                        // the click (the click itself would take the focus away again).
                        let settled = ui.input(|i| !i.pointer.any_down() && !i.pointer.any_released());
                        if self.goto_line.is_some() && !settled {
                            ui.ctx().request_repaint();
                        }
                        let jump = self.goto_line.take_if(|_| settled).map(|n| {
                            let idx: usize = self.text.split_inclusive('\n').take(n.saturating_sub(1)).map(|l| l.chars().count()).sum();
                            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                            let c = egui::text::CCursor::new(idx);
                            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                            state.store(ui.ctx(), id);
                            ui.ctx().memory_mut(|m| m.request_focus(id));
                            c
                        });
                        let out = egui::TextEdit::multiline(&mut self.text).id(id).code_editor().desired_rows(34).desired_width(f32::INFINITY).frame(false).show(ui);
                        if let Some(c) = jump {
                            let rect = out.galley.pos_from_cursor(c).translate(out.galley_pos.to_vec2());
                            ui.scroll_to_rect(rect.expand(40.0), Some(egui::Align::Center));
                        }
                        if out.response.changed() {
                            self.dirty = true;
                            self.revalidate();
                        }
                    });
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(12))).show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("One card per enemy Pokémon").strong());
                let w = (ui.available_width() - 230.0).max(0.0);
                ui.add_sized([w, 20.0], egui::Label::new(egui::RichText::new("Both sides edit the same text; comments at the top are kept.").color(theme::MUTED).size(13.0)).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(theme::ghost("Collapse all")).clicked() {
                        self.force_open = Some(false);
                    }
                    if ui.add(theme::ghost("Expand all")).clicked() {
                        self.force_open = Some(true);
                    }
                });
            });
            let (Some(ctx), Some(parsed)) = (ctx, self.parsed.as_mut()) else {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(if self.prepared.is_none() {
                    "Load a save state (Setup) to use the form; the text can be edited meanwhile."
                } else {
                    "Fix the syntax error on the left to use the form."
                })
                .color(theme::MUTED));
                return;
            };
            // Sections naming a Pokémon this trainer does not have: shown last, with a fix.
            let orphans: Vec<Target> = parsed
                .sections
                .iter()
                .filter(|s| match &s.target {
                    Target::Species(n) => !foe_species.iter().any(|f| f.eq_ignore_ascii_case(n)),
                    Target::Slot(i) => *i == 0 || *i as usize > foe_species.len(),
                    Target::Default => false,
                })
                .map(|s| s.target.clone())
                .collect();
            if !orphans.is_empty() {
                egui::Frame::new().fill(theme::BAD_BG).stroke(egui::Stroke::new(1.0, theme::BAD_BORDER)).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let names = orphans.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                        ui.label(egui::RichText::new(format!("Not in this battle: {names}")).size(13.0).color(theme::BAD));
                        let label = if orphans.len() == 1 { "Remove it".to_string() } else { format!("Remove all {}", orphans.len()) };
                        if ui.add(theme::danger(&label).small()).clicked() {
                            parsed.sections.retain(|s| !orphans.contains(&s.target));
                            form_changed = true;
                        }
                    });
                });
                ui.add_space(4.0);
            }
            egui::ScrollArea::vertical().id_salt("form-scroll").show(ui, |ui| {
                // One card per enemy species (and slot when species repeat), then default, then
                // sections for Pokémon the trainer does not have. (target, info, losses last run)
                let mut targets: Vec<(Target, String, Option<u64>)> = Vec::new();
                for (i, m) in self.prepared.as_ref().map(|p| p.info.foe_party.clone()).unwrap_or_default().iter().enumerate() {
                    let t = Target::Species(display_name(&m.species_name));
                    if !targets.iter().any(|(x, ..)| x == &t) {
                        let item = if m.item != 0 { format!(" · {}", display_name(self.game.as_ref().unwrap().data.item_name(m.item))) } else { String::new() };
                        let moves = m.moves.iter().filter(|&&x| x != 0).map(|&x| display_name(self.game.as_ref().unwrap().data.move_name(x))).collect::<Vec<_>>().join(", ");
                        let losses = (!losses_by_slot.is_empty()).then(|| {
                            foe_species.iter().enumerate().filter(|(_, s)| s.eq_ignore_ascii_case(&display_name(&m.species_name))).map(|(j, _)| losses_by_slot[j]).sum()
                        });
                        targets.push((t, format!("#{} · L{}{item} · {moves}", i + 1, m.level), losses));
                    }
                }
                for s in &parsed.sections {
                    if let Target::Slot(i) = s.target
                        && !orphans.contains(&s.target)
                        && !targets.iter().any(|(x, ..)| x == &s.target)
                    {
                        targets.push((s.target.clone(), "party slot".into(), losses_by_slot.get(i as usize - 1).copied()));
                    }
                }
                targets.push((Target::Default, "any enemy without its own section".into(), None));
                for t in &orphans {
                    targets.push((t.clone(), "not in this battle".into(), None));
                }
                for (t, info, losses) in targets {
                    let orphan = orphans.contains(&t);
                    let pos = parsed.sections.iter().position(|s| match (&s.target, &t) {
                        (Target::Species(a), Target::Species(b)) => a.eq_ignore_ascii_case(b),
                        (a, b) => a == b,
                    });
                    match pos {
                        Some(i) => {
                            let (default_open, n_int, summary) = {
                                let section = &parsed.sections[i];
                                (!section.interrupts.is_empty() || section.steps.len() > 1 || section.fallback.is_some(), section.interrupts.len(), section_summary(section))
                            };
                            let id = ui.make_persistent_id(("card", t.to_string()));
                            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
                            if let Some(o) = force_open {
                                state.set_open(o);
                            }
                            let mut remove = false;
                            theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                state
                                    .show_header(ui, |ui| {
                                        ui.label(egui::RichText::new(t.to_string()).strong().size(15.0).color(if orphan { theme::BAD } else { theme::TEXT }));
                                        ui.add(egui::Label::new(egui::RichText::new(&info).size(12.0).color(if orphan { theme::BAD } else { theme::MUTED })).truncate());
                                        if let Some(n) = losses.filter(|&n| n > 0) {
                                            egui::Frame::new().fill(theme::BAD_BG).corner_radius(255).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                                                ui.label(egui::RichText::new(format!("{n} loss{}", if n == 1 { "" } else { "es" })).size(11.5).strong().color(theme::BAD));
                                            })
                                            .response
                                            .on_hover_text(format!("{:.0}% of the losses in the last run ended against this Pokémon", n as f64 * 100.0 / total_losses.max(1) as f64));
                                        }
                                        if n_int > 0 {
                                            theme::pill(ui, &format!("{n_int} interrupt{}", if n_int == 1 { "" } else { "s" }), theme::WARN, theme::WARN_BG);
                                        }
                                        let w = (ui.available_width() - 70.0).max(40.0);
                                        ui.allocate_ui_with_layout(egui::vec2(w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                            ui.add(egui::Label::new(egui::RichText::new(summary).monospace().size(12.5).color(theme::TEXT2)).truncate());
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add(theme::ghost(if orphan { "Remove" } else { "Clear" }).small()).on_hover_text("remove this section").clicked() {
                                                remove = true;
                                            }
                                        });
                                    })
                                    .body(|ui| {
                                        if let Some(sec) = parsed.sections.get_mut(i) {
                                            form_changed |= section_ui(ui, sec, &ctx);
                                        }
                                    });
                            });
                            if remove {
                                parsed.sections.remove(i);
                                form_changed = true;
                            }
                        }
                        None => {
                            egui::Frame::new().stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(t.to_string()).strong().size(15.0).color(theme::MUTED));
                                    ui.label(egui::RichText::new(if t == Target::Default { "optional; covers enemies without a section" } else { "no section yet" }).size(13.0).color(theme::FAINT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let mut add = None;
                                        if ui.add(theme::ghost("+ custom")).on_hover_text("a section with one step to edit").clicked() {
                                            add = ctx.my_moves.first().cloned();
                                        }
                                        if !attack.is_empty() && ui.add(theme::ghost(&format!("+ {attack}"))).on_hover_text(format!("{attack} until the enemy faints")).clicked() {
                                            add = Some(attack.clone());
                                        }
                                        if let Some(mv) = add {
                                            parsed.sections.push(Section {
                                                target: t.clone(),
                                                interrupts: vec![],
                                                steps: vec![Step { action: MoveRef::new(&mv), repeat: Repeat::Once, line: 0 }],
                                                fallback: None,
                                                line: 0,
                                            });
                                            form_changed = true;
                                        }
                                    });
                                });
                            });
                        }
                    }
                    ui.add_space(2.0);
                }
            });
        });

        if form_changed
            && let Some(parsed) = &self.parsed
        {
            self.text = format!("{}{}", strategy::print::leading_comments(&self.text), parsed);
            self.dirty = true;
            self.revalidate();
        }
        if reload && let Some(p) = self.strategy_path.clone() {
            self.open_strategy(p);
        }
        if keep_mine {
            self.strategy_mtime = self.strategy_path.as_deref().and_then(mtime);
            self.disk_conflict = false;
        }
        if open {
            self.open_strategy_dialog();
        }
        if save {
            self.save_strategy(false);
        }
        if save_as {
            self.save_strategy(true);
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Results

    fn results_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(game) = self.game.clone() else {
            ui.label(egui::RichText::new("Load a save state first.").color(theme::MUTED));
            return;
        };
        if self.results.is_none() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("No results yet").strong().size(16.0));
                ui.label(egui::RichText::new("Press Run (Ctrl+Enter) with a loaded battle and a valid strategy.").color(theme::MUTED));
                if let Some(j) = &self.job {
                    ui.add_space(8.0);
                    ui.label(format!("Running: {} battles done so far…", j.progress.lock().unwrap().done));
                }
            });
            return;
        }
        let mut watch: Option<(u64, Option<u32>)> = None;
        let mut export: Option<u64> = None;
        let mut run_again = false;
        let mut new_seed = false;
        let mut export_json = false;
        let mut copy = false;

        egui::ScrollArea::vertical().id_salt("results").show(ui, |ui| {
            let r = self.results.as_ref().unwrap();
            let s = &r.summary;
            let export_problem = sim::replay::export_problem(r.mode, r.turbo);

            // ------------------------------------------------------------------ Hero
            ui.horizontal_top(|ui| {
                let total = ui.available_width();
                let hero_w = (total * 0.52).max(360.0);
                theme::card().inner_margin(egui::Margin::symmetric(20, 16)).show(ui, |ui| {
                    ui.set_width(hero_w - 42.0);
                    ui.vertical(|ui| {
                    theme::caption(ui, &format!("Win rate · {} decided battles", s.wins + s.losses + s.draws));
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{:.1}%", s.win_rate * 100.0)).size(52.0).strong());
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.add_space(22.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("95% CI").color(theme::MUTED));
                                ui.label(egui::RichText::new(format!("{:.1} – {:.1}", s.ci_low * 100.0, s.ci_high * 100.0)).strong());
                            });
                        });
                    });
                    // Interval bar.
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 10.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 999.0, theme::RAISED);
                    let x0 = rect.min.x + rect.width() * s.ci_low as f32;
                    let x1 = (rect.min.x + rect.width() * s.ci_high as f32).max(x0 + 4.0);
                    ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(x0, rect.min.y), egui::pos2(x1, rect.max.y)), 999.0, theme::GOOD);
                    let xm = rect.min.x + rect.width() * s.win_rate as f32;
                    ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(xm, rect.center().y), egui::vec2(2.0, 14.0)), 1.0, theme::TEXT);
                    ui.horizontal(|ui| {
                        let w = ui.available_width().max(60.0);
                        for (i, t) in ["0", "50", "100"].iter().enumerate() {
                            let align = [egui::Align::Min, egui::Align::Center, egui::Align::Max][i];
                            ui.allocate_ui_with_layout(egui::vec2(w / 3.0 - 6.0, 14.0), egui::Layout::top_down(align), |ui| {
                                ui.label(egui::RichText::new(*t).size(11.0).monospace().color(theme::FAINT));
                            });
                        }
                    });
                    // Against the previous run: the number that matters when tuning a strategy.
                    if let [.., before, last] = &self.history[..] {
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            let d = (last.win_rate - before.win_rate) * 100.0;
                            let real = last.differs_from(before);
                            let color = match (real, d > 0.0) {
                                (false, _) => theme::MUTED,
                                (true, true) => theme::GOOD,
                                (true, false) => theme::BAD,
                            };
                            ui.label(egui::RichText::new(format!("{d:+.1} pts")).strong().color(color));
                            ui.label(egui::RichText::new(format!("vs previous run ({:.1}%)", before.win_rate * 100.0)).color(theme::MUTED));
                            let verdict = if real { "a real difference" } else { "within chance; run more battles to tell" };
                            ui.label(egui::RichText::new(format!("· {verdict}")).size(12.5).color(theme::FAINT));
                        });
                    }
                    let edited = self.validated.as_ref().is_some_and(|v| v.to_string() != r.strategy.to_string());
                    if edited {
                        ui.label(egui::RichText::new("The strategy has changed since this run: Run again to see the new numbers.").size(12.5).color(theme::WARN));
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let b = ui.add_enabled(self.job.is_none(), egui::Button::new(egui::RichText::new("Run again").strong().color(if edited { theme::GROUND } else { theme::TEXT })).fill(if edited { theme::ACCENT } else { theme::PANEL2 }).corner_radius(8));
                        if b.on_hover_text("Same seed and settings, with the strategy as it is now").clicked() {
                            run_again = true;
                        }
                        if ui.add_enabled(self.job.is_none(), theme::ghost("New seed")).on_hover_text("Run again with a fresh seed").clicked() {
                            new_seed = true;
                        }
                        if ui.add(theme::ghost("Export JSON…")).on_hover_text("Summary and every run, as `battlesim run --json` writes it").clicked() {
                            export_json = true;
                        }
                        if ui.add(theme::ghost("Copy summary")).on_hover_text("The text report, to the clipboard").clicked() {
                            copy = true;
                        }
                    });
                    });
                });
                // Stat tiles.
                let tile_w = ((ui.available_width() - 20.0) / 3.0).max(80.0);
                egui::Grid::new("tiles").num_columns(3).spacing([10.0, 10.0]).show(ui, |ui| {
                    let tile = |ui: &mut egui::Ui, label: &str, value: String, color: egui::Color32, size: f32| {
                        theme::card().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                            ui.set_width(tile_w - 28.0);
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(label).size(12.0).color(theme::MUTED));
                                ui.label(egui::RichText::new(value).size(size).strong().color(color));
                            });
                        });
                    };
                    tile(ui, "Wins", s.wins.to_string(), theme::GOOD, 24.0);
                    tile(ui, "Losses", s.losses.to_string(), theme::BAD, 24.0);
                    tile(ui, "Stalled", s.stalled.to_string(), if s.stalled > 0 { theme::WARN } else { theme::TEXT }, 24.0);
                    ui.end_row();
                    tile(ui, "Speed", format!("{:.1} battles/s", r.records.len() as f64 / r.elapsed.max(1e-9)), theme::TEXT, 16.0);
                    tile(ui, "RNG · seed", format!("{:?} · {}", r.mode, r.seed).to_lowercase(), theme::TEXT, 16.0);
                    let secs = r.elapsed as u64;
                    tile(ui, "Elapsed", if secs >= 60 { format!("{}m {:02}s", secs / 60, secs % 60) } else { format!("{secs}s") }, theme::TEXT, 16.0);
                    ui.end_row();
                });
            });

            // ------------------------------------------------------------------ Example runs
            if !s.examples.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    theme::caption(ui, "Watch");
                    for e in &s.examples {
                        let (fg, bg, border) = match e.kind {
                            ExampleKind::LossTo { .. } => (theme::BAD, theme::BAD_BG, theme::BAD_BORDER),
                            ExampleKind::CritLoss => (theme::WARN, theme::WARN_BG, theme::BORDER2),
                            ExampleKind::Win => (theme::GOOD, theme::GOOD_BG, theme::BORDER2),
                        };
                        let short = match e.kind {
                            ExampleKind::LossTo { foe_slot } => {
                                let foe = self.prepared.as_ref().and_then(|p| p.info.foe_party.get(foe_slot as usize)).map(|m| display_name(&m.species_name)).unwrap_or_else(|| format!("#{}", foe_slot + 1));
                                format!("Loss to {foe}")
                            }
                            ExampleKind::CritLoss => "Crit loss".to_string(),
                            ExampleKind::Win => "Typical win".to_string(),
                        };
                        let b = ui.add(theme::chip(&format!("▶ {short} · run {}", e.run), fg, bg, border));
                        let b = b.on_hover_text(format!("{}\nOpens the viewer at turn {}. Right-click for the turn log.", e.label, e.key_turn));
                        if b.clicked() {
                            watch = Some((e.run, Some(e.key_turn)));
                        }
                        if b.secondary_clicked() {
                            self.selected = Some(e.run);
                        }
                    }
                    ui.label(egui::RichText::new("one loss to each enemy, a loss to a crit, a typical win").size(12.0).color(theme::FAINT));
                });
            }

            // ------------------------------------------------------------------ Charts
            ui.add_space(4.0);
            ui.columns(3, |cols| {
                theme::card().show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    crate::charts::bars(ui, "Losses by enemy Pokémon", &s.losses_by_foe.iter().map(|c| (display_name(&c.label), c.count)).collect::<Vec<_>>(), theme::BAD);
                });
                theme::card().show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    crate::charts::bars(ui, "Losses by cause", &s.losses_by_cause.iter().take(8).map(|c| (display_name(&c.label), c.count)).collect::<Vec<_>>(), theme::BAD);
                });
                theme::card().show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    crate::charts::histogram(
                        ui,
                        "HP left after wins",
                        &(0..10u32)
                            .map(|i| {
                                let b = i * 10;
                                (format!("{b}–{}%", b + 9), s.hp_left_histogram.iter().find(|(x, _)| *x == b).map(|(_, n)| *n).unwrap_or(0))
                            })
                            .collect::<Vec<_>>(),
                        theme::GOOD,
                        ["0%", "50%", "100%"],
                    );
                    if !s.interrupts.is_empty() {
                        ui.add_space(4.0);
                        crate::charts::bars(ui, "Interrupts fired", &s.interrupts.iter().map(|c| (c.label.clone(), c.count)).collect::<Vec<_>>(), theme::WARN);
                    }
                    if s.runs_with_fallbacks > 0 {
                        ui.label(egui::RichText::new(format!("{} run{} used a fallback move (no PP or disabled)", s.runs_with_fallbacks, if s.runs_with_fallbacks == 1 { "" } else { "s" })).size(12.0).color(theme::WARN));
                    }
                });
            });

            // ------------------------------------------------------------------ This session
            if self.history.len() >= 2 {
                ui.add_space(4.0);
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("This session").strong().size(13.0));
                        ui.label(egui::RichText::new("every run so far, newest first; \"changed\" lists the sections edited since the run before").size(12.0).color(theme::FAINT));
                    });
                    egui::ScrollArea::vertical().id_salt("history").max_height(150.0).show(ui, |ui| {
                        egui::Grid::new("history").striped(true).num_columns(7).spacing([14.0, 4.0]).show(ui, |ui| {
                            for h in ["", "Strategy", "Changed", "Battles", "Win rate", "95% CI", "Δ"] {
                                ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                            }
                            ui.end_row();
                            for (i, e) in self.history.iter().enumerate().rev() {
                                let prev = i.checked_sub(1).map(|j| &self.history[j]);
                                ui.label(egui::RichText::new(ago(e.finished)).size(12.0).color(theme::FAINT));
                                ui.label(egui::RichText::new(&e.file).monospace().size(12.5));
                                let changed = prev.map(|p| e.changed_sections(p)).unwrap_or_default();
                                let changed = if prev.is_none() {
                                    "-".to_string()
                                } else if changed.is_empty() {
                                    if prev.is_some_and(|p| p.seed != e.seed || p.mode != e.mode) { "seed / mode only".into() } else { "nothing".into() }
                                } else {
                                    changed
                                };
                                ui.add(egui::Label::new(egui::RichText::new(changed).size(12.5).color(theme::TEXT2)).truncate());
                                ui.label(egui::RichText::new(e.decided.to_string()).monospace().size(12.5));
                                ui.label(egui::RichText::new(format!("{:.1}%", e.win_rate * 100.0)).strong());
                                ui.label(egui::RichText::new(format!("{:.1} – {:.1}", e.ci_low * 100.0, e.ci_high * 100.0)).size(12.5).color(theme::MUTED));
                                match prev {
                                    Some(p) => {
                                        let d = (e.win_rate - p.win_rate) * 100.0;
                                        let color = if !e.differs_from(p) { theme::MUTED } else if d > 0.0 { theme::GOOD } else { theme::BAD };
                                        ui.label(egui::RichText::new(format!("{d:+.1}")).monospace().color(color))
                                            .on_hover_text(if e.differs_from(p) { "a real difference (95%)" } else { "within chance" });
                                    }
                                    None => {
                                        ui.label("");
                                    }
                                }
                                ui.end_row();
                            }
                        });
                    });
                });
            }

            // ------------------------------------------------------------------ Runs
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::ZERO).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Runs").strong().size(13.0));
                        let items = [
                            (format!("losses {}", s.losses), self.filter == Filter::Losses),
                            (format!("wins {}", s.wins), self.filter == Filter::Wins),
                            (format!("stalled {}", s.stalled), self.filter == Filter::Stalled),
                            ("all".to_string(), self.filter == Filter::All),
                        ];
                        if let Some(i) = theme::segmented(ui, &items, 24.0) {
                            self.filter = [Filter::Losses, Filter::Wins, Filter::Stalled, Filter::All][i];
                        }
                        ui.label(egui::RichText::new("enemy").size(12.0).color(theme::MUTED));
                        let foes: Vec<(u8, String)> = self
                            .prepared
                            .as_ref()
                            .map(|p| p.info.foe_party.iter().enumerate().map(|(i, m)| (i as u8, format!("#{} {}", i + 1, display_name(&m.species_name)))).collect())
                            .unwrap_or_default();
                        let cur = self.foe_filter.and_then(|f| foes.iter().find(|(i, _)| *i == f)).map(|(_, n)| n.clone()).unwrap_or_else(|| "any".into());
                        egui::ComboBox::from_id_salt("foe-filter").selected_text(cur).width(130.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.foe_filter, None, "any");
                            for (i, n) in &foes {
                                ui.selectable_value(&mut self.foe_filter, Some(*i), n);
                            }
                        });
                        ui.label(egui::RichText::new("sort").size(12.0).color(theme::MUTED));
                        egui::ComboBox::from_id_salt("sort")
                            .selected_text(match self.sort {
                                SortBy::Run => "run",
                                SortBy::Turns => "turns",
                                SortBy::Foe => "enemy",
                                SortBy::HpLeft => "HP left",
                            })
                            .width(90.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.sort, SortBy::Run, "run");
                                ui.selectable_value(&mut self.sort, SortBy::Turns, "turns");
                                ui.selectable_value(&mut self.sort, SortBy::Foe, "enemy");
                                ui.selectable_value(&mut self.sort, SortBy::HpLeft, "HP left");
                            });
                        ui.label(egui::RichText::new("click a row for its log · double-click to watch").size(12.0).color(theme::FAINT));
                    });
                });
                let mut rows: Vec<&RunRecord> = r
                    .records
                    .iter()
                    .filter(|x| match self.filter {
                        Filter::All => true,
                        Filter::Wins => x.outcome == Outcome::Win,
                        Filter::Losses => x.outcome == Outcome::Loss,
                        Filter::Stalled => x.outcome == Outcome::Stalled,
                    })
                    .filter(|x| self.foe_filter.is_none_or(|f| x.foe_slot == f))
                    .collect();
                match self.sort {
                    SortBy::Run => rows.sort_by_key(|x| x.run),
                    SortBy::Turns => rows.sort_by_key(|x| std::cmp::Reverse(x.turns)),
                    SortBy::Foe => rows.sort_by_key(|x| (x.foe_slot, x.run)),
                    SortBy::HpLeft => rows.sort_by_key(|x| std::cmp::Reverse(x.my_hp)),
                }
                let shown = rows.len().min(500);
                egui::ScrollArea::vertical().id_salt("runs").max_height(240.0).show(ui, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
                        egui::Grid::new("run-list").striped(true).num_columns(7).spacing([14.0, 4.0]).show(ui, |ui| {
                            for h in ["Run", "Result", "Turns", "Enemy at end", "KO by", "Your HP", ""] {
                                ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                            }
                            ui.end_row();
                            for x in rows.iter().take(500) {
                                let resp = ui.selectable_label(self.selected == Some(x.run), egui::RichText::new(x.run.to_string()).monospace());
                                if resp.clicked() {
                                    self.selected = Some(x.run);
                                }
                                if resp.double_clicked() {
                                    watch = Some((x.run, None));
                                }
                                let (label, color) = match x.outcome {
                                    Outcome::Win => ("Win", theme::GOOD),
                                    Outcome::Loss => ("Loss", theme::BAD),
                                    Outcome::Stalled => ("Stalled", theme::WARN),
                                    _ => ("Draw", theme::MUTED),
                                };
                                ui.label(egui::RichText::new(label).color(color));
                                ui.label(egui::RichText::new(x.turns.to_string()).monospace());
                                ui.label(format!("#{} {}", x.foe_slot + 1, display_name(game.data.species_name(x.foe_species))));
                                ui.label(match &x.ko {
                                    Some(k) if k.move_id != 0 => format!("{}{}", display_name(game.data.move_name(k.move_id)), if k.crit { " (crit)" } else { "" }),
                                    Some(_) => "residual".into(),
                                    None => "-".into(),
                                });
                                ui.label(egui::RichText::new(format!("{}/{}", x.my_hp, x.my_max_hp)).monospace());
                                ui.horizontal(|ui| {
                                    if ui.add(theme::ghost("▶ watch").small()).clicked() {
                                        watch = Some((x.run, None));
                                    }
                                    let b = ui.add_enabled(export_problem.is_none(), theme::ghost(".replay…").small());
                                    let b = match export_problem {
                                        Some(why) => b.on_disabled_hover_text(why),
                                        None => b.on_hover_text("Write a Super Shuckie replay file of this battle"),
                                    };
                                    if b.clicked() {
                                        export = Some(x.run);
                                    }
                                });
                                ui.end_row();
                            }
                        });
                        if rows.len() > shown {
                            ui.label(egui::RichText::new(format!("showing {shown} of {}", rows.len())).size(12.0).color(theme::FAINT));
                        }
                    });
                });
                if let Some(sel) = self.selected
                    && let Some(rec) = r.records.iter().find(|x| x.run == sel)
                {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("Run {sel} · turn log")).strong().size(13.0));
                            let how = match (&rec.outcome, &rec.ko) {
                                (Outcome::Loss, Some(k)) if k.move_id != 0 => format!(
                                    "Loss on turn {} to {}'s {}{}",
                                    rec.turns,
                                    display_name(game.data.species_name(k.foe_species)),
                                    display_name(game.data.move_name(k.move_id)),
                                    if k.crit { " (crit)" } else { "" }
                                ),
                                (Outcome::Win, _) => format!("Win after {} turns with {}/{} HP", rec.turns, rec.my_hp, rec.my_max_hp),
                                (o, _) => format!("{o:?} after {} turns{}", rec.turns, rec.stall_reason.as_ref().map(|r| format!(" ({r})")).unwrap_or_default()),
                            };
                            ui.label(egui::RichText::new(how).color(theme::MUTED).size(13.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(theme::ghost("▶ Watch this run")).clicked() {
                                    watch = Some((sel, None));
                                }
                            });
                        });
                        egui::ScrollArea::vertical().id_salt("sel-log").max_height(220.0).show(ui, |ui| {
                            turn_log_ui(ui, &game, rec, None);
                        });
                    });
                }
            });
            ui.add_space(8.0);
        });

        if let Some((i, turn)) = watch
            && let Some(r) = &self.results
        {
            let (st, seed, mode, turbo) = (r.strategy.clone(), r.seed, r.mode, r.turbo);
            self.open_viewer(st, seed, mode, turbo, i, turn, ctx);
        }
        if let Some(i) = export {
            self.export_replay(i);
        }
        if run_again {
            self.start_job();
        }
        if new_seed {
            self.seed = fresh_seed();
            self.start_job();
        }
        if export_json {
            self.export_json();
        }
        if copy {
            let text = self.summary_text();
            ctx.copy_text(text);
            self.say("Summary copied to the clipboard");
        }
    }

    // ---------------------------------------------------------------------------------------------

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let (run, esc, save, save_as, open, open_state, s1, s2, s3) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, Key::Enter) || i.consume_key(Modifiers::NONE, Key::F5),
                i.consume_key(Modifiers::NONE, Key::Escape),
                i.consume_key(Modifiers::COMMAND, Key::S),
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
                i.consume_key(Modifiers::COMMAND, Key::O),
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::O),
                i.consume_key(Modifiers::COMMAND, Key::Num1),
                i.consume_key(Modifiers::COMMAND, Key::Num2),
                i.consume_key(Modifiers::COMMAND, Key::Num3),
            )
        });
        if run && self.ready() {
            self.start_job();
        }
        if esc {
            if self.job.is_some() {
                self.stop_job();
            } else if let Some(mut v) = self.viewer.take() {
                v.stop();
            }
        }
        if save_as {
            self.save_strategy(true);
        } else if save {
            self.save_strategy(false);
        }
        if open_state {
            self.open_state_dialog();
        } else if open {
            self.open_strategy_dialog();
        }
        if s1 {
            self.screen = Screen::Setup;
        }
        if s2 {
            self.screen = Screen::Strategy;
        }
        if s3 {
            self.screen = Screen::Results;
        }
    }

    fn drag_and_drop(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for p in dropped {
            self.dropped(p);
        }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering {
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop-overlay")));
            let rect = ctx.content_rect();
            painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(170));
            painter.rect_stroke(rect.shrink(12.0), 12.0, egui::Stroke::new(2.0, theme::ACCENT), egui::StrokeKind::Inside);
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Drop to load", egui::FontId::proportional(28.0), theme::TEXT);
            painter.text(
                rect.center() + egui::vec2(0.0, 32.0),
                egui::Align2::CENTER_CENTER,
                ".save_state loads the battle · .strat opens in the editor",
                egui::FontId::proportional(14.0),
                theme::MUTED,
            );
        }
    }
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// "line 16: the trainer has no Gastly" -> 16.
fn problem_line(p: &str) -> Option<usize> {
    p.trim().strip_prefix("line ")?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// "3 min ago" for the run history.
fn ago(t: Instant) -> String {
    let s = t.elapsed().as_secs();
    match s {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", s / 60),
        _ => format!("{} h ago", s / 3600),
    }
}

fn fresh_seed() -> u64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    ((t ^ (t >> 32)) % 1_000_000) as u64 + 1
}

/// Load the ROM (unless already loaded), the state, and play it up to the first turn.
fn load_game_and_state(paths: GamePaths, game: Option<Arc<Game>>, state: String, fast: bool, opener: Vec<emu::Buttons>) -> Loaded {
    let game = match game {
        Some(g) => g,
        None => Arc::new(Game::load(&paths)?),
    };
    let bytes = sim::read_state(Path::new(&state))?;
    let p = sim::prepare(&game, &bytes, &SetupOptions { fast, opener, ..Default::default() })?;
    Ok((game, Arc::new(p)))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_job();
        self.poll_loading();
        self.check_disk();
        if self.strategy_path.is_some() {
            // Wake up now and then to notice edits made to the file elsewhere.
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if let Some(done) = &self.export {
            let result = done.lock().unwrap().take();
            if let Some(msg) = result {
                self.say(msg);
                self.export = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
        if self.loading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.shortcuts(ctx);
        self.top_bar(ctx);
        self.status_strip(ctx);
        self.rail(ctx);
        // The strategy screen manages its own margins (editor flush left).
        let margin = if self.screen == Screen::Strategy { 0 } else { 16 };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(margin))).show(ctx, |ui| match self.screen {
            Screen::Setup => self.setup_screen(ui),
            Screen::Strategy => self.strategy_screen(ui),
            Screen::Results => self.results_screen(ui, ctx),
        });
        let mut close = false;
        if let (Some(v), Some(game)) = (self.viewer.as_mut(), self.game.clone()) {
            let mut open = true;
            egui::Window::new(v.title.clone())
                .open(&mut open)
                .default_size(egui::vec2(560.0, 860.0))
                .resizable(true)
                .show(ctx, |ui| egui::ScrollArea::vertical().show(ui, |ui| v.ui(ui, &game)));
            close = !open;
            if v.active() {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
        if close {
            self.viewer = None;
        }
        self.drag_and_drop(ctx);
    }
}
