//! The desktop app, over the same libraries as the CLI. A test is built in numbered steps, tabs
//! along the top: 1 Load (a save state, a replay, a strategy or a bundle), 2 Configure (the battle
//! and your Pokémon), 3 Strategy, 4 Test (the run settings and Run), 5 Results and 6 Save (the
//! strategy, the test, replays of runs, the results, or all of it as one bundle). The rail on the
//! left holds the rest: saved Tests, the History of finished runs, the Queue that runs
//! tests one after another, Issues and Settings.
//!
//! Fewer clicks: files load the moment they are picked (or dropped on the window), the last
//! state and strategy reopen on launch, Run sits in the top bar on every screen (Ctrl+Enter
//! runs, Esc stops), Ctrl+S saves, and the summarizer's example runs are one-click watch chips on
//! the results.
//!
//! F12 (or Report on the rail) reports an issue from any screen, mid-run or not: the window is
//! captured for marking up, and the report is filed under `issues/` for the `/issues` skill.
//!
//! A Super Shuckie replay gives a save state for every battle in it (`replays`), and your Pokémon
//! can be changed for the tests without a new save state (`mon_edit`); a bundle (`bundle`) holds a
//! whole test with its results in one file.
//!
//! Every battle keeps its variants (`variants`): named ways to fight it, each a strategy and
//! changes to your Pokémon, saved as they are edited and back when the battle is loaded again.
//! 4 Test compares them on the same battles (`compare`).

use crate::theme::Bold;
use crate::bundle;
use crate::compare::CompareJob;
use crate::form::{
    FormCtx, Icon, IntList, add_step, apply_int_drop, card_int_drop, display_name, icon_button, interrupts_ui, learn_rules_ui, loss_rules_ui, new_interrupt,
    placeholder_section, section_ui, summary as section_summary, take_int_drop, take_sweep,
};
use crate::issues_screen::{self, IssuesScreen};
use crate::library::{self, QueueItem, QueueStatus, ResultMeta, SavedTest, TestSpec};
use crate::updater::Updater;
use crate::updates_screen;
use crate::mon_edit;
use crate::prefs::{self, Prefs};
use crate::presets::{self, Preset};
use crate::replays::{self, ReplayView};
use crate::report::{self, Reporter};
use crate::reset_times::{self, ResetTime};
use crate::sprites;
use crate::theme;
use crate::trainer_art;
use crate::variants::{self, VariantResult, VariantSet};
use crate::viewer::{Viewer, ViewerJob, turn_log_ui};
use sim::driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
use sim::edit::MonConfig;
use sim::game::{Game, GamePaths};
use sim::prepare::{Prepared, SetupOptions};
use sim::runner::{Progress, Runner, StopRule};
use sim::stats::{ExampleKind, Summary};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};
use strategy::Strategy;
use strategy::ast::{Section, Target};

/// The numbers of battles one click away: in the top bar and the run settings.
/// The numbers of battles one click away, by engine (issue #58): the emulator plays a battle in
/// about a second, the native engine thousands of them.
fn run_presets(mode: RngMode) -> [u64; 5] {
    if mode == RngMode::Parity { [1000, 5000, 10_000, 100_000, 1_000_000] } else { [50, 100, 250, 500, 1000] }
}

/// The number of battles after switching engines: the same place in the new engine's presets as
/// in the old one's, so a run takes about as long (native 10K is authentic 250, native 100K
/// authentic 500). A number that is no preset counts as the preset nearest it (by ratio, as the
/// presets grow by multiples). Where the two engines share presets the number is left alone.
fn scaled_runs(runs: u64, from: RngMode, to: RngMode) -> u64 {
    let (old, new) = (run_presets(from), run_presets(to));
    if old == new {
        return runs;
    }
    let off = |p: u64| ((runs.max(1) as f64).ln() - (p as f64).ln()).abs();
    let i = (0..old.len()).min_by(|&a, &b| off(old[a]).total_cmp(&off(old[b]))).unwrap_or(0);
    new[i]
}

mod graphics_ui;
mod roms_ui;
mod route_ui;
mod sent_ui;
mod storage_ui;
mod variant_ui;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Screen {
    // The steps of building a test, the last run's results, and saving.
    Load,
    Configure,
    Strategy,
    Test,
    Results,
    Save,
    // The rail.
    Tests,
    History,
    Queue,
    Issues,
    Updates,
    Settings,
}

impl Screen {
    fn is_step(self) -> bool {
        matches!(self, Screen::Load | Screen::Configure | Screen::Strategy | Screen::Test | Screen::Results | Screen::Save)
    }

    fn name(self) -> &'static str {
        match self {
            Screen::Load => "1 Load",
            Screen::Configure => "2 Configure",
            Screen::Strategy => "3 Strategy",
            Screen::Test => "4 Test",
            Screen::Results => "5 Results",
            Screen::Save => "6 Save",
            Screen::Tests => "Tests",
            Screen::History => "History",
            Screen::Queue => "Queue",
            Screen::Issues => "Issues",
            Screen::Updates => "Updates",
            Screen::Settings => "Settings",
        }
    }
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
    /// Frames from the save state to the top of turn 1, as prepared for the run.
    opening_frames: u64,
    /// The test as it was when Run was pressed, saved with the results.
    spec: TestSpec,
    /// The variant it ran (its save state and id), to keep the numbers with it.
    variant: Option<(String, u64)>,
}

/// Measuring a save state's reset for accurate time accounting (`sim::reset::measure`).
struct ResetJob {
    /// The save state's SHA-1.
    hash: String,
    /// The step it is on, for Results.
    step: Arc<Mutex<String>>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<anyhow::Result<sim::reset::ResetTiming>>>,
}

/// What Results asks of the reset time.
enum ResetAction {
    /// Seconds typed in; `None` clears them (back to the measured time).
    Type(Option<f64>),
    Measure,
}

/// The queue's current test, loading and running on its own thread with its own copy of
/// everything, so the editor can be changed meanwhile.
struct QueueJob {
    id: u64,
    progress: Arc<Mutex<Progress>>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<anyhow::Result<QueueDone>>>,
    max_runs: u64,
    started: Instant,
}

struct QueueDone {
    dir: PathBuf,
    meta: ResultMeta,
    game: Arc<Game>,
}

/// A past result being opened: shown once its save state has loaded.
struct PendingResults {
    records: Vec<RunRecord>,
    meta: ResultMeta,
}

struct Results {
    /// The test as it ran, with the numbers (as History keeps it).
    meta: ResultMeta,
    records: Vec<RunRecord>,
    summary: Summary,
    strategy: Strategy,
    mode: RngMode,
    turbo: bool,
    seed: u64,
    elapsed: f64,
    /// Frames the wins and the losses take (average, median), worked out once.
    frames: [Option<(f64, f64)>; 2],
    /// The battles table: the records' order for a filter and sort, kept until they change.
    order: std::cell::RefCell<Option<((Filter, SortBy, Option<u8>), Vec<usize>)>>,
    /// The battles table's column widths and row height, grown to what was drawn.
    columns: std::cell::Cell<([f32; 7], f32)>,
}

impl Results {
    #[allow(clippy::too_many_arguments)]
    fn new(meta: ResultMeta, records: Vec<RunRecord>, summary: Summary, strategy: Strategy, mode: RngMode, turbo: bool, seed: u64, elapsed: f64) -> Results {
        let frames = [frame_stats(&records, Outcome::Win), frame_stats(&records, Outcome::Loss)];
        Results { meta, records, summary, strategy, mode, turbo, seed, elapsed, frames, order: Default::default(), columns: std::cell::Cell::new(([0.0; 7], 0.0)) }
    }

    /// The records shown for a filter and sort, as indices into `records`.
    fn order(&self, filter: Filter, sort: SortBy, foe: Option<u8>) -> std::cell::Ref<'_, Vec<usize>> {
        let key = (filter, sort, foe);
        if self.order.borrow().as_ref().is_none_or(|(k, _)| *k != key) {
            let r = &self.records;
            let mut rows: Vec<usize> = (0..r.len())
                .filter(|&i| match filter {
                    Filter::All => true,
                    Filter::Wins => r[i].outcome == Outcome::Win,
                    Filter::Losses => r[i].outcome == Outcome::Loss,
                    Filter::Stalled => r[i].outcome == Outcome::Stalled,
                })
                .filter(|&i| foe.is_none_or(|f| r[i].foe_slot == f))
                .collect();
            match sort {
                SortBy::Run => rows.sort_by_key(|&i| r[i].run),
                SortBy::Turns => rows.sort_by_key(|&i| std::cmp::Reverse(r[i].turns)),
                SortBy::Foe => rows.sort_by_key(|&i| (r[i].foe_slot, r[i].run)),
                SortBy::HpLeft => rows.sort_by_key(|&i| std::cmp::Reverse(r[i].my_hp)),
            }
            *self.order.borrow_mut() = Some((key, rows));
        }
        std::cell::Ref::map(self.order.borrow(), |o| &o.as_ref().unwrap().1)
    }
}

/// One row of a table laid out by hand: a cell per column, `widths` wide and `gap` apart, each
/// left to right and centred, on a stripe if `stripe`. The widths grow to what was drawn (for the
/// next row and frame); returns the tallest cell.
fn table_row(ui: &mut egui::Ui, widths: &mut [f32], gap: f32, height: f32, stripe: bool, mut cell: impl FnMut(usize, &mut egui::Ui)) -> f32 {
    let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(total.max(ui.available_width()), height), egui::Sense::hover());
    if stripe {
        ui.painter().rect_filled(rect.expand2(egui::vec2(4.0, 2.0)), 0.0, ui.visuals().faint_bg_color);
    }
    let mut x = rect.left();
    let mut tallest: f32 = 0.0;
    for (i, w) in widths.iter_mut().enumerate() {
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(w.max(1.0), height));
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(i).max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
        cell(i, &mut child);
        let used = child.min_rect();
        *w = w.max(used.width());
        tallest = tallest.max(used.height());
        x += *w + gap;
    }
    tallest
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
    /// Changes to your Pokémon for this save state (`None`: as the state has it).
    mon: Option<MonConfig>,
    /// When `mon` last changed: the state is prepared again once the edits pause.
    mon_changed: Option<Instant>,
    /// A replay's battles, being found or listed.
    replay: Option<ReplayView>,
    /// New battle on 1 Load: any Pokémon against any trainer, set up by the game.
    new_battle: crate::new_battle::NewBattleView,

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
    /// The moves the strategy's steps could use when the cards were last drawn: a card whose
    /// steps use one that has since gone (the moveset changed) opens by itself.
    known_moves: Option<Vec<String>>,

    runs: u64,
    use_ci: bool,
    ci: f64,
    threads: usize,
    seed: u64,
    mode: RngMode,
    turbo: bool,
    /// Accurate time accounting: battles timed as played, and the expected time to win shown.
    accurate_time: bool,
    /// The reset time of the save state on Results (its SHA-1 and what is kept for it), and the
    /// measuring of one.
    reset_time: Option<(String, ResetTime)>,
    reset_job: Option<ResetJob>,
    job: Option<Job>,
    results: Option<Results>,
    history: Vec<HistoryEntry>,
    filter: Filter,
    sort: SortBy,
    foe_filter: Option<u8>,
    selected: Option<u64>,
    viewer: Option<Viewer>,
    message: Option<(String, Instant)>,
    /// The run typed on 6 Save to write as a Super Shuckie replay.
    save_run: u64,
    /// A replay export in progress; set to its result message when done.
    export: Option<Arc<Mutex<Option<String>>>>,
    /// The "Export video" window, and the folder videos were last saved to.
    video: Option<crate::video::VideoWindow>,
    video_dir: Option<PathBuf>,
    /// An issue being reported; it takes over the window once the capture arrives.
    reporter: Option<Reporter>,
    issues: IssuesScreen,
    /// New versions from GitHub (updater.rs); on only in a copy from a release.
    updater: Updater,

    /// The text editor beside the cards (hidden unless asked for).
    show_text: bool,
    /// The battle count is typed in ("N") rather than a preset.
    custom_runs: bool,
    /// The step last shown, for the rail's Build.
    last_step: Screen,
    /// The current test's name (for Save test and the queue); blank until named.
    test_name: String,
    /// "New test" was pressed with unsaved edits: ask first.
    confirm_new: bool,
    /// The test as it was last saved (Save test or a bundle), as JSON: 6 Save shows as finished
    /// while the current test still matches it.
    saved_spec: Option<String>,
    /// The bundles in `bundle::saved_dir`, for 1 Load, and when they were last listed.
    saved_bundles: (Option<Instant>, Vec<(PathBuf, std::time::SystemTime)>),
    /// Which copy of the app opens a double-clicked `.battlesim` file (`file_assoc`).
    file_assoc: crate::file_assoc::Status,
    /// The strategy put aside when a battle against another trainer loaded, to bring back.
    put_aside: Option<PutAside>,
    /// Plans saved from a card, to put on another (`presets.json`).
    presets: Vec<Preset>,
    /// `when … use` rules saved to put on any card with a click (`rule_presets.json`).
    rule_presets: Vec<presets::RulePreset>,
    tests: Vec<SavedTest>,
    past: Vec<ResultMeta>,
    last_scan: Option<Instant>,
    /// Saved tests and past results being read on another thread.
    library_scan: Option<JoinHandle<(Vec<SavedTest>, Vec<ResultMeta>)>>,
    /// Each History card's height when last drawn, so the ones out of view need not be.
    card_heights: std::collections::HashMap<PathBuf, f32>,
    /// A scan of them has finished (before that, empty lists only mean not read yet).
    library_read: bool,
    pending_results: Option<PendingResults>,
    queue: Vec<QueueItem>,
    queue_running: bool,
    queue_job: Option<QueueJob>,
    /// How many tests this pass of the queue has finished.
    queue_done: usize,
    /// The game the queue loaded last, reused while the ROM stays the same.
    queue_game: Option<Arc<Game>>,

    /// The loaded battle's variants (`variant_ui`).
    variants: Option<VariantSet>,
    /// The editor holds something that is none of the variants (a saved test, a past result):
    /// edits are not written to a variant until it is saved as one.
    detached: bool,
    /// When the variant last changed, to write it once the edits pause.
    variants_changed: Option<Instant>,
    /// A variant being renamed: its id and the name typed so far.
    renaming: Option<(u64, String)>,
    /// The list of variants to compare (4 Test): its open groups, and a rename there.
    picker: variant_ui::Picker,
    /// A variant to delete once confirmed.
    confirm_delete: Option<u64>,
    /// How much past runs take, and clearing them (storage_ui.rs).
    storage: storage_ui::StorageState,
    /// Every save state with variants (for the replay's list), and when it was read.
    briefs: (Option<Instant>, std::collections::HashMap<String, variants::Brief>),
    /// Other battles against this trainer with variants, to copy from, and when they were read.
    others: (Option<Instant>, Vec<(String, PathBuf, usize)>),
    compare: Option<CompareJob>,
    /// Testing across levels: the lowest and highest level (0: not chosen yet, around your
    /// Pokémon's own level).
    levels: (u8, u8),
    /// Testing across levels against a second setup: the variant to run against the one being
    /// edited, at the same levels (`None`: the one being edited on its own).
    levels_vs: Option<u64>,
    /// Testing across EVs: the lowest and highest EVs (stat experience in Generations 1 and 2)
    /// for the stat (`None`: not chosen yet, the whole range).
    evs: Option<(u16, u16)>,
    /// Testing across PP: the move's slot, and its lowest and highest starting PP (`None`: not
    /// chosen yet, 0 to its full PP).
    pp_slot: usize,
    pps: Option<(u8, u8)>,
    /// The XP router route opened on 1 Load (`route_ui`), one being read, and why one could not be.
    route: Option<Arc<route::Route>>,
    route_loading: Option<route_ui::RouteLoading>,
    route_error: Option<String>,
    /// The last route test (4 Test), or the one running.
    route_test: Option<route_ui::RouteTest>,
    route_matches: route_ui::MatchCache,
    /// Your Pokémon sent from the running XP router (`sent_ui`).
    router_link: sent_ui::RouterLink,
    /// The ROM library and the hack wizard (`roms_ui`).
    roms: roms_ui::RomsState,
}

impl App {
    pub fn new(paths: PathOverrides) -> App {
        let prefs = Prefs::load();
        library::keep_logs(prefs.logs_kept);
        // Command-line paths win; otherwise the remembered ones; blank means automatic (the game
        // is told from the save state, its ROM and symbols found on this PC).
        let pick = |cli: &Option<PathBuf>, saved: &str| match cli {
            Some(p) => p.display().to_string(),
            None => saved.to_owned(),
        };
        let custom_runs = !prefs.use_ci && !run_presets(if prefs.native { RngMode::Parity } else { RngMode::Authentic }).contains(&prefs.runs);
        App {
            screen: Screen::Load,
            rom: pick(&paths.rom, &prefs.rom),
            sym: pick(&paths.sym, &prefs.sym),
            boot_rom: pick(&paths.boot_rom, &prefs.boot_rom),
            state: String::new(),
            fast: prefs.fast,
            opener: "a".into(),
            game: None,
            game_paths: None,
            prepared: None,
            setup_error: None,
            loading: None,
            mon: None,
            mon_changed: None,
            replay: None,
            new_battle: Default::default(),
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
            known_moves: None,
            runs: prefs.runs,
            use_ci: prefs.use_ci,
            ci: prefs.ci,
            threads: prefs.threads.max(1),
            seed: prefs.seed,
            mode: if prefs.native {
                RngMode::Parity
            } else if prefs.ideal {
                RngMode::Ideal
            } else {
                RngMode::Authentic
            },
            turbo: prefs.turbo,
            accurate_time: prefs.accurate_time,
            reset_time: None,
            reset_job: None,
            job: None,
            results: None,
            history: Vec::new(),
            filter: Filter::Losses,
            sort: SortBy::Run,
            foe_filter: None,
            selected: None,
            viewer: None,
            message: None,
            save_run: 0,
            export: None,
            video: None,
            video_dir: None,
            reporter: None,
            issues: IssuesScreen::new(),
            updater: Updater::new(),
            show_text: prefs.show_text,
            custom_runs,
            last_step: Screen::Load,
            test_name: String::new(),
            confirm_new: false,
            saved_spec: None,
            saved_bundles: (None, Vec::new()),
            file_assoc: crate::file_assoc::status(),
            put_aside: None,
            presets: presets::load(),
            rule_presets: presets::load_rules(),
            tests: Vec::new(),
            past: Vec::new(),
            last_scan: None,
            library_scan: None,
            card_heights: Default::default(),
            library_read: false,
            pending_results: None,
            queue: library::load_queue(),
            queue_running: false,
            queue_job: None,
            queue_done: 0,
            queue_game: None,
            variants: None,
            detached: false,
            variants_changed: None,
            renaming: None,
            picker: Default::default(),
            confirm_delete: None,
            storage: storage_ui::StorageState::new(),
            briefs: (None, Default::default()),
            others: (None, Vec::new()),
            compare: None,
            levels: (0, 0),
            levels_vs: None,
            evs: None,
            pp_slot: 0,
            pps: None,
            route: None,
            route_loading: None,
            route_error: None,
            route_test: route_ui::load_last_test(),
            route_matches: Default::default(),
            router_link: Default::default(),
            roms: roms_ui::RomsState::start(),
            prefs,
        }
    }

    /// Start with a save state and (optionally) a strategy already loaded; without arguments,
    /// the files from last time.
    pub fn with_files(paths: PathOverrides, state: Option<PathBuf>, strategy: Option<PathBuf>) -> App {
        let mut app = App::new(paths);
        let state = state.or_else(|| (!app.prefs.state.is_empty()).then(|| PathBuf::from(&app.prefs.state)));
        if let Some(s) = &state {
            // The battle's variant last edited comes back with it.
            app.state = s.display().to_string();
            app.enter_variants();
        }
        // The strategy named on the command line (a variant of the battle, if it has variants);
        // else the last one opened, unless the battle brought its own.
        let strategy = strategy.or_else(|| (app.variants.is_none() && !app.prefs.strategy.is_empty()).then(|| PathBuf::from(&app.prefs.strategy)));
        if let Some(st) = strategy {
            app.open_strategy(st);
        }
        if state.is_some() {
            app.load_setup();
            if app.strategy_path.is_some() || app.variants.is_some() {
                app.screen = Screen::Strategy;
            }
        }
        // The replay from last time (kept from here on, where the prefs had none yet).
        if let Some(r) = app.replay_from_last_time(state.as_deref()) {
            app.prefs.replay = Some(r.display().to_string());
            app.show_replay(r);
        }
        // The route from last time.
        if !app.prefs.route.is_empty() {
            app.open_route(PathBuf::from(&app.prefs.route));
        }
        app.revalidate();
        app
    }

    /// Open straight into watching one run (`battlesim replay --watch`).
    #[allow(clippy::too_many_arguments)]
    pub fn watch(
        paths: PathOverrides,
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
        app.storage.off = true;
        // The main window updates; a window watching one run never does.
        app.updater = Updater::off("This window only watches a run; the main window checks for updates.");
        app.state = state.display().to_string();
        let opener = app.parse_opener()?;
        app.mon = mon_edit::saved_for(&app.state);
        let loaded = load_game_and_state(app.overrides(), None, app.state.clone(), app.fast, opener, app.mon.clone());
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

    /// The ROM, symbols and boot ROM set by hand (blank fields are found automatically).
    fn overrides(&self) -> PathOverrides {
        let opt = |v: &str| (!v.trim().is_empty()).then(|| PathBuf::from(v.trim()));
        PathOverrides { rom: opt(&self.rom), sym: opt(&self.sym), boot_rom: opt(&self.boot_rom) }
    }

    /// The ROM the loaded game came from.
    fn rom_path(&self) -> PathBuf {
        self.game.as_ref().map(|g| g.paths.rom.clone()).unwrap_or_else(|| PathBuf::from(self.rom.trim()))
    }

    fn say(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), Instant::now()));
    }

    fn save_prefs(&mut self) {
        self.prefs.rom = self.rom.trim().to_owned();
        self.prefs.sym = self.sym.trim().to_owned();
        self.prefs.boot_rom = self.boot_rom.trim().to_owned();
        self.prefs.runs = self.runs;
        self.prefs.use_ci = self.use_ci;
        self.prefs.ci = self.ci;
        self.prefs.ideal = self.mode == RngMode::Ideal;
        self.prefs.native = self.mode == RngMode::Parity;
        self.prefs.turbo = self.turbo;
        self.prefs.fast = self.fast;
        self.prefs.accurate_time = self.accurate_time;
        self.prefs.threads = self.threads;
        self.prefs.seed = self.seed;
        self.prefs.show_text = self.show_text;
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
        let paths = self.overrides();
        let game = self.game.clone();
        let (state, fast, mon) = (self.state.trim().to_owned(), self.fast && !self.accurate_time, self.mon.clone());
        let handle = std::thread::spawn(move || load_game_and_state(paths, game, state, fast, opener, mon));
        self.loading = Some(Loading { handle: Some(handle) });
    }

    /// Once edits to your Pokémon pause, keep them for this state and prepare the battle again
    /// with them (not while a run uses the current snapshot).
    fn apply_mon_changes(&mut self, ctx: &egui::Context) {
        let Some(t) = self.mon_changed else { return };
        if t.elapsed() < Duration::from_millis(600) || self.loading.is_some() || self.job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(150));
            return;
        }
        self.mon_changed = None;
        mon_edit::save_for(&self.state, self.mon.as_ref());
        self.load_setup();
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
                let trainer_before = self.prepared.as_ref().map(|p| (p.info.trainer_class, p.info.trainer_id));
                let other_trainer = trainer_before.is_some_and(|t| t != (p.info.trainer_class, p.info.trainer_id));
                let other_mon = self.prepared.as_ref().is_some_and(|b| b.info.me.species != p.info.me.species);
                self.game_paths = Some(game.paths.clone());
                self.game = Some(game);
                self.prepared = Some(p);
                self.setup_error = None;
                let state = self.state.trim().to_owned();
                self.prefs.touch_state(&state);
                self.save_prefs();
                // A battle with variants brought its own strategy (`enter_variants`).
                let own = self.variants.as_ref().is_some_and(|s| s.state == state && !s.variants.is_empty() && !self.detached);
                if self.text.trim().is_empty() {
                    self.text = self.starter_strategy();
                } else if other_trainer && !own && !self.strategy_fits_party() {
                    // A different trainer and none of the strategy's Pokémon: start afresh, and
                    // keep the old one to bring back.
                    self.start_fresh("A fresh strategy for this trainer: none of the last one's Pokémon are here");
                    self.say("A different trainer: started a fresh strategy for this battle (3 Strategy can bring the old one back)");
                } else if other_mon && !own && !self.strategy_fits_my_moves() {
                    // Another Pokémon of yours that lacks the strategy's moves: the same.
                    self.start_fresh("A fresh strategy for this Pokémon: it doesn't know the last strategy's moves");
                    self.say("A different Pokémon: started a fresh strategy for this battle (3 Strategy can bring the old one back)");
                } else if self.refresh_header() {
                    self.dirty = true;
                }
                self.revalidate();
                self.settle_variants();
                if let Some(pending) = self.pending_results.take() {
                    self.show_past(pending);
                }
            }
            Err(e) => {
                self.prepared = None;
                self.setup_error = Some(format!("{e:#}"));
                if self.pending_results.take().is_some() {
                    self.say("The result's save state could not be loaded (1 Load)");
                }
            }
        }
    }

    /// Show a past result's battles, now that its save state is loaded.
    fn show_past(&mut self, pending: PendingResults) {
        let Some(game) = self.game.clone() else { return };
        let PendingResults { records, meta } = pending;
        // As validated for this battle if it still is (moves resolved), else as written.
        let validated = self.prepared.as_ref().and_then(|p| sim::load_strategy(&meta.spec.strategy, &game, &p.info).ok()).map(|(v, _)| v);
        let strategy = match validated.map(Ok).unwrap_or_else(|| strategy::parse(&meta.spec.strategy)) {
            Ok(s) => s,
            Err(e) => {
                self.say(format!("The result's strategy no longer reads: {e}"));
                return;
            }
        };
        let summary = sim::stats::summarize(&game, &strategy, &records);
        let (mode, turbo, seed, elapsed) = (meta.spec.mode(), meta.spec.turbo, meta.spec.seed, meta.elapsed);
        self.results = Some(Results::new(meta.clone(), records, summary, strategy, mode, turbo, seed, elapsed));
        self.refresh_reset_time();
        self.selected = None;
        self.foe_filter = None;
        self.screen = Screen::Results;
        self.say(format!("Showing \"{}\" from {}", meta.spec.name, crate::issues::pretty_time(&meta.finished)));
    }

    /// Only a default section using the best attack each turn (`default: best`): every enemy gets
    /// it, and each enemy's own card starts empty, so the first move clicked on one starts its
    /// section with that move.
    fn starter_strategy(&self) -> String {
        if self.game.is_none() || self.prepared.is_none() {
            return String::new();
        }
        format!("{}\ndefault: best\n", self.header_line().unwrap_or_default())
    }

    /// Whether the strategy is for this trainer: it has no species sections, or one of them names a
    /// Pokémon in the party.
    fn strategy_fits_party(&self) -> bool {
        let Some(p) = &self.prepared else { return true };
        fits_party(&self.text, &p.info.foe_party.iter().map(|m| display_name(&m.species_name)).collect::<Vec<_>>())
    }

    /// Whether every move of mine the strategy uses is one the loaded Pokémon knows.
    fn strategy_fits_my_moves(&self) -> bool {
        let (Some(game), Some(p)) = (&self.game, &self.prepared) else { return true };
        match sim::load_strategy(&self.text, game, &p.info) {
            Ok(_) => true,
            Err(e) => !format!("{e:#}").contains("your Pokémon does not know"),
        }
    }

    /// Put the strategy aside (to bring back) and start a fresh one for the loaded battle; `why`
    /// is said above the fresh one.
    fn start_fresh(&mut self, why: &str) {
        let fresh = self.starter_strategy();
        self.replace_strategy(why, fresh);
    }

    /// Put the strategy aside (to bring back) and leave nothing in its place: no sections, not
    /// even the default. Only the line naming the battle is kept, so loading a battle later
    /// doesn't fill the empty strategy back in with the starter one.
    fn clear_strategy(&mut self) {
        let empty = self.header_line().map(|h| format!("{h}\n")).unwrap_or_default();
        self.replace_strategy("Cleared", empty);
    }

    /// Put the strategy aside (to bring back), with `why` said above `text`, which replaces it.
    fn replace_strategy(&mut self, why: &str, text: String) {
        self.put_aside = Some(PutAside {
            text: std::mem::take(&mut self.text),
            path: self.strategy_path.take(),
            dirty: self.dirty,
            mtime: self.strategy_mtime.take(),
            why: why.to_string(),
        });
        self.text = text;
        self.dirty = true;
        self.disk_conflict = false;
    }

    /// Bring back the strategy put aside for the last trainer.
    fn bring_back(&mut self) {
        let Some(old) = self.put_aside.take() else { return };
        self.text = old.text;
        self.strategy_path = old.path;
        self.dirty = old.dirty;
        self.strategy_mtime = old.mtime;
        self.disk_conflict = false;
        self.revalidate();
    }

    /// "# Gloom vs Red": the line a new strategy starts with, for the loaded battle.
    fn header_line(&self) -> Option<String> {
        let p = self.prepared.as_ref()?;
        Some(format!("# {} vs {}", display_name(&p.info.me.species_name), display_name(&p.info.trainer_name)))
    }

    /// Keep the strategy's first line naming the loaded battle, if it is that line (written for
    /// another battle); true if it changed.
    fn refresh_header(&mut self) -> bool {
        let Some(want) = self.header_line() else { return false };
        let first = self.text.lines().next().unwrap_or("");
        if first == want || !is_battle_header(first) {
            return false;
        }
        self.text = format!("{want}{}", &self.text[first.len()..]);
        true
    }

    fn revalidate(&mut self) {
        self.problems.clear();
        self.validated = None;
        if self.text.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with('#')) {
            // Nothing written yet: let the form start from scratch.
            self.parsed = Some(Strategy { sections: vec![], lose: vec![], interrupts: vec![], learn: vec![] });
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
        let name = |id: u16| display_name(game.data.move_name(id));
        let kind = |m: u16| {
            let damaging = game.data.moves.get(m as usize).is_some_and(|i| i.power > 0 || i.variable_power);
            crate::form::classify(game.data.move_name(m), damaging, game.backend.raised_stat(m), game.backend.lowered_stat(m))
        };
        let start: Vec<u16> = p.info.me.moves.iter().copied().filter(|&m| m != 0).collect();
        // Moves the strategy's `learn` rules add at a level-up can be used once learned.
        let mut mine = start.clone();
        for r in self.parsed.iter().flat_map(|s| &s.learn) {
            if !matches!(r.slot, strategy::ast::LearnSlot::Skip)
                && let Some(m) = game.data.find_move(&r.mv.name)
                && !mine.contains(&m.id)
            {
                mine.push(m.id);
            }
        }
        // With Mimic, the enemies' moves can become mine.
        let knows_mimic = mine.iter().any(|&m| strategy::ast::is_mimic(game.data.move_name(m)));
        let mut copyable: Vec<u16> = if knows_mimic {
            p.info.foe_party.iter().flat_map(|f| f.moves.iter().copied()).filter(|&m| m != 0 && !mine.contains(&m)).collect()
        } else {
            vec![]
        };
        copyable.sort_by_key(|&m| name(m));
        copyable.dedup();
        let stat_moves = mine
            .iter()
            .chain(&copyable)
            .filter_map(|&m| {
                let raised = game.backend.raised_stat(m).map(|s| (strategy::ast::Who::Me, s));
                let (who, stat) = raised.or_else(|| game.backend.lowered_stat(m).map(|s| (strategy::ast::Who::Foe, s)))?;
                Some((name(m), who, stat))
            })
            .collect();
        Some(FormCtx {
            stat_moves,
            my_moves: mine.iter().map(|&m| name(m)).collect(),
            my_kinds: mine.iter().map(|&m| kind(m)).collect(),
            mimic_moves: copyable.iter().map(|&m| name(m)).collect(),
            mimic_kinds: copyable.iter().map(|&m| kind(m)).collect(),
            mimic_picks: knows_mimic && game.backend.generation() == 1,
            start_moves: start.iter().map(|&m| name(m)).collect(),
            learnable: game.backend.learnset(p.info.me.species, 0).into_iter().filter(|&(l, _)| l > p.info.me.level).map(|(l, m)| (l, name(m))).collect(),
            level: p.info.me.level,
            can_forget: game.backend.can_forget_moves(),
            rule_presets: self.rule_presets.clone(),
            foes: p
                .info
                .foe_party
                .iter()
                .map(|m| (display_name(&m.species_name), m.moves.iter().filter(|&&x| x != 0).map(|&x| name(x)).collect()))
                .collect(),
        })
    }

    // ---------------------------------------------------------------------------------------------
    // Tests: the current one as a copy, and loading one back

    /// "Nidorina L78 vs Pkmn Trainer Red"
    fn battle_label(&self) -> String {
        self.prepared
            .as_ref()
            .map(|p| {
                let edited = if p.mon.is_some() { " (edited)" } else { "" };
                format!("{} L{}{edited} vs {} {}", display_name(&p.info.me.species_name), p.info.me.level, display_name(&p.info.class_name), display_name(&p.info.trainer_name))
            })
            .unwrap_or_default()
    }

    /// The current test's name: the one given, else the variant's, else the strategy file's, else
    /// the battle's.
    fn test_title(&self) -> String {
        if !self.test_name.trim().is_empty() {
            return self.test_name.trim().to_owned();
        }
        if let Some(v) = self.active_variant() {
            return v.name.clone();
        }
        if let Some(p) = &self.strategy_path {
            return p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        }
        let b = self.battle_label();
        if b.is_empty() { "untitled".into() } else { b }
    }

    /// Everything needed to run the current test later, copied.
    fn current_spec(&self) -> TestSpec {
        TestSpec {
            name: self.test_title(),
            battle: self.battle_label(),
            state: self.state.trim().to_owned(),
            strategy_path: self.strategy_path.as_ref().map(|p| p.display().to_string()),
            strategy: self.text.clone(),
            runs: self.runs,
            use_ci: self.use_ci,
            ci: self.ci,
            ideal: self.mode == RngMode::Ideal,
            native: self.mode == RngMode::Parity,
            seed: self.seed,
            turbo: self.turbo,
            threads: self.threads,
            fast: self.fast,
            accurate_time: self.accurate_time,
            opener: self.opener.clone(),
            rom: self.rom.trim().to_owned(),
            sym: self.sym.trim().to_owned(),
            boot_rom: self.boot_rom.trim().to_owned(),
            mon: self.mon.clone(),
        }
    }

    /// Load a saved test (or a queued or past one) into the three steps.
    fn apply_spec(&mut self, spec: &TestSpec) {
        self.flush_variants();
        self.test_name = spec.name.clone();
        self.text = spec.strategy.clone();
        // Keep the file only if it still holds this text; otherwise this is an unsaved copy.
        let path = spec.strategy_path.as_ref().map(PathBuf::from).filter(|p| std::fs::read_to_string(p).is_ok_and(|t| t == spec.strategy));
        self.dirty = path.is_none();
        self.strategy_mtime = path.as_deref().and_then(mtime);
        self.strategy_path = path;
        self.disk_conflict = false;
        self.runs = spec.runs.max(1);
        self.use_ci = spec.use_ci;
        self.ci = spec.ci;
        self.custom_runs = !spec.use_ci && !run_presets(spec.mode()).contains(&spec.runs);
        self.mode = spec.mode();
        self.seed = spec.seed;
        self.turbo = spec.turbo;
        self.threads = spec.threads.max(1);
        self.fast = spec.fast;
        self.accurate_time = spec.accurate_time;
        self.opener = if spec.opener.trim().is_empty() { "a".into() } else { spec.opener.clone() };
        self.rom = spec.rom.clone();
        self.sym = spec.sym.clone();
        self.boot_rom = spec.boot_rom.clone();
        self.results = None;
        self.selected = None;
        self.state = spec.state.clone();
        self.mon = spec.mon.clone();
        self.mon_changed = None;
        mon_edit::save_for(&self.state, self.mon.as_ref());
        // The variant it is, if it is one; else edited apart from them.
        self.match_variant(&spec.state);
        self.revalidate();
        self.load_setup();
    }

    /// Start over: a fresh strategy for the loaded battle, no results, no name.
    fn new_test(&mut self) {
        self.confirm_new = false;
        self.put_aside = None;
        self.test_name.clear();
        self.strategy_path = None;
        self.strategy_mtime = None;
        self.disk_conflict = false;
        self.text = self.starter_strategy();
        self.dirty = !self.text.is_empty();
        self.results = None;
        self.selected = None;
        self.revalidate();
        // A battle with variants gets a new one; the others stay as they were.
        self.add_variant_from_editor(None);
        self.screen = Screen::Load;
        self.say("New test: pick the battle, then edit the strategy");
    }

    fn save_test(&mut self) {
        let spec = self.current_spec();
        match library::save_test(&spec) {
            Ok(_) => {
                self.test_name = spec.name.clone();
                self.saved_spec = serde_json::to_string(&spec).ok();
                self.last_scan = None;
                self.say(format!("Test \"{}\" saved (Tests)", spec.name));
            }
            Err(e) => self.say(format!("Could not save the test: {e:#}")),
        }
    }

    /// Why the current test cannot go in the queue, if it cannot.
    fn not_queueable_reason(&self) -> Option<&'static str> {
        if self.state.trim().is_empty() {
            Some("choose a save state first (1 Load)")
        } else if self.loading.is_some() {
            Some("the save state is still loading")
        } else if self.validated.is_none() {
            Some("the strategy has problems (3 Strategy)")
        } else {
            None
        }
    }

    fn add_to_queue(&mut self, spec: TestSpec) {
        let id = self.queue.iter().map(|q| q.id).max().unwrap_or(0) + 1;
        let name = spec.name.clone();
        self.queue.push(QueueItem { id, added: crate::issues::now(), spec, status: QueueStatus::Waiting, note: String::new(), result: None });
        self.save_queue();
        let waiting = self.queue.iter().filter(|q| q.status == QueueStatus::Waiting).count();
        self.say(format!("\"{name}\" added to the queue ({waiting} waiting). Editing it here now won't change the queued copy."));
    }

    fn save_queue(&mut self) {
        if let Err(e) = library::save_queue(&self.queue) {
            self.say(format!("Could not save the queue: {e:#}"));
        }
    }

    /// Start the queue's next waiting test when nothing else is running.
    fn pump_queue(&mut self) {
        if !self.queue_running || self.queue_job.is_some() || self.job.is_some() || self.compare.is_some() {
            return;
        }
        let Some(item) = self.queue.iter_mut().find(|q| q.status == QueueStatus::Waiting) else {
            self.queue_running = false;
            let n = self.queue_done;
            self.say(format!("Queue finished: {n} test{} run (History)", if n == 1 { "" } else { "s" }));
            return;
        };
        item.status = QueueStatus::Running;
        item.note.clear();
        let (id, spec) = (item.id, item.spec.clone());
        self.save_queue();
        let progress = Arc::new(Mutex::new(Progress::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let (pr, ca) = (progress.clone(), cancel.clone());
        // Reuse a game already in memory when it is the same ROM.
        let game = self.queue_game.clone().or_else(|| self.game.clone());
        let handle = std::thread::spawn(move || run_queued(spec, game, &ca, &pr));
        let max_runs = self.queue.iter().find(|q| q.id == id).map(|q| q.spec.runs).unwrap_or(0);
        self.queue_job = Some(QueueJob { id, progress, cancel, handle: Some(handle), max_runs, started: Instant::now() });
    }

    fn poll_queue(&mut self) {
        let finished = self.queue_job.as_ref().is_some_and(|j| j.handle.as_ref().is_some_and(|h| h.is_finished()));
        if !finished {
            return;
        }
        let mut job = self.queue_job.take().unwrap();
        let cancelled = job.cancel.load(Ordering::Relaxed);
        let result = job.handle.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("the run crashed")));
        if let Some(item) = self.queue.iter_mut().find(|q| q.id == job.id) {
            match result {
                Ok(done) => {
                    item.status = if cancelled { QueueStatus::Stopped } else { QueueStatus::Done };
                    item.note = format!(
                        "{:.1}% of {} battles (95% CI {:.1} – {:.1}){}",
                        done.meta.win_rate * 100.0,
                        library::group(done.meta.battles),
                        done.meta.ci_low * 100.0,
                        done.meta.ci_high * 100.0,
                        if cancelled { ", stopped early" } else { "" }
                    );
                    item.result = Some(done.dir);
                    self.queue_game = Some(done.game);
                    self.queue_done += 1;
                    self.last_scan = None;
                }
                Err(e) => {
                    item.status = if cancelled { QueueStatus::Stopped } else { QueueStatus::Failed };
                    item.note = format!("{e:#}");
                }
            }
        }
        if cancelled {
            self.queue_running = false;
        }
        self.save_queue();
    }

    fn stop_queue(&mut self) {
        self.queue_running = false;
        if let Some(j) = &self.queue_job {
            j.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Open a past result: load its test, then show its battles once the state has loaded.
    /// One whose battles were cleared loads its test alone, to run again.
    fn open_result(&mut self, meta: &ResultMeta) {
        if library::battles_cleared(&meta.dir) {
            self.apply_spec(&meta.spec);
            self.screen = Screen::Test;
            self.say(format!("This run's battles were cleared to save space ({:.1}% of {} battles won). Its test is loaded: Run plays it again.", meta.win_rate * 100.0, library::group(meta.battles)));
            return;
        }
        match library::load_records(&meta.dir) {
            Ok(records) => {
                self.apply_spec(&meta.spec);
                self.pending_results = Some(PendingResults { records, meta: meta.clone() });
                self.screen = Screen::Results;
            }
            Err(e) => self.say(format!("Could not open the result: {e:#}")),
        }
    }

    /// Rescan saved tests and past results now and then while their screens are open.
    /// Read on another thread (hundreds of results take a while); what it found is shown when it
    /// is done. A scan started before `last_scan` was cleared (a result added or deleted) is
    /// thrown away and started again.
    fn scan_library(&mut self, ctx: &egui::Context) {
        if self.library_scan.as_ref().is_some_and(|h| h.is_finished()) {
            let found = self.library_scan.take().unwrap().join();
            if self.last_scan.is_some()
                && let Ok((tests, past)) = found
            {
                (self.tests, self.past) = (tests, past);
                self.library_read = true;
            }
        }
        if self.library_scan.is_some() {
            ctx.request_repaint_after(Duration::from_millis(30));
            return;
        }
        if self.last_scan.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
            return;
        }
        self.last_scan = Some(Instant::now());
        self.library_scan = Some(std::thread::spawn(|| (library::tests(), library::results())));
        ctx.request_repaint_after(Duration::from_millis(30));
    }

    /// Nothing saved yet, as far as is known (not while the first scan is still reading).
    fn library_empty(&self, list_empty: bool) -> bool {
        list_empty && self.library_read
    }

    fn ready(&self) -> bool {
        self.not_ready_reason().is_none()
    }

    /// Why Run is disabled, for its tooltip.
    fn not_ready_reason(&self) -> Option<&'static str> {
        if self.job.is_some() {
            Some("a run is in progress")
        } else if self.compare.is_some() {
            Some(if self.compare.as_ref().is_some_and(|c| c.kind == crate::compare::Kind::Levels) { "levels are being tested (4 Test)" } else if self.compare.as_ref().is_some_and(|c| c.kind == crate::compare::Kind::Evs) { "EVs are being tested (4 Test)" } else if self.compare.as_ref().is_some_and(|c| c.kind == crate::compare::Kind::Pps) { "PP values are being tested (4 Test)" } else { "the variants are being compared (4 Test)" })
        } else if self.queue_running || self.queue_job.is_some() {
            Some("the queue is running (Queue)")
        } else if self.loading.is_some() {
            Some("the save state is still loading")
        } else if self.mon_changed.is_some() {
            Some("applying the changes to your Pokémon")
        } else if self.prepared.is_none() {
            Some("choose a save state first (1 Load)")
        } else if self.validated.is_none() {
            Some("the strategy has problems (3 Strategy)")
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
        let spec = self.current_spec();
        let progress = Arc::new(Mutex::new(Progress::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let (pr, ca, st) = (progress.clone(), cancel.clone(), s.clone());
        let config = spec.run_config(&game);
        let (turbo, opening_frames) = (config.turbo, p.opening_frames);
        let (runs, threads, seed, mode) = (self.runs, self.threads, self.seed, self.mode);
        let until_ci = self.use_ci.then_some(self.ci);
        let handle = std::thread::spawn(move || {
            let driver = Driver {
                game: &game,
                strategy: &st,
                snapshot: &p.snapshot,
                machine: p.machine,
                config,
                master_seed: seed,
            };
            let runner = Runner { driver: &driver, threads, stop: StopRule { max_runs: runs, until_ci, first: 0 } };
            runner.run(&ca, &|p: &Progress| *pr.lock().unwrap() = p.clone())
        });
        let variant = self.active_variant().map(|v| (self.state.trim().to_owned(), v.id));
        self.job = Some(Job { progress, cancel, handle: Some(handle), max_runs: runs, strategy: s, mode, turbo, seed, started: Instant::now(), opening_frames, spec, variant });
    }

    /// The reset time for the save state on Results (with accurate time accounting): what is
    /// kept for it, and measuring it if nothing is.
    fn refresh_reset_time(&mut self) {
        let Some(r) = self.results.as_ref().filter(|r| r.meta.spec.accurate_time) else { return };
        let state = r.meta.spec.state.clone();
        let hash = variants::state_hash(&state);
        if hash.is_empty() {
            self.reset_time = None;
            return;
        }
        if self.reset_time.as_ref().is_none_or(|(h, _)| *h != hash) {
            self.reset_time = Some((hash.clone(), reset_times::get(&hash).unwrap_or_default()));
        }
        let kept = &self.reset_time.as_ref().unwrap().1;
        let nothing = kept.measured.is_none() && kept.typed.is_none() && kept.error.is_none();
        if nothing && self.reset_job.as_ref().is_none_or(|j| j.hash != hash) {
            self.measure_reset(&hash, &state, &r.meta.spec.opener.clone());
        }
    }

    /// Measure the reset of the save state at `state` on a background thread.
    fn measure_reset(&mut self, hash: &str, state: &str, opener: &str) {
        let Some(game) = self.game.clone() else { return };
        if let Some(j) = &self.reset_job {
            j.cancel.store(true, Ordering::Relaxed);
        }
        let opener: Vec<emu::Buttons> = opener.split(',').filter_map(|b| emu::Buttons::parse(b.trim())).collect();
        let opener = if opener.is_empty() { vec![emu::Buttons::A] } else { opener };
        let step = Arc::new(Mutex::new(String::from("starting")));
        let cancel = Arc::new(AtomicBool::new(false));
        let (st, ca, path) = (step.clone(), cancel.clone(), state.to_owned());
        let handle = std::thread::spawn(move || {
            let bytes = sim::read_state(Path::new(&path))?;
            sim::reset::measure(&game, &bytes, &opener, &|s| *st.lock().unwrap() = s.to_owned(), &ca)
        });
        self.reset_job = Some(ResetJob { hash: hash.to_owned(), step, cancel, handle: Some(handle) });
    }

    fn poll_reset_time(&mut self, ctx: &egui::Context) {
        let Some(job) = self.reset_job.as_mut() else { return };
        if !job.handle.as_ref().is_some_and(|h| h.is_finished()) {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        let result = job.handle.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("measuring crashed")));
        let hash = std::mem::take(&mut job.hash);
        let cancelled = job.cancel.load(Ordering::Relaxed);
        self.reset_job = None;
        if cancelled {
            return;
        }
        let mut kept = reset_times::get(&hash).unwrap_or_default();
        match result {
            Ok(t) => (kept.measured, kept.error) = (Some(t), None),
            Err(e) => kept.error = Some(format!("{e:#}")),
        }
        reset_times::put(&hash, &kept);
        if let Some((h, k)) = self.reset_time.as_mut()
            && *h == hash
        {
            *k = kept;
        }
    }

    fn reset_action(&mut self, action: ResetAction) {
        let Some((hash, kept)) = self.reset_time.as_mut() else { return };
        match action {
            ResetAction::Type(v) => {
                kept.typed = v;
                reset_times::put(hash, kept);
            }
            ResetAction::Measure => {
                let hash = hash.clone();
                if let Some(r) = &self.results {
                    let (state, opener) = (r.meta.spec.state.clone(), r.meta.spec.opener.clone());
                    self.measure_reset(&hash, &state, &opener);
                }
            }
        }
    }

    /// Results' expected time to win: from the win rate, how long won and lost battles last,
    /// the first attempt's opening and the reset (see `sim::reset::expected_time`).
    fn time_to_win_ui(&self, ui: &mut egui::Ui, r: &Results, action: &mut Option<ResetAction>) {
        theme::card().inner_margin(egui::Margin::symmetric(20, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::caption(ui, &format!("Expected time to win · at {}x, losses and resets included", sim::reset::PLAY_SPEED));
            if !r.meta.spec.accurate_time {
                ui.label(
                    egui::RichText::new("Turn on accurate time accounting in the run settings and run again: battles are then timed as you play them, and the reset measured.")
                        .color(theme::MUTED),
                );
                return;
            }
            let kind = self.prepared.as_ref().map(|p| p.machine).or_else(|| self.game.as_ref().map(|g| g.default_machine_kind()));
            let fps = kind.map_or(FRAMES_PER_SECOND, sim::reset::frame_rate);
            let secs = |frames: f64| frames / fps / sim::reset::PLAY_SPEED;
            let mean = |o: Outcome| sim::stats::mean_frames(&r.records, o).map(secs);
            let (win, loss) = (mean(Outcome::Win), mean(Outcome::Loss));
            let opening = secs(r.meta.opening_frames as f64);
            let kept = self.reset_time.as_ref().map(|(_, k)| k.clone()).unwrap_or_default();
            let measuring = self.reset_job.as_ref().map(|j| j.step.lock().unwrap().clone());
            let reset = kept.seconds();
            ui.horizontal_wrapped(|ui| {
                let expected = reset.and_then(|reset| sim::reset::expected_time(r.summary.win_rate, opening, win.unwrap_or(0.0), loss.unwrap_or(0.0), reset));
                match expected {
                    Some(t) => {
                        ui.label(egui::RichText::new(clock(t.mean)).size(30.0).bold().color(theme::accent()));
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!("{:.1} attempts on average · half the time within {} · 9 in 10 within {}", t.attempts, clock(t.median), clock(t.p90)))
                                .color(theme::TEXT2),
                        );
                    }
                    None if r.summary.wins == 0 => {
                        ui.label(egui::RichText::new("never: no battle was won").size(18.0).bold().color(theme::BAD));
                    }
                    None if measuring.is_some() => {
                        ui.add(egui::Spinner::new());
                        ui.label(egui::RichText::new("measuring the reset…").color(theme::MUTED));
                    }
                    None => {
                        ui.label(egui::RichText::new("needs the reset time (below)").size(18.0).bold().color(theme::WARN));
                    }
                }
            });
            let part = |x: Option<f64>| x.map_or("-".to_string(), clock_tenths);
            ui.label(
                egui::RichText::new(format!(
                    "Each attempt: {} to win, {} to lose; each loss then a reset of {}. The first attempt's opening: {}.",
                    part(win),
                    part(loss),
                    part(reset),
                    clock_tenths(opening)
                ))
                .size(12.5)
                .color(theme::MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Reset").bold());
                if let Some(step) = &measuring {
                    ui.add(egui::Spinner::new());
                    ui.label(egui::RichText::new(format!("measuring: {step}")).color(theme::MUTED));
                    return;
                }
                let in_battle = kept.error.as_deref().is_some_and(|e| e.contains(sim::reset::IN_BATTLE));
                if let Some(m) = &kept.measured {
                    ui.label(
                        egui::RichText::new(format!(
                            "measured {} (power on to CONTINUE {}, then talking to the trainer to the first turn {})",
                            clock_tenths(secs(m.reset_frames as f64)),
                            clock_tenths(secs(m.continue_frames as f64)),
                            clock_tenths(secs(m.talk_frames as f64))
                        ))
                        .color(theme::TEXT2),
                    )
                    .on_hover_text("Saved in front of the trainer, the console reset, the title screen and CONTINUE pressed through, the trainer talked to and the battle's opening played: in the game, once");
                } else if in_battle {
                    ui.label(egui::RichText::new("this save state was made in the battle, so it cannot be measured: type how long a reset takes you, from power on to the battle's first turn").color(theme::MUTED));
                } else if let Some(e) = &kept.error {
                    ui.label(egui::RichText::new(format!("could not be measured: {e}")).color(theme::WARN));
                }
                let mut typed = kept.typed.unwrap_or_else(|| reset.unwrap_or(0.0));
                let label = if kept.measured.is_some() { "your own" } else { "seconds" };
                ui.label(egui::RichText::new(label).color(theme::MUTED));
                let field = ui.add(egui::DragValue::new(&mut typed).range(0.0..=3600.0).speed(0.1).suffix(" s").max_decimals(1));
                if field.on_hover_text("A reset as you time it, from power on to the battle's first turn: used in place of the measured one").changed() {
                    *action = Some(ResetAction::Type(Some(typed)));
                }
                if kept.typed.is_some() && kept.measured.is_some() && ui.add(theme::ghost("use measured").small()).clicked() {
                    *action = Some(ResetAction::Type(None));
                }
                if !in_battle && ui.add(theme::ghost("measure again").small()).on_hover_text("Measure the reset from the save state again").clicked() {
                    *action = Some(ResetAction::Measure);
                }
            });
        });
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
            let elapsed = job.started.elapsed().as_secs_f64();
            let mut meta = result_meta(&job.spec, "run", &summary, records.len() as u64, elapsed);
            meta.opening_frames = job.opening_frames;
            if !records.is_empty() {
                // Kept under History; written meanwhile, as there can be a lot of it.
                if let Ok(dir) = library::new_result_dir(&meta) {
                    meta.dir = dir.clone();
                    let (meta, copy) = (meta.clone(), records.clone());
                    std::thread::spawn(move || library::write_result(&dir, &meta, &copy));
                }
                self.last_scan = None;
                // The variant keeps its latest numbers.
                if let Some((state, id)) = &job.variant {
                    let r = VariantResult::from_summary(&summary, &records, job.spec.settings_text(), meta.dir.clone(), &job.spec.strategy, job.spec.mon.as_ref());
                    self.record_variant_result(state, *id, r);
                }
            }
            self.results = Some(Results::new(meta, records, summary, job.strategy, job.mode, job.turbo, job.seed, elapsed));
            self.refresh_reset_time();
            self.selected = None;
            self.foe_filter = None;
            self.screen = Screen::Results;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn open_viewer(&mut self, strategy: Strategy, seed: u64, mode: RngMode, turbo: bool, index: u64, start_at_turn: Option<u32>, ctx: &egui::Context) {
        let Some(job) = self.viewer_job(strategy, seed, mode, turbo, index) else { return };
        if let Some(mut v) = self.viewer.take() {
            v.stop();
        }
        self.viewer = Some(Viewer::start(job, format!("Run {index} (seed {seed}, {mode:?})"), ctx.clone(), start_at_turn));
    }

    /// What playing run `index` again takes.
    fn viewer_job(&self, strategy: Strategy, seed: u64, mode: RngMode, turbo: bool, index: u64) -> Option<ViewerJob> {
        let (game, p) = (self.game.clone()?, self.prepared.clone()?);
        let turbo = turbo && game.backend.turbo_supported();
        Some(ViewerJob {
            game,
            strategy,
            snapshot: Arc::new(p.snapshot.clone()),
            machine: p.machine,
            config: RunConfig { rng: mode, turbo, ..Default::default() },
            seed,
            index,
            rom_path: self.rom_path(),
            state_path: self.state.trim().into(),
            expected_frames: self.results.as_ref().and_then(|r| r.records.iter().find(|x| x.run == index)).map(|x| x.frames),
        })
    }

    /// Open the "Export video" window for run `index` of the current results.
    fn export_video(&mut self, index: u64) {
        let Some(r) = &self.results else { return };
        let turns = r.records.iter().find(|x| x.run == index).map(|x| x.turns);
        if let Some(job) = self.viewer_job(r.strategy.clone(), r.seed, r.mode, r.turbo, index) {
            self.open_video(job, turns, None);
        }
    }

    /// Open the window in front, over `over` (the watcher) or the middle of the app.
    fn open_video(&mut self, job: ViewerJob, turns: Option<u32>, over: Option<egui::Rect>) {
        if let Some(v) = self.video.as_mut().filter(|v| v.running()) {
            v.raise(over);
            self.say("A video is already being written: wait for it, or cancel it.".to_string());
            return;
        }
        let mut window = crate::video::VideoWindow::new(job, turns);
        window.raise(over);
        self.video = Some(window);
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
        let rom_path = self.rom_path();
        let done = Arc::new(Mutex::new(None));
        let d2 = done.clone();
        std::thread::spawn(move || {
            let driver = Driver {
                game: &game,
                strategy: &strategy,
                snapshot: &p.snapshot,
                machine: p.machine,
                config: RunConfig { rng: mode, turbo, ..Default::default() },
                master_seed: seed,
            };
            let msg = match sim::replay::export_run(&driver, index, &rom_path, &path) {
                Ok(note) if note.is_empty() => format!("Wrote {}", path.display()),
                Ok(note) => format!("Wrote {}. {note}", path.display()),
                Err(e) => format!("Could not write the replay: {e:#}"),
            };
            *d2.lock().unwrap() = Some(msg);
        });
        if mode == RngMode::Parity {
            self.say(format!("Exporting run {index}: finding the input timing that plays it on the real game (a few minutes)…"));
        } else {
            self.say(format!("Exporting run {index}…"));
        }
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
        for (label, outcome) in [("Wins", Outcome::Win), ("Losses", Outcome::Loss)] {
            if let Some((mean, median)) = frame_stats(&r.records, outcome) {
                let _ = writeln!(t, "  {label}: {mean:.0} frames on average, median {median:.0}; {} at 4x speed", at_4x(mean));
            }
        }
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

    /// Open a strategy file. For a battle with variants it is one of them (if one has its text) or
    /// a new one, so no variant is written over.
    fn open_strategy(&mut self, path: PathBuf) {
        let here = self.variants.as_ref().is_some_and(|s| s.state == self.state.trim() && !s.variants.is_empty());
        if !here {
            self.read_strategy_file(path);
            return;
        }
        // Apart from the variants until it is one, so the one being edited is not written over.
        self.flush_variants();
        let was = std::mem::replace(&mut self.detached, true);
        if self.read_strategy_file(path.clone()) {
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            self.take_editor_as_variant(&name);
        } else {
            self.detached = was;
        }
    }

    /// Read a strategy file into the editor (for the variant being edited); false if it could not
    /// be read.
    fn read_strategy_file(&mut self, path: PathBuf) -> bool {
        match std::fs::read_to_string(&path) {
            Ok(t) => {
                self.put_aside = None;
                self.text = t.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(t);
                self.prefs.touch_strategy(&path.display().to_string());
                self.strategy_mtime = mtime(&path);
                self.strategy_path = Some(path);
                self.dirty = false;
                self.disk_conflict = false;
                self.revalidate();
                self.save_prefs();
                true
            }
            Err(e) => {
                self.say(format!("Could not open {}: {e}", path.display()));
                false
            }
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
            self.read_strategy_file(path.clone());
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
        let path = p.display().to_string();
        if path.trim() != self.state.trim() {
            // Another battle: its own variants (strategy and Pokémon) come back with it.
            self.flush_variants();
            self.state = path;
            self.enter_variants();
        }
        self.load_setup();
    }

    fn open_replay_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("Super Shuckie replay", &["replay"]);
        if let Some(dir) = self.replay.as_ref().and_then(|r| r.path.parent()).filter(|p| p.is_dir()) {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_replay(p);
        }
    }

    /// Find the battles in a replay and make their save states (in the background). It comes
    /// back on the next launch.
    fn open_replay(&mut self, path: PathBuf) {
        self.prefs.replay = Some(path.display().to_string());
        self.save_prefs();
        self.show_replay(path);
        self.screen = Screen::Configure;
    }

    /// The replay to list again on launch: the one listed last time; for prefs from before it
    /// was kept, the replay the save state is a battle of.
    fn replay_from_last_time(&self, state: Option<&Path>) -> Option<PathBuf> {
        match &self.prefs.replay {
            Some(r) => (!r.is_empty()).then(|| PathBuf::from(r)),
            None => state.and_then(replays::replay_of_state).filter(|r| r.exists()),
        }
    }

    /// List a replay's battles on 2 Configure.
    fn show_replay(&mut self, path: PathBuf) {
        let o = self.overrides();
        let paths = replays::Paths { rom: o.rom, sym: o.sym, boot_rom: o.boot_rom };
        self.replay = Some(ReplayView::open(path, paths, self.game.clone()));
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

    /// A file named on the command line (a double-clicked `.battlesim` bundle): opened as if it
    /// were dropped on the window.
    pub fn open_file(&mut self, path: PathBuf) {
        self.dropped(path);
    }

    /// A file dropped on the window: a strategy or a save state, by extension.
    fn dropped(&mut self, path: PathBuf) {
        let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if ext == "strat" || ext == "txt" {
            self.open_strategy(path);
            self.screen = Screen::Strategy;
        } else if ext == "replay" {
            self.open_replay(path);
        } else if ext == bundle::EXTENSION {
            self.open_bundle(path);
        } else if ext == "json" {
            self.open_route(path);
        } else {
            self.use_state(path);
            if self.strategy_path.is_none() {
                self.screen = Screen::Load;
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Chrome: top bar, rail, status strip

    fn top_bar(&mut self, ctx: &egui::Context) {
        let mut run = false;
        let mut queue = false;
        let mut open_state = false;
        let prepared = self.prepared.clone();
        let loading = self.loading.is_some();
        let state_name = prefs::file_name(self.state.trim());
        let game_kind = self.game.as_ref().map(|g| g.kind);
        let reason = self.not_ready_reason();
        let queue_reason = self.not_queueable_reason();
        let running = self.job.is_some();
        let win = self.results.as_ref().map(|r| r.summary.win_rate);
        let moves: Vec<String> = match (&prepared, &self.game) {
            (Some(p), Some(g)) => p.info.me.moves.iter().filter(|&&m| m != 0).map(|&m| display_name(g.data.move_name(m))).collect(),
            _ => vec![],
        };
        egui::TopBottomPanel::top("topbar")
            .exact_height(76.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin { left: 70, right: 20, top: 0, bottom: 3 }))
            .show(ctx, |ui| {
                // The bar is a broadcast scoreboard: the card colour, the run colour's wedge in
                // the corner and its line along the bottom.
                let bar = ui.max_rect();
                let full = egui::Rect::from_min_max(egui::pos2(bar.left() - 70.0, bar.top()), egui::pos2(bar.right() + 20.0, bar.bottom() + 3.0));
                let p = ui.painter().with_clip_rect(full);
                p.rect_filled(full, 0.0, theme::PANEL);
                let shapes = theme::card_shapes(full.expand(2.0), 0.0);
                p.add(shapes.into_iter().next().unwrap());
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(full.left(), full.bottom() - 3.0), full.right_bottom()), 0.0, theme::accent());
                theme::corner_wedge(&p, full, 56.0);
                ui.horizontal_centered(|ui| {
                    // Run controls on the right get their room first; the scoreboard takes
                    // what is left, truncated, so the two never overlap.
                    theme::split_row(
                        ui,
                        |ui| {
                            // One button in one place: Run, or Stop while running.
                            if running {
                                if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc").clicked() {
                                    self.stop_job();
                                }
                            } else {
                                let b = ui.add_enabled(reason.is_none(), theme::run("▶  Run"));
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
                            // As big as Run beside it, in grey: Run is the main thing, queueing the
                            // other way to run.
                            let b = ui.add_enabled(queue_reason.is_none(), theme::ghost("+ Queue").big());
                            let b = match queue_reason {
                                Some(why) => b.on_disabled_hover_text(why),
                                None => b.on_hover_text("Put a copy of this test (battle, strategy, settings) in the queue, to run later with others"),
                            };
                            if b.clicked() {
                                queue = true;
                            }
                            // The gear opens every run setting; the number of battles and the
                            // engine are one click beside it (issue #52).
                            theme::menu_button(ui, theme::ghost("⚙").small(), |ui| {
                                // A menu's own style takes the padding and frames off the widgets,
                                // which left the values cramped and unclear (issue #48).
                                ui.set_style(ui.ctx().style());
                                ui.set_min_width(460.0);
                                ui.label(egui::RichText::new("Run settings").bold());
                                ui.add_space(4.0);
                                self.run_settings_ui(ui);
                            })
                            .on_hover_text("Run settings: battles, RNG, seed, threads (also on 4 Test and in Settings)");
                            self.quick_runs(ui);
                            self.quick_mode(ui);
                            if let Some(w) = win {
                                // The headline number, as on the top right of an STP graphic.
                                ui.add_space(12.0);
                                let g = ui.fonts_mut(|f| f.layout_no_wrap(format!("{:.1}%", w * 100.0), theme::bold(30.0), theme::accent()));
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(g.size().x.max(72.0), 56.0), egui::Sense::hover());
                                let p = ui.painter();
                                p.text(rect.right_top() + egui::vec2(0.0, 6.0), egui::Align2::RIGHT_TOP, "WIN RATE", theme::bold(10.5), theme::MUTED);
                                p.galley(egui::pos2(rect.right() - g.size().x, rect.top() + 19.0), g, theme::accent());
                                resp.on_hover_text("The last run (5 Results, Ctrl+5)");
                            }
                        },
                        |ui| {
                        // Your Pokémon against the trainer, as a scoreboard.
                        match (&prepared, loading) {
                            (Some(p), _) => {
                                // Short of room, the moves under your Pokémon's name give way
                                // first, then the trainer's party, the trainer's name, and last
                                // the whole trainer side; what still doesn't fit is cut off at
                                // the run controls, never drawn over them.
                                ui.set_clip_rect(ui.clip_rect().intersect(ui.max_rect()));
                                let me = &p.info.me;
                                let name = egui::RichText::new(display_name(&me.species_name)).font(theme::bold(24.0)).color(theme::accent());
                                let name_w = ui.fonts_mut(|f| f.layout_no_wrap(display_name(&me.species_name), theme::bold(24.0), theme::TEXT)).size().x;
                                let trainer = format!("{} {}", display_name(&p.info.class_name), display_name(&p.info.trainer_name));
                                let foes = foe_order(&p.info);
                                const ICON: f32 = 24.0;
                                // Narrower than this, the trainer's name is left out rather than
                                // cut to a letter or two (it's on the face's hover).
                                const NAME_MIN: f32 = 48.0;
                                let party_w = foes.len() as f32 * (ICON + 1.0) - 1.0;
                                let face = game_kind.is_some_and(|k| trainer_art::face_of(k, p.info.trainer_class, &p.info.class_name, &p.info.trainer_name).is_some());
                                let sp = ui.spacing().item_spacing.x;
                                let vs = ui.fonts_mut(|f| f.layout_no_wrap("VS".into(), theme::bold(14.0), theme::TEXT)).size();
                                let vs_w = vs.x + (vs.y + 8.0) * 0.6 + 14.0;
                                // VS and the face, as laid out below; the trainer's side is
                                // shown when there's room for them (or VS and a few letters of
                                // the name, without a face) beside your Pokémon's picture and name.
                                let versus = 4.0 + vs_w + sp + 4.0 + if face { 46.0 + sp + 2.0 } else { 0.0 };
                                let room = ui.available_width();
                                let trainer_side = room >= 60.0 + 2.0 * sp + name_w + versus + if face { 0.0 } else { NAME_MIN };
                                let me_w = if trainer_side { (room - 60.0 - 2.0 * sp - versus - party_w).max(name_w) } else { room - 60.0 - sp };
                                let r = sprites::show(ui, &me.species_name, 60.0);
                                // A glow of the run colour behind the picture.
                                ui.painter().circle_filled(r.rect.center(), 26.0, theme::alpha(theme::accent(), 0.12));
                                ui.vertical(|ui| {
                                    ui.set_max_width(me_w);
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.add_space(12.0);
                                    ui.add(egui::Label::new(name).extend());
                                    let line = if moves.is_empty() { format!("L{}", me.level) } else { format!("L{} · {}", me.level, moves.join(", ")) };
                                    ui.add(egui::Label::new(egui::RichText::new(line).size(12.0).color(theme::MUTED)).truncate());
                                });
                                if trainer_side {
                                    ui.add_space(4.0);
                                    theme::plate(ui, "VS", 14.0, theme::TEXT, theme::RAISED);
                                    ui.add_space(4.0);
                                    // The trainer's face, for the major trainers that have one (issue #51).
                                    if let Some(kind) = game_kind
                                        && let Some(r) = trainer_art::bubble(ui, kind, p.info.trainer_class, &p.info.class_name, &p.info.trainer_name, 46.0)
                                    {
                                        r.on_hover_text(&trainer);
                                        ui.add_space(2.0);
                                    }
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 0.0;
                                        ui.add_space(10.0);
                                        if ui.available_width() >= NAME_MIN {
                                            ui.add(egui::Label::new(egui::RichText::new(&trainer).font(theme::bold(24.0))).truncate());
                                        }
                                        if ui.available_width() >= party_w {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 1.0;
                                                for i in foes {
                                                    let m = &p.info.foe_party[i];
                                                    sprites::show(ui, &m.species_name, ICON).on_hover_text(format!("#{} {} L{}", i + 1, display_name(&m.species_name), m.level));
                                                }
                                            });
                                        }
                                    });
                                }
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

                        },
                    );
                });
            });
        if open_state {
            self.open_state_dialog();
        }
        if queue {
            let spec = self.current_spec();
            self.add_to_queue(spec);
        }
        if run {
            self.start_job();
        }
    }

    /// "5,000 battles", "until ±1 pt"
    fn runs_text(&self) -> String {
        if self.use_ci { format!("until ±{} pt", self.ci) } else { format!("{} battles", library::group(self.runs)) }
    }

    /// Switch engines, keeping the run about as long: the number of battles moves to the same
    /// preset in the new engine's list ([`scaled_runs`]). A typed number becomes that preset; a
    /// run "until ±1 pt" keeps its target and its cap.
    fn set_mode(&mut self, mode: RngMode) {
        if mode == self.mode {
            return;
        }
        if !self.use_ci && run_presets(mode) != run_presets(self.mode) {
            self.runs = scaled_runs(self.runs, self.mode, mode);
            self.custom_runs = false;
        }
        self.mode = mode;
    }

    /// The engines this battle can use: authentic and ideal always, native for generations 1 to 4.
    /// A native mode the battle can't use falls back to ideal. With no battle loaded yet (the
    /// first frames, while the last one loads) native stays: it is the default.
    fn mode_items(&mut self) -> Vec<(String, bool)> {
        let native = self.game.as_ref().is_none_or(|g| sim::native::Native::supports(g));
        if !native && self.mode == RngMode::Parity {
            self.set_mode(RngMode::Ideal);
        }
        let mut items = vec![("authentic".to_string(), self.mode == RngMode::Authentic), ("ideal".to_string(), self.mode == RngMode::Ideal)];
        if native {
            items.push(("native".to_string(), self.mode == RngMode::Parity));
        }
        items
    }

    /// Authentic, ideal or native in the top bar, one click to switch; the battles follow.
    fn quick_mode(&mut self, ui: &mut egui::Ui) {
        let items = self.mode_items();
        let size = egui::vec2(theme::segmented_width(ui, &items), theme::CONTROL_H);
        let r = ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| theme::segmented(ui, &items));
        r.response.on_hover_text("Engine: authentic (the game's own RNG), ideal (fair dice, on the emulator) or native (fair dice, thousands of times faster). The number of battles moves to match.");
        if let Some(i) = r.inner {
            self.set_mode([RngMode::Authentic, RngMode::Ideal, RngMode::Parity][i]);
        }
    }

    /// The number of battles in the top bar, one click to change: the presets, and the current
    /// number when it is none of them ("until ±1 pt", a typed number; set in the gear's menu).
    fn quick_runs(&mut self, ui: &mut egui::Ui) {
        let presets = run_presets(self.mode);
        let preset = (!self.use_ci && !self.custom_runs).then(|| presets.iter().position(|&n| n == self.runs)).flatten();
        let mut items: Vec<(String, bool)> = presets.iter().enumerate().map(|(i, &n)| (library::short_count(n), preset == Some(i))).collect();
        if preset.is_none() {
            // Short in the strip, as the presets are: "12k battles".
            let text = if self.use_ci { self.runs_text() } else { format!("{} battles", library::short_count(self.runs)) };
            items.push((text, true));
        }
        // The top bar's row runs right to left; the strip itself reads left to right.
        let size = egui::vec2(theme::segmented_width(ui, &items), theme::CONTROL_H);
        let r = ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| theme::segmented(ui, &items));
        r.response.on_hover_text("Battles per run (the gear has the rest)");
        if let Some(i) = r.inner.filter(|&i| i < presets.len()) {
            self.custom_runs = false;
            self.use_ci = false;
            self.runs = presets[i];
        }
    }

    /// Battles, RNG, seed, threads and turbo: in the top bar's menu, on 4 Test and in Settings.
    fn run_settings_ui(&mut self, ui: &mut egui::Ui) {
        let presets = run_presets(self.mode);
        let mut accurate_changed = false;
        egui::Grid::new(ui.id().with("run-settings")).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
            ui.label(if self.use_ci { "Battles (at most)" } else { "Battles" });
            ui.horizontal(|ui| {
                let until = self.use_ci && self.ci == 1.0 && !self.custom_runs;
                let preset = (!self.use_ci && !self.custom_runs).then(|| presets.iter().position(|&n| n == self.runs)).flatten();
                let typed = !until && preset.is_none();
                let mut items: Vec<(String, bool)> = presets.iter().enumerate().map(|(i, &n)| (library::short_count(n), preset == Some(i))).collect();
                items.push(("until ±1 pt".into(), until));
                items.push(("N".into(), typed));
                let field_id = ui.id().with("runs-n");
                match theme::segmented(ui, &items) {
                    Some(i) if i < presets.len() => {
                        self.custom_runs = false;
                        self.use_ci = false;
                        self.runs = presets[i];
                    }
                    Some(i) if i == presets.len() => {
                        self.custom_runs = false;
                        self.use_ci = true;
                        self.ci = 1.0;
                        if self.runs < 5000 {
                            self.runs = 20_000;
                        }
                    }
                    Some(_) => {
                        self.custom_runs = true;
                        ui.memory_mut(|m| m.request_focus(field_id));
                    }
                    None => {}
                }
                if typed || self.custom_runs {
                    let field = egui::DragValue::new(&mut self.runs).range(1..=10_000_000).speed(10);
                    if ui.add_sized([80.0, theme::CONTROL_H], field).on_hover_text("type the number of battles").changed() {
                        self.custom_runs = true;
                    }
                }
            });
            ui.end_row();
            ui.label("Stop early");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.use_ci, "when the 95% interval is within ±");
                ui.add_enabled(self.use_ci, egui::DragValue::new(&mut self.ci).range(0.1..=20.0).speed(0.1).suffix(" pt"));
            });
            ui.end_row();
            ui.label("RNG");
            ui.horizontal(|ui| {
                // Generations 1 to 4 also have the native engine: much faster, with ideal mode's
                // statistics.
                let items = self.mode_items();
                if let Some(i) = theme::segmented(ui, &items) {
                    self.set_mode([RngMode::Authentic, RngMode::Ideal, RngMode::Parity][i]);
                }
                if self.mode == RngMode::Parity {
                    ui.label(egui::RichText::new("native engine, ideal-mode odds").weak()).on_hover_text(
                        "Battles are played by the native engine instead of the emulator: thousands of times faster.                          Its random numbers are fair dice, so the odds are ideal mode's. A battle it does not cover yet                          is played on the emulator, the same battle. Watching or exporting a battle uses the emulator.",
                    );
                }
            });
            ui.end_row();
            ui.label("Seed");
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut self.seed));
                if ui.add(theme::ghost("New").small()).on_hover_text("pick a fresh seed").clicked() {
                    self.seed = fresh_seed();
                }
            });
            ui.end_row();
            ui.label("Threads");
            let mut t = self.threads as i64;
            if theme::stepper(ui, &mut t, 1..=256, "", "") {
                self.threads = t as usize;
            }
            ui.end_row();
            ui.label("Turbo");
            let can_turbo = self.game.as_ref().is_none_or(|g| g.backend.turbo_supported());
            ui.add_enabled(can_turbo && !self.accurate_time, egui::Checkbox::new(&mut self.turbo, "cut the game's fixed delays to one frame (experimental)"))
                .on_disabled_hover_text(if can_turbo { "off with accurate time accounting" } else { "Game Boy games only" });
            ui.end_row();
            ui.label("Time");
            if ui
                .checkbox(&mut self.accurate_time, "accurate time accounting")
                .on_hover_text(
                    "Time every battle as you play it and show the expected time to win on Results, losses and resets included. \
                     The game's own text speed and animations, each win until \"defeated\" has printed, no turbo: slower to simulate.",
                )
                .changed()
            {
                accurate_changed = true;
            }
            ui.end_row();
        });
        ui.label(egui::RichText::new("Same seed and strategy give the same battles, bit for bit.").weak().size(12.0));
        // The battle is prepared at the game's own text speed for accurate time accounting.
        if accurate_changed && self.fast && self.job.is_none() && !self.state.trim().is_empty() {
            self.load_setup();
        }
    }

    fn rail(&mut self, ctx: &egui::Context) {
        let mut report = false;
        let mut go: Option<Screen> = None;
        let waiting = self.queue.iter().filter(|q| q.status == QueueStatus::Waiting).count();
        let queue_busy = self.queue_job.is_some();
        let issues = self.issues.to_check();
        egui::SidePanel::left("rail")
            .exact_width(104.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin { left: 0, right: 8, top: 14, bottom: 12 }))
            .show(ctx, |ui| {
                // Darker toward the bottom, as the cards.
                let r = ui.max_rect().expand2(egui::vec2(0.0, 14.0));
                let r = egui::Rect::from_min_max(r.min, egui::pos2(r.right() + 8.0, r.bottom()));
                ui.painter().rect_filled(r, 0.0, theme::PANEL);
                // An item: upper case and spaced; the open one a slanted plate in the run colour,
                // a count after its name in the run colour.
                let item = |ui: &mut egui::Ui, on: bool, label: &str, count: Option<String>, tip: &str| {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(96.0, 40.0), egui::Sense::click());
                    let a = theme::accent();
                    let hover = resp.hovered();
                    let p = ui.painter();
                    let plate = vec![rect.left_top(), rect.right_top(), egui::pos2(rect.right() - 10.0, rect.bottom()), rect.left_bottom()];
                    if on {
                        p.add(egui::Shape::convex_polygon(plate, a, egui::Stroke::NONE));
                    } else if hover {
                        p.add(egui::Shape::convex_polygon(plate, theme::RAISED, egui::Stroke::NONE));
                    }
                    let ink = theme::ink_on(a);
                    let mut job = egui::text::LayoutJob::default();
                    let fmt = |c: egui::Color32| egui::TextFormat { font_id: theme::bold(11.5), extra_letter_spacing: 1.3, color: c, ..Default::default() };
                    job.append(&label.to_uppercase(), 0.0, fmt(if on { ink } else if hover { theme::TEXT } else { theme::MUTED }));
                    if let Some(c) = count {
                        job.append(&format!(" {c}"), 0.0, fmt(if on { ink } else { a }));
                    }
                    let g = ui.fonts_mut(|f| f.layout_job(job));
                    p.galley(egui::pos2(rect.left() + 16.0, rect.center().y - g.size().y / 2.0), g, theme::TEXT);
                    if hover {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    resp.on_hover_text(tip).clicked()
                };
                ui.spacing_mut().item_spacing.y = 4.0;
                if item(ui, self.screen.is_step(), "Build", None, "Build a test: 1 Load, 2 Configure, 3 Strategy, 4 Test, 5 Results, 6 Save") {
                    go = Some(self.last_step);
                }
                let queue_tip = if queue_busy { "The queue is running".to_string() } else { format!("Tests waiting to run one after another: {waiting}") };
                let issues_tip = if issues > 0 { format!("Reported issues and their fixes (Ctrl+I)\n{issues} fixed, waiting for you to check") } else { "Reported issues and their fixes (Ctrl+I)".to_string() };
                let rows = [
                    (Screen::Tests, "Tests", None, "Saved tests: open one, or put it in the queue".to_string()),
                    (Screen::History, "History", None, "Every finished run: this session's side by side, and all of them to open again".to_string()),
                    (Screen::Queue, "Queue", if queue_busy { Some("▶".to_string()) } else { (waiting > 0).then(|| waiting.to_string()) }, queue_tip),
                    (Screen::Issues, "Issues", (issues > 0).then(|| issues.to_string()), issues_tip),
                ];
                for (screen, label, count, tip) in rows {
                    if item(ui, self.screen == screen, label, count, &tip) {
                        go = Some(screen);
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    // The version, out of the way under everything else (issue #56).
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(96.0, 16.0), egui::Sense::hover());
                    ui.painter().text(egui::pos2(rect.left() + 16.0, rect.center().y), egui::Align2::LEFT_CENTER, concat!("v", env!("CARGO_PKG_VERSION")), egui::FontId::proportional(12.0), theme::FAINT);
                    // Next to Report, as in the unified frontend; marked while a new version
                    // waits (one the user hasn't put off) or downloads.
                    let badge = self.updater.badge();
                    let updates_tip = match badge {
                        Some("▶") => "New versions: downloading one now",
                        Some(_) => "New versions: one is ready for you",
                        None => "New versions: check, install any version, roll back",
                    };
                    if item(ui, self.screen == Screen::Updates, "Updates", badge.map(str::to_owned), updates_tip) {
                        go = Some(Screen::Updates);
                    }
                    if item(ui, false, "Report", None, "Report an issue: capture the window, mark the problem, describe it (F12)") {
                        report = true;
                    }
                    if item(ui, self.screen == Screen::Settings, "Settings", None, "Run defaults, the game files, the editor, the look") {
                        go = Some(Screen::Settings);
                    }
                });
            });
        if let Some(s) = go {
            self.screen = s;
        }
        if report {
            self.report(ctx);
        }
    }

    /// The numbered steps of building a test, along the top of the Build screens: chevrons, the
    /// open one in the run colour, the finished ones tinted with it.
    fn steps_bar(&mut self, ctx: &egui::Context) {
        let mut go: Option<Screen> = None;
        let battle = self.prepared.as_ref().map(|p| format!("{} vs {}", display_name(&p.info.me.species_name), display_name(&p.info.trainer_name)));
        let strategy_ok = self.validated.is_some();
        let win = self.results.as_ref().map(|r| format!("{:.1}%", r.summary.win_rate * 100.0));
        let loading = self.loading.is_some();
        let running = self.job.is_some();
        // Test is finished once it has run (or is running); Save while the test still matches
        // the one last saved.
        let tested = running || self.results.is_some();
        let saved = self.saved_spec.as_ref().is_some_and(|s| serde_json::to_string(&self.current_spec()).ok().as_ref() == Some(s));
        egui::TopBottomPanel::top("steps")
            .exact_height(62.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin { left: 26, right: 16, top: 14, bottom: 2 }))
            .show(ctx, |ui| {
                let tabs = [
                    (Screen::Load, "Load", if loading { "loading…".into() } else if self.prepared.is_some() { "loaded".into() } else { "a save state or replay".into() }, self.prepared.is_some(), "A save state, a replay, a strategy or a bundle (Ctrl+1)"),
                    (Screen::Configure, "Configure", battle.clone().unwrap_or_else(|| "the battle".into()), battle.is_some(), "The battle (a replay's battles to pick from) and your Pokémon, every value one click to change (Ctrl+2)"),
                    (Screen::Strategy, "Strategy", if strategy_ok { "valid".into() } else { "needs work".into() }, strategy_ok, "What to do against each enemy Pokémon (Ctrl+3)"),
                    (Screen::Test, "Test", if running { "running…".into() } else { self.runs_text() }, tested, "How many battles, the RNG and the rest, then Run (Ctrl+4)"),
                    (Screen::Results, "Results", win.clone().unwrap_or_else(|| "not run yet".into()), win.is_some(), "The last run: win rate, losses, and every battle to watch (Ctrl+5)"),
                    (Screen::Save, "Save", if saved { "saved".into() } else { "replays, bundle".into() }, saved, "Save the strategy, the test, replays of runs, the results, or all of it as one bundle (Ctrl+6)"),
                ];
                let n = tabs.len() as f32;
                // The chevrons overlap by their notch, so the row reads as one bar.
                const OVERLAP: f32 = 10.0;
                let width = ((ui.available_width() + OVERLAP * (n - 1.0)) / n).clamp(110.0, 230.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = -OVERLAP;
                    for (i, (screen, name, status, done, tip)) in tabs.into_iter().enumerate() {
                        let on = self.screen == screen;
                        if theme::step(ui, i + 1, name, &status, done, on, width, 44.0).on_hover_text(tip).clicked() {
                            go = Some(screen);
                        }
                    }
                });
            });
        if let Some(s) = go {
            self.screen = s;
        }
    }

    fn status_strip(&mut self, ctx: &egui::Context) {
        let message = self.message.clone().filter(|(_, at)| at.elapsed() < Duration::from_secs(8));
        if message.is_none() {
            self.message = None;
        }
        if self.job.is_none() && self.queue_job.is_none() && self.compare.is_none() && message.is_none() {
            return;
        }
        let queued = self.queue_job.as_ref().map(|j| {
            let name = self.queue.iter().find(|q| q.id == j.id).map(|q| q.spec.name.clone()).unwrap_or_default();
            let left = self.queue.iter().filter(|q| q.status == QueueStatus::Waiting).count();
            (j.progress.lock().unwrap().clone(), j.max_runs, name, left, j.started.elapsed())
        });
        egui::TopBottomPanel::bottom("status")
            .exact_height(48.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ctx, |ui| {
                // The run colour along the top edge, as a live ticker.
                let r = ui.max_rect();
                ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(r.left() - 16.0, r.top()), egui::pos2(r.right() + 16.0, r.top() + 2.0)), 0.0, theme::accent());
                ui.horizontal_centered(|ui| {
                    if let Some(j) = &self.job {
                        let p = j.progress.lock().unwrap().clone();
                        let (lo, hi) = sim::stats::wilson(p.wins, p.decided);
                        theme::pill(ui, "Live", theme::INK, theme::BAD);
                        let frac = if self.use_ci { (p.done as f32 / j.max_runs.max(1) as f32).max(0.02) } else { p.done as f32 / j.max_runs.max(1) as f32 };
                        theme::progress(ui, 220.0, frac, theme::accent());
                        ui.label(egui::RichText::new(format!("{}", p.done)).font(theme::bold(15.0)));
                        ui.label(egui::RichText::new(format!("/ {}", j.max_runs)).color(theme::FAINT));
                        ui.add_space(6.0);
                        theme::caption(ui, "Win rate");
                        ui.label(egui::RichText::new(format!("{:.1}%", p.wins as f64 * 100.0 / p.decided.max(1) as f64)).font(theme::bold(20.0)).color(theme::accent()));
                        ui.label(egui::RichText::new(format!("95% CI {:.1} – {:.1}", lo * 100.0, hi * 100.0)).color(theme::MUTED).size(13.0));
                        ui.label(egui::RichText::new(format!("{:.1} battles/s", p.done as f64 / j.started.elapsed().as_secs_f64().max(1e-9))).color(theme::MUTED).size(13.0));
                        if let Some(left) = time_left(p.done, j.max_runs, j.started.elapsed()) {
                            let text = if self.use_ci { format!("{left} left at most") } else { format!("about {left} left") };
                            ui.label(egui::RichText::new(text).bold().size(13.0))
                                .on_hover_text(if self.use_ci { "At this speed, if it runs all the battles; it stops sooner once the interval is narrow enough" } else { "At the speed so far" });
                        }
                        if p.stalled > 0 {
                            ui.label(egui::RichText::new(format!("{} stalled", p.stalled)).color(theme::WARN).size(13.0));
                        }
                        theme::end_hint(ui, "Esc stops · results so far are kept");
                        ui.ctx().request_repaint_after(Duration::from_millis(200));
                    } else if self.compare_status(ui) {
                        // Drawn by `compare_status`.
                    } else if let Some((m, _)) = &message {
                        ui.label(m);
                        ui.ctx().request_repaint_after(Duration::from_secs(1));
                    } else if let Some((p, max, name, left, elapsed)) = &queued {
                        theme::pill(ui, "Queue", theme::ink_on(theme::accent()), theme::accent());
                        ui.add(egui::Label::new(egui::RichText::new(name).monospace().size(13.0)).truncate());
                        if p.done == 0 {
                            ui.spinner();
                            ui.label(egui::RichText::new("loading").color(theme::MUTED).size(13.0));
                        } else {
                            theme::progress(ui, 160.0, p.done as f32 / (*max).max(1) as f32, theme::accent());
                            ui.label(egui::RichText::new(format!("{} / {}", p.done, max)).font(theme::bold(14.0)));
                            ui.label(egui::RichText::new(format!("Win rate {:.1}%", p.wins as f64 * 100.0 / p.decided.max(1) as f64)).bold());
                            if let Some(t) = time_left(p.done, *max, *elapsed) {
                                ui.label(egui::RichText::new(format!("about {t} left for this test")).size(13.0));
                            }
                        }
                        ui.label(egui::RichText::new(format!("{left} more waiting")).color(theme::MUTED).size(13.0));
                        ui.ctx().request_repaint_after(Duration::from_millis(200));
                    }
                });
            });
    }

    // ---------------------------------------------------------------------------------------------
    // Setup

    /// 1 Load: the files a test starts from (a save state, a replay, a strategy, a bundle), and
    /// recent ones.
    fn load_screen(&mut self, ui: &mut egui::Ui) {
        let mut pick_state: Option<PathBuf> = None;
        let mut pick_strategy: Option<PathBuf> = None;
        let mut browse_state = false;
        let mut browse_strategy = false;
        let mut browse_replay = false;
        let mut browse_route = false;
        let mut browse_bundle = false;
        let mut pick_bundle: Option<PathBuf> = None;
        let mut new_strategy = false;
        let mut undo_mon = false;
        let mut go_configure = false;
        let prepared = self.prepared.clone();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            let drop_zone = egui::Frame::new().fill(theme::PANEL).stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(2).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Drop a save state, a replay, a route, a strategy or a bundle anywhere in the window").bold());
                    ui.label(
                        egui::RichText::new(
                            ".save_state loads the battle; .replay lists every battle in it, each with its own save state (pick one on 2 Configure); a router route (.json) sets your Pokémon for each battle as the route has it; .strat opens in the editor; .battlesim opens a saved bundle. Browsing loads immediately too.",
                        )
                        .color(theme::MUTED)
                        .size(13.0),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let w = ui.available_width().max(60.0);
                        ui.add_space((w - 690.0).max(0.0) / 2.0);
                        if ui.add(theme::action("Browse for save state…")).on_hover_text("Ctrl+Shift+O").clicked() {
                            browse_state = true;
                        }
                        if ui
                            .add(theme::ghost("Load replay…"))
                            .on_hover_text("A Super Shuckie .replay: every trainer battle in it gets a save state from its start, as you played up to it")
                            .clicked()
                        {
                            browse_replay = true;
                        }
                        if ui
                            .add(theme::ghost("Open route…"))
                            .on_hover_text("An XP router route (after the replay of the run): your Pokémon and a plan for each battle as the route has them, and Test route on 4 Test")
                            .clicked()
                        {
                            browse_route = true;
                        }
                        if ui.add(theme::ghost("Open strategy…")).on_hover_text("Ctrl+O").clicked() {
                            browse_strategy = true;
                        }
                        if ui
                            .add(theme::ghost("Open bundle…"))
                            .on_hover_text("A .battlesim bundle (6 Save): its save state, Pokémon changes, strategy, test settings and results")
                            .clicked()
                        {
                            browse_bundle = true;
                        }
                    });
                });
            });
            theme::frame_top_line(ui.painter(), drop_zone.response.rect);
            if let Some(e) = self.setup_error.clone() {
                ui.colored_label(theme::BAD, &e);
                self.rom_problem_actions(ui, &e);
                if self.mon.is_some() && ui.add(theme::ghost("Undo the changes to your Pokémon")).clicked() {
                    undo_mon = true;
                }
            }
            ui.add_space(4.0);
            ui.columns(3, |c| {
                // Save state card
                theme::card().show(&mut c[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Save state").bold().size(13.0));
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
                    if let Some(label) = prepared.as_ref().map(|_| self.battle_label()) {
                        ui.label(egui::RichText::new(label).size(12.5).color(theme::MUTED));
                    }
                    let recent: Vec<String> = self.prefs.recent_states.iter().filter(|p| p.as_str() != self.state.trim()).cloned().collect();
                    if !recent.is_empty() {
                        ui.add_space(6.0);
                        theme::caption(ui, "Recent");
                        for p in recent {
                            let b = theme::ghost(&prefs::file_name(&p)).width(ui.available_width());
                            if ui.add(b).on_hover_text(&p).clicked() {
                                pick_state = Some(PathBuf::from(p));
                            }
                        }
                    }
                });
                // Replay card
                theme::card().show(&mut c[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Replay").bold().size(13.0));
                        if self.replay.as_ref().is_some_and(|r| r.busy()) {
                            ui.spinner();
                        }
                    });
                    match &self.replay {
                        Some(r) => {
                            let s = r.path.display().to_string();
                            ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&s)).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(&s);
                            ui.add(egui::Label::new(egui::RichText::new(prefs::short_dir(&s)).size(12.0).color(theme::FAINT)).truncate());
                            ui.add_space(6.0);
                            if ui.add(theme::ghost("Choose a battle (2 Configure)").width(ui.available_width())).clicked() {
                                go_configure = true;
                            }
                        }
                        None => {
                            ui.label(egui::RichText::new("none").color(theme::FAINT));
                            ui.label(
                                egui::RichText::new("A replay of your run gives a save state at the start of every trainer battle in it, with your party as it was then.")
                                    .size(12.5)
                                    .color(theme::MUTED),
                            );
                        }
                    }
                    ui.separator();
                    self.route_load_section(ui);
                });
                // Strategy card
                theme::card().show(&mut c[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Strategy").bold().size(13.0));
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
                        let b = theme::ghost(&prefs::file_name(&p)).width(ui.available_width());
                        if ui.add(b).on_hover_text(&p).clicked() {
                            pick_strategy = Some(PathBuf::from(p));
                        }
                    }
                    ui.add_enabled_ui(prepared.is_some(), |ui| {
                        let b = theme::dashed("New from this battle").width(ui.available_width());
                        if ui.add(b).on_hover_text("A default section using the best attack each turn against every enemy (`default: best`); each enemy's own card starts empty").clicked() {
                            new_strategy = true;
                        }
                    });
                });
            });
            ui.add_space(4.0);
            // Saved bundles: the ones in the app's folder (6 Save), newest first.
            if self.saved_bundles.0.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
                self.saved_bundles = (Some(Instant::now()), bundle::saved());
            }
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                let dir = bundle::saved_dir();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Saved bundles").bold().size(13.0));
                    if let Some(d) = &dir {
                        ui.add(egui::Label::new(egui::RichText::new(d.display().to_string()).size(12.0).color(theme::FAINT)).truncate());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Open bundle…")).on_hover_text("A .battlesim bundle from anywhere").clicked() {
                            browse_bundle = true;
                        }
                        if let Some(d) = &dir
                            && ui.add(theme::ghost("Show folder")).on_hover_text("Open the folder in Explorer").clicked()
                        {
                            let _ = std::fs::create_dir_all(d);
                            let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn();
                        }
                    });
                });
                let list = &self.saved_bundles.1;
                if list.is_empty() {
                    ui.label(egui::RichText::new("None yet. Save bundle on 6 Save puts the test, its save state and its results here as one .battlesim file; double-click one or drop it on the window to open it.").size(12.5).color(theme::MUTED));
                }
                ui.horizontal_wrapped(|ui| {
                    for (p, when) in list.iter().take(12) {
                        let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                        let age = match when.elapsed().map(|d| d.as_secs()).unwrap_or(0) {
                            0..=89 => "just now".to_owned(),
                            s @ 90..=5399 => format!("{} minutes ago", (s + 30) / 60),
                            s @ 5400..=129_599 => format!("{} hours ago", (s + 1800) / 3600),
                            s => format!("{} days ago", (s + 43_200) / 86_400),
                        };
                        if ui.add(theme::ghost(&name)).on_hover_text(format!("{}\nsaved {age}", p.display())).clicked() {
                            pick_bundle = Some(p.clone());
                        }
                    }
                    if list.len() > 12 {
                        ui.label(egui::RichText::new(format!("and {} more (Open bundle…)", list.len() - 12)).size(12.0).color(theme::FAINT));
                    }
                });
            });
            ui.add_space(4.0);
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(p) = self.new_battle.ui(ui) {
                    pick_state = Some(p);
                    go_configure = true;
                }
            });
        });

        if undo_mon {
            self.undo_mon();
        }
        if go_configure {
            self.screen = Screen::Configure;
        }
        if browse_replay {
            self.open_replay_dialog();
        }
        if browse_route {
            self.open_route_dialog();
        }
        if browse_bundle {
            self.open_bundle_dialog();
        }
        if let Some(p) = pick_bundle {
            self.open_bundle(p);
        }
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
            // As a new variant, when the battle has them.
            self.flush_variants();
            let was = std::mem::replace(&mut self.detached, true);
            self.text = self.starter_strategy();
            self.strategy_path = None;
            self.dirty = true;
            self.revalidate();
            self.detached = was;
            self.add_variant_from_editor(None);
            self.screen = Screen::Strategy;
        }
    }

    /// Forget the changes to your Pokémon for this save state, and prepare it again without them.
    fn undo_mon(&mut self) {
        self.mon = None;
        self.mon_changed = None;
        mon_edit::save_for(&self.state, None);
        self.load_setup();
    }

    /// 2 Configure: the battle (a replay's battles to pick from, and the trainer's party) and your
    /// Pokémon, every value one click to change.
    fn configure_screen(&mut self, ui: &mut egui::Ui) {
        let mut pick_state: Option<PathBuf> = None;
        let mut close_replay = false;
        let mut load_replay = false;
        let game = self.game.clone();
        let prepared = self.prepared.clone();
        // Your Pokémon as edited (or as the state has it), changed by the editor below.
        let original = prepared.as_ref().and_then(|p| p.lead.clone());
        let mut mon_cfg = self.mon.clone().or_else(|| original.clone());
        let mut mon_out = mon_edit::Outcome::default();
        let mut party_changed = false;
        // Which of the replay's battles have variants.
        let briefs = if self.replay.is_some() { self.variant_briefs().clone() } else { Default::default() };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            self.waiting_card(ui);
            self.variant_bar(ui);
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                // ------------------------------------------------------------------ The battle
                let ui = &mut cols[0];
                // As tall as its buttons; the other column's heading takes the same height so the
                // two cards start on one line (issue #59).
                let head_h = ui
                    .horizontal(|ui| {
                        ui.label(egui::RichText::new("The battle").bold().size(16.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            self.graphic_button(ui, graphics_ui::Graphic::Stats, "Stat sheet…");
                            self.graphic_button(ui, graphics_ui::Graphic::Setup, "Setup graphic…");
                        });
                    })
                    .response
                    .rect
                    .height();
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new("configure-left-top"), ui.cursor().top()));
                if let Some(e) = &self.setup_error {
                    ui.colored_label(theme::BAD, e);
                }
                match self.replay.as_mut() {
                    Some(r) => {
                        if let Some(p) = r.ui(ui, self.state.trim(), &briefs, &mut close_replay) {
                            pick_state = Some(p);
                        }
                    }
                    None => {
                        theme::card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(egui::RichText::new("From the save state loaded on 1 Load.").color(theme::MUTED));
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new("To pick from every battle of a run instead,").size(12.5).color(theme::FAINT));
                                if ui.add(theme::ghost("Load replay…")).clicked() {
                                    load_replay = true;
                                }
                            });
                        });
                    }
                }
                ui.add_space(4.0);
                let (Some(game), Some(p)) = (&game, &prepared) else {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if self.loading.is_some() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Loading the ROM and playing the state up to the first turn…");
                            });
                        } else {
                            ui.label(egui::RichText::new("Load a save state taken in the overworld facing the trainer (1 Load), or pick a battle from a replay. The trainer's party shows here.").color(theme::MUTED));
                        }
                    });
                    return;
                };
                let info = &p.info;
                let me = &info.me;
                ui.horizontal(|ui| {
                    theme::caption(ui, &format!("{} {}", info.class_name, info.trainer_name));
                    ui.label(egui::RichText::new(format!("{} Pokémon, in the order they come out", info.foe_party.len())).color(theme::MUTED).size(13.0))
                        .on_hover_text("Worked out from the game's own rule for picking the next Pokémon; #n is the party slot. An AI switch or Roar can still bring one in early.");
                });
                let w = ((ui.available_width() - 10.0) / 2.0).max(120.0);
                let order = foe_order(info);
                // Two cards a row, tops lined up and as tall as each other (a grid centres each
                // card in its row instead, which left the right-hand column out of line).
                for (row, pair) in order.chunks(2).enumerate() {
                    let mut same = theme::SameHeight::new(ui, ("foes", row));
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        for &i in pair {
                            let m = &info.foe_party[i];
                            same.card(ui, theme::card().inner_margin(egui::Margin::symmetric(12, 8)), |ui| {
                                ui.set_width(w - 26.0);
                                ui.set_max_width(w - 26.0);
                                ui.horizontal(|ui| {
                                    sprites::show(ui, &m.species_name, 48.0);
                                    ui.vertical(|ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(egui::RichText::new(format!("#{}", i + 1)).monospace().size(12.0).color(theme::FAINT));
                                            ui.label(egui::RichText::new(display_name(&m.species_name)).bold());
                                            let item = if m.item != 0 { format!(" · {}", display_name(game.data.item_name(m.item))) } else { String::new() };
                                            ui.label(egui::RichText::new(format!("L{} · {} HP{item}", m.level, m.max_hp)).size(12.0).color(theme::MUTED));
                                            // Speed against mine: who moves first when both pick an attack.
                                            let (spe, mine) = (m.stats[2], me.stats[2]);
                                            let (color, verdict) = match spe.cmp(&mine) {
                                                std::cmp::Ordering::Less => (theme::GOOD, "you are faster"),
                                                std::cmp::Ordering::Greater => (theme::BAD, "it is faster"),
                                                std::cmp::Ordering::Equal => (theme::WARN, "a speed tie"),
                                            };
                                            ui.label(egui::RichText::new(format!("Spe {spe}")).size(12.0).bold().color(color))
                                                .on_hover_text(format!("Speed {spe}, yours {mine}: {verdict} (before stat stages, paralysis, items and priority moves)"));
                                        });
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(m.moves.iter().filter(|&&x| x != 0).map(|&x| display_name(game.data.move_name(x))).collect::<Vec<_>>().join(" · ")).size(12.5).color(theme::TEXT2),
                                            )
                                            .wrap(),
                                        );
                                    });
                                });
                            });
                        }
                    });
                    same.finish(ui);
                    ui.add_space(10.0 - ui.spacing().item_spacing.y);
                }
                if info.foe_order_fixed < order.len() {
                    let names: Vec<String> = order[info.foe_order_fixed..].iter().map(|&i| display_name(&info.foe_party[i].species_name)).collect();
                    ui.label(egui::RichText::new(format!("{} come last, in an order the battle decides (shown in party order).", names.join(", "))).size(12.5).color(theme::FAINT));
                }
                if p.started_mid_battle {
                    ui.add_space(4.0);
                    egui::Frame::new().fill(theme::WARN_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("This state was saved mid-battle: the enemy's first move is the same in every run.").color(theme::WARN).size(13.0));
                    });
                }

                // ------------------------------------------------------------------ Your Pokémon
                let ui = &mut cols[1];
                if self.route.is_some() {
                    self.route_card(ui);
                    ui.add_space(4.0);
                }
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), head_h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_height(head_h);
                    ui.label(egui::RichText::new("Your Pokémon").bold().size(16.0));
                });
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new("configure-right-top"), ui.cursor().top()));
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        sprites::show(ui, &me.species_name, 64.0);
                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(format!("{} ({})", info.my_nickname, display_name(&me.species_name))).bold().size(16.0));
                                // Generation 2: the gender follows from the Attack DV.
                                if let Some(g) = p.mon.as_ref().or(p.lead.as_ref()).and_then(|c| game.backend.gender(c)) {
                                    ui.label(egui::RichText::new(g.symbol()).size(15.0).color(theme::MUTED)).on_hover_text(g.name());
                                }
                                // With some left out: the Pokémon still in the battle.
                                let benched = mon_cfg.as_ref().map_or(0, |c| c.benched.len());
                                let party_of = if benched > 0 && !p.party.is_empty() { p.party.len() - benched } else { info.my_party_size as usize };
                                ui.label(egui::RichText::new(format!("L{} · {} · party of {}", me.level, display_name(game.data.item_name(me.item)), party_of)).color(theme::MUTED));
                                if p.mon.is_some() || self.mon.is_some() {
                                    theme::pill(ui, "edited", theme::accent(), theme::WARN_BG);
                                }
                                if self.mon_changed.is_some() || self.loading.is_some() && self.mon.is_some() {
                                    ui.spinner().on_hover_text("Preparing the battle with the changes");
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                let stat = |ui: &mut egui::Ui, k: &str, v: String| {
                                    ui.label(egui::RichText::new(format!("{k} {v}")).monospace().size(12.5).color(theme::TEXT2));
                                };
                                // Generation 3 applies badge boosts in the formulas, not to the stats: add them here.
                                let s = match p.info.badge_boosts {
                                    Some(b) if !b.in_battle_stats() => b.apply(me.stats),
                                    _ => me.stats,
                                };
                                theme::caption(ui, "In battle");
                                stat(ui, "HP", format!("{}/{}", me.hp, me.max_hp));
                                stat(ui, "Atk", s[0].to_string());
                                stat(ui, "Def", s[1].to_string());
                                stat(ui, "Spe", s[2].to_string());
                                stat(ui, "SpA", s[3].to_string());
                                stat(ui, "SpD", s[4].to_string());
                            })
                            .response
                            .on_hover_text(match p.info.badge_boosts {
                                Some(b) if b.any() => "As the battle has them at turn 1, with badge boosts",
                                Some(_) => "As the battle has them at turn 1 (no badge that boosts a stat)",
                                None => "As the battle has them at turn 1 (this game has no badge boosts)",
                            });
                        });
                    });
                    if let Some(cfg) = mon_cfg.as_mut() {
                        party_changed = party_row(ui, &p.party, &mut cfg.benched);
                    }
                    if let Some(note) = &p.mon_note {
                        ui.label(egui::RichText::new(format!("Note: {note}.")).size(12.5).color(theme::WARN));
                    }
                    // Click any value to change it; the battle is prepared again with it.
                    if let (Some(orig), Some(cfg)) = (&original, mon_cfg.as_mut()) {
                        ui.add_space(4.0);
                        ui.separator();
                        mon_out = mon_edit::editor(ui, game, orig, cfg, p.info.badge_boosts);
                    } else {
                        ui.label(egui::RichText::new("This game's Pokémon cannot be changed here.").color(theme::FAINT));
                    }
                });
            });
        });

        if mon_out.changed || party_changed {
            self.mon = mon_cfg.filter(|c| Some(c) != original.as_ref());
            self.mon_changed = Some(Instant::now());
        }
        if close_replay {
            self.replay = None;
            self.prefs.replay = Some(String::new());
            self.save_prefs();
        }
        if load_replay {
            self.open_replay_dialog();
        }
        if let Some(p) = pick_state {
            self.use_state(p);
        }
    }

    /// 6 Save: the strategy, the test, Super Shuckie replays of runs, the results, or all of it in
    /// one bundle.
    fn save_screen(&mut self, ui: &mut egui::Ui) {
        let mut save_strategy = None;
        let mut save_test = false;
        let mut queue = false;
        let mut export_run: Option<u64> = None;
        let mut video_run: Option<u64> = None;
        let mut export_json = false;
        let mut copy = false;
        let mut save_bundle: Option<bool> = None;
        let mut register_assoc = false;
        let mut new = false;
        let has_state = !self.state.trim().is_empty();
        // Worked out first: the cards below also change fields of `self`.
        let spec_now = self.current_spec();
        let hint = self.test_title();
        let queue_why = self.not_queueable_reason();
        let battle_label = self.battle_label();
        let section = |ui: &mut egui::Ui, title: &str, about: &str| {
            ui.label(egui::RichText::new(title).bold().size(14.0));
            ui.label(egui::RichText::new(about).size(12.5).color(theme::MUTED));
            ui.add_space(4.0);
        };
        egui::ScrollArea::vertical().id_salt("save").show(ui, |ui| {
            ui.add_space(4.0);
            self.graphics_card(ui);
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                // ------------------------------------------------------------------ Strategy
                let ui = &mut cols[0];
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section(ui, "Strategy", "The .strat file: what to do against each enemy Pokémon.");
                    match &self.strategy_path {
                        Some(p) => {
                            let s = p.display().to_string();
                            ui.horizontal(|ui| {
                                ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&s)).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(&s);
                                if self.dirty {
                                    theme::pill(ui, "unsaved edits", theme::WARN, theme::WARN_BG);
                                }
                            });
                        }
                        None => {
                            ui.label(egui::RichText::new(if self.text.trim().is_empty() { "no strategy yet" } else { "not saved to a file yet" }).color(theme::FAINT));
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(!self.text.trim().is_empty(), |ui| {
                            if ui.add(theme::ghost("Save")).on_hover_text("Ctrl+S").clicked() {
                                save_strategy = Some(false);
                            }
                            if ui.add(theme::ghost("Save as…")).on_hover_text("Ctrl+Shift+S").clicked() {
                                save_strategy = Some(true);
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                // ------------------------------------------------------------------ Test
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section(ui, "Test", "The save state, your Pokémon's changes, the strategy and the run settings, kept under Tests to open or queue again.");
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Name").size(12.5).color(theme::MUTED));
                        ui.add(theme::text_field(&mut self.test_name).hint_text(hint.as_str()).desired_width(220.0));
                    });
                    ui.label(egui::RichText::new(spec_now.settings_text()).size(12.5).color(theme::TEXT2));
                    ui.horizontal(|ui| {
                        if ui.add_enabled(has_state, theme::ghost("Save test")).on_disabled_hover_text("Load a save state first").clicked() {
                            save_test = true;
                        }
                        let b = ui.add_enabled(queue_why.is_none(), theme::ghost("+ Queue"));
                        queue = match queue_why {
                            Some(w) => b.on_disabled_hover_text(w).clicked(),
                            None => b.on_hover_text("Run it later with other tests (Queue)").clicked(),
                        };
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if self.confirm_new {
                            ui.label(egui::RichText::new("The strategy has unsaved edits.").size(12.5).color(theme::WARN));
                            if ui.add(theme::danger("Discard")).clicked() {
                                new = true;
                            }
                            if ui.add(theme::ghost("Cancel")).clicked() {
                                self.confirm_new = false;
                            }
                        } else if ui.add(theme::ghost("New test")).on_hover_text("Start over: a fresh strategy for this battle, no results (the queue keeps its own copies)").clicked() {
                            if self.dirty && self.strategy_path.is_some() {
                                self.confirm_new = true;
                            } else {
                                new = true;
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                // ------------------------------------------------------------------ Bundle
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section(ui, "Bundle", "Everything in one .battlesim file, to keep or to send: open it on 1 Load, drop it on the window or double-click it to have the test back as it is now.");
                    let tick = |ui: &mut egui::Ui, on: bool, text: &str| {
                        ui.label(egui::RichText::new(format!("{}  {text}", if on { "✔" } else { "–" })).size(12.5).color(if on { theme::TEXT2 } else { theme::FAINT }));
                    };
                    tick(ui, has_state, &if has_state { format!("Save state ({})", prefs::file_name(self.state.trim())) } else { "Save state (none loaded)".into() });
                    tick(ui, self.prepared.is_some(), &format!("Battle{}", self.prepared.as_ref().map(|_| format!(": {battle_label}")).unwrap_or_default()));
                    tick(ui, self.mon.is_some(), if self.mon.is_some() { "Your Pokémon's changes" } else { "Your Pokémon's changes (none: as the save state has it)" });
                    tick(ui, !self.text.trim().is_empty(), "Strategy");
                    tick(ui, true, "Test settings");
                    match &self.results {
                        Some(r) => {
                            tick(ui, true, &format!("Results ({:.1}% of {} battles)", r.summary.win_rate * 100.0, library::group(r.records.len() as u64)));
                            if r.meta.spec.strategy != spec_now.strategy || r.meta.spec.mon != spec_now.mon || r.meta.spec.state != spec_now.state {
                                ui.label(
                                    egui::RichText::new("The test changed since these results; they go in with the test they came from.").size(12.0).color(theme::WARN),
                                );
                            }
                        }
                        None => tick(ui, false, "Results (none yet)"),
                    }
                    ui.add_space(4.0);
                    let dir = bundle::saved_dir();
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(has_state, |ui| {
                            let b = ui.add(theme::action("Save bundle"));
                            let b = match &dir {
                                Some(d) => b.on_hover_text(format!("To {} (listed on 1 Load)", d.display())),
                                None => b,
                            };
                            if b.on_disabled_hover_text("Load a save state first").clicked() {
                                save_bundle = Some(false);
                            }
                            if ui.add(theme::ghost("Save as…")).on_hover_text("Pick the folder and name").on_disabled_hover_text("Load a save state first").clicked() {
                                save_bundle = Some(true);
                            }
                        });
                        if let Some(d) = &dir
                            && ui.add(theme::ghost("Show folder")).on_hover_text(d.display().to_string()).clicked()
                        {
                            let _ = std::fs::create_dir_all(d);
                            let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn();
                        }
                    });
                    if let Some(d) = &dir {
                        ui.add(egui::Label::new(egui::RichText::new(format!("Saves to {}", d.display())).size(12.0).color(theme::FAINT)).truncate());
                    }
                    use crate::file_assoc::Status;
                    let (text, button) = match &self.file_assoc {
                        Status::ThisCopy => (Some("Double-clicking a .battlesim file opens it in this copy of the app.".to_owned()), None),
                        Status::Other(p) => (Some(format!("Double-clicking a .battlesim file opens another copy of the app ({}).", p.display())), Some("Use this copy")),
                        Status::None => (Some("Double-clicking a .battlesim file doesn't open the app yet.".to_owned()), Some("Set up")),
                        Status::Unsupported => (None, None),
                    };
                    if let Some(text) = text {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(text).size(12.0).color(theme::MUTED));
                            if let Some(b) = button
                                && ui.add(theme::ghost(b)).on_hover_text("Register .battlesim files with Windows for your user, to open in this exe").clicked()
                            {
                                register_assoc = true;
                            }
                        });
                    }
                });

                // ------------------------------------------------------------------ Results
                let ui = &mut cols[1];
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section(ui, "Results", "Every run is also kept under History. Here: the summary and every battle as a file, or the text report.");
                    ui.add_enabled_ui(self.results.is_some(), |ui| {
                        ui.horizontal(|ui| {
                            if ui.add(theme::ghost("Export JSON…")).on_hover_text("Summary and every run, as `battlesim run --json` writes it").clicked() {
                                export_json = true;
                            }
                            if ui.add(theme::ghost("Copy summary")).on_hover_text("The text report, to the clipboard").clicked() {
                                copy = true;
                            }
                        });
                    });
                    if self.results.is_none() {
                        ui.label(egui::RichText::new("No results yet (4 Test).").color(theme::FAINT));
                    }
                });
                ui.add_space(4.0);
                // ------------------------------------------------------------------ Replays
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section(ui, "Replays and videos", "Any run of the last results as a Super Shuckie .replay, to play in Super Shuckie (Replays > Play replay), or as an MP4.");
                    let Some(r) = &self.results else {
                        ui.label(egui::RichText::new("No results yet (4 Test).").color(theme::FAINT));
                        return;
                    };
                    let problem = sim::replay::export_problem(r.mode, r.turbo);
                    if let Some(why) = problem {
                        ui.label(egui::RichText::new(format!("No replays of these results, only videos: {why}.")).size(12.5).color(theme::WARN));
                    }
                    let mut buttons = |ui: &mut egui::Ui, run: u64| {
                        if problem.is_none() && ui.add(theme::ghost("Replay…")).clicked() {
                            export_run = Some(run);
                        }
                        if ui.add(theme::ghost("Video…")).clicked() {
                            video_run = Some(run);
                        }
                    };
                    for e in &r.summary.examples {
                        ui.horizontal(|ui| {
                            buttons(ui, e.run);
                            ui.add(egui::Label::new(egui::RichText::new(format!("run {}: {}", e.run, e.label)).size(12.5).color(theme::TEXT2)).truncate());
                        });
                    }
                    if let Some(sel) = self.selected {
                        ui.horizontal(|ui| {
                            buttons(ui, sel);
                            ui.label(egui::RichText::new(format!("run {sel} (picked on Results)")).size(12.5).color(theme::TEXT2));
                        });
                    }
                    ui.horizontal(|ui| {
                        let last = r.records.iter().map(|x| x.run).max().unwrap_or(0);
                        ui.label(egui::RichText::new("Run").size(12.5).color(theme::MUTED));
                        ui.add(egui::DragValue::new(&mut self.save_run).range(0..=last));
                        buttons(ui, self.save_run);
                    });
                    if let Some(msg) = self.export.as_ref().and_then(|e| e.lock().unwrap().clone()) {
                        ui.label(egui::RichText::new(msg).size(12.0).color(theme::MUTED));
                    }
                });
            });
        });

        if let Some(as_new) = save_strategy {
            self.save_strategy(as_new);
        }
        if save_test {
            self.save_test();
        }
        if queue {
            let spec = self.current_spec();
            self.add_to_queue(spec);
        }
        if let Some(i) = export_run {
            self.export_replay(i);
        }
        if let Some(i) = video_run {
            self.export_video(i);
        }
        if export_json {
            self.export_json();
        }
        if copy {
            let text = self.summary_text();
            ui.ctx().copy_text(text);
            self.say("Summary copied");
        }
        if let Some(choose) = save_bundle {
            self.save_bundle(choose);
        }
        if register_assoc {
            match crate::file_assoc::register() {
                Ok(()) => self.say("Double-clicking a .battlesim file now opens this copy"),
                Err(e) => self.say(format!("Could not register .battlesim files: {e:#}")),
            }
            self.file_assoc = crate::file_assoc::status();
        }
        if new {
            self.new_test();
        }
    }

    /// Save the bundle: to the app's bundles folder (`bundle::saved_dir`) under the test's name,
    /// or, with `choose`, wherever the user picks.
    fn save_bundle(&mut self, choose: bool) {
        let spec = self.current_spec();
        let name = self.test_title();
        let dir = bundle::saved_dir();
        if let Some(d) = &dir
            && let Err(e) = std::fs::create_dir_all(d)
        {
            self.say(format!("Could not create {}: {e}", d.display()));
            return;
        }
        let path = match &dir {
            Some(d) if !choose => bundle::free_path(d, &name),
            _ => {
                let fresh = bundle::free_path(dir.as_deref().unwrap_or(Path::new(".")), &name);
                let mut d = rfd::FileDialog::new().add_filter("Battle Simulator bundle", &[bundle::EXTENSION]);
                if let Some(f) = fresh.file_name() {
                    d = d.set_file_name(f.to_string_lossy());
                }
                if let Some(dir) = &dir {
                    d = d.set_directory(dir);
                }
                let Some(path) = d.save_file() else { return };
                path
            }
        };
        let summary = self.summary_text();
        let contents = bundle::Contents {
            spec: &spec,
            game: self.game.as_ref().map(|g| g.kind.title()).unwrap_or_default(),
            battle_info: self.prepared.as_ref().and_then(|p| serde_json::to_value(&p.info).ok()).unwrap_or_default(),
            result: self.results.as_ref().map(|r| (&r.meta, r.records.as_slice())),
            summary,
        };
        match bundle::write(&path, &contents) {
            Ok(()) => {
                self.saved_spec = serde_json::to_string(&spec).ok();
                self.saved_bundles.0 = None;
                self.say(format!("Saved {}", path.display()));
            }
            Err(e) => self.say(format!("Could not save the bundle: {e:#}")),
        }
    }

    fn open_bundle_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("Battle Simulator bundle", &[bundle::EXTENSION]);
        if let Some(dir) = bundle::saved_dir().filter(|d| d.is_dir()) {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_bundle(p);
        }
    }

    /// Open a bundle: its test (save state unpacked, Pokémon changes, strategy, settings) as the
    /// current one, and its results under History and on Results.
    fn open_bundle(&mut self, path: PathBuf) {
        match bundle::open(&path) {
            Ok(o) => {
                self.apply_spec(&o.spec);
                match o.result {
                    Some((mut meta, records)) => {
                        if let Ok(dir) = library::save_result(&meta, &records) {
                            meta.dir = dir;
                        }
                        self.last_scan = None;
                        self.pending_results = Some(PendingResults { records, meta });
                        self.screen = Screen::Results;
                    }
                    None => self.screen = Screen::Configure,
                }
                self.say(format!("Opened {}", path.display()));
            }
            Err(e) => self.say(format!("Could not open the bundle: {e:#}")),
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Strategy

    fn strategy_screen(&mut self, ui: &mut egui::Ui) {
        let mut open = false;
        let mut save = false;
        let mut save_as = false;
        let mut plan_graphic = false;
        let mut reload = false;
        let mut keep_mine = false;
        let mut bring_back = false;
        let mut dismiss = false;
        let mut clear = false;
        let mut reset = false;
        let ctx = self.form_ctx();
        // Losses per enemy party slot in the last run, shown on each card.
        let losses_by_slot: Vec<u64> = match (&self.results, &self.prepared) {
            (Some(r), Some(p)) => (0..p.info.foe_party.len()).map(|i| r.records.iter().filter(|x| x.outcome == Outcome::Loss && x.foe_slot as usize == i).count() as u64).collect(),
            _ => Vec::new(),
        };
        let total_losses = self.results.as_ref().map(|r| r.summary.losses).unwrap_or(0);
        let foe_species: Vec<String> = self.prepared.as_ref().map(|p| p.info.foe_party.iter().map(|m| display_name(&m.species_name)).collect()).unwrap_or_default();
        let mut form_changed = false;
        let force_open = self.force_open.take();
        // Moves my Pokémon could use last time and can't now: cards using them open.
        let lost_moves: Vec<String> = match &ctx {
            Some(c) => {
                let now = c.move_options();
                let lost = self.known_moves.as_ref().map(|before| before.iter().filter(|m| !now.iter().any(|n| n.eq_ignore_ascii_case(m))).cloned().collect()).unwrap_or_default();
                self.known_moves = Some(now);
                lost
            }
            None => Vec::new(),
        };
        // A preset to save or delete (after the cards are drawn), or one put on a card.
        let preset_list = self.presets.clone();
        let mut preset_save: Option<Preset> = None;
        let mut preset_delete: Option<usize> = None;
        let mut preset_applied: Option<(String, String)> = None;
        let mut preset_error: Option<String> = None;

        // File, validity and problems across the top; the text itself only when asked for (the
        // cards below edit the same strategy).
        let mut toggle_text = false;
        // Variants asked for from a step's menu: (name, strategy text).
        let mut swept: Option<(Vec<(String, String)>, String)> = None;
        egui::TopBottomPanel::top("strategy-head")
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(12, 8)))
            .show_inside(ui, |ui| {
                self.variant_bar(ui);
                let name = self.strategy_path.as_ref().map(|p| prefs::file_name(&p.display().to_string())).unwrap_or_else(|| "untitled.strat".into());
                let path = self.strategy_path.as_ref().map(|p| p.display().to_string());
                let status = egui::RichText::new(if self.dirty { "unsaved changes" } else { "saved" }).size(12.0).color(theme::MUTED);
                let (pill, pill_fg, pill_bg) = if self.validated.is_some() && self.problems.is_empty() {
                    ("✔ valid for this battle", theme::GOOD, theme::GOOD_BG)
                } else if self.validated.is_some() {
                    ("valid, with warnings", theme::WARN, theme::WARN_BG)
                } else if self.prepared.is_none() {
                    ("no battle loaded", theme::MUTED, theme::PANEL2)
                } else {
                    ("problems", theme::BAD, theme::BAD_BG)
                };
                let missing = self.graphic_missing(graphics_ui::Graphic::Plan);
                let text_label = if self.show_text { "Hide text" } else { "Show text" };
                let mut force_open = None;
                // After the file name: the status and the pill.
                let sp = ui.spacing().item_spacing.x;
                let status_w = egui::WidgetText::from(status.clone()).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body).size().x;
                let pill_w = ui.fonts_mut(|f| f.layout_no_wrap(pill.to_uppercase(), theme::bold(11.0), pill_fg)).size().x + 14.0;
                let tail = status_w + pill_w + 2.0 * sp;
                // The buttons' width as it was last frame (a frame where it changed is laid out
                // again).
                let buttons_id = ui.id().with("strategy-buttons");
                let buttons_w: f32 = ui.data(|d| d.get_temp(buttons_id)).unwrap_or(0.0);
                // Right to left; gives the width they took.
                let buttons = |ui: &mut egui::Ui| {
                    if ui.add(theme::ghost("Save as…")).clicked() {
                        save_as = true;
                    }
                    if ui.add(theme::ghost("Save")).on_hover_text("Ctrl+S").clicked() {
                        save = true;
                    }
                    if ui.add(theme::ghost("Open")).on_hover_text("Ctrl+O").clicked() {
                        open = true;
                    }
                    let b = ui.add_enabled(missing.is_none(), theme::ghost("Plan graphic…"));
                    let b = match missing {
                        Some(why) => b.on_disabled_hover_text(why),
                        None => b.on_hover_text("The strategy as what will happen against each enemy, as a Scott's Thoughts graphic (1920 x 1080 png)"),
                    };
                    plan_graphic = b.clicked();
                    ui.add_space(8.0);
                    if ui
                        .add(theme::ghost("Reset to defaults"))
                        .on_hover_text("Start this battle's strategy afresh: the default section uses the best attack, each enemy's own card is empty; the one replaced can be brought back")
                        .clicked()
                    {
                        reset = true;
                    }
                    if ui
                        .add(theme::ghost("Clear"))
                        .on_hover_text("Empty the strategy: no sections, not even the default; the one cleared can be brought back")
                        .clicked()
                    {
                        clear = true;
                    }
                    ui.add_space(8.0);
                    if ui.add(theme::ghost("Collapse all")).clicked() {
                        force_open = Some(false);
                    }
                    if ui.add(theme::ghost("Expand all")).clicked() {
                        force_open = Some(true);
                    }
                    ui.add_space(8.0);
                    if ui.add(theme::ghost(text_label)).on_hover_text("The strategy as text, beside the cards; both edit the same strategy").clicked() {
                        toggle_text = true;
                    }
                    ui.min_rect().width()
                };
                let title = |ui: &mut egui::Ui| {
                    // The name gets what the status and the pill after it leave.
                    let room = (ui.available_width() - tail).max(0.0);
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        let label = ui.add(egui::Label::new(egui::RichText::new(&name).monospace().size(13.0)).truncate());
                        if let Some(p) = &path {
                            label.on_hover_text(p);
                        }
                    });
                    ui.label(status);
                    theme::pill(ui, pill, pill_fg, pill_bg);
                };
                // One row while the buttons fit beside the status and some of the name (the
                // name cut short to make room); narrower, the name and status above and the
                // buttons under them.
                const NAME_MIN: f32 = 80.0;
                let measured = if ui.available_width() >= buttons_w + sp + NAME_MIN + tail {
                    ui.horizontal(|ui| theme::split_row(ui, buttons, title)).inner
                } else {
                    ui.horizontal(title);
                    ui.horizontal(|ui| ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), buttons).inner).inner
                };
                if (measured - buttons_w).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(buttons_id, measured));
                    ui.ctx().request_discard("strategy buttons measured");
                }
                if force_open.is_some() {
                    self.force_open = force_open;
                }
                if let Some(old) = &self.put_aside {
                    egui::Frame::new().fill(theme::WARN_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let name = old.path.as_ref().map(|p| prefs::file_name(&p.display().to_string())).unwrap_or_else(|| "the untitled one".into());
                            ui.label(egui::RichText::new(format!("{} ({name} is put aside).", old.why)).size(12.5).color(theme::WARN));
                            if ui.add(theme::ghost("Bring it back").small()).on_hover_text("Replace this strategy with the one put aside").clicked() {
                                bring_back = true;
                            }
                            if ui.add(theme::ghost("Dismiss").small()).clicked() {
                                dismiss = true;
                            }
                        });
                    });
                }
                if self.disk_conflict {
                    egui::Frame::new().fill(theme::WARN_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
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
                // One problem per line; those with a line number open the text there.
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
                                    let r = ui.add(egui::Label::new(text).sense(egui::Sense::click())).on_hover_text("Show this line in the text");
                                    if r.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if r.clicked() {
                                        self.goto_line = Some(n);
                                        self.show_text = true;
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

        if self.show_text {
            egui::SidePanel::left("strategy-text")
                .resizable(true)
                .default_width(420.0)
                .frame(egui::Frame::new().fill(theme::GROUND).stroke(egui::Stroke::new(1.0, theme::BORDER)))
                .show_inside(ui, |ui| {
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
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(12))).show_inside(ui, |ui| {
            let (Some(ctx), Some(parsed)) = (ctx, self.parsed.as_mut()) else {
                ui.add_space(8.0);
                if self.prepared.is_none() {
                    ui.label(egui::RichText::new("Load a save state (1 Load) to use the cards; the text can be edited meanwhile (Show text).").color(theme::MUTED));
                } else {
                    ui.label(egui::RichText::new("The text has a mistake the cards can't show (see above). Fix it in the text, and the cards come back.").color(theme::MUTED));
                    if !self.show_text && ui.add(theme::ghost("Show text")).clicked() {
                        toggle_text = true;
                    }
                }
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
                egui::Frame::new().fill(theme::BAD_BG).stroke(egui::Stroke::new(1.0, theme::BAD_BORDER)).corner_radius(2).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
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
                // One card per enemy: per species, or per party slot for a species the trainer has
                // more than once, so each one can be planned on its own. Then default, then sections
                // for Pokémon the trainer does not have.
                let mut targets: Vec<CardTarget> = Vec::new();
                let party = self.prepared.as_ref().map(|p| p.info.foe_party.clone()).unwrap_or_default();
                let game = self.game.clone();
                let describe = |m: &sim::backend::MonInfo| {
                    let data = &game.as_ref().unwrap().data;
                    let item = if m.item != 0 { format!(" · {}", display_name(data.item_name(m.item))) } else { String::new() };
                    let moves = m.moves.iter().filter(|&&x| x != 0).map(|&x| display_name(data.move_name(x))).collect::<Vec<_>>().join(", ");
                    format!("L{}{item} · {moves}", m.level)
                };
                let repeats = |species: u16| party.iter().filter(|m| m.species == species).count() > 1;
                for i in self.prepared.as_ref().map(|p| foe_order(&p.info)).unwrap_or_default() {
                    let m = &party[i];
                    let name = display_name(&m.species_name);
                    if repeats(m.species) {
                        targets.push(CardTarget {
                            target: Target::Slot(i as u8 + 1),
                            title: format!("{name} #{}", i + 1),
                            species: Some(m.species_name.clone()),
                            info: describe(m),
                            losses: losses_by_slot.get(i).copied(),
                        });
                    } else {
                        targets.push(CardTarget {
                            target: Target::Species(name.clone()),
                            title: name,
                            species: Some(m.species_name.clone()),
                            info: format!("#{} · {}", i + 1, describe(m)),
                            losses: losses_by_slot.get(i).copied(),
                        });
                    }
                }
                for s in &parsed.sections {
                    if orphans.contains(&s.target) || targets.iter().any(|c| same_target(&c.target, &s.target)) {
                        continue;
                    }
                    match &s.target {
                        // A section for every one of a repeated species, beside their own cards.
                        Target::Species(n) => {
                            let slots: Vec<usize> = foe_species.iter().enumerate().filter(|(_, f)| f.eq_ignore_ascii_case(n)).map(|(j, _)| j).collect();
                            targets.push(CardTarget {
                                target: s.target.clone(),
                                title: format!("{} (all)", display_name(n)),
                                species: slots.first().map(|&j| party[j].species_name.clone()),
                                info: format!("every {} without its own #n card", display_name(n)),
                                losses: (!losses_by_slot.is_empty()).then(|| slots.iter().map(|&j| losses_by_slot[j]).sum()),
                            });
                        }
                        Target::Slot(i) => {
                            let m = &party[*i as usize - 1];
                            targets.push(CardTarget {
                                target: s.target.clone(),
                                title: format!("{} #{i}", display_name(&m.species_name)),
                                species: Some(m.species_name.clone()),
                                info: describe(m),
                                losses: losses_by_slot.get(*i as usize - 1).copied(),
                            });
                        }
                        Target::Default => {}
                    }
                }
                targets.push(CardTarget { target: Target::Default, title: "default".into(), species: None, info: "any enemy without its own section".into(), losses: None });
                // Moves a level-up can teach, and which slot each goes in.
                if !ctx.learnable.is_empty() || !parsed.learn.is_empty() {
                    theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Level-up moves").bold().size(15.0));
                            ui.label(egui::RichText::new(format!("your Pokémon is level {}; Results shows where in the battle it levels up", ctx.level)).size(12.0).color(theme::MUTED));
                        });
                        form_changed |= learn_rules_ui(ui, egui::Id::new("learn-moves"), &mut parsed.learn, &ctx);
                    });
                    ui.add_space(2.0);
                }
                // Rules for the whole battle, first.
                let every_card = theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Every enemy").bold().size(15.0));
                        ui.label(egui::RichText::new("rules for the whole battle, whichever enemy is out").size(12.0).color(theme::MUTED));
                    });
                    let every_foe_moves = ctx.foe_moves(&Target::Default);
                    form_changed |= interrupts_ui(
                        ui,
                        egui::Id::new("every-enemy"),
                        IntList::Every,
                        &mut parsed.interrupts,
                        &ctx,
                        &every_foe_moves,
                        "When … use · checked every turn against every enemy, after its own card's and before its steps",
                    );
                    ui.add_space(6.0);
                    form_changed |= loss_rules_ui(ui, egui::Id::new("lose-every-enemy"), &mut parsed.lose, &ctx, &every_foe_moves);
                });
                card_int_drop(ui, &every_card.response, IntList::Every);
                ui.add_space(2.0);
                for t in &orphans {
                    targets.push(CardTarget { target: t.clone(), title: t.to_string(), species: None, info: "not in this battle".into(), losses: None });
                }
                for CardTarget { target: t, title, species, info, losses } in targets {
                    let orphan = orphans.contains(&t);
                    let pos = parsed.sections.iter().position(|s| same_target(&s.target, &t));
                    let preset_species = match &t {
                        Target::Species(n) => display_name(n),
                        _ => species.as_deref().map(display_name).unwrap_or_default(),
                    };
                    let preset_id = egui::Id::new(("card-preset", t.to_string()));
                    // Picture, name and a button per move of mine: each adds a step with that move
                    // (and the section, if there is none yet). Always there, open or closed.
                    let sprite = |ui: &mut egui::Ui| {
                        if let Some(sp) = &species {
                            sprites::show(ui, sp, 36.0);
                        }
                    };
                    let move_buttons = |ui: &mut egui::Ui| -> Option<String> {
                        let mut add = None;
                        if ui
                            .add(theme::ghost("+ best").small())
                            .on_hover_text(format!(
                                "add a step against {title} that uses the best attack each turn: the likeliest to knock it out first when it can knock you out, else the fewest turns to knock it out (damage rolls, accuracy, priority, charging and recharging counted)"
                            ))
                            .clicked()
                        {
                            add = Some("best".to_string());
                        }
                        for mv in ctx.my_moves.iter().rev() {
                            if ui.add(theme::ghost(&format!("+ {mv}")).small()).on_hover_text(format!("add a {mv} step against {title}")).clicked() {
                                add = Some(mv.clone());
                            }
                        }
                        add
                    };
                    // Starts with a condition: a `when … use` rule (the card's section too, if none).
                    let when_button = |ui: &mut egui::Ui| -> bool {
                        ui.add(theme::ghost("+ when").small())
                            .on_hover_text(format!("add a \"when … use\" rule against {title}: use a move whenever a condition holds"))
                            .clicked()
                    };
                    match pos {
                        Some(i) => {
                            let (default_open, n_int, n_off, n_lose, summary, missing) = {
                                let section = &parsed.sections[i];
                                let missing = ctx.missing_moves(section);
                                let open = !section.interrupts.is_empty() || section.steps.len() > 1 || section.fallback.is_some() || !section.lose.is_empty() || !missing.is_empty();
                                let n_off = section.interrupts.iter().filter(|i| i.off).count();
                                (open, section.interrupts.len(), n_off, section.lose.len(), section_summary(section), missing)
                            };
                            let id = ui.make_persistent_id(("card", t.to_string()));
                            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
                            if let Some(o) = force_open {
                                state.set_open(o);
                            }
                            // The moveset just lost a move this card uses: open it to show where.
                            if missing.iter().any(|m| lost_moves.iter().any(|l| l.eq_ignore_ascii_case(m))) {
                                state.set_open(true);
                            }
                            let mut remove = false;
                            let mut add: Option<String> = None;
                            let mut add_when = false;
                            let mut preset: Option<presets::Act> = None;
                            let card = theme::card().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                // The whole header row opens and closes the card. Registered
                                // before the row's own widgets so Clear and the arrow keep theirs.
                                let row_h = if species.is_some() { 36.0 } else { ui.spacing().interact_size.y };
                                let row = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), row_h));
                                let hit = ui.interact(row, id.with("header-hit"), egui::Sense::click());
                                if hit.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if hit.clicked() {
                                    state.toggle(ui);
                                }
                                ui.style_mut().interaction.selectable_labels = false;
                                state
                                    .show_header(ui, |ui| {
                                        sprite(ui);
                                        ui.label(egui::RichText::new(&title).bold().size(15.0).color(if orphan { theme::BAD } else { theme::TEXT }));
                                        // The buttons first, from the right; the text gets the room
                                        // left of them, so it is cut short rather than drawn under them.
                                        theme::split_row(
                                            ui,
                                            |ui| {
                                                if ui.add(theme::ghost(if orphan { "Remove" } else { "Clear" }).small()).on_hover_text("remove this section").clicked() {
                                                    remove = true;
                                                }
                                                ui.add_space(4.0);
                                                preset = presets::menu(ui, preset_id, &preset_list, true, &preset_species, &ctx);
                                                if !orphan {
                                                    ui.add_space(6.0);
                                                    add_when = when_button(ui);
                                                    add = move_buttons(ui);
                                                }
                                            },
                                            |ui| {
                                                // The level and moves get up to half the room; the
                                                // steps, in one line, what is left.
                                                let half = ui.available_width() * 0.5;
                                                ui.allocate_ui_with_layout(egui::vec2(half, ui.available_height()), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                    ui.add(egui::Label::new(egui::RichText::new(&info).size(12.0).color(if orphan { theme::BAD } else { theme::MUTED })).truncate())
                                                        .on_hover_text(&info);
                                                });
                                                if let Some(n) = losses.filter(|&n| n > 0) {
                                                    egui::Frame::new().fill(theme::BAD_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                                                        ui.label(egui::RichText::new(format!("{n} loss{}", if n == 1 { "" } else { "es" })).size(11.5).bold().color(theme::BAD));
                                                    })
                                                    .response
                                                    .on_hover_text(format!("{:.0}% of the losses in the last run ended against this Pokémon", n as f64 * 100.0 / total_losses.max(1) as f64));
                                                }
                                                if n_int > 0 {
                                                    let off = if n_off > 0 { format!(" ({n_off} off)") } else { String::new() };
                                                    theme::pill(ui, &format!("when … use ×{n_int}{off}"), theme::WARN, theme::WARN_BG);
                                                }
                                                if n_lose > 0 {
                                                    theme::pill(ui, &format!("lost when ×{n_lose}"), theme::BAD, theme::BAD_BG);
                                                }
                                                if !missing.is_empty() {
                                                    let names = missing.iter().map(|m| if m.is_empty() { "(no move)".to_string() } else { m.clone() }).collect::<Vec<_>>().join(", ");
                                                    theme::pill(ui, &format!("unknown move: {names}"), theme::BAD, theme::BAD_BG)
                                                        .on_hover_text("Your Pokémon doesn't know these moves any more; the steps or rules using them are in red");
                                                }
                                                ui.add(egui::Label::new(egui::RichText::new(summary).monospace().size(12.5).color(theme::TEXT2)).truncate());
                                            },
                                        );
                                    })
                                    .body(|ui| {
                                        if let Some(sec) = parsed.sections.get_mut(i) {
                                            form_changed |= section_ui(ui, sec, &ctx);
                                        }
                                    });
                            });
                            card_int_drop(ui, &card.response, IntList::Section(t.clone()));
                            if let Some(mv) = add
                                && let Some(sec) = parsed.sections.get_mut(i)
                            {
                                add_step(sec, &ctx, &mv);
                                form_changed = true;
                                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
                                state.set_open(true);
                                state.store(ui.ctx());
                            }
                            if add_when && let Some(sec) = parsed.sections.get_mut(i) {
                                sec.interrupts.push(new_interrupt(&ctx, &ctx.foe_moves(&t)));
                                form_changed = true;
                                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
                                state.set_open(true);
                                state.store(ui.ctx());
                            }
                            if remove {
                                parsed.sections.remove(i);
                                form_changed = true;
                            }
                            match preset.filter(|_| !remove) {
                                Some(presets::Act::Save(name)) => preset_save = Some(Preset::new(&name, &preset_species, &parsed.sections[i])),
                                Some(presets::Act::Delete(k)) => preset_delete = Some(k),
                                Some(presets::Act::Apply(k)) => match preset_list[k].section(&t) {
                                    Ok(sec) => {
                                        parsed.sections[i] = sec;
                                        form_changed = true;
                                        preset_applied = Some((preset_list[k].name.clone(), title.clone()));
                                    }
                                    Err(e) => preset_error = Some(format!("The preset \"{}\" can't be used: {e}", preset_list[k].name)),
                                },
                                None => {}
                            }
                        }
                        None => {
                            // A repeated species' own card is covered by a section for all of them.
                            let covered_by = match (&t, &species) {
                                (Target::Slot(_), Some(sp)) => parsed.sections.iter().any(|s| matches!(&s.target, Target::Species(n) if n.eq_ignore_ascii_case(&display_name(sp)))).then(|| display_name(sp)),
                                _ => None,
                            };
                            let hint = match (&t, covered_by) {
                                (Target::Default, _) => "optional; covers enemies without a section".to_string(),
                                (_, Some(n)) => format!("no section yet; the {n} (all) one covers it"),
                                _ => "no section yet".to_string(),
                            };
                            let empty = egui::Frame::new().stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(2).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    sprite(ui);
                                    ui.label(egui::RichText::new(&title).bold().size(15.0).color(theme::MUTED));
                                    theme::split_row(ui, |ui| {
                                        match presets::menu(ui, preset_id, &preset_list, false, &preset_species, &ctx) {
                                            Some(presets::Act::Apply(k)) => match preset_list[k].section(&t) {
                                                Ok(sec) => {
                                                    parsed.sections.push(sec);
                                                    form_changed = true;
                                                    preset_applied = Some((preset_list[k].name.clone(), title.clone()));
                                                }
                                                Err(e) => preset_error = Some(format!("The preset \"{}\" can't be used: {e}", preset_list[k].name)),
                                            },
                                            Some(presets::Act::Delete(k)) => preset_delete = Some(k),
                                            Some(presets::Act::Save(_)) | None => {}
                                        }
                                        ui.add_space(6.0);
                                        if when_button(ui) {
                                            // A section needs a step: `best` holds the place until a move is added.
                                            let mut sec = placeholder_section(&t);
                                            sec.interrupts.push(new_interrupt(&ctx, &ctx.foe_moves(&t)));
                                            parsed.sections.push(sec);
                                            form_changed = true;
                                        }
                                        if let Some(mv) = move_buttons(ui) {
                                            parsed.sections.push(Section { target: t.clone(), interrupts: vec![], steps: vec![ctx.new_step(&mv)], fallback: None, lose: vec![], line: 0 });
                                            form_changed = true;
                                        }
                                    }, |ui| {
                                        ui.add(egui::Label::new(egui::RichText::new(&hint).size(13.0).color(theme::FAINT)).truncate());
                                    });
                                });
                            });
                            // A rule dragged here makes the card's section.
                            card_int_drop(ui, &empty.response, IntList::Section(t.clone()));
                        }
                    }
                    ui.add_space(2.0);
                }
            });
            // An interrupt dragged from one list to another (or within one), now that both have
            // been drawn.
            if let Some(drop) = take_int_drop(ui.ctx()) {
                form_changed |= apply_int_drop(parsed, &drop);
            }
            // Variants made from a step: the strategy with that card changed, one per value.
            if let Some(sweep) = take_sweep(ui.ctx()) {
                let comments = strategy::print::leading_comments(&self.text);
                // The enemy the step is for, to tell the batch by.
                let against = match &sweep.target {
                    Target::Species(n) => n.clone(),
                    Target::Slot(n) => foe_species.get((*n as usize).wrapping_sub(1)).cloned().unwrap_or_default(),
                    Target::Default => String::new(),
                };
                swept = Some((
                    sweep
                        .sections
                        .into_iter()
                        .filter_map(|(label, sec)| {
                            let mut s = parsed.clone();
                            *s.sections.iter_mut().find(|x| x.target == sweep.target)? = sec;
                            Some((label, format!("{comments}{s}")))
                        })
                        .collect(),
                    against,
                ));
            }
        });

        if form_changed
            && let Some(parsed) = &self.parsed
        {
            self.text = format!("{}{}", strategy::print::leading_comments(&self.text), parsed);
            self.refresh_header();
            self.dirty = true;
            self.revalidate();
        }
        if let Some((made, against)) = swept {
            self.add_swept_variants(made, &against);
        }
        if toggle_text {
            self.show_text = !self.show_text;
            self.save_prefs();
        }
        match presets::take_rule_act(ui.ctx()) {
            Some(presets::RuleAct::Save(p)) => {
                let name = p.name.clone();
                presets::put_rule(&mut self.rule_presets, p);
                match presets::save_rules(&self.rule_presets) {
                    Ok(()) => self.say(format!("Saved the rule \"{name}\"; its tile beside \"+ when … use\" on any card puts it there")),
                    Err(e) => self.say(format!("Couldn't save the rule: {e:#}")),
                }
            }
            Some(presets::RuleAct::Delete(name)) => {
                self.rule_presets.retain(|p| !p.name.eq_ignore_ascii_case(&name));
                match presets::save_rules(&self.rule_presets) {
                    Ok(()) => self.say(format!("Deleted the rule preset \"{name}\"")),
                    Err(e) => self.say(format!("Couldn't save the rule presets: {e:#}")),
                }
            }
            None => {}
        }
        if let Some(p) = preset_save {
            let name = p.name.clone();
            presets::put(&mut self.presets, p);
            match presets::save(&self.presets) {
                Ok(()) => self.say(format!("Saved the preset \"{name}\"; the Presets button on any card puts it there")),
                Err(e) => self.say(format!("Couldn't save the preset: {e:#}")),
            }
        }
        if let Some(k) = preset_delete
            && k < self.presets.len()
        {
            let name = self.presets.remove(k).name;
            match presets::save(&self.presets) {
                Ok(()) => self.say(format!("Deleted the preset \"{name}\"")),
                Err(e) => self.say(format!("Couldn't save the presets: {e:#}")),
            }
        }
        if let Some((name, card)) = preset_applied {
            self.say(format!("Put the preset \"{name}\" on {card}"));
        }
        if let Some(e) = preset_error {
            self.say(e);
        }
        if reload && let Some(p) = self.strategy_path.clone() {
            self.read_strategy_file(p);
        }
        if keep_mine {
            self.strategy_mtime = self.strategy_path.as_deref().and_then(mtime);
            self.disk_conflict = false;
        }
        if bring_back {
            self.bring_back();
        }
        if dismiss {
            self.put_aside = None;
        }
        if clear {
            self.clear_strategy();
            self.revalidate();
            self.say("Cleared the strategy (3 Strategy can bring the old one back)");
        }
        if reset {
            self.start_fresh("Reset to defaults");
            self.revalidate();
            self.say("Reset the strategy to the defaults (3 Strategy can bring the old one back)");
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
        if plan_graphic {
            self.export_graphic(graphics_ui::Graphic::Plan);
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Results

    /// Step 3: how many battles and the rest of the run settings, with Run and + Queue.
    fn run_card(&mut self, ui: &mut egui::Ui) {
        let mut run = false;
        let mut queue = false;
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Run settings").bold().size(13.0));
                    self.run_settings_ui(ui);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let reason = self.not_ready_reason();
                    if self.job.is_none() {
                        let b = ui.add_enabled(reason.is_none(), theme::run("▶  Run"));
                        let b = match reason {
                            Some(why) => b.on_disabled_hover_text(why),
                            None => b.on_hover_text("Ctrl+Enter or F5"),
                        };
                        run = b.clicked();
                    }
                    let why = self.not_queueable_reason();
                    let b = ui.add_enabled(why.is_none(), theme::ghost("+ Queue").big());
                    let b = match why {
                        Some(w) => b.on_disabled_hover_text(w),
                        None => b.on_hover_text("Run it later with other tests (Queue)"),
                    };
                    queue = b.clicked();
                });
            });
        });
        if queue {
            let spec = self.current_spec();
            self.add_to_queue(spec);
        }
        if run {
            self.start_job();
        }
    }

    /// 4 Test: the settings and Run. The results have their own tab.
    fn run_screen(&mut self, ui: &mut egui::Ui) {
        let mut see = false;
        egui::ScrollArea::vertical().id_salt("run").show(ui, |ui| {
            self.run_card(ui);
            ui.add_space(12.0);
            self.compare_card(ui);
            ui.add_space(12.0);
            self.levels_card(ui);
            ui.add_space(12.0);
            self.evs_card(ui);
            ui.add_space(12.0);
            self.pps_card(ui);
            ui.add_space(12.0);
            self.route_test_card(ui);
            ui.add_space(12.0);
            if let Some(j) = &self.job {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("Running: {} of {} battles done; the results open when it finishes (Esc stops).", j.progress.lock().unwrap().done, j.max_runs));
                });
            } else if let Some(r) = &self.results {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Last run: {:.1}% of {} battles", r.summary.win_rate * 100.0, library::group(r.records.len() as u64))).color(theme::MUTED));
                    if ui.add(theme::ghost("See the results")).clicked() {
                        see = true;
                    }
                });
            }
        });
        if see {
            self.screen = Screen::Results;
        }
    }

    /// Results: the last run (or one opened from History), using the whole page.
    fn results_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(game) = self.game.clone().filter(|_| self.results.is_some()) else {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                if self.pending_results.is_some() {
                    ui.spinner();
                    ui.label(egui::RichText::new("Loading the result's battle…").color(theme::MUTED));
                } else {
                    ui.label(egui::RichText::new("No results yet").bold().size(16.0));
                    ui.label(egui::RichText::new("Set up the run on 4 Test, then press Run (Ctrl+Enter) with a loaded battle and a valid strategy.").color(theme::MUTED));
                }
                if let Some(j) = &self.job {
                    ui.add_space(8.0);
                    ui.label(format!("Running: {} battles done so far…", j.progress.lock().unwrap().done));
                }
            });
            return;
        };
        let mut watch: Option<(u64, Option<u32>)> = None;
        let mut export: Option<u64> = None;
        let mut video: Option<u64> = None;
        let mut run_again = false;
        let mut new_seed = false;
        let mut export_json = false;
        let mut results_graphic = false;
        let mut copy = false;
        let mut reset_action: Option<ResetAction> = None;

        egui::ScrollArea::vertical().id_salt("results").show(ui, |ui| {
            // Where the page starts and how much of it the window shows, so the runs table can
            // take what is left.
            let top = ui.cursor().min.y;
            let view_h = ui.clip_rect().height();
            let r = self.results.as_ref().unwrap();
            let s = &r.summary;
            let export_problem = sim::replay::export_problem(r.mode, r.turbo);

            // ------------------------------------------------------------------ Hero
            // The win rate as an STP headline, your Pokémon's art in the card's top-right
            // corner; the tiles beside it as tall as it (or it as tall as them).
            let me = self.prepared.as_ref().map(|p| p.info.me.species_name.clone());
            let mut same = theme::SameHeight::new(ui, "hero");
            ui.horizontal_top(|ui| {
                let total = ui.available_width();
                let hero_w = (total * 0.52).max(360.0);
                same.card(ui, theme::card().inner_margin(egui::Margin::symmetric(22, 18)), |ui| {
                    ui.set_width(hero_w - 44.0);
                    let art = ui.painter().add(egui::Shape::Noop);
                    let headline = ui.vertical(|ui| {
                    let caption = theme::caption(ui, &format!("Win rate · {} decided battles", library::group(s.wins + s.losses + s.draws))).rect;
                    let mut job = egui::text::LayoutJob::default();
                    let big = |size: f32| egui::TextFormat { font_id: theme::bold(size), color: theme::accent(), valign: egui::Align::BOTTOM, ..Default::default() };
                    job.append(&format!("{:.1}", s.win_rate * 100.0), 0.0, big(92.0));
                    job.append("%", 2.0, big(46.0));
                    let headline = caption.union(ui.label(job).rect);
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        theme::plate(ui, &format!("95% CI  {:.1} – {:.1}", s.ci_low * 100.0, s.ci_high * 100.0), 14.0, theme::TEXT, egui::Color32::from_white_alpha(20));
                        // Against the previous run: the number that matters when tuning a strategy.
                        if let [.., before, last] = &self.history[..] {
                            let d = (last.win_rate - before.win_rate) * 100.0;
                            let real = last.differs_from(before);
                            let color = match (real, d > 0.0) {
                                (false, _) => theme::MUTED,
                                (true, true) => theme::GOOD,
                                (true, false) => theme::BAD,
                            };
                            theme::plate(ui, &format!("{d:+.1} PTS"), 14.0, color, theme::alpha(color, 0.18));
                            let verdict = if real { "a real difference" } else { "within chance; run more battles to tell" };
                            ui.label(egui::RichText::new(format!("vs previous run ({:.1}%) · {verdict}", before.win_rate * 100.0)).size(12.5).color(theme::MUTED));
                        }
                    });
                    // The interval on a 0-100 track.
                    ui.add_space(4.0);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.add(egui::Shape::convex_polygon(theme::slanted(rect, 5.0), egui::Color32::from_white_alpha(14), egui::Stroke::NONE));
                    let x0 = rect.min.x + rect.width() * s.ci_low as f32;
                    let x1 = (rect.min.x + rect.width() * s.ci_high as f32).max(x0 + 4.0);
                    p.rect_filled(egui::Rect::from_min_max(egui::pos2(x0, rect.min.y), egui::pos2(x1, rect.max.y)), 0.0, theme::GOOD);
                    let xm = rect.min.x + rect.width() * s.win_rate as f32;
                    p.rect_filled(egui::Rect::from_center_size(egui::pos2(xm, rect.center().y), egui::vec2(3.0, 18.0)), 0.0, theme::TEXT);
                    let (row, _) = ui.allocate_exact_size(egui::vec2(rect.width(), 14.0), egui::Sense::hover());
                    for (t, align) in [("0", egui::Align2::LEFT_CENTER), ("50", egui::Align2::CENTER_CENTER), ("100", egui::Align2::RIGHT_CENTER)] {
                        let x = match align {
                            egui::Align2::LEFT_CENTER => row.left(),
                            egui::Align2::CENTER_CENTER => row.center().x,
                            _ => row.right(),
                        };
                        ui.painter().text(egui::pos2(x, row.center().y), align, t, egui::FontId::proportional(11.0), theme::FAINT);
                    }
                    let edited = self.validated.as_ref().is_some_and(|v| v.to_string() != r.strategy.to_string());
                    if edited {
                        ui.label(egui::RichText::new("The strategy has changed since this run: Run again to see the new numbers.").size(12.5).color(theme::WARN));
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let again = if edited { theme::action("Run again") } else { theme::ghost("Run again") };
                        if ui.add_enabled(self.job.is_none(), again).on_hover_text("Same seed and settings, with the strategy as it is now").clicked() {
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
                        if ui.add(theme::ghost("Graphic…")).on_hover_text("These results as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                            results_graphic = true;
                        }
                    });
                    headline
                    })
                    .inner;
                    // The art in the card's top-right corner, level with the caption and the
                    // headline (above the interval's track): no bigger than the picture's own
                    // pixels, which blur when stretched, and smaller when the headline leaves
                    // less room beside it.
                    if let Some(at) = me.as_deref().and_then(|m| hero_art(ui, m, ui.min_rect(), headline)) {
                        ui.painter().set(art, at);
                    }
                });
                // Stat tiles: three rows.
                const ROWS: f32 = 3.0;
                const GAP: f32 = 10.0;
                let tile_w = ((ui.available_width() - 2.0 * GAP) / 3.0).max(80.0);
                let tile_h = ((same.target() - GAP * (ROWS - 1.0)) / ROWS).max(0.0);
                let mut tallest_tile: f32 = 0.0;
                egui::Grid::new("tiles").num_columns(3).spacing([GAP, GAP]).show(ui, |ui| {
                    let mut tile = |ui: &mut egui::Ui, label: &str, value: String, color: egui::Color32, size: f32| {
                        let frame = theme::tile();
                        let extra = frame.total_margin().sum().y;
                        frame
                            .show(ui, |ui| {
                                ui.set_width(tile_w - 28.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    theme::caption(ui, label);
                                    ui.label(egui::RichText::new(value).font(theme::bold(size)).color(color));
                                });
                                tallest_tile = tallest_tile.max(ui.min_rect().height() + extra);
                                theme::stretch_to(ui, tile_h - extra);
                            })
                            .response
                    };
                    tile(ui, "Wins", library::group(s.wins), theme::GOOD, 28.0);
                    tile(ui, "Losses", library::group(s.losses), theme::BAD, 28.0);
                    tile(ui, "Stalled", library::group(s.stalled), if s.stalled > 0 { theme::WARN } else { theme::TEXT }, 28.0);
                    ui.end_row();
                    tile(ui, "Speed", format!("{} /s", library::group_decimal(r.records.len() as f64 / r.elapsed.max(1e-9), 1)), theme::TEXT, 18.0).on_hover_text("Battles a second");
                    tile(ui, "RNG · seed", format!("{} · {}", crate::library::mode_name(r.mode), r.seed), theme::TEXT, 18.0);
                    let secs = r.elapsed as u64;
                    tile(ui, "Elapsed", if secs >= 60 { format!("{}m {:02}s", secs / 60, secs % 60) } else { format!("{:.1}s", r.elapsed) }, theme::TEXT, 18.0);
                    ui.end_row();
                    // How long the battles take, in the game's own frames.
                    let [wins, losses] = r.frames;
                    let frames = |x: Option<(f64, f64)>| x.map(|(mean, median)| format!("{} · {}", library::group(mean.round() as u64), library::group(median.round() as u64))).unwrap_or_else(|| "-".into());
                    let note = if r.turbo { "\nTurbo was on: the game's fixed delays were cut, so these are shorter than on the console." } else { "" };
                    tile(ui, "Win length", frames(wins), theme::GOOD, 18.0)
                        .on_hover_text(format!("Frames from the first turn to the last enemy fainting, over the wins: average · median.{note}"));
                    tile(ui, "Loss length", frames(losses), theme::BAD, 18.0)
                        .on_hover_text(format!("Frames from the first turn to your Pokémon fainting, over the losses: average · median.{note}"));
                    let time = |x: Option<(f64, f64)>| x.map(|(mean, _)| at_4x(mean)).unwrap_or_else(|| "-".into());
                    tile(ui, "At 4x · win · loss", format!("{} · {}", time(wins), time(losses)), theme::TEXT, 18.0)
                        .on_hover_text(format!("The average battle's length played at four times the console's speed ({FRAMES_PER_SECOND} frames a second).{note}"));
                    ui.end_row();
                });
                same.measured(ROWS * tallest_tile + GAP * (ROWS - 1.0));
            });
            same.finish(ui);

            // ------------------------------------------------------------------ Time to win
            ui.add_space(4.0);
            self.time_to_win_ui(ui, r, &mut reset_action);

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
                            ExampleKind::StatusLoss { .. } => (theme::BAD, theme::BAD_BG, theme::BORDER2),
                            ExampleKind::StatusWin { .. } => (theme::GOOD, theme::GOOD_BG, theme::BORDER2),
                            ExampleKind::OutOfAttacksLoss => (theme::BAD, theme::BAD_BG, theme::BAD_BORDER),
                            ExampleKind::StruggleLoss => (theme::BAD, theme::BAD_BG, theme::BORDER2),
                            ExampleKind::StruggleWin => (theme::GOOD, theme::GOOD_BG, theme::BORDER2),
                            ExampleKind::LevelUp { .. } => (theme::accent(), theme::WARN_BG, theme::BORDER2),
                        };
                        let short = match &e.kind {
                            &ExampleKind::LossTo { foe_slot } => {
                                let foe = self.prepared.as_ref().and_then(|p| p.info.foe_party.get(foe_slot as usize)).map(|m| display_name(&m.species_name)).unwrap_or_else(|| format!("#{}", foe_slot + 1));
                                format!("Loss to {foe}")
                            }
                            ExampleKind::CritLoss => "Crit loss".to_string(),
                            ExampleKind::Win => "Typical win".to_string(),
                            ExampleKind::StatusLoss { status } => format!("Loss while {}", sim::stats::status_word(status)),
                            ExampleKind::StatusWin { status } => format!("Win while {}", sim::stats::status_word(status)),
                            ExampleKind::OutOfAttacksLoss => "Loss out of attacks".to_string(),
                            ExampleKind::StruggleLoss => "Loss using Struggle".to_string(),
                            ExampleKind::StruggleWin => "Win using Struggle".to_string(),
                            ExampleKind::LevelUp { level } => format!("Level-up to {level}"),
                        };
                        let b = ui.add(theme::tinted(&format!("▶ {short} · run {}", library::group(e.run)), fg, bg, border));
                        let b = b.on_hover_text(format!("{}\nWatches it from the start; Go jumps to turn {}. Right-click for the turn log.", e.label, e.key_turn));
                        if b.clicked() {
                            watch = Some((e.run, Some(e.key_turn)));
                        }
                        if b.secondary_clicked() {
                            self.selected = Some(e.run);
                        }
                    }
                    ui.label(egui::RichText::new("one loss to each enemy, a loss to a crit, a typical win, a loss and a win with a status, a loss out of attacks, a loss and a win using Struggle, each level-up").size(12.0).color(theme::FAINT));
                });
            }

            // ------------------------------------------------------------------ Level-ups
            if !s.level_ups.is_empty() {
                ui.add_space(4.0);
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Level-ups").bold().size(13.0));
                        ui.label(egui::RichText::new("where in the battle your Pokémon levels up, and the moves it learns (set on 3 Strategy, Level-up moves)").size(12.0).color(theme::MUTED));
                    });
                    egui::Grid::new("level-ups").striped(true).num_columns(5).spacing([14.0, 3.0]).show(ui, |ui| {
                        for h in ["Level-up", "Battles", "Turn of the knockout", "Won / lost", ""] {
                            ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                        }
                        ui.end_row();
                        for c in &s.level_ups {
                            ui.label(egui::RichText::new(display_name(&c.label)).color(theme::accent()));
                            ui.label(format!("{} of {} ({:.0}%)", library::group(c.count), library::group(s.runs), c.count as f64 * 100.0 / s.runs.max(1) as f64));
                            ui.label(if c.turns.0 == c.turns.1 { format!("{}", c.turns.0) } else { format!("{} – {}", c.turns.0, c.turns.1) });
                            ui.label(format!("{} / {}", library::group(c.wins), library::group(c.losses)));
                            let key = r.records.iter().find(|x| x.run == c.run).and_then(|x| x.level_ups.iter().find(|l| l.level == c.level)).map_or(c.turns.0, |l| l.turn);
                            let run = library::group(c.run);
                            if ui.add(theme::ghost(&format!("▶ run {run}")).small()).on_hover_text(format!("Watch run {run} from turn {key}, the knockout that levels it up")).clicked() {
                                watch = Some((c.run, Some(key)));
                            }
                            ui.end_row();
                        }
                    });
                });
            }

            // ------------------------------------------------------------------ Charts
            ui.add_space(4.0);
            let mut same = theme::SameHeight::new(ui, "charts");
            ui.columns(3, |cols| {
                same.card(&mut cols[0], theme::card(), |ui| {
                    ui.set_width(ui.available_width());
                    crate::charts::ranking(ui, "Who beats you", &format!("{} losses", library::group(s.losses)), &s.losses_by_foe.iter().map(|c| (display_name(&c.label), c.count)).collect::<Vec<_>>(), theme::BAD);
                });
                same.card(&mut cols[1], theme::card(), |ui| {
                    ui.set_width(ui.available_width());
                    crate::charts::bars(ui, "Losses by cause", &s.losses_by_cause.iter().take(8).map(|c| (display_name(&c.label), c.count)).collect::<Vec<_>>(), theme::BAD);
                });
                same.card(&mut cols[2], theme::card(), |ui| {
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
                        ui.label(egui::RichText::new(format!("{} run{} used a fallback move (no PP or disabled)", library::group(s.runs_with_fallbacks), if s.runs_with_fallbacks == 1 { "" } else { "s" })).size(12.0).color(theme::WARN));
                    }
                    if s.out_of_attacks_losses > 0 {
                        let n = s.out_of_attacks_losses;
                        ui.label(egui::RichText::new(format!("{} loss{} out of attacks, before using Struggle", library::group(n), if n == 1 { "" } else { "es" })).size(12.0).color(theme::BAD));
                    }
                    if s.struggle_wins + s.struggle_losses > 0 {
                        ui.label(egui::RichText::new(format!("Came to Struggle: {} won, {} lost", library::group(s.struggle_wins), library::group(s.struggle_losses))).size(12.0).color(theme::WARN));
                    }
                });
            });
            same.finish(ui);

            // ------------------------------------------------------------------ Runs
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::ZERO).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Runs").bold().size(13.0));
                        // A strip of choices: its counts short (3.3k); the tiles above have them in full.
                        let items = [
                            (format!("losses {}", library::short_count(s.losses)), self.filter == Filter::Losses),
                            (format!("wins {}", library::short_count(s.wins)), self.filter == Filter::Wins),
                            (format!("stalled {}", library::short_count(s.stalled)), self.filter == Filter::Stalled),
                            ("all".to_string(), self.filter == Filter::All),
                        ];
                        if let Some(i) = theme::segmented(ui, &items) {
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
                let order = r.order(self.filter, self.sort, self.foe_filter);
                // The rest of the window, less the selected run's log below it; at least 240.
                let used = ui.cursor().min.y - top;
                let log = if self.selected.is_some() { 300.0 } else { 0.0 };
                let height = (view_h - used - log - 24.0).max(240.0);
                // Only the rows in view are laid out, so every battle can be listed.
                egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
                    const GAP: f32 = 14.0;
                    let (mut widths, mut row_h) = r.columns.get();
                    row_h = row_h.max(ui.spacing().interact_size.y);
                    table_row(ui, &mut widths, GAP, row_h, false, |i, ui| {
                        let h = ["Run", "Result", "Turns", "Enemy at end", "KO by", "Your HP", ""][i];
                        ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                    });
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let mut tallest = row_h;
                    egui::ScrollArea::vertical().id_salt("runs").max_height(height - row_h - 4.0).show_rows(ui, row_h, order.len(), |ui, range| {
                        for n in range {
                            let x = &r.records[order[n]];
                            ui.push_id(x.run, |ui| {
                                tallest = tallest.max(table_row(ui, &mut widths, GAP, row_h, n % 2 == 1, |i, ui| match i {
                                    0 => {
                                        let resp = ui.selectable_label(self.selected == Some(x.run), egui::RichText::new(library::group(x.run)).monospace());
                                        if resp.clicked() {
                                            self.selected = Some(x.run);
                                        }
                                        if resp.double_clicked() {
                                            watch = Some((x.run, None));
                                        }
                                    }
                                    1 => {
                                        let (label, color) = match x.outcome {
                                            Outcome::Win => ("Win", theme::GOOD),
                                            Outcome::Loss => ("Loss", theme::BAD),
                                            Outcome::Stalled => ("Stalled", theme::WARN),
                                            _ => ("Draw", theme::MUTED),
                                        };
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(egui::RichText::new(label).color(color));
                                        run_flags(ui, &game, x);
                                    }
                                    2 => {
                                        ui.label(egui::RichText::new(x.turns.to_string()).monospace());
                                    }
                                    3 => {
                                        ui.label(format!("#{} {}", x.foe_slot + 1, display_name(game.data.species_name(x.foe_species))));
                                    }
                                    4 => match (&x.ko, &x.gave_up) {
                                        (Some(k), _) => {
                                            // The move, then what else was against me: a crit, my status.
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            ui.label(if k.move_id != 0 { display_name(game.data.move_name(k.move_id)) } else { "residual".into() });
                                            if k.crit {
                                                theme::pill(ui, "crit", theme::BAD, theme::BAD_BG);
                                            }
                                            for s in ko_conditions(k) {
                                                theme::pill(ui, s, theme::WARN, theme::WARN_BG);
                                            }
                                        }
                                        (None, Some(rule)) => {
                                            ui.label(egui::RichText::new("counted as lost").color(theme::BAD)).on_hover_text(rule);
                                        }
                                        (None, None) => {
                                            ui.label("-");
                                        }
                                    },
                                    5 => {
                                        ui.label(egui::RichText::new(format!("{}/{}", x.my_hp, x.my_max_hp)).monospace());
                                    }
                                    _ => {
                                        if ui.add(theme::ghost("▶ watch").small()).clicked() {
                                            watch = Some((x.run, None));
                                        }
                                        if ui.add(theme::ghost("video…").small()).on_hover_text("Write an MP4 of this battle").clicked() {
                                            video = Some(x.run);
                                        }
                                        let b = ui.add_enabled(export_problem.is_none(), theme::ghost(".replay…").small());
                                        let b = match export_problem {
                                            Some(why) => b.on_disabled_hover_text(why),
                                            None => b.on_hover_text("Write a Super Shuckie replay file of this battle"),
                                        };
                                        if b.clicked() {
                                            export = Some(x.run);
                                        }
                                    }
                                }));
                            });
                        }
                    });
                    r.columns.set((widths, tallest));
                });
                if let Some(sel) = self.selected
                    && let Some(rec) = r.records.iter().find(|x| x.run == sel)
                {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("Run {} · turn log", library::group(sel))).bold().size(13.0));
                            let how = match (&rec.outcome, &rec.ko) {
                                (Outcome::Loss, None) if rec.gave_up.is_some() => format!("Counted as lost on turn {}: {}", rec.turns, rec.gave_up.as_deref().unwrap_or_default()),
                                (Outcome::Loss, Some(k)) if k.move_id != 0 => format!(
                                    "Loss on turn {} to {}'s {}{}{}",
                                    rec.turns,
                                    display_name(game.data.species_name(k.foe_species)),
                                    display_name(game.data.move_name(k.move_id)),
                                    if k.crit { " (crit)" } else { "" },
                                    match ko_conditions(k).as_slice() {
                                        [] => String::new(),
                                        c => format!(", while {}", c.join(" and ")),
                                    }
                                ),
                                (Outcome::Win, _) => format!("Win after {} turns with {}/{} HP", rec.turns, rec.my_hp, rec.my_max_hp),
                                (o, _) => format!("{o:?} after {} turns{}", rec.turns, rec.stall_reason.as_ref().map(|r| format!(" ({r})")).unwrap_or_default()),
                            };
                            ui.label(egui::RichText::new(how).color(theme::MUTED).size(13.0));
                            run_flags(ui, &game, rec);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(theme::ghost("▶ Watch this run")).clicked() {
                                    watch = Some((sel, None));
                                }
                                if ui.add(theme::ghost("Export video…")).on_hover_text("Write an MP4 of this battle").clicked() {
                                    video = Some(sel);
                                }
                            });
                        });
                        egui::ScrollArea::vertical().id_salt("sel-log").max_height(220.0).show(ui, |ui| {
                            if rec.log.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!("No turn log kept: a test across levels, EVs or PP keeps the first {} battles' at each value, a comparison or a route the first {}, and a saved run as many as Settings (Disk space) says. Watch this run to see it played.", library::group(crate::compare::LOGGED), library::group(crate::compare::LOGGED_VARIANT)))
                                        .color(theme::FAINT),
                                );
                            } else {
                                turn_log_ui(ui, &game, rec, None);
                            }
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
        if let Some(i) = video {
            self.export_video(i);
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
        if results_graphic {
            self.export_graphic(graphics_ui::Graphic::Results);
        }
        if copy {
            let text = self.summary_text();
            ctx.copy_text(text);
            self.say("Summary copied to the clipboard");
        }
        if let Some(a) = reset_action {
            self.reset_action(a);
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Settings, Tests, Results, Queue

    fn page_title(ui: &mut egui::Ui, title: &str, about: &str) {
        theme::title(ui, title, about);
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        let mut reload = false;
        egui::ScrollArea::vertical().id_salt("settings").show(ui, |ui| {
            Self::page_title(ui, "Settings", "Remembered between launches; every new run starts from them.");
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Runs").bold().size(14.0));
                self.run_settings_ui(ui);
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.storage_card(ui);
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Strategy editor").bold().size(14.0));
                if ui.checkbox(&mut self.show_text, "Show the strategy's text beside the cards").on_hover_text("The cards and the text edit the same strategy; Show text on 3 Strategy does the same").changed() {
                    self.save_prefs();
                }
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Look").bold().size(14.0));
                ui.horizontal(|ui| {
                    if ui
                        .checkbox(&mut self.prefs.run_colour, "Colour the app by your Pokémon")
                        .on_hover_text("The accent takes the loaded Pokémon's colour, from its picture, as the Scott's Thoughts graphics colour each run. Off: always gold.")
                        .changed()
                    {
                        self.save_prefs();
                    }
                    let c = self.run_colour();
                    let (r, _) = ui.allocate_exact_size(egui::vec2(46.0, 18.0), egui::Sense::hover());
                    // A flat swatch: the slant is kept for toggles.
                    ui.painter().rect_filled(r, 2.0, c);
                });
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.roms_card(ui);
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Starting the battle").bold().size(14.0));
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Opener").color(theme::MUTED));
                    ui.add(theme::text_field(&mut self.opener).font(egui::TextStyle::Monospace).desired_width(80.0)).on_hover_text("Buttons pressed until the battle starts, e.g. a,a,b");
                });
                ui.add_enabled(!self.accurate_time, egui::Checkbox::new(&mut self.fast, "Instant text, no animations (same outcomes, much faster)"))
                    .on_disabled_hover_text("off with accurate time accounting (run settings), which plays the game's own text speed and animations");
                let set_by_hand = !(self.rom.trim().is_empty() && self.sym.trim().is_empty() && self.boot_rom.trim().is_empty());
                egui::CollapsingHeader::new(egui::RichText::new(if set_by_hand { "Game files set by hand (in use)" } else { "Set the game files by hand" }).size(12.5).color(if set_by_hand { theme::WARN } else { theme::MUTED }))
                    .id_salt("paths-by-hand")
                    .default_open(set_by_hand)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Only to force a particular ROM or symbol file for every save state; blank finds them in the ROM folders.")
                                .color(theme::MUTED)
                                .size(12.5),
                        );
                        if let Some(g) = &self.game {
                            ui.label(egui::RichText::new(format!("Using {}: {} with {}", g.kind.title(), g.paths.rom.display(), g.paths.sym.display())).color(theme::MUTED).size(12.0));
                        }
                        egui::Grid::new("paths").num_columns(3).spacing([8.0, 6.0]).show(ui, |ui| {
                            let pick = |ui: &mut egui::Ui, label: &str, value: &mut String, ext: &[&str]| {
                                ui.label(egui::RichText::new(label).color(theme::MUTED));
                                ui.add(theme::text_field(value).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                if ui.add(theme::ghost("…").small()).clicked()
                                    && let Some(p) = rfd::FileDialog::new().add_filter(label, ext).pick_file()
                                {
                                    *value = p.display().to_string();
                                }
                                ui.end_row();
                            };
                            pick(ui, "ROM", &mut self.rom, &sim::roms::ROM_EXTENSIONS);
                            pick(ui, "Symbols", &mut self.sym, &["sym", "syms", "txt"]);
                            pick(ui, "Boot ROM", &mut self.boot_rom, &["bin"]);
                        });
                        if set_by_hand && ui.add(theme::ghost("Clear (find them by themselves)").small()).clicked() {
                            self.rom.clear();
                            self.sym.clear();
                            self.boot_rom.clear();
                            reload = true;
                        }
                    });
                if ui.add(theme::ghost("Reload the battle with these settings")).clicked() {
                    reload = true;
                }
            });
            ui.add_space(4.0);
            theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Where things are kept").bold().size(14.0));
                if let Some(dir) = prefs::dir() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(dir.display().to_string()).monospace().size(12.5).color(theme::TEXT2));
                        if ui.add(theme::ghost("Open folder").small()).clicked() {
                            let _ = std::fs::create_dir_all(&dir);
                            issues_screen::open_path(&dir);
                        }
                    });
                    ui.label(egui::RichText::new("Saved tests in tests, every finished run in results, the queue in queue.json.").color(theme::MUTED).size(12.5));
                }
            });
        });
        if reload {
            self.save_prefs();
            self.load_setup();
            self.screen = Screen::Load;
        }
    }

    /// One saved, queued or past test: name, battle, settings, and the strategy on hover.
    /// A test's name, battle, settings and files, on two lines; short of room the battle and the
    /// file names are cut short (the whole of each on hover).
    fn spec_lines(ui: &mut egui::Ui, spec: &TestSpec) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&spec.name).bold().size(14.0));
            ui.add(egui::Label::new(egui::RichText::new(&spec.battle).color(theme::MUTED).size(12.5)).truncate());
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(spec.settings_text()).size(12.5).color(theme::TEXT2));
            ui.label(egui::RichText::new("·").color(theme::FAINT));
            let file = spec.strategy_path.as_deref().map(prefs::file_name).unwrap_or_else(|| "unsaved strategy".into());
            ui.add(egui::Label::new(egui::RichText::new(file).monospace().size(12.0).color(theme::MUTED)).truncate()).on_hover_ui(|ui| {
                ui.label(egui::RichText::new(&spec.strategy).monospace().size(12.0));
            });
            ui.label(egui::RichText::new("·").color(theme::FAINT));
            ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&spec.state)).monospace().size(12.0).color(theme::MUTED)).truncate()).on_hover_text(&spec.state);
        });
    }

    fn tests_screen(&mut self, ui: &mut egui::Ui) {
        self.scan_library(ui.ctx());
        let mut open: Option<TestSpec> = None;
        let mut queue: Option<TestSpec> = None;
        let mut delete: Option<PathBuf> = None;
        let mut save = false;
        egui::ScrollArea::vertical().id_salt("tests").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| Self::page_title(ui, "Tests", "A test is a battle, a strategy and run settings, saved together. Open one to change it, or queue it."));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let b = ui.add_enabled(!self.state.trim().is_empty(), theme::ghost(&format!("Save \"{}\"", self.test_title())));
                    if b.on_hover_text("Save the test being built (same as Save test at the top of Build)").clicked() {
                        save = true;
                    }
                });
            });
            if self.library_empty(self.tests.is_empty()) {
                ui.label(egui::RichText::new("No saved tests yet. Build one (1 Load to 4 Test) and press Save test on 6 Save.").color(theme::FAINT));
            }
            for t in &self.tests {
                theme::card().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::card_row(
                        ui,
                        &t.path,
                        |ui| Self::spec_lines(ui, &t.spec),
                        |ui| {
                            if ui.add(theme::ghost("Delete").small()).clicked() {
                                delete = Some(t.path.clone());
                            }
                            if ui.add(theme::ghost("+ Queue")).on_hover_text("Run it later with other tests").clicked() {
                                queue = Some(t.spec.clone());
                            }
                            if ui.add(theme::ghost("Open")).on_hover_text("Load it into Build to change or run it").clicked() {
                                open = Some(t.spec.clone());
                            }
                            ui.label(egui::RichText::new(format!("saved {}", crate::issues::ago(&t.saved))).size(12.0).color(theme::FAINT));
                        },
                    );
                });
                ui.add_space(2.0);
            }
        });
        if save {
            self.save_test();
        }
        if let Some(spec) = open {
            self.apply_spec(&spec);
            self.screen = Screen::Strategy;
        }
        if let Some(spec) = queue {
            self.add_to_queue(spec);
        }
        if let Some(p) = delete {
            if let Err(e) = library::delete(&p) {
                self.say(format!("{e:#}"));
            }
            self.last_scan = None;
        }
    }

    /// This session's runs, newest first, each against the one before it.
    fn session_card(&self, ui: &mut egui::Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("This session").bold().size(13.0));
                ui.label(egui::RichText::new("every run since the app opened, newest first; \"changed\" lists the sections edited since the run before").size(12.0).color(theme::FAINT));
            });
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
                    ui.allocate_ui_with_layout(egui::vec2(320.0, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(&changed).size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(&changed);
                    });
                    ui.label(egui::RichText::new(e.decided.to_string()).monospace().size(12.5));
                    ui.label(egui::RichText::new(format!("{:.1}%", e.win_rate * 100.0)).bold());
                    ui.label(egui::RichText::new(format!("{:.1} – {:.1}", e.ci_low * 100.0, e.ci_high * 100.0)).size(12.5).color(theme::MUTED));
                    match prev {
                        Some(p) => {
                            let d = (e.win_rate - p.win_rate) * 100.0;
                            let color = if !e.differs_from(p) { theme::MUTED } else if d > 0.0 { theme::GOOD } else { theme::BAD };
                            ui.label(egui::RichText::new(format!("{d:+.1}")).monospace().color(color)).on_hover_text(if e.differs_from(p) { "a real difference (95%)" } else { "within chance" });
                        }
                        None => {
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
        });
    }

    /// History: this session's runs compared, then every finished run kept on disk.
    fn history_screen(&mut self, ui: &mut egui::Ui) {
        self.scan_library(ui.ctx());
        let mut open: Option<ResultMeta> = None;
        let mut delete: Option<PathBuf> = None;
        let mut disk_space = false;
        let mut heights = std::mem::take(&mut self.card_heights);
        egui::ScrollArea::vertical().id_salt("past").show(ui, |ui| {
            Self::page_title(ui, "History", "Every finished run, newest first, from Run and from the queue. Open one to see its battles again.");
            if let Some((line, over)) = self.storage_line() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(line).size(12.5).color(if over { theme::WARN } else { theme::MUTED }));
                    if ui.add(theme::ghost("Disk space…").small()).on_hover_text("Set how much to keep, and clear old runs (Settings)").clicked() {
                        disk_space = true;
                    }
                });
                ui.add_space(4.0);
            }
            if !self.history.is_empty() {
                self.session_card(ui);
                ui.add_space(10.0);
                ui.label(egui::RichText::new("All runs").bold().size(14.0));
                ui.add_space(2.0);
            }
            if self.library_empty(self.past.is_empty()) {
                ui.label(egui::RichText::new("Nothing yet: results appear here as runs finish.").color(theme::FAINT));
            }
            // Only the cards in view (and a screen's worth around it) are laid out; the others
            // keep the height they had when last drawn.
            let view = ui.clip_rect().expand2(egui::vec2(0.0, ui.clip_rect().height()));
            for m in &self.past {
                let top = ui.cursor().min.y;
                if let Some(&h) = heights.get(&m.dir)
                    && (top + h < view.top() || top > view.bottom())
                {
                    ui.add_space(h);
                    continue;
                }
                ui.push_id(&m.dir, |ui| theme::card().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::card_row(
                        ui,
                        &m.dir,
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(110.0);
                                    ui.label(egui::RichText::new(format!("{:.1}%", m.win_rate * 100.0)).bold().size(22.0));
                                    ui.label(egui::RichText::new(format!("{:.1} – {:.1}", m.ci_low * 100.0, m.ci_high * 100.0)).size(12.0).color(theme::MUTED)).on_hover_text("95% interval");
                                });
                                ui.vertical(|ui| {
                                    Self::spec_lines(ui, &m.spec);
                                    let mut parts = vec![format!("{} battles", library::group(m.battles)), format!("{} wins", library::group(m.wins)), format!("{} losses", library::group(m.losses))];
                                    if m.stalled > 0 {
                                        parts.push(format!("{} stalled", library::group(m.stalled)));
                                    }
                                    parts.push(m.records_size.map(crate::storage::size).unwrap_or_else(|| "battles cleared".into()));
                                    ui.label(egui::RichText::new(parts.join(" · ")).size(12.5).color(theme::MUTED));
                                });
                            });
                        },
                        |ui| {
                            if ui.add(theme::ghost("Delete").small()).clicked() {
                                delete = Some(m.dir.clone());
                            }
                            if ui.add(theme::ghost("Folder").small()).on_hover_text(m.dir.display().to_string()).clicked() {
                                issues_screen::open_path(&m.dir);
                            }
                            let tip = if m.records_size.is_some() { "Load its battle and strategy, and show these results under Results" } else { "Load its battle and strategy, to run again (its battles were cleared)" };
                            if ui.add(theme::ghost("Open")).on_hover_text(tip).clicked() {
                                open = Some(m.clone());
                            }
                            let from = match m.source.as_str() {
                                "queue" => "queue",
                                "compare" => "comparison",
                                "levels" => "level test",
                                "evs" => "EV test",
                                "pps" => "PP test",
                                _ => "run",
                            };
                            ui.label(egui::RichText::new(format!("{} · {from}", crate::issues::ago(&m.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&m.finished));
                        },
                    );
                }));
                ui.add_space(2.0);
                heights.insert(m.dir.clone(), ui.cursor().min.y - top);
            }
        });
        self.card_heights = heights;
        if disk_space {
            self.screen = Screen::Settings;
        }
        if let Some(m) = open {
            if self.job.is_some() {
                self.say("Wait for the run to finish (or stop it) before opening another result");
            } else {
                self.open_result(&m);
            }
        }
        if let Some(p) = delete {
            if let Err(e) = library::delete(&p) {
                self.say(format!("{e:#}"));
            }
            self.last_scan = None;
        }
    }

    fn queue_screen(&mut self, ui: &mut egui::Ui) {
        let mut start = false;
        let mut stop = false;
        let mut add = false;
        let mut clear_done = false;
        let mut action: Option<(u64, &'static str)> = None;
        let waiting = self.queue.iter().filter(|q| q.status == QueueStatus::Waiting).count();
        let busy = self.queue_running || self.queue_job.is_some();
        egui::ScrollArea::vertical().id_salt("queue").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    Self::page_title(ui, "Queue", "Tests run one after another, each with its own copy of the battle, strategy and settings: change or clear Build freely meanwhile.");
                });
            });
            ui.horizontal(|ui| {
                if busy {
                    if ui.add(theme::danger("■  Stop the queue").big()).on_hover_text("Stops the test running now (its battles so far are kept) and doesn't start the next").clicked() {
                        stop = true;
                    }
                } else {
                    let b = ui.add_enabled(waiting > 0 && self.job.is_none(), theme::run(&format!("▶  Run the queue ({waiting})")));
                    let b = if self.job.is_some() { b.on_disabled_hover_text("a run is in progress") } else { b.on_disabled_hover_text("nothing waiting") };
                    if b.clicked() {
                        start = true;
                    }
                }
                let why = self.not_queueable_reason();
                let b = ui.add_enabled(why.is_none(), theme::ghost(&format!("+ Add \"{}\"", self.test_title())));
                let b = match why {
                    Some(w) => b.on_disabled_hover_text(w),
                    None => b.on_hover_text("A copy of the test being built"),
                };
                if b.clicked() {
                    add = true;
                }
                if self.queue.iter().any(|q| matches!(q.status, QueueStatus::Done | QueueStatus::Failed | QueueStatus::Stopped)) && ui.add(theme::ghost("Clear finished")).clicked() {
                    clear_done = true;
                }
            });
            ui.add_space(6.0);
            if self.queue.is_empty() {
                ui.label(egui::RichText::new("Empty. Build a test and press + Queue at the top (or + Queue on a saved test).").color(theme::FAINT));
            }
            let n = self.queue.len();
            for (i, item) in self.queue.iter().enumerate() {
                let running = self.queue_job.as_ref().is_some_and(|j| j.id == item.id);
                theme::card().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::card_row(
                        ui,
                        item.id,
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(format!("{}", i + 1)).monospace().size(13.0).color(theme::FAINT));
                                ui.vertical(|ui| {
                                    Self::spec_lines(ui, &item.spec);
                                    if running {
                                        let p = self.queue_job.as_ref().unwrap().progress.lock().unwrap().clone();
                                        ui.horizontal(|ui| {
                                            if p.done == 0 {
                                                ui.spinner();
                                                ui.label(egui::RichText::new("loading the battle…").size(12.5).color(theme::MUTED));
                                            } else {
                                                let max = item.spec.runs.max(1);
                                                ui.add_sized([220.0, 8.0], egui::ProgressBar::new(p.done as f32 / max as f32).desired_height(8.0).fill(theme::accent()).corner_radius(2));
                                                ui.label(egui::RichText::new(format!("{} / {}  ·  win rate {:.1}%", p.done, max, p.wins as f64 * 100.0 / p.decided.max(1) as f64)).size(12.5));
                                            }
                                        });
                                    } else if !item.note.is_empty() {
                                        let color = if item.status == QueueStatus::Failed { theme::BAD } else { theme::TEXT2 };
                                        ui.label(egui::RichText::new(&item.note).size(12.5).color(color));
                                    }
                                });
                            });
                        },
                        |ui| {
                            ui.add_enabled_ui(!running, |ui| {
                                if icon_button(ui, Icon::Cross, "remove from the queue") {
                                    action = Some((item.id, "remove"));
                                }
                                ui.add_enabled_ui(i + 1 < n, |ui| {
                                    if icon_button(ui, Icon::Down, "move down") {
                                        action = Some((item.id, "down"));
                                    }
                                });
                                ui.add_enabled_ui(i > 0, |ui| {
                                    if icon_button(ui, Icon::Up, "move up") {
                                        action = Some((item.id, "up"));
                                    }
                                });
                            });
                            if item.result.is_some() && ui.add(theme::ghost("Results")).on_hover_text("Show this test's battles under Results").clicked() {
                                action = Some((item.id, "open"));
                            }
                            if ui.add(theme::ghost("Open")).on_hover_text("Load this test into Build (the queued copy stays as it is)").clicked() {
                                action = Some((item.id, "edit"));
                            }
                            if matches!(item.status, QueueStatus::Done | QueueStatus::Failed | QueueStatus::Stopped) && ui.add(theme::ghost("Again")).on_hover_text("Wait for another turn").clicked() {
                                action = Some((item.id, "again"));
                            }
                            let (label, fg, bg) = match item.status {
                                QueueStatus::Waiting => ("waiting", theme::MUTED, theme::PANEL2),
                                QueueStatus::Running => ("running", theme::accent(), theme::WARN_BG),
                                QueueStatus::Done => ("done", theme::GOOD, theme::GOOD_BG),
                                QueueStatus::Failed => ("failed", theme::BAD, theme::BAD_BG),
                                QueueStatus::Stopped => ("stopped", theme::WARN, theme::WARN_BG),
                            };
                            theme::pill(ui, label, fg, bg);
                        },
                    );
                });
                ui.add_space(2.0);
            }
        });
        if start {
            self.queue_running = true;
            self.queue_done = 0;
        }
        if stop {
            self.stop_queue();
        }
        if add {
            let spec = self.current_spec();
            self.add_to_queue(spec);
        }
        if clear_done {
            self.queue.retain(|q| matches!(q.status, QueueStatus::Waiting | QueueStatus::Running));
            self.save_queue();
        }
        if let Some((id, what)) = action
            && let Some(i) = self.queue.iter().position(|q| q.id == id)
        {
            match what {
                "remove" => {
                    self.queue.remove(i);
                }
                "up" => self.queue.swap(i, i - 1),
                "down" => self.queue.swap(i, i + 1),
                "again" => {
                    self.queue[i].status = QueueStatus::Waiting;
                    self.queue[i].note.clear();
                }
                "edit" => {
                    let spec = self.queue[i].spec.clone();
                    self.apply_spec(&spec);
                    self.screen = Screen::Strategy;
                }
                "open" => {
                    let dir = self.queue[i].result.clone().unwrap_or_default();
                    match library::result_at(&dir) {
                        Some(m) => self.open_result(&m),
                        None => self.say("That result is no longer under History"),
                    }
                }
                _ => {}
            }
            self.save_queue();
        }
    }

    // ---------------------------------------------------------------------------------------------

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let (run, esc, save, save_as, open, open_state, steps, issues) = ctx.input_mut(|i| {
            let steps = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6].map(|k| i.consume_key(Modifiers::COMMAND, k));
            (
                i.consume_key(Modifiers::COMMAND, Key::Enter) || i.consume_key(Modifiers::NONE, Key::F5),
                i.consume_key(Modifiers::NONE, Key::Escape),
                i.consume_key(Modifiers::COMMAND, Key::S),
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
                i.consume_key(Modifiers::COMMAND, Key::O),
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::O),
                steps,
                i.consume_key(Modifiers::COMMAND, Key::I),
            )
        });
        if run && self.ready() {
            self.start_job();
        }
        if esc {
            if self.job.is_some() {
                self.stop_job();
            } else if let Some(c) = &self.compare {
                c.stop();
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
        let order = [Screen::Load, Screen::Configure, Screen::Strategy, Screen::Test, Screen::Results, Screen::Save];
        if let Some(k) = steps.iter().position(|&on| on) {
            self.screen = order[k];
        }
        if issues {
            self.screen = Screen::Issues;
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Issues

    /// Start reporting an issue: capture the window as it is now.
    fn report(&mut self, ctx: &egui::Context) {
        if self.reporter.is_some() {
            return;
        }
        let mut generated = vec![];
        if !self.text.trim().is_empty() {
            let name = self.strategy_path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "strategy.strat".into());
            let unsaved = if self.dirty { ", with its unsaved edits" } else { "" };
            generated.push(report::Generated { label: format!("Attach the strategy in the editor ({name}{unsaved})"), name, text: self.text.clone(), include: true });
        }
        if self.results.is_some() {
            generated.push(report::Generated { label: "Attach the last run's summary".into(), name: "last-run-summary.txt".into(), text: self.summary_text(), include: true });
        }
        self.reporter = Some(Reporter::start(ctx, self.report_context(ctx), generated));
    }

    /// What the app was doing, saved with a report so the bug can be reproduced.
    fn report_context(&self, ctx: &egui::Context) -> BTreeMap<String, String> {
        let mut c = BTreeMap::new();
        let mut put = |k: &str, v: String| {
            if !v.trim().is_empty() {
                c.insert(k.to_owned(), v);
            }
        };
        put("screen", self.screen.name().into());
        put("app", format!("battlesim-gui {} ({}, {})", env!("CARGO_PKG_VERSION"), if cfg!(debug_assertions) { "debug" } else { "release" }, std::env::consts::OS));
        let r = ctx.content_rect();
        put("window", format!("{:.0}×{:.0} points at {:.2} pixels per point", r.width(), r.height(), ctx.pixels_per_point()));
        put("save_state", self.state.trim().to_owned());
        if let Some(g) = &self.game {
            put("game", format!("{} ({})", g.kind.title(), g.paths.rom.display()));
        }
        if let Some(p) = &self.prepared {
            put("battle", format!("{} L{} vs {} {}", display_name(&p.info.me.species_name), p.info.me.level, display_name(&p.info.class_name), display_name(&p.info.trainer_name)));
        }
        if let Some(e) = &self.setup_error {
            put("setup_error", e.clone());
        }
        if let Some(p) = &self.strategy_path {
            put("strategy_file", format!("{}{}", p.display(), if self.dirty { " (unsaved edits)" } else { "" }));
        }
        if !self.problems.is_empty() {
            put("strategy_problems", self.problems.join("\n"));
        }
        let stop = if self.use_ci { format!("until ±{} pt (at most {})", self.ci, self.runs) } else { self.runs.to_string() };
        put("run_settings", format!("battles {stop}, {:?} RNG, seed {}, {} threads{}", self.mode, self.seed, self.threads, if self.turbo { ", turbo" } else { "" }));
        if let Some(j) = &self.job {
            let p = j.progress.lock().unwrap().clone();
            put("running", format!("{} / {} battles done", p.done, j.max_runs));
        }
        if let Some(r) = &self.results {
            put("last_run", format!("{} battles, win rate {:.1}%, {:?} RNG, seed {}", r.records.len(), r.summary.win_rate * 100.0, r.mode, r.seed));
        }
        if let Some(v) = &self.viewer {
            put("viewer", v.title.clone());
        }
        if !self.queue.is_empty() {
            let count = |st: QueueStatus| self.queue.iter().filter(|q| q.status == st).count();
            put(
                "queue",
                format!(
                    "{} waiting, {} done, {} failed{}",
                    count(QueueStatus::Waiting),
                    count(QueueStatus::Done),
                    count(QueueStatus::Failed),
                    if self.queue_job.is_some() { ", running" } else { "" }
                ),
            );
        }
        if let Some((m, at)) = &self.message
            && at.elapsed() < Duration::from_secs(8)
        {
            put("status_message", m.clone());
        }
        c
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
            painter.rect_stroke(rect.shrink(12.0), 12.0, egui::Stroke::new(2.0, theme::accent()), egui::StrokeKind::Inside);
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

/// The consoles' frame rate (Game Boy and Game Boy Advance; the DS's is 59.83).
const FRAMES_PER_SECOND: f64 = 59.7275;

/// The mean and median length in frames of the runs that ended in `outcome`.
pub(crate) fn frame_stats(records: &[RunRecord], outcome: Outcome) -> Option<(f64, f64)> {
    mean_median(records.iter().filter(|x| x.outcome == outcome).map(|x| x.frames).collect())
}

fn mean_median(mut v: Vec<u64>) -> Option<(f64, f64)> {
    if v.is_empty() {
        return None;
    }
    v.sort_unstable();
    let mean = v.iter().sum::<u64>() as f64 / v.len() as f64;
    let mid = v.len() / 2;
    let median = if v.len().is_multiple_of(2) { (v[mid - 1] + v[mid]) as f64 / 2.0 } else { v[mid] as f64 };
    Some((mean, median))
}

/// A length of time: "45 s", "3:07", "1:02:05".
fn clock(secs: f64) -> String {
    let s = secs.round() as u64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{}:{:02}", s / 60, s % 60),
        _ => format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60),
    }
}

/// A shorter length of time, to a tenth of a second under a minute: "5.5 s", "1:52".
fn clock_tenths(secs: f64) -> String {
    if secs < 59.95 { format!("{secs:.1} s") } else { clock(secs) }
}

/// `frames` played at four times the console's speed: "17.6 s", "1:05".
pub(crate) fn at_4x(frames: f64) -> String {
    let secs = frames / FRAMES_PER_SECOND / 4.0;
    if secs < 60.0 { format!("{secs:.1} s") } else { format!("{}:{:02}", secs as u64 / 60, secs as u64 % 60) }
}

/// How strongly the Results card shows your Pokémon's picture (of 255): faded, as a backdrop
/// to the win rate rather than a second headline.
const HERO_ART_ALPHA: u8 = 52;

/// Where the Results card's picture of your Pokémon goes: the top-right corner of `content`,
/// beside `text` (the caption and the headline) and no lower than it, so the interval's track
/// below never crosses it. At most `native` (the picture's own pixels, in points: stretched,
/// they blur), kept to its shape; `None` when the room left would make it too small to make out.
fn hero_art_rect(content: egui::Rect, text: egui::Rect, native: egui::Vec2) -> Option<egui::Rect> {
    const GAP: f32 = 16.0;
    const SMALLEST: f32 = 40.0;
    let room = egui::vec2(content.right() - text.right() - GAP, text.bottom() - content.top());
    let size = native * (room.x / native.x).min(room.y / native.y).min(1.0);
    (size.min_elem() >= SMALLEST).then(|| egui::Rect::from_min_size(egui::pos2(content.right() - size.x, content.top()), size))
}

/// Your Pokémon's picture on the Results card, trimmed to its visible pixels and placed by
/// [`hero_art_rect`].
fn hero_art(ui: &egui::Ui, species: &str, content: egui::Rect, text: egui::Rect) -> Option<egui::Shape> {
    let (tex, uv, _) = sprites::trimmed(ui.ctx(), species)?;
    let px = ui.ctx().tex_manager().read().meta(tex).map(|m| egui::vec2(m.size[0] as f32, m.size[1] as f32))?;
    let at = hero_art_rect(content, text, px * uv.size() / ui.ctx().pixels_per_point())?;
    Some(egui::Shape::image(tex, at, uv, egui::Color32::from_white_alpha(HERO_ART_ALPHA)))
}

/// Whether a strategy can be for a trainer with this party: it has no species sections (or does
/// not read), or one of them names a Pokémon in it.
fn fits_party(text: &str, party: &[String]) -> bool {
    let Ok(s) = strategy::parse(text) else { return true };
    let mut species = s.sections.iter().filter_map(|x| match &x.target {
        Target::Species(n) => Some(n),
        _ => None,
    });
    let mut any = false;
    let fits = species.any(|n| {
        any = true;
        party.iter().any(|m| m.eq_ignore_ascii_case(n))
    });
    fits || !any
}

/// A strategy put aside for a new trainer: everything needed to bring it back as it was.
struct PutAside {
    text: String,
    path: Option<PathBuf>,
    dirty: bool,
    mtime: Option<SystemTime>,
    /// Why, said above the fresh strategy.
    why: String,
}

/// One card on 3 Strategy: the section it edits and how the enemy is shown.
struct CardTarget {
    target: Target,
    title: String,
    /// The species as the game names it, for its picture.
    species: Option<String>,
    info: String,
    /// Losses against it in the last run.
    losses: Option<u64>,
}

/// Whether two sections are for the same enemy (species names in any case).
fn same_target(a: &Target, b: &Target) -> bool {
    match (a, b) {
        (Target::Species(x), Target::Species(y)) => x.eq_ignore_ascii_case(y),
        (a, b) => a == b,
    }
}

/// "# Weepinbell vs Abe": the line a new strategy starts with, as opposed to a comment of the
/// user's own.
fn is_battle_header(line: &str) -> bool {
    let Some((a, b)) = line.strip_prefix("# ").and_then(|r| r.split_once(" vs ")) else { return false };
    let name = |s: &str| !s.trim().is_empty() && s.split_whitespace().count() <= 3 && s.chars().all(|c| c.is_alphanumeric() || " .-'♀♂".contains(c));
    name(a) && name(b)
}

/// Pills for how a decided run ended up fighting: out of attacks (lost before ever using Struggle),
/// or using Struggle.
fn run_flags(ui: &mut egui::Ui, game: &Game, x: &RunRecord) {
    if let Some(last) = x.level_ups.last() {
        let lines: Vec<String> = x.level_ups.iter().map(|l| format!("{} (turn {})", display_name(&sim::stats::level_up_text(game, l)), l.turn)).collect();
        let learned = x.level_ups.iter().any(|l| !l.learned.is_empty());
        theme::pill(ui, &format!("Lv {}{}", last.level, if learned { " +move" } else { "" }), theme::accent(), theme::WARN_BG).on_hover_text(lines.join("\n"));
    }
    if x.lost_out_of_attacks() {
        let turn = x.out_of_attacks.unwrap_or(x.turns);
        theme::pill(ui, "out of attacks", theme::BAD, theme::BAD_BG)
            .on_hover_text(format!("No damaging move had PP left from turn {turn}; lost before getting to use Struggle"));
    }
    if x.decided_by_struggle() {
        let turn = x.struggled.unwrap_or(x.turns);
        let (fg, bg) = if x.outcome == Outcome::Win { (theme::GOOD, theme::GOOD_BG) } else { (theme::WARN, theme::WARN_BG) };
        theme::pill(ui, "Struggle", fg, bg).on_hover_text(format!("Every move out of PP: used Struggle from turn {turn}"));
    }
}

/// What my Pokémon was suffering from when the KO landed: "paralyzed", "confused", ...
fn ko_conditions(k: &sim::driver::KoCause) -> Vec<&'static str> {
    let status = match k.my_status.as_str() {
        "par" => Some("paralyzed"),
        "slp" => Some("asleep"),
        "psn" => Some("poisoned"),
        "brn" => Some("burned"),
        "frz" => Some("frozen"),
        _ => None,
    };
    status.into_iter().chain(k.confused.then_some("confused")).collect()
}

/// The enemy party slots in the order they come out (party order if the game gave none).
fn foe_order(info: &sim::backend::BattleInfo) -> Vec<usize> {
    let n = info.foe_party.len();
    let order: Vec<usize> = info.foe_order.iter().map(|&i| i as usize).filter(|&i| i < n).collect();
    if order.len() == n { order } else { (0..n).collect() }
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// "line 16: the trainer has no Gastly" -> 16.
fn problem_line(p: &str) -> Option<usize> {
    p.trim().strip_prefix("line ")?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// "about 4 min" left for `done` of `total` battles after `elapsed`, at the speed so far; `None`
/// before there is a speed to go by.
fn time_left(done: u64, total: u64, elapsed: Duration) -> Option<String> {
    if done == 0 || done >= total || elapsed < Duration::from_secs(1) {
        return None;
    }
    let secs = (total - done) as f64 * elapsed.as_secs_f64() / done as f64;
    Some(match secs as u64 {
        0..=59 => format!("{} s", (secs as u64).max(1)),
        60..=3599 => format!("{} min", (secs / 60.0).round() as u64),
        s => format!("{} h {:02} min", s / 3600, (s % 3600) / 60),
    })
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

/// ROM, symbols and boot ROM given by hand (the rest is found automatically).
#[derive(Clone, Debug, Default)]
pub struct PathOverrides {
    pub rom: Option<PathBuf>,
    pub sym: Option<PathBuf>,
    pub boot_rom: Option<PathBuf>,
}

/// Work out the game from the state (unless set by hand), load its ROM unless `game` is already
/// it, and play the state up to the first turn.
/// Your party as chips, the Pokémon in the battle lit: click one to leave it out of the battle
/// (an HM user, say) or put it back. The one that leads stays in. Whether `benched` changed.
fn party_row(ui: &mut egui::Ui, party: &[sim::backend::PartyMember], benched: &mut Vec<u8>) -> bool {
    // Only those the battle could send out; fainted ones and eggs are out already.
    let slots: Vec<usize> = (0..party.len()).filter(|&i| party[i].can_fight()).collect();
    if slots.len() < 2 && benched.is_empty() {
        return false;
    }
    let lead = sim::backend::lead_slot(party);
    let mut changed = false;
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        theme::caption(ui, "In the battle");
        let items: Vec<(String, bool)> =
            slots.iter().map(|&i| (format!("{} L{}", display_name(&party[i].species_name), party[i].level), !benched.contains(&(i as u8)))).collect();
        if let Some(k) = theme::segmented(ui, &items)
            && Some(slots[k]) != lead
        {
            let s = slots[k] as u8;
            match benched.iter().position(|&b| b == s) {
                Some(at) => {
                    benched.remove(at);
                }
                None => {
                    benched.push(s);
                    benched.sort_unstable();
                }
            }
            changed = true;
        }
    })
    .response
    .on_hover_text("Click a Pokémon to leave it out of the battle (an HM user, say) or put it back: one left out has its HP set to 0, so the battle cannot send it out. The one that leads stays in.");
    changed
}

pub(crate) fn load_game_and_state(paths: PathOverrides, game: Option<Arc<Game>>, state: String, fast: bool, opener: Vec<emu::Buttons>, mon: Option<MonConfig>) -> Loaded {
    let bytes = sim::read_state(Path::new(&state))?;
    let resolved = GamePaths::resolve(None, paths.rom, paths.sym, paths.boot_rom, Some(&bytes))?;
    let same = |g: &Game| g.paths.rom == resolved.rom && g.paths.sym == resolved.sym && g.paths.boot_rom == resolved.boot_rom;
    let game = match game.filter(|g| same(g)) {
        Some(g) => g,
        None => Arc::new(Game::load(&resolved)?),
    };
    if let Some(kind) = sim::game::GameKind::of_state(&bytes)
        && kind != game.kind
    {
        anyhow::bail!(
            "the save state is for {}, but the ROM set by hand is {} ({}); clear the game files set by hand (Settings > Starting the battle) to find the right one by itself",
            kind.title(),
            game.kind.title(),
            game.paths.rom.display()
        );
    }
    let p = sim::prepare(&game, &bytes, &SetupOptions { fast, opener, mon, ..Default::default() })?;
    Ok((game, Arc::new(p)))
}

/// Run one queued test from its own copy of everything: load the game and the state, check the
/// strategy, run, and save the result. Stopping keeps the battles finished so far.
fn run_queued(spec: TestSpec, game: Option<Arc<Game>>, cancel: &AtomicBool, progress: &Mutex<Progress>) -> anyhow::Result<QueueDone> {
    let opt = |v: &str| (!v.trim().is_empty()).then(|| PathBuf::from(v.trim()));
    let paths = PathOverrides { rom: opt(&spec.rom), sym: opt(&spec.sym), boot_rom: opt(&spec.boot_rom) };
    let opener = spec
        .opener
        .split(',')
        .filter(|b| !b.trim().is_empty())
        .map(|b| emu::Buttons::parse(b.trim()).ok_or_else(|| anyhow::anyhow!("unknown opener button `{b}`")))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let (game, p) = load_game_and_state(paths, game, spec.state.clone(), spec.fast_text(), opener, spec.mon.clone())?;
    let (strategy, _) = sim::load_strategy(&spec.strategy, &game, &p.info)?;
    let started = Instant::now();
    let driver = Driver {
        game: &game,
        strategy: &strategy,
        snapshot: &p.snapshot,
        machine: p.machine,
        config: spec.run_config(&game),
        master_seed: spec.seed,
    };
    let runner = Runner { driver: &driver, threads: spec.threads.max(1), stop: StopRule { max_runs: spec.runs, until_ci: spec.use_ci.then_some(spec.ci), first: 0 } };
    let records = runner.run(cancel, &|x: &Progress| *progress.lock().unwrap() = x.clone());
    let summary = sim::stats::summarize(&game, &strategy, &records);
    let mut meta = result_meta(&spec, "queue", &summary, records.len() as u64, started.elapsed().as_secs_f64());
    meta.opening_frames = p.opening_frames;
    if meta.battles == 0 {
        anyhow::bail!("stopped before any battle finished");
    }
    let dir = library::save_result(&meta, &records)?;
    Ok(QueueDone { dir, meta, game })
}

pub(crate) fn result_meta(spec: &TestSpec, source: &str, s: &Summary, battles: u64, elapsed: f64) -> ResultMeta {
    ResultMeta {
        finished: crate::issues::now(),
        source: source.into(),
        spec: spec.clone(),
        battles,
        wins: s.wins,
        losses: s.losses,
        draws: s.draws,
        stalled: s.stalled,
        win_rate: s.win_rate,
        ci_low: s.ci_low,
        ci_high: s.ci_high,
        elapsed,
        opening_frames: 0,
        dir: PathBuf::new(),
        records_size: None,
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }

    /// eframe's storage keeps only the window's place and size (main.rs); the app's own state
    /// is in prefs, and each launch starts egui fresh (scroll positions, open sections).
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

impl App {
    /// The run colour: the loaded Pokémon's, as the STP graphics colour each run by its art;
    /// STP gold before a battle is loaded, or with the setting off.
    fn run_colour(&self) -> egui::Color32 {
        let mon = self.prefs.run_colour.then(|| self.prepared.as_ref().and_then(|p| sprites::art_colour(&p.info.me.species_name))).flatten();
        mon.unwrap_or(theme::GOLD)
    }

    /// One frame of the whole window.
    fn frame(&mut self, ctx: &egui::Context) {
        theme::set_accent(ctx, self.run_colour());
        self.poll_job();
        self.poll_queue();
        self.pump_queue();
        if self.queue_job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        self.poll_loading();
        self.poll_reset_time(ctx);
        self.poll_route(ctx);
        self.poll_router(ctx);
        self.apply_mon_changes(ctx);
        self.check_disk();
        self.sync_variants(ctx);
        self.poll_compare(ctx);
        self.poll_storage(ctx);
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
        self.issues.refresh(false);
        // The first frame starts the start-up check for a new version (after 5 s).
        self.updater.frame(ctx);
        if let Some(note) = self.updater.take_installed_note() {
            self.say(note);
        }
        // F12 reports an issue from anywhere; it is taken before any widget can see it.
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F12)) {
            self.report(ctx);
        }
        if let Some(r) = &mut self.reporter {
            r.poll_capture(ctx);
            if !r.capturing() {
                match r.ui(ctx, &self.issues.root) {
                    report::Outcome::Continue => {}
                    report::Outcome::Cancelled => self.reporter = None,
                    report::Outcome::Saved(issue) => {
                        self.reporter = None;
                        self.issues.refresh(true);
                        self.issues.select(issue.key());
                        self.say(format!("Issue #{} saved: \"{}\" (Issues, Ctrl+I)", issue.file.id, issue.file.title));
                    }
                }
                if self.job.is_some() {
                    // Keep collecting the run underneath.
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
                return;
            }
        }
        self.shortcuts(ctx);
        self.top_bar(ctx);
        self.status_strip(ctx);
        self.storage_warning(ctx);
        self.rail(ctx);
        if self.screen.is_step() {
            self.last_step = self.screen;
            self.steps_bar(ctx);
        }
        // The strategy screen manages its own margins (editor flush left).
        let margin = if self.screen == Screen::Strategy { 0 } else { 16 };
        // A restart to install an update stops a run or the queue: the questions say so.
        let busy = self.job.is_some() || self.queue_job.is_some();
        let mut update_action = updates_screen::Action::None;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(margin))).show(ctx, |ui| match self.screen {
            Screen::Load => self.load_screen(ui),
            Screen::Configure => self.configure_screen(ui),
            Screen::Strategy => self.strategy_screen(ui),
            Screen::Test => self.run_screen(ui),
            Screen::Results => self.results_screen(ui, ctx),
            Screen::Save => self.save_screen(ui),
            Screen::Tests => self.tests_screen(ui),
            Screen::History => self.history_screen(ui),
            Screen::Queue => self.queue_screen(ui),
            Screen::Settings => self.settings_screen(ui),
            Screen::Issues => match self.issues.ui(ui) {
                issues_screen::Action::None => {}
                issues_screen::Action::Report => self.report(ctx),
                issues_screen::Action::Say(m) => self.say(m),
            },
            Screen::Updates => update_action = updates_screen::screen(ui, &self.updater, busy),
        });
        if matches!(update_action, updates_screen::Action::None) {
            update_action = updates_screen::dialogs(ctx, &self.updater, busy);
        }
        match update_action {
            updates_screen::Action::None => {}
            updates_screen::Action::Show => self.screen = Screen::Updates,
            // The new version has started: this one closes (the window's place is saved as usual).
            updates_screen::Action::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
        let mut close = false;
        let mut watcher = None;
        if let (Some(v), Some(game)) = (self.viewer.as_mut(), self.game.clone()) {
            let mut open = true;
            let window = egui::Window::new(v.title.clone())
                .open(&mut open)
                .default_size(egui::vec2(560.0, 860.0))
                .resizable(true)
                .show(ctx, |ui| egui::ScrollArea::vertical().show(ui, |ui| v.ui(ui, &game)));
            if let Some(w) = window {
                theme::dialog_top_line(ctx, w.response.layer_id, w.response.rect);
                watcher = Some(w.response.rect);
            }
            close = !open;
            if v.active() {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
        if let Some((job, turns)) = self.viewer.as_mut().and_then(|v| v.video.take()) {
            self.open_video(job, turns, watcher);
        }
        if close {
            self.viewer = None;
        }
        if let Some(v) = &mut self.video
            && !v.show(ctx, &mut self.video_dir)
        {
            self.video = None;
        }
        self.poll_roms(ctx);
        self.storage_dialog(ctx);
        self.drag_and_drop(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Native, the default, survives the first frames before the last battle has loaded
    /// (it used to fall back to ideal there, with its battles cut to 250).
    #[test]
    fn native_stays_while_no_battle_is_loaded() {
        prefs::use_temp_dir();
        let mut app = App::new(PathOverrides::default());
        app.mode = RngMode::Parity;
        app.runs = 10_000;
        assert!(app.game.is_none());
        let items = app.mode_items();
        assert_eq!(items.iter().map(|(s, on)| (s.as_str(), *on)).collect::<Vec<_>>(), [("authentic", false), ("ideal", false), ("native", true)]);
        assert_eq!((app.mode, app.runs), (RngMode::Parity, 10_000));
    }

    /// Switching engines keeps the place in the presets (issue: a native 10K left on authentic).
    #[test]
    fn runs_scale_with_the_engine() {
        use RngMode::*;
        assert_eq!(scaled_runs(10_000, Parity, Authentic), 250);
        assert_eq!(scaled_runs(100_000, Parity, Authentic), 500);
        assert_eq!(scaled_runs(1_000_000, Parity, Ideal), 1000);
        assert_eq!(scaled_runs(1000, Parity, Ideal), 50);
        assert_eq!(scaled_runs(50, Authentic, Parity), 1000);
        assert_eq!(scaled_runs(500, Ideal, Parity), 100_000);
        // Authentic and ideal share presets: nothing moves, typed numbers included.
        assert_eq!(scaled_runs(777, Authentic, Ideal), 777);
        // A typed number snaps to the nearest preset first.
        assert_eq!(scaled_runs(20_000, Parity, Authentic), 250);
        assert_eq!(scaled_runs(40_000, Parity, Authentic), 500);
        assert_eq!(scaled_runs(5_000_000, Parity, Authentic), 1000);
        assert_eq!(scaled_runs(10, Authentic, Parity), 1000);
        assert_eq!(scaled_runs(300, Authentic, Parity), 10_000);
    }

    /// Draw `screen` for one frame without a window.
    fn draw(app: &mut App, screen: Screen) -> egui::Context {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
        app.screen = screen;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| match screen {
                Screen::Load => app.load_screen(ui),
                Screen::Configure => app.configure_screen(ui),
                Screen::Strategy => app.strategy_screen(ui),
                Screen::Test => app.run_screen(ui),
                Screen::Results => app.results_screen(ui, ctx),
                Screen::Save => app.save_screen(ui),
                _ => {}
            });
        });
        ctx
    }

    const STEPS: [Screen; 6] = [Screen::Load, Screen::Configure, Screen::Strategy, Screen::Test, Screen::Results, Screen::Save];

    /// On launch the replay listed last time is listed again, unless it was closed; prefs from
    /// before it was kept get the replay the save state is a battle of.
    #[test]
    fn the_replay_comes_back_on_launch() {
        let dir = prefs::use_temp_dir().join("launch").join("replays").join("run-00000000");
        std::fs::create_dir_all(&dir).unwrap();
        let replay = dir.join("run.replay");
        std::fs::write(&replay, b"x").unwrap();
        std::fs::write(dir.join("index.json"), serde_json::json!({ "replay": replay, "size": 1, "modified": 0, "game": "Pokémon Red", "battles": [] }).to_string()).unwrap();
        let state = dir.join("001 Rival (1-1).save_state");
        let mut app = App::new(PathOverrides::default());
        app.prefs.replay = None;
        assert_eq!(app.replay_from_last_time(Some(&state)), Some(replay.clone()));
        assert_eq!(app.replay_from_last_time(Some(&dir.join("../../elsewhere.save_state"))), None);
        assert_eq!(app.replay_from_last_time(None), None);
        app.prefs.replay = Some(String::new());
        assert_eq!(app.replay_from_last_time(Some(&state)), None, "closed last time");
        app.open_replay(replay.clone());
        assert!(app.replay.is_some() && app.screen == Screen::Configure);
        assert_eq!(app.replay_from_last_time(None), Some(replay));
    }

    /// Settings (the ROM folders and the list of ROMs) and the hack wizard draw, the wizard with
    /// a ROM picked.
    #[test]
    fn settings_and_hack_wizard_draw() {
        prefs::use_temp_dir();
        let mut app = App::new(PathOverrides::default());
        while app.roms.busy() {
            app.poll_roms(&egui::Context::default());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        app.roms.show_all = true;
        let rom = app.roms.lib.as_ref().and_then(|l| l.entries.first()).map(|e| e.file.path.clone());
        app.open_hack_wizard(rom.as_deref());
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.settings_screen(ui));
                app.hack_wizard(ctx);
            });
        }
        assert!(app.roms.wizard.is_some());
    }

    /// The six steps draw with nothing loaded, and with a battle loaded (Red: Nidoking against
    /// the Champion), your Pokémon editable on 2 Configure.
    #[test]
    fn every_step_draws() {
        let dir = prefs::use_temp_dir().join("steps");
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::new(PathOverrides::default());
        for s in STEPS {
            draw(&mut app, s);
        }
        let Ok(game) = Game::load(&GamePaths::for_game(sim::game::GameKind::Red)) else { return };
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = sim::backend::FixtureSpec { mons: vec!["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam".into()], trainer: Some("43:1".into()), badges: true, badge_count: None };
        let state = dir.join("red.save_state");
        std::fs::write(&state, game.backend.fixture(&base, &spec).unwrap()).unwrap();
        app.state = state.display().to_string();
        let loaded = load_game_and_state(PathOverrides::default(), Some(Arc::new(game)), app.state.clone(), true, vec![emu::Buttons::A], None);
        app.finish_load(loaded);
        assert!(app.prepared.as_ref().is_some_and(|p| p.lead.is_some()), "{:?}", app.setup_error);
        for s in STEPS {
            draw(&mut app, s);
        }
        // Issue 59: the two columns of 2 Configure start their cards on one line.
        let ctx = draw(&mut app, Screen::Configure);
        let top = |name: &str| ctx.data(|d| d.get_temp::<f32>(egui::Id::new(name))).unwrap();
        assert_eq!(top("configure-left-top"), top("configure-right-top"));
        // Issue 58: the battle counts one click away follow the engine.
        assert_eq!(run_presets(RngMode::Authentic).map(library::short_count), ["50", "100", "250", "500", "1k"]);
        assert_eq!(run_presets(RngMode::Parity).map(library::short_count), ["1k", "5k", "10k", "100k", "1m"]);
    }

    /// Issue 43: loading the same trainer with another Pokémon of yours that lacks the
    /// strategy's moves starts a fresh strategy (the old one can be brought back); one that knows
    /// them keeps it. Clear does the same by hand.
    #[test]
    fn another_pokemon_starts_a_fresh_strategy() {
        let dir = prefs::use_temp_dir().join("fresh");
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::new(PathOverrides::default());
        let Ok(game) = Game::load(&GamePaths::for_game(sim::game::GameKind::Red)) else { return };
        let game = Arc::new(game);
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let mut load = |app: &mut App, name: &str, mon: &str| {
            let spec = sim::backend::FixtureSpec { mons: vec![mon.into()], trainer: Some("43:1".into()), badges: true, badge_count: None };
            let state = dir.join(format!("{name}.save_state"));
            std::fs::write(&state, game.backend.fixture(&base, &spec).unwrap()).unwrap();
            app.state = state.display().to_string();
            let loaded = load_game_and_state(PathOverrides::default(), Some(game.clone()), app.state.clone(), true, vec![emu::Buttons::A], None);
            app.finish_load(loaded);
            assert!(app.prepared.is_some(), "{:?}", app.setup_error);
        };
        load(&mut app, "nidoking", "Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam");
        app.text = "# mine\ndefault: Earthquake until KO\n".into();
        app.revalidate();
        assert!(app.validated.is_some(), "{:?}", app.problems);

        // Knows Earthquake: kept.
        load(&mut app, "rhydon", "Rhydon:65:Earthquake,Rock Slide,Body Slam,Substitute");
        assert!(app.put_aside.is_none());
        assert!(app.text.contains("Earthquake until KO"));

        // Doesn't: put aside for a fresh one, which runs.
        load(&mut app, "pidgeot", "Pidgeot:65:Fly,Quick Attack,Sky Attack,Mirror Move");
        assert!(app.put_aside.as_ref().is_some_and(|p| p.text.contains("Earthquake until KO")));
        assert!(!app.text.contains("Earthquake"));
        assert!(app.validated.is_some(), "{:?}", app.problems);
        app.bring_back();
        assert!(app.text.contains("Earthquake until KO"));

        // Reset to defaults: only the default, using the best attack; no enemy has its own
        // section, so the first move clicked on one starts its section. Then bring it back.
        load(&mut app, "nidoking", "Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam");
        app.start_fresh("Reset to defaults");
        assert!(!app.text.contains("Earthquake") && app.dirty);
        app.revalidate();
        let targets: Vec<Target> = app.parsed.as_ref().unwrap().sections.iter().map(|s| s.target.clone()).collect();
        assert_eq!(targets, vec![Target::Default], "{}", app.text);
        assert!(app.text.contains("default: best") && app.validated.is_some(), "{:?}", app.problems);
        draw(&mut app, Screen::Strategy);
        app.bring_back();
        assert!(app.text.contains("Earthquake until KO"));

        // Clear: nothing at all, not even the default; loading the battle again doesn't fill it
        // back in. Then bring it back.
        app.clear_strategy();
        app.revalidate();
        assert!(app.parsed.as_ref().unwrap().sections.is_empty() && !app.text.contains("best") && app.dirty, "{}", app.text);
        draw(&mut app, Screen::Strategy);
        load(&mut app, "nidoking", "Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam");
        assert!(app.parsed.as_ref().unwrap().sections.is_empty(), "{}", app.text);
        app.bring_back();
        assert!(app.text.contains("Earthquake until KO"));
    }

    /// Ctrl+1 to Ctrl+6 go to the six steps and Ctrl+I to Issues, from anywhere, even with the
    /// cursor in a text field (which must not get the digit).
    #[test]
    fn ctrl_numbers_switch_tabs() {
        prefs::use_temp_dir();
        let mut app = App::new(PathOverrides::default());
        let ctx = egui::Context::default();
        let mut text = String::from("Thunder");
        let frame = |app: &mut App, text: &mut String, key: Option<egui::Key>| {
            let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), ..Default::default() };
            if let Some(key) = key {
                input.modifiers = egui::Modifiers::COMMAND;
                input.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND });
            }
            let _ = ctx.run(input, |ctx| {
                app.shortcuts(ctx);
                egui::CentralPanel::default().show(ctx, |ui| {
                    let r = ui.add(theme::text_field(text).id_salt("field"));
                    r.request_focus();
                });
            });
        };
        frame(&mut app, &mut text, None);
        let keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6];
        for (key, want) in keys.into_iter().zip(STEPS) {
            app.screen = Screen::Tests;
            frame(&mut app, &mut text, Some(key));
            assert!(app.screen == want, "{key:?} went to {}, not {}", app.screen.name(), want.name());
        }
        frame(&mut app, &mut text, Some(egui::Key::I));
        assert!(app.screen == Screen::Issues);
        assert_eq!(text, "Thunder", "the focused field got a key");
    }

    #[test]
    fn battle_headers_are_told_from_comments() {
        assert!(is_battle_header("# Weepinbell vs Abe"));
        assert!(is_battle_header("# Mr. Mime vs Lt. Surge"));
        assert!(!is_battle_header("# Weepinbell vs Abe: Sleep Powder first, then Wrap"));
        assert!(!is_battle_header("# notes"));
        assert!(!is_battle_header("Pikachu: Thunder"));
    }

    #[test]
    fn battle_lengths() {
        assert_eq!(mean_median(vec![100, 300, 200, 1000]), Some((400.0, 250.0)));
        assert_eq!(mean_median(vec![50]), Some((50.0, 50.0)));
        assert_eq!(mean_median(vec![]), None);
        assert_eq!(at_4x(FRAMES_PER_SECOND * 4.0 * 17.6), "17.6 s");
        assert_eq!(at_4x(FRAMES_PER_SECOND * 4.0 * 65.0), "1:05");
    }

    /// Issue 60: the Results card's picture sits in the top-right corner, beside and level with
    /// the headline (so the interval's track never crosses it), never stretched past its pixels.
    #[test]
    fn hero_art_in_the_corner() {
        let content = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(760.0, 260.0));
        let text = egui::Rect::from_min_size(content.min, egui::vec2(260.0, 125.0));
        let native = egui::vec2(111.0, 106.0);
        // Room to spare: its own size, in the corner.
        let at = hero_art_rect(content, text, native).unwrap();
        assert_eq!(at.size(), native);
        assert_eq!((at.right(), at.top()), (content.right(), content.top()));
        assert!(at.bottom() <= text.bottom());
        // A shorter headline band: smaller, to its height, the shape kept.
        let short = egui::Rect::from_min_size(content.min, egui::vec2(260.0, 80.0));
        let at = hero_art_rect(content, short, native).unwrap();
        assert!((at.height() - 80.0).abs() < 0.01 && (at.width() / at.height() - native.x / native.y).abs() < 0.01, "{at:?}");
        // A narrow card: smaller, to the room beside the headline; none when that is too little.
        let narrow = egui::Rect::from_min_size(content.min, egui::vec2(360.0, 260.0));
        let at = hero_art_rect(narrow, text, native).unwrap();
        assert!(at.left() >= text.right() + 16.0 - 0.01, "{at:?}");
        assert_eq!(hero_art_rect(egui::Rect::from_min_size(content.min, egui::vec2(300.0, 260.0)), text, native), None);
    }

    #[test]
    fn strategies_fit_their_trainer() {
        let red: Vec<String> = ["Pikachu", "Espeon", "Snorlax"].iter().map(|s| s.to_string()).collect();
        let abe: Vec<String> = vec!["Spearow".into()];
        let for_red = "# Gloom vs Red
Pikachu: Sludge Bomb
Espeon: Sludge Bomb
default: Sludge Bomb
";
        assert!(fits_party(for_red, &red));
        assert!(!fits_party(for_red, &abe));
        // Only a default (or slots), or text that does not read: kept.
        assert!(fits_party("default: Vine Whip
", &abe));
        assert!(fits_party("#2: Vine Whip
", &abe));
        assert!(fits_party("Pikachu Sludge Bomb", &abe));
        // One Pokémon in common is enough.
        assert!(fits_party("Pikachu: Thunder
Spearow: Vine Whip
", &abe));
    }

    #[test]
    fn time_left_reads_well() {
        assert_eq!(time_left(0, 100, Duration::from_secs(5)), None);
        assert_eq!(time_left(50, 100, Duration::from_secs(20)), Some("20 s".into()));
        assert_eq!(time_left(10, 100, Duration::from_secs(60)), Some("9 min".into()));
        assert_eq!(time_left(1, 100, Duration::from_secs(100)), Some("2 h 45 min".into()));
        assert_eq!(time_left(100, 100, Duration::from_secs(5)), None);
    }

    #[test]
    fn same_target_ignores_case() {
        assert!(same_target(&Target::Species("Koffing".into()), &Target::Species("KOFFING".into())));
        assert!(!same_target(&Target::Species("Koffing".into()), &Target::Slot(2)));
        assert!(same_target(&Target::Slot(2), &Target::Slot(2)));
    }

    /// Clicking "Export video…" in the watcher, with real pointer input, must bring its window up
    /// in front of the watcher, on screen: the first time, and again when it is already open but
    /// under the watcher (Scott's report: the button seemed to do nothing). A Game Boy battle and
    /// a DS one, whose watcher is taller than most windows. Skips without the ROMs.
    #[test]
    fn export_video_in_the_watcher_comes_up_in_front() {
        prefs::use_temp_dir();
        let Ok(game) = Game::load(&GamePaths::for_game(sim::game::GameKind::Red)) else {
            eprintln!("skipping: no Red ROM");
            return;
        };
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = sim::backend::FixtureSpec { mons: vec!["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam".into()], trainer: Some("34:1".into()), badges: true, badge_count: None };
        let red = std::env::temp_dir().join(format!("battlesim-video-click-{}.save_state", std::process::id()));
        std::fs::write(&red, game.backend.fixture(&base, &spec).unwrap()).unwrap();
        let platinum = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gen4/platinum-roark-start.save_state");
        let mut wrong = vec![];
        for (state, size) in [&red, &platinum].into_iter().flat_map(|s| [(1400.0, 900.0), (1100.0, 600.0), (2560.0, 1400.0)].map(|z| (s, egui::Vec2::from(z)))) {
            let case = format!("{} {size:?}", state.file_stem().unwrap().to_string_lossy());
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let mut app = App::new(PathOverrides::default());
            app.state = state.display().to_string();
            app.finish_load(load_game_and_state(PathOverrides::default(), None, app.state.clone(), true, vec![emu::Buttons::A], None));
            let (Some(game), Some(p)) = (app.game.clone(), app.prepared.clone()) else {
                eprintln!("skipping {case}: not loaded");
                continue;
            };
            let (strategy, _) = sim::load_strategy("default: best", &game, &p.info).unwrap();
            app.open_viewer(strategy, 1, RngMode::Parity, false, 0, None, &ctx);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            let mut time = 0.0;
            let mut frame = |app: &mut App, events: Vec<egui::Event>| {
                time += 0.05;
                let input = egui::RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() };
                ctx.run(input, |ctx| app.frame(ctx))
            };
            let wait = Instant::now();
            while app.viewer.as_ref().unwrap().shared.lock().unwrap().phase != crate::viewer::Phase::Playing {
                assert!(wait.elapsed() < Duration::from_secs(120), "the watcher never finished loading");
                frame(&mut app, vec![]);
                std::thread::sleep(Duration::from_millis(20));
            }
            for _ in 0..10 {
                frame(&mut app, vec![]);
            }
            let button = |pos: egui::Pos2, pressed: bool| {
                vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]
            };
            let video = egui::Id::new("export-video");
            let watcher = app.viewer.as_ref().unwrap().window_id();
            let rect = |id| ctx.memory(|m| m.area_rect(id));
            let on = |pos: egui::Pos2| ctx.layer_id_at(pos).map(|l| l.id);
            for round in ["first", "again, under the watcher"] {
                if round != "first" {
                    // Drag the watcher over the video window by its title bar.
                    let (w, v) = (rect(watcher).unwrap(), rect(video).unwrap());
                    let from = egui::pos2(w.left() + 120.0, w.top() + 20.0);
                    let by = v.center() - w.center() + egui::vec2(30.0, 10.0);
                    frame(&mut app, button(from, true));
                    for k in 1..=5 {
                        frame(&mut app, vec![egui::Event::PointerMoved(from + by * k as f32 / 5.0)]);
                    }
                    frame(&mut app, button(from + by, false));
                    frame(&mut app, vec![]);
                }
                // The button, scrolled into sight if the watcher is taller than the window.
                let mut at = None;
                for _ in 0..60 {
                    for _ in 0..12 {
                        frame(&mut app, vec![]);
                    }
                    let w = rect(watcher).unwrap().intersect(screen);
                    at = app.viewer.as_ref().unwrap().video_button.map(|r| r.center()).filter(|&c| w.shrink(16.0).contains(c) && on(c) == Some(watcher));
                    if at.is_some() {
                        break;
                    }
                    let over = egui::pos2(w.center().x, w.bottom() - 60.0);
                    frame(&mut app, vec![egui::Event::PointerMoved(over), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -60.0), modifiers: Default::default() }]);
                }
                let Some(at) = at else {
                    wrong.push(format!("{case}, {round}: the button is out of reach; watcher {:?}, button {:?}", rect(watcher), app.viewer.as_ref().unwrap().video_button));
                    break;
                };
                frame(&mut app, vec![egui::Event::PointerMoved(at)]);
                frame(&mut app, button(at, true));
                frame(&mut app, button(at, false));
                for _ in 0..10 {
                    frame(&mut app, vec![]);
                }
                let Some(r) = rect(video).filter(|_| app.video.is_some()) else {
                    wrong.push(format!("{case}, {round}: no video window"));
                    break;
                };
                eprintln!("{case}, {round}: button {at:?}, watcher {:?}, video {r:?}", rect(watcher).unwrap());
                if !screen.contains_rect(r) {
                    wrong.push(format!("{case}, {round}: the video window is off screen: {r:?}"));
                }
                if !rect(watcher).unwrap().contains(r.center()) {
                    wrong.push(format!("{case}, {round}: the video window is not over the watcher: {r:?}"));
                }
                if on(r.center()) != Some(video) {
                    wrong.push(format!("{case}, {round}: the video window is behind another"));
                }
            }
        }
        let _ = std::fs::remove_file(&red);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Pictures of every screen, for checking the look without opening a window: run with
    /// `cargo test --release --workspace --bins snapshots -- --ignored`; the PNGs go in
    /// `SNAPSHOT_DIR` (else the temp folder's `battlesim-snapshots`). `SNAPSHOT_RUNS` sets the
    /// battles in the run pictured (400; 10000 shows the counts' thousands).
    #[test]
    #[ignore]
    fn snapshots() {
        let out = std::env::var("SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("battlesim-snapshots"));
        std::fs::create_dir_all(&out).unwrap();
        let dir = prefs::use_temp_dir().join("snapshots");
        std::fs::create_dir_all(&dir).unwrap();
        let Some(mut renderer) = crate::export::Renderer::new() else {
            eprintln!("no GPU to draw with");
            return;
        };
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut app = App::new(PathOverrides::default());
        // `SNAPSHOT_SIZES`: the window widths pictured ("1400" unless set; "1400,1320" pictures
        // every screen at both, the size in each file name; "1320x600" sets the height too).
        let sizes: Vec<(String, f32, Option<f32>)> = std::env::var("SNAPSHOT_SIZES")
            .unwrap_or_else(|_| "1400".into())
            .split(',')
            .filter_map(|s| {
                let s = s.trim();
                let (w, h) = s.split_once('x').map_or((s, None), |(w, h)| (w, Some(h)));
                Some((s.to_owned(), w.parse().ok()?, h.and_then(|h| h.parse().ok())))
            })
            .collect();
        let mut shot = |app: &mut App, name: &str, height: f32| {
            for (label, w, h) in &sizes {
                let file = if sizes.len() > 1 { format!("{name}-{label}.png") } else { format!("{name}.png") };
                renderer.render(&ctx, egui::vec2(*w, h.unwrap_or(height)), 1.0, 3, false, |ctx| app.frame(ctx)).save(out.join(file)).unwrap();
            }
        };
        app.screen = Screen::Load;
        shot(&mut app, "00-empty-load", 900.0);
        let Ok(game) = Game::load(&GamePaths::for_game(sim::game::GameKind::Red)) else { return };
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = sim::backend::FixtureSpec { mons: vec!["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam".into()], trainer: Some("43:1".into()), badges: true, badge_count: None };
        // A long name, as real ones often are, so the pictures show where names get cut short.
        let state = dir.join("Pokemon Red - Nidoking solo - Champion Blue (after the Elite Four).save_state");
        std::fs::write(&state, game.backend.fixture(&base, &spec).unwrap()).unwrap();
        app.state = state.display().to_string();
        let loaded = load_game_and_state(PathOverrides::default(), Some(Arc::new(game)), app.state.clone(), true, vec![emu::Buttons::A], None);
        app.finish_load(loaded);
        for (i, s) in STEPS.into_iter().enumerate() {
            app.screen = s;
            shot(&mut app, &format!("{:02}-{}", i + 1, s.name().to_lowercase().replace(' ', "-")), 900.0);
        }
        // A short run on the native engine, a picture while it runs and of its results.
        app.mode = RngMode::Parity;
        app.runs = std::env::var("SNAPSHOT_RUNS").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
        app.use_ci = false;
        app.screen = Screen::Test;
        app.start_job();
        if app.job.is_some() {
            shot(&mut app, "07-running", 900.0);
            let started = Instant::now();
            while app.job.is_some() && started.elapsed() < Duration::from_secs(120) {
                app.frame(&ctx);
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        app.screen = Screen::Results;
        shot(&mut app, "08-results", 900.0);
        // Tall enough for the battles table and its strip of choices.
        shot(&mut app, "08-results-tall", 1300.0);
        // A run picked, its video being chosen and (with ffmpeg) written, over the watcher.
        app.selected = Some(1);
        app.screen = Screen::Save;
        shot(&mut app, "08-save-run", 900.0);
        app.screen = Screen::Results;
        let r = app.results.as_ref().unwrap();
        let (st, seed, mode) = (r.strategy.clone(), r.seed, r.mode);
        app.open_viewer(st, seed, mode, false, 1, None, &ctx);
        let wait = Instant::now();
        while app.viewer.as_ref().is_some_and(|v| v.shared.lock().unwrap().phase != crate::viewer::Phase::Playing) && wait.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(50));
        }
        shot(&mut app, "08-watcher", 1300.0);
        app.viewer = None;
        app.export_video(1);
        shot(&mut app, "08-video", 900.0);
        let video = out.join("run-1.mp4");
        let _ = std::fs::remove_file(&video);
        app.video.as_mut().unwrap().start(video.clone(), &ctx);
        shot(&mut app, "08-video-running", 900.0);
        let wait = Instant::now();
        while app.video.as_ref().is_some_and(|v| v.running()) && wait.elapsed() < Duration::from_secs(120) {
            app.frame(&ctx);
            std::thread::sleep(Duration::from_millis(50));
        }
        shot(&mut app, "08-video-done", 900.0);
        app.video = None;
        // The graphics, from the real battle and run.
        for g in graphics_ui::Graphic::ALL {
            if let Some(r) = app.save_graphic_to(g, &out.join(format!("real-{g:?}.png").to_lowercase())) {
                r.unwrap();
            }
        }
        for s in [Screen::Tests, Screen::History, Screen::Queue, Screen::Issues, Screen::Settings] {
            app.screen = s;
            shot(&mut app, &format!("09-{}", s.name().to_lowercase().replace(' ', "-")), 900.0);
        }
        eprintln!("snapshots in {}", out.display());
    }

    /// How long a frame of Results and History takes with the real saved results (the largest
    /// one, and all of History), and whether a still screen keeps asking to be drawn again.
    /// Run alone: `cargo test --release --workspace --bins frame_times -- --ignored --exact app::tests::frame_times --nocapture`.
    #[test]
    #[ignore]
    fn frame_times() {
        let past = library::results();
        // The most battles (drawn with Red's names: the largest kept are gen 1 ones).
        let big = past.iter().max_by_key(|m| m.battles).cloned();
        prefs::use_temp_dir();
        let Ok(game) = Game::load(&GamePaths::for_game(sim::game::GameKind::Red)) else { return };
        let game = Arc::new(game);
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut app = App::new(PathOverrides::default());
        app.game = Some(game.clone());
        app.past = past.clone();
        app.last_scan = Some(Instant::now() + Duration::from_secs(3600));
        let time = |app: &mut App, label: &str| {
            let mut ms = vec![];
            let mut again = vec![];
            for frame in 0..40 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
                let t = Instant::now();
                let out = ctx.run(input, |ctx| app.frame(ctx));
                ms.push(t.elapsed().as_secs_f64() * 1000.0);
                if out.viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.repaint_delay.is_zero()) {
                    again.push(frame);
                }
            }
            let tail = &mut ms[10..];
            tail.sort_by(f64::total_cmp);
            eprintln!("{label}: median {:.2} ms, worst {:.2} ms; frames {again:?} of 40 asked for another at once", tail[tail.len() / 2], tail[tail.len() - 1]);
        };
        app.screen = Screen::History;
        time(&mut app, &format!("History ({} results)", past.len()));
        let Some(meta) = big else { return };
        let records = library::load_records(&meta.dir).unwrap();
        let strategy = strategy::parse(&meta.spec.strategy).unwrap();
        let summary = sim::stats::summarize(&game, &strategy, &records);
        let n = records.len();
        app.results = Some(Results::new(meta.clone(), records, summary, strategy, meta.spec.mode(), meta.spec.turbo, meta.spec.seed, meta.elapsed));
        app.screen = Screen::Results;
        app.filter = Filter::All;
        time(&mut app, &format!("Results ({n} battles, all shown)"));
        app.filter = Filter::Losses;
        time(&mut app, "Results (losses)");
        // Pictures of both, tall enough to show the battles table, with `SNAPSHOT_DIR` set.
        if let Ok(out) = std::env::var("SNAPSHOT_DIR")
            && let Some(mut renderer) = crate::export::Renderer::new()
        {
            // A new context: the timed one's textures were never handed to a renderer.
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            app.filter = Filter::All;
            for s in [Screen::Results, Screen::History] {
                app.screen = s;
                let name = format!("timed-{}.png", s.name().to_lowercase());
                renderer.render(&ctx, egui::vec2(1400.0, 1500.0), 1.0, 3, false, |ctx| app.frame(ctx)).save(PathBuf::from(&out).join(name)).unwrap();
            }
        }
    }
}
