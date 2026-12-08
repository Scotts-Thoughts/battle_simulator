//! Comparing a battle's variants (4 Test): each one plays the same battles (the same seed, so run
//! `i` of every variant starts from the same random numbers). For a set number of battles each, a
//! variant plays all of its battles, then the next does. Until a clear winner, they play in rounds,
//! so they keep level, and stop once the best is better than every other beyond chance (with a cap). Each variant's battles are kept as a result under
//! History, like a run.
//!
//! Testing across levels (also 4 Test) runs on the same machinery: one strategy, with your Pokémon
//! at each level of a range (its stats worked out again for each), every level on the same battles.
//! Two setups can be tested across the same levels against each other (each a strategy and your
//! Pokémon as it has it: a Brave and a Quiet Nidoqueen, say): the second's entries carry ids from
//! [`VS`] up, every level of both on the same battles, so each level is a fair head-to-head.
//! So does testing across EVs: one strategy, with one of your Pokémon's EVs (stat experience in
//! Generations 1 and 2) at each value of a range.
//! So does testing across PP: one strategy, with one of your Pokémon's moves starting the battle at
//! each PP of a range (how soon it runs out, and comes to Struggle).
//! So does testing a route: each battle of a replay that is in an XP router route, with your Pokémon
//! as the route has it there and the battle's own strategy (or one from the route's plan).

use crate::app::{PathOverrides, load_game_and_state, result_meta};
use crate::library::{self, TestSpec};
use crate::variants::{self, CompareRow, Comparison, VariantResult};
use anyhow::Result;
use sim::driver::{Driver, Outcome, RunRecord};
use sim::game::Game;
use sim::runner::{Progress, Runner, StopRule};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;

/// When a comparison stops.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Until {
    /// This many battles each.
    Fixed(u64),
    /// Once the best is clearly better than every other, or at most this many battles each.
    Clear { cap: u64 },
}

impl Until {
    pub fn most(self) -> u64 {
        match self {
            Until::Fixed(n) => n,
            Until::Clear { cap } => cap,
        }
    }

    /// "1,000 battles each", "until a clear winner, at most 5,000 each"
    pub fn text(self) -> String {
        match self {
            Until::Fixed(n) => format!("{} battles each", library::group(n)),
            Until::Clear { cap } => format!("until a clear winner, at most {} each", library::group(cap)),
        }
    }
}

/// What is being compared.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The battle's variants.
    Variants,
    /// One strategy at each level of a range (each entry's id is its level).
    Levels,
    /// One strategy with one stat's EVs at each value of a range (each entry's id is the value).
    Evs,
    /// One strategy with one move's starting PP at each value of a range (each entry's id is the
    /// PP).
    Pps,
    /// Every battle of a replay that is in a route, with your Pokémon as the route has it there
    /// (each entry's id is its battle's index in the route).
    Route,
}

impl Kind {
    /// One strategy at each value of a range: every value plays all its battles in one pass.
    fn is_range(self) -> bool {
        matches!(self, Kind::Levels | Kind::Evs | Kind::Pps)
    }
}

/// A test of two setups across levels: the second setup's entries are numbered from here (its
/// level plus `VS`), the first's by their level.
pub const VS: u64 = 1_000;

/// A test across a range keeps the turn-by-turn log of this many battles at each value; the rest
/// keep everything else (who won, how, how long, Struggle). With every log, 31 PP values of 100,000
/// battles were 41 GB and took nearly four minutes to save. Any battle can still be watched: that plays it
/// again.
pub const LOGGED: u64 = 1_000;

/// The same for the battles of a comparison or a route, which keep more of them: 7 variants of
/// 100,000 battles with every log are about 3 GB on disk, and more in memory while they run.
pub const LOGGED_VARIANT: u64 = 10_000;

/// Battles per variant in the first round, until a clear winner: small enough that a clear winner stops it early, large enough
/// that the threads stay busy.
pub fn round_size(threads: usize) -> u64 {
    (threads as u64 * 25).clamp(100, 500)
}

/// Battles per variant in the next round, after `done` each: a quarter as many again, once that is
/// more than the first round. A round costs its setup, and the threads waiting for its slowest
/// battle. Measured on Crystal, 14 threads: 100,000 native battles took 9.3 s in rounds of 350 and
/// 0.9 s in one pass; with 1 battle in 200 handed to the emulator, 5,000 took 10 s and 1.4 s.
fn next_round(first: u64, done: u64) -> u64 {
    first.max(done / 4)
}

/// Results saved at once, at most. Measured with every turn log and indented: saving a level of 10,000 battles is 51 MB of JSON (60 ms to
/// write out, 25 ms to disk); 8 levels took 0.68 s one after another, 0.30 s on 4 threads and
/// 0.22 s on 8 (each thread holds one result's JSON while it writes).
const SAVE_THREADS: usize = 8;

/// A variant to run: its id, name and test (strategy, Pokémon, save state, run settings).
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub spec: TestSpec,
    /// Testing a route: the route's battle. Your Pokémon is set as the route has it, and a blank
    /// strategy is written from the route's plan.
    pub route: Option<route::RouteBattle>,
}

/// Live numbers for the screen.
#[derive(Clone, Debug, Default)]
pub struct Live {
    /// "Preparing Curse setup", "Round 3", …
    pub phase: String,
    pub rows: Vec<LiveRow>,
    /// Battles each, at most.
    pub most: u64,
}

#[derive(Clone, Debug, Default)]
pub struct LiveRow {
    pub name: String,
    pub done: u64,
    pub wins: u64,
    pub decided: u64,
    pub error: Option<String>,
}

pub struct Finished {
    pub comparison: Comparison,
    /// Each variant's latest numbers, by id.
    pub results: Vec<(u64, VariantResult)>,
    /// Two setups across levels: the second's rows (by level), its verdict how the two compare.
    pub versus: Option<Comparison>,
}

pub struct CompareJob {
    pub live: Arc<Mutex<Live>>,
    pub cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<Result<Finished>>>,
    pub started: Instant,
    /// The save state whose variants these are.
    pub state: String,
    pub kind: Kind,
    /// A test across levels, EVs or PP: the strategy (variant) being tested.
    pub subject: String,
    /// A test across EVs: the stat ("Atk"). Across PP: the move ("Harden").
    pub stat: String,
    /// A test of two setups across levels: the second setup (variant) being tested.
    pub versus: String,
}

impl CompareJob {
    pub fn start(kind: Kind, state: String, entries: Vec<Entry>, until: Until, game: Option<Arc<Game>>) -> CompareJob {
        let rows = entries.iter().map(|e| LiveRow { name: e.name.clone(), ..Default::default() }).collect();
        let live = Arc::new(Mutex::new(Live { phase: "Starting".into(), rows, most: until.most() }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (l, c) = (live.clone(), cancel.clone());
        let handle = std::thread::spawn(move || work(kind, entries, until, game, &l, &c));
        CompareJob { live, cancel, handle: Some(handle), started: Instant::now(), state, kind, subject: String::new(), stat: String::new(), versus: String::new() }
    }

    pub fn is_finished(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| h.is_finished())
    }

    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn stopped(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// Once finished: the outcome.
    pub fn take(&mut self) -> Result<Finished> {
        self.handle.take().map(|h| h.join().unwrap_or_else(|_| Err(anyhow::anyhow!("the comparison crashed")))).unwrap_or_else(|| Err(anyhow::anyhow!("already taken")))
    }
}

/// One variant, ready to run.
struct Ready {
    game: Arc<Game>,
    prepared: Arc<sim::Prepared>,
    strategy: strategy::Strategy,
    /// The test as it runs (for a route: the strategy and Pokémon worked out for it).
    spec: TestSpec,
}

fn prepare(e: &Entry, game: Option<Arc<Game>>) -> Result<Ready> {
    let mut spec = e.spec.clone();
    if let Some(battle) = &e.route {
        // As the state has it first: your Pokémon there, and the battle to write a strategy for.
        let mut plain = spec.clone();
        plain.mon = None;
        let (game, base) = load(&plain, game)?;
        let lead = base.lead.clone().ok_or_else(|| anyhow::anyhow!("this game's Pokémon cannot be changed"))?;
        let (cfg, _) = route::apply::mon_config(&game, &lead, &battle.mon)?;
        if spec.strategy.trim().is_empty() {
            let (body, _) = route::apply::strategy_text(&game, &base.info, battle, cfg.moves);
            spec.strategy = format!("# {} vs {}\n{body}", crate::form::display_name(&base.info.me.species_name), crate::form::display_name(&base.info.trainer_name));
        }
        spec.mon = (cfg != lead).then_some(cfg);
        return finish(spec, Some(game));
    }
    finish(spec, game)
}

fn load(spec: &TestSpec, game: Option<Arc<Game>>) -> Result<(Arc<Game>, Arc<sim::Prepared>)> {
    let opt = |v: &str| (!v.trim().is_empty()).then(|| PathBuf::from(v.trim()));
    let paths = PathOverrides { rom: opt(&spec.rom), sym: opt(&spec.sym), boot_rom: opt(&spec.boot_rom) };
    let opener = spec
        .opener
        .split(',')
        .filter(|b| !b.trim().is_empty())
        .map(|b| emu::Buttons::parse(b.trim()).ok_or_else(|| anyhow::anyhow!("unknown opener button `{b}`")))
        .collect::<Result<Vec<_>>>()?;
    load_game_and_state(paths, game, spec.state.clone(), spec.fast_text(), opener, spec.mon.clone())
}

fn finish(spec: TestSpec, game: Option<Arc<Game>>) -> Result<Ready> {
    let (game, prepared) = load(&spec, game)?;
    let (strategy, _) = sim::load_strategy(&spec.strategy, &game, &prepared.info).map_err(|e| anyhow::anyhow!("the strategy has problems: {e:#}"))?;
    Ok(Ready { game, prepared, strategy, spec })
}

/// Prepare every entry (each has its own Pokémon, so its own prepared battle), several at once on
/// the test's threads: each plays its battle's opening on a machine of its own. One after another,
/// a Crystal test across 21 levels spent 6 s here (0.3 s a level); on 8 threads, under 1 s.
/// An entry that cannot be prepared keeps its error on its row.
fn prepare_all(entries: &[Entry], mut game: Option<Arc<Game>>, live: &Mutex<Live>, cancel: &AtomicBool) -> Result<Vec<Option<Ready>>> {
    let n = entries.len();
    let mut ready: Vec<Option<Ready>> = (0..n).map(|_| None).collect();
    let keep = |i: usize, got: Result<Ready>, ready: &mut Vec<Option<Ready>>| match got {
        Ok(r) => ready[i] = Some(r),
        Err(err) => live.lock().unwrap().rows[i].error = Some(format!("{err:#}")),
    };
    let say = |l: &mut Live, done: usize| l.phase = if n == 1 { format!("Preparing {}", entries[0].name) } else { format!("Preparing: {done} of {n} ready") };
    let phase = |done: usize| say(&mut live.lock().unwrap(), done);
    let mut first = 0;
    // The game not loaded yet: the first entry loads it, and the rest share it.
    while game.is_none() && first < n {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("stopped");
        }
        phase(first);
        let got = prepare(&entries[first], None);
        if let Ok(r) = &got {
            game = Some(r.game.clone());
        }
        keep(first, got, &mut ready);
        first += 1;
    }
    let threads = entries.first().map(|e| e.spec.threads).unwrap_or(1);
    let done = AtomicUsize::new(first);
    phase(first);
    let got = at_once(first..n, threads, cancel, |i| {
        let r = prepare(&entries[i], game.clone());
        // Counted under the lock, so the count shown never goes back.
        let mut l = live.lock().unwrap();
        say(&mut l, done.fetch_add(1, Ordering::Relaxed) + 1);
        r
    });
    if cancel.load(Ordering::Relaxed) {
        anyhow::bail!("stopped");
    }
    for (i, r) in got.into_iter().enumerate().skip(first) {
        match r {
            Some(r) => keep(i, r, &mut ready),
            None => live.lock().unwrap().rows[i].error = Some("preparing it crashed".into()),
        }
    }
    Ok(ready)
}

/// `f(i)` for each `i` of `range`, on up to `threads` threads at once (each takes the next one
/// left), by index: `None` where it did not run (outside the range, stopped, or its thread crashed).
fn at_once<T: Send>(range: std::ops::Range<usize>, threads: usize, cancel: &AtomicBool, f: impl Fn(usize) -> T + Sync) -> Vec<Option<T>> {
    let mut out: Vec<Option<T>> = (0..range.end).map(|_| None).collect();
    let next = AtomicUsize::new(range.start);
    let threads = threads.clamp(1, range.len().max(1));
    let got: Vec<(usize, T)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut got = Vec::new();
                    while !cancel.load(Ordering::Relaxed) {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= range.end {
                            break;
                        }
                        got.push((i, f(i)));
                    }
                    got
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    for (i, x) in got {
        out[i] = Some(x);
    }
    out
}

fn work(kind: Kind, entries: Vec<Entry>, until: Until, game: Option<Arc<Game>>, live: &Mutex<Live>, cancel: &AtomicBool) -> Result<Finished> {
    let started = Instant::now();
    let ready = prepare_all(&entries, game, live, cancel)?;
    let runnable = ready.iter().filter(|r| r.is_some()).count();
    match kind {
        Kind::Variants if runnable < 2 => anyhow::bail!("{} of the variants can run; a comparison needs two", if runnable == 0 { "none" } else { "only one" }),
        Kind::Levels if runnable == 0 => anyhow::bail!("none of the levels can run"),
        Kind::Evs if runnable == 0 => anyhow::bail!("none of the EV values can run"),
        Kind::Pps if runnable == 0 => anyhow::bail!("none of the PP values can run"),
        Kind::Route if runnable == 0 => anyhow::bail!("none of the battles can run"),
        _ => {}
    }
    let spec0 = &entries[0].spec;
    let most = until.most();
    // Only a comparison until a clear winner looks at the numbers on the way: the rest run all of
    // an entry's battles in one pass.
    let in_rounds = kind == Kind::Variants && matches!(until, Until::Clear { .. });
    let first_round = round_size(spec0.threads.max(1));
    let keep_logs = if kind.is_range() { LOGGED } else { LOGGED_VARIANT };
    let mut records: Vec<Vec<RunRecord>> = vec![Vec::new(); entries.len()];
    let mut done_each = 0u64;
    let mut rounds = 0u32;
    let mut clear_early = false;
    'rounds: while done_each < most {
        rounds += 1;
        let batch = if in_rounds { next_round(first_round, done_each).min(most - done_each) } else { most };
        live.lock().unwrap().phase = if rounds == 1 && batch == most { "Running".into() } else { format!("Round {rounds}") };
        for (i, r) in ready.iter().enumerate() {
            let Some(r) = r else { continue };
            if cancel.load(Ordering::Relaxed) {
                break 'rounds;
            }
            let spec = &r.spec;
            // (first battle, how many, with their turn logs)
            let logged = keep_logs.saturating_sub(done_each).min(batch);
            for (first, n, keep_log) in [(done_each, logged, true), (done_each + logged, batch - logged, false)] {
                if n == 0 || cancel.load(Ordering::Relaxed) {
                    continue;
                }
                let driver = Driver {
                    game: &r.game,
                    strategy: &r.strategy,
                    snapshot: &r.prepared.snapshot,
                    machine: r.prepared.machine,
                    config: sim::RunConfig { keep_log, ..spec.run_config(&r.game) },
                    master_seed: spec.seed,
                };
                let runner = Runner { driver: &driver, threads: spec.threads.max(1), stop: StopRule { max_runs: n, until_ci: None, first } };
                let before = {
                    let row = &live.lock().unwrap().rows[i];
                    (row.done, row.wins, row.decided)
                };
                let got = runner.run(cancel, &|p: &Progress| {
                    let row = &mut live.lock().unwrap().rows[i];
                    (row.done, row.wins, row.decided) = (before.0 + p.done, before.1 + p.wins, before.2 + p.decided);
                });
                records[i].extend(got);
            }
        }
        done_each += batch;
        if in_rounds {
            let table = table(&entries, &records);
            let (winner, _, _) = variants::standings(&table, variants::Z_ROUNDS);
            if winner.is_some() {
                clear_early = done_each < most;
                break;
            }
        }
    }
    let stopped = cancel.load(Ordering::Relaxed);
    live.lock().unwrap().phase = "Saving the results".into();

    // Each variant's battles as a result, like a run, several saved at once.
    let source = match kind {
        Kind::Levels => "levels",
        Kind::Evs => "evs",
        Kind::Pps => "pps",
        Kind::Route => "route",
        Kind::Variants => "compare",
    };
    // Folders are made one at a time: two results of the same name and second would pick the same.
    let one_folder = Mutex::new(());
    let saved = at_once(0..entries.len(), spec0.threads.min(SAVE_THREADS), &AtomicBool::new(false), |i| {
        let (Some(r), false) = (&ready[i], records[i].is_empty()) else { return None };
        let mut spec = r.spec.clone();
        if kind.is_range() {
            // "Variant 1 · Level 45" (or "Variant 1 · 252 Atk EVs", "Variant 1 · 12 Harden PP") under History; two setups'
            // entries are named that way already.
            spec.name = if entries[i].name.starts_with(&format!("{} · ", spec.name)) { entries[i].name.clone() } else { format!("{} · {}", spec.name, entries[i].name) };
        }
        spec.runs = records[i].len() as u64;
        spec.use_ci = false;
        let summary = sim::stats::summarize(&r.game, &r.strategy, &records[i]);
        let mut meta = result_meta(&spec, source, &summary, records[i].len() as u64, started.elapsed().as_secs_f64());
        meta.opening_frames = r.prepared.opening_frames;
        let dir = {
            let _one = one_folder.lock().unwrap();
            library::new_result_dir(&meta)
        };
        let dir = dir.and_then(|d| library::write_result(&d, &meta, &records[i]).map(|_| d)).unwrap_or_default();
        Some(VariantResult::from_summary(&summary, &records[i], spec.settings_text(), dir, &r.spec.strategy, r.spec.mon.as_ref()))
    });
    let mut results = Vec::new();
    let mut rows = Vec::new();
    let z = if matches!(until, Until::Clear { .. }) { variants::Z_ROUNDS } else { variants::Z_ONCE };
    let table = table(&entries, &records);
    let (winner, lines, best) = variants::standings(&table, z);
    for ((i, e), saved) in entries.iter().enumerate().zip(saved) {
        let mut error = live.lock().unwrap().rows[i].error.clone();
        let result = saved.unwrap_or_else(|| {
            error.get_or_insert_with(|| "saving it crashed".into());
            None
        });
        if let Some(res) = &result {
            results.push((e.id, res.clone()));
        }
        rows.push(CompareRow { id: e.id, name: e.name.clone(), vs_best: lines[i].clone(), error, result, vs_other: String::new() });
    }
    if rows.iter().all(|r| r.result.is_none()) {
        anyhow::bail!("stopped before any battle finished");
    }
    let name = |i: usize| entries[i].name.clone();
    let each = records.iter().map(|r| r.len() as u64).max().unwrap_or(0);
    if kind == Kind::Route {
        for row in &mut rows {
            row.vs_best.clear();
        }
        let verdict = route_verdict(&rows);
        let verdict = if stopped { format!("Stopped early. {verdict}") } else { verdict };
        let settings = format!("{} · {} · seed {}", until.text(), crate::library::mode_name(spec0.mode()), spec0.seed);
        let comparison = Comparison { finished: crate::issues::now(), settings, rows, winner: None, verdict, ..Default::default() };
        return Ok(Finished { comparison, results: Vec::new(), versus: None });
    }
    if kind == Kind::Levels && entries.iter().any(|e| e.id >= VS) {
        let (a, b) = levels_versus(&entries, &records, rows, until, stopped);
        return Ok(Finished { comparison: a, results: Vec::new(), versus: Some(b) });
    }
    if kind.is_range() {
        // A row by its id: "level 45", or by its name: "252 Atk EVs", "12 Harden PP".
        let at = |id: u64| if kind == Kind::Levels { format!("level {id}") } else { entries.iter().find(|e| e.id == id).map(|e| e.name.clone()).unwrap_or_else(|| id.to_string()) };
        let best = best.map(|b| entries[b].id);
        let verdict = if kind == Kind::Pps { pps_verdict(&rows, best, at) } else { levels_verdict(&rows, best, at) };
        let verdict = if stopped { format!("Stopped early. {verdict}") } else { verdict };
        let first = entries.first().map(|e| e.id).unwrap_or(0);
        let last = entries.last().map(|e| e.id).unwrap_or(0);
        let range = if kind == Kind::Levels { format!("levels {first}–{last}") } else { format!("{} {first}–{last}", entries.first().map(|e| e.name.split_once(' ').map(|(_, unit)| unit).unwrap_or("")).unwrap_or("")) };
        let settings = format!("{} · {range} · {} · {} · seed {}", spec0.name, until.text(), crate::library::mode_name(spec0.mode()), spec0.seed);
        let comparison = Comparison { finished: crate::issues::now(), settings, rows, winner: None, verdict, ..Default::default() };
        return Ok(Finished { comparison, results: Vec::new(), versus: None });
    }
    // Stopped before some of them had a battle: nothing is the best of them all yet.
    let unplayed: Vec<&str> = (0..entries.len()).filter(|&i| ready[i].is_some() && records[i].is_empty()).map(|i| entries[i].name.as_str()).collect();
    let winner = winner.filter(|_| unplayed.is_empty());
    let verdict = match (winner, best) {
        (_, Some(b)) if !unplayed.is_empty() => {
            let played = records.iter().filter(|r| !r.is_empty()).count();
            let so_far = if played > 1 { format!("{} leads those that have", name(b)) } else { format!("only {} has", name(b)) };
            format!("{} had no battles yet; {so_far}.", unplayed.join(", "))
        }
        (Some(w), _) if clear_early => format!("{} is the best: clearly better than every other variant (99%), after {} battles each.", name(w), library::group(each)),
        (Some(w), _) => format!("{} is the best: clearly better than every other variant ({}%).", name(w), if z == variants::Z_ROUNDS { 99 } else { 95 }),
        (None, Some(b)) => {
            let close: Vec<String> = rows.iter().filter(|r| r.vs_best.contains("within chance")).map(|r| r.name.clone()).collect();
            format!(
                "{} leads, but {} could be as good: the difference is within chance{}.",
                name(b),
                close.join(", "),
                if matches!(until, Until::Clear { .. }) && !stopped { format!(" after {} battles each (the cap)", library::group(each)) } else { String::new() }
            )
        }
        (None, None) => "Nothing to compare.".into(),
    };
    let verdict = if stopped { format!("Stopped early. {verdict}") } else { verdict };
    let settings = format!("{} · {} · seed {}", until.text(), crate::library::mode_name(spec0.mode()), spec0.seed);
    let comparison = Comparison { finished: crate::issues::now(), settings, rows, winner: winner.map(|w| entries[w].id), verdict, ..Default::default() };
    Ok(Finished { comparison, results, versus: None })
}

/// Two setups tested across the same levels: each setup's rows as a test across levels of its own
/// (ids back to levels, each against its own best level, its own verdict), and each level against
/// the other setup's at the same level (`vs_other`, from the same battles: McNemar's test, as the
/// variants are compared). Returns (the first setup's, the second's); the second's verdict says
/// how the two compare.
fn levels_versus(entries: &[Entry], records: &[Vec<RunRecord>], rows: Vec<CompareRow>, until: Until, stopped: bool) -> (Comparison, Comparison) {
    let table = table(entries, records);
    let groups: [Vec<usize>; 2] = [(0..entries.len()).filter(|&i| entries[i].id < VS).collect(), (0..entries.len()).filter(|&i| entries[i].id >= VS).collect()];
    let at = |id: u64| format!("level {id}");
    let finished = crate::issues::now();
    let mut out: Vec<(Comparison, Vec<usize>)> = Vec::new();
    for g in groups {
        let sub: Vec<(&str, &[RunRecord], f64)> = g.iter().map(|&i| table[i]).collect();
        let (_, lines, best) = variants::standings(&sub, variants::Z_ONCE);
        let own: Vec<CompareRow> = g.iter().zip(lines).map(|(&i, line)| CompareRow { id: entries[i].id % VS, vs_best: line, ..rows[i].clone() }).collect();
        let verdict = levels_verdict(&own, best.map(|b| entries[g[b]].id % VS), at);
        let spec = &entries[g.first().copied().unwrap_or(0)].spec;
        let (first, last) = (own.first().map(|r| r.id).unwrap_or(0), own.last().map(|r| r.id).unwrap_or(0));
        let settings = format!("{} · levels {first}–{last} · {} · {} · seed {}", spec.name, until.text(), crate::library::mode_name(spec.mode()), spec.seed);
        out.push((Comparison { finished: finished.clone(), settings, rows: own, winner: None, verdict, subject: spec.name.clone(), ..Default::default() }, g));
    }
    let (mut b, gb) = out.pop().unwrap_or_default();
    let (mut a, ga) = out.pop().unwrap_or_default();
    // Level by level, the second against the first, on the same battles.
    let (mut a_better, mut b_better, mut even, mut diffs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (ra, &ia) in a.rows.iter_mut().zip(&ga) {
        let Some(k) = b.rows.iter().position(|r| r.id == ra.id) else { continue };
        let ib = gb[k];
        let rb = &mut b.rows[k];
        let (Some(xa), Some(xb)) = (&ra.result, &rb.result) else { continue };
        let d = (xb.win_rate - xa.win_rate) * 100.0;
        let (z, _) = variants::paired_z(&records[ib], &records[ia]);
        diffs.push(d);
        let (word_b, word_a) = if z >= variants::Z_ONCE {
            b_better.push(ra.id);
            ("clearly better", "clearly worse")
        } else if z <= -variants::Z_ONCE {
            a_better.push(ra.id);
            ("clearly worse", "clearly better")
        } else {
            even.push(ra.id);
            ("within chance", "within chance")
        };
        rb.vs_other = format!("{d:+.1} pt, {word_b}");
        ra.vs_other = format!("{:+.1} pt, {word_a}", -d);
    }
    b.verdict = versus_verdict(&a.subject, &b.subject, &a_better, &b_better, &even, &diffs);
    if stopped {
        a.verdict = format!("Stopped early. {}", a.verdict);
        b.verdict = format!("Stopped early. {}", b.verdict);
    }
    (a, b)
}

/// One line on two setups across levels: at which levels each is better beyond chance, and by how
/// much one wins more often on average.
fn versus_verdict(a: &str, b: &str, a_better: &[u64], b_better: &[u64], even: &[u64], diffs: &[f64]) -> String {
    if diffs.is_empty() {
        return "Nothing to compare: no level ran for both.".into();
    }
    let mean = diffs.iter().sum::<f64>() / diffs.len() as f64;
    let (lead, behind, ahead) = if mean >= 0.0 { (b, a, mean) } else { (a, b, -mean) };
    let average = format!("on average {lead} wins {ahead:.1} pt more often than {behind}");
    let at = |l: &[u64]| format!("{} ({})", if l.len() == 1 { "1 level".to_string() } else { format!("{} levels", l.len()) }, level_list(l));
    let mut parts = Vec::new();
    if !b_better.is_empty() {
        parts.push(format!("{b} is clearly better at {}", at(b_better)));
    }
    if !a_better.is_empty() {
        parts.push(format!("{a} is clearly better at {}", at(a_better)));
    }
    if parts.is_empty() {
        return format!("{a} and {b} are within chance of each other at every level; {average}.");
    }
    if !even.is_empty() {
        parts.push(format!("within chance at {}", at(even)));
    }
    format!("{}; {average}.", parts.join(", "))
}

/// "45–48, 50": levels, runs of them as ranges.
fn level_list(levels: &[u64]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < levels.len() {
        let mut j = i;
        while j + 1 < levels.len() && levels[j + 1] == levels[j] + 1 {
            j += 1;
        }
        out.push(if j > i { format!("{}–{}", levels[i], levels[j]) } else { levels[i].to_string() });
        i = j + 1;
    }
    out.join(", ")
}

/// One line on a test across levels (or EVs): the win rate at the lowest and highest level, the
/// best, and the lowest level as good as the best within chance. Each row's id is its level (or
/// EVs); `at` says it in words ("level 45", "252 Atk EVs").
fn levels_verdict(rows: &[CompareRow], best: Option<u64>, at: impl Fn(u64) -> String) -> String {
    let ran: Vec<(&CompareRow, &VariantResult)> = rows.iter().filter_map(|r| r.result.as_ref().map(|x| (r, x))).collect();
    let (Some(lo), Some(hi), Some(best)) = (ran.first(), ran.last(), best) else { return "Nothing to compare.".into() };
    let Some((_, b)) = ran.iter().find(|(r, _)| r.id == best) else { return "Nothing to compare.".into() };
    let pct = |x: &VariantResult| format!("{:.1}%", x.win_rate * 100.0);
    if ran.len() == 1 {
        return format!("{} at {}.", pct(lo.1), at(lo.0.id));
    }
    let mut line = format!("{} at {}, {} at {}. Best: {} ({})", pct(lo.1), at(lo.0.id), pct(hi.1), at(hi.0.id), at(best), pct(b));
    // The lowest level from which every level up to the best is within chance of it.
    let mut from = best;
    for (r, _) in ran.iter().rev().filter(|(r, _)| r.id < best) {
        if r.vs_best.contains("within chance") {
            from = r.id;
        } else {
            break;
        }
    }
    if from < best {
        line += &format!("; from {} on, within chance of it", at(from));
    }
    line + "."
}

/// One line on a test across PP, as [`levels_verdict`]. More PP is not always better (fewer bring
/// Struggle sooner), so it gives the whole stretch around the best that is within chance of it.
fn pps_verdict(rows: &[CompareRow], best: Option<u64>, at: impl Fn(u64) -> String) -> String {
    let ran: Vec<(&CompareRow, &VariantResult)> = rows.iter().filter_map(|r| r.result.as_ref().map(|x| (r, x))).collect();
    let Some(b) = best.and_then(|best| ran.iter().position(|(r, _)| r.id == best)) else { return "Nothing to compare.".into() };
    let last = ran.len() - 1;
    let rate = |i: usize| format!("{:.1}%", ran[i].1.win_rate * 100.0);
    let place = |i: usize| at(ran[i].0.id);
    if last == 0 {
        return format!("{} at {}.", rate(0), place(0));
    }
    let close = |i: usize| i == b || ran[i].0.vs_best.contains("within chance");
    let from = (0..=b).rev().take_while(|&i| close(i)).last().unwrap_or(b);
    let to = (b..=last).take_while(|&i| close(i)).last().unwrap_or(b);
    let ends = format!("{} at {}, {} at {}.", rate(0), place(0), rate(last), place(last));
    if (from, to) == (0, last) {
        return format!("{ends} The PP make no difference beyond chance.");
    }
    let near = if from < to { format!("; {} to {} PP are within chance of it", ran[from].0.id, ran[to].0.id) } else { String::new() };
    format!("{ends} Best: {} ({}){near}.", place(b), rate(b))
}

/// One line on a route test: how many battles were won almost always, and the hardest ones.
fn route_verdict(rows: &[CompareRow]) -> String {
    let ran: Vec<(&CompareRow, &VariantResult)> = rows.iter().filter_map(|r| r.result.as_ref().map(|x| (r, x))).collect();
    if ran.is_empty() {
        return "Nothing ran.".into();
    }
    let failed = rows.len() - ran.len();
    let safe = ran.iter().filter(|(_, x)| x.win_rate >= 0.95).count();
    let mut hard: Vec<&(&CompareRow, &VariantResult)> = ran.iter().filter(|(_, x)| x.win_rate < 0.95).collect();
    hard.sort_by(|a, b| a.1.win_rate.total_cmp(&b.1.win_rate));
    let mut line = format!("{safe} of {} battles won at least 95% of the time", ran.len());
    if !hard.is_empty() {
        let list: Vec<String> = hard.iter().take(3).map(|(r, x)| format!("{} {:.1}%", r.name, x.win_rate * 100.0)).collect();
        line += &format!("; hardest: {}", list.join(", "));
    }
    if failed > 0 {
        line += &format!("; {failed} could not run");
    }
    line + "."
}

/// (name, records, win rate) for each variant.
fn table<'a>(entries: &'a [Entry], records: &'a [Vec<RunRecord>]) -> Vec<(&'a str, &'a [RunRecord], f64)> {
    entries
        .iter()
        .zip(records)
        .map(|(e, r)| {
            let decided = r.iter().filter(|x| x.outcome != Outcome::Stalled).count();
            let wins = r.iter().filter(|x| x.outcome == Outcome::Win).count();
            (e.name.as_str(), r.as_slice(), if decided == 0 { 0.0 } else { wins as f64 / decided as f64 })
        })
        .collect()
}

#[cfg(test)]
mod round_tests {
    use super::*;

    /// Rounds start small (a clear winner stops early) and grow, so a long comparison is few rounds.
    #[test]
    fn rounds_grow() {
        let (mut done, mut rounds) = (0, Vec::new());
        while done < 100_000 {
            let n = next_round(350, done).min(100_000 - done);
            rounds.push(n);
            done += n;
        }
        assert_eq!(rounds[..4], [350, 350, 350, 350]);
        assert_eq!(done, 100_000);
        assert!(rounds.len() < 30, "{} rounds", rounds.len());
    }
}
