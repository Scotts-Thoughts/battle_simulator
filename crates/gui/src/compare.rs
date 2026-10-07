//! Comparing a battle's variants (4 Test): each one plays the same battles (the same seed, so run
//! `i` of every variant starts from the same random numbers), in rounds, one variant after another,
//! so they keep level. It stops after a set number of battles each, or once the best is better
//! than every other beyond chance (with a cap). Each variant's battles are kept as a result under
//! History, like a run.
//!
//! Testing across levels (also 4 Test) runs on the same machinery: one strategy, with your Pokémon
//! at each level of a range (its stats worked out again for each), every level on the same battles.

use crate::app::{PathOverrides, load_game_and_state, result_meta};
use crate::library::{self, TestSpec};
use crate::variants::{self, CompareRow, Comparison, VariantResult};
use anyhow::Result;
use sim::driver::{Driver, Outcome, RunConfig, RunRecord};
use sim::game::Game;
use sim::runner::{Progress, Runner, StopRule};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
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

    /// "1 000 battles each", "until a clear winner, at most 5 000 each"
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
}

/// Battles per variant per round: small enough that a clear winner stops it early, large enough
/// that the threads stay busy.
pub fn round_size(threads: usize) -> u64 {
    (threads as u64 * 25).clamp(100, 500)
}

/// A variant to run: its id, name and test (strategy, Pokémon, save state, run settings).
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub spec: TestSpec,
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
}

pub struct CompareJob {
    pub live: Arc<Mutex<Live>>,
    pub cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<Result<Finished>>>,
    pub started: Instant,
    /// The save state whose variants these are.
    pub state: String,
    pub kind: Kind,
}

impl CompareJob {
    pub fn start(kind: Kind, state: String, entries: Vec<Entry>, until: Until, game: Option<Arc<Game>>) -> CompareJob {
        let rows = entries.iter().map(|e| LiveRow { name: e.name.clone(), ..Default::default() }).collect();
        let live = Arc::new(Mutex::new(Live { phase: "Starting".into(), rows, most: until.most() }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (l, c) = (live.clone(), cancel.clone());
        let handle = std::thread::spawn(move || work(kind, entries, until, game, &l, &c));
        CompareJob { live, cancel, handle: Some(handle), started: Instant::now(), state, kind }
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
}

fn prepare(e: &Entry, game: Option<Arc<Game>>) -> Result<Ready> {
    let spec = &e.spec;
    let opt = |v: &str| (!v.trim().is_empty()).then(|| PathBuf::from(v.trim()));
    let paths = PathOverrides { rom: opt(&spec.rom), sym: opt(&spec.sym), boot_rom: opt(&spec.boot_rom) };
    let opener = spec
        .opener
        .split(',')
        .filter(|b| !b.trim().is_empty())
        .map(|b| emu::Buttons::parse(b.trim()).ok_or_else(|| anyhow::anyhow!("unknown opener button `{b}`")))
        .collect::<Result<Vec<_>>>()?;
    let (game, prepared) = load_game_and_state(paths, game, spec.state.clone(), spec.fast, opener, spec.mon.clone())?;
    let (strategy, _) = sim::load_strategy(&spec.strategy, &game, &prepared.info).map_err(|e| anyhow::anyhow!("the strategy has problems: {e:#}"))?;
    Ok(Ready { game, prepared, strategy })
}

fn work(kind: Kind, entries: Vec<Entry>, until: Until, mut game: Option<Arc<Game>>, live: &Mutex<Live>, cancel: &AtomicBool) -> Result<Finished> {
    let started = Instant::now();
    // Each variant has its own Pokémon, so its own prepared battle.
    let mut ready: Vec<Option<Ready>> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("stopped");
        }
        live.lock().unwrap().phase = format!("Preparing {}", e.name);
        match prepare(e, game.clone()) {
            Ok(r) => {
                game = Some(r.game.clone());
                ready.push(Some(r));
            }
            Err(err) => {
                live.lock().unwrap().rows[i].error = Some(format!("{err:#}"));
                ready.push(None);
            }
        }
    }
    let runnable = ready.iter().filter(|r| r.is_some()).count();
    match kind {
        Kind::Variants if runnable < 2 => anyhow::bail!("{} of the variants can run; a comparison needs two", if runnable == 0 { "none" } else { "only one" }),
        Kind::Levels if runnable == 0 => anyhow::bail!("none of the levels can run"),
        _ => {}
    }
    let spec0 = &entries[0].spec;
    let round = round_size(spec0.threads.max(1));
    let most = until.most();
    let mut records: Vec<Vec<RunRecord>> = vec![Vec::new(); entries.len()];
    let mut done_each = 0u64;
    let mut rounds = 0u32;
    let mut clear_early = false;
    'rounds: while done_each < most {
        rounds += 1;
        let batch = round.min(most - done_each);
        live.lock().unwrap().phase = if rounds == 1 && batch == most { "Running".into() } else { format!("Round {rounds}") };
        for (i, r) in ready.iter().enumerate() {
            let Some(r) = r else { continue };
            if cancel.load(Ordering::Relaxed) {
                break 'rounds;
            }
            let spec = &entries[i].spec;
            let turbo = spec.turbo && r.game.backend.turbo_supported();
            let driver = Driver {
                game: &r.game,
                strategy: &r.strategy,
                snapshot: &r.prepared.snapshot,
                machine: r.prepared.machine,
                config: RunConfig { rng: spec.mode(), keep_log: true, turbo, ..Default::default() },
                master_seed: spec.seed,
            };
            let runner = Runner { driver: &driver, threads: spec.threads.max(1), stop: StopRule { max_runs: batch, until_ci: None, first: done_each } };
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
        done_each += batch;
        if let Until::Clear { .. } = until {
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

    // Each variant's battles as a result, like a run.
    let mut results = Vec::new();
    let mut rows = Vec::new();
    let z = if matches!(until, Until::Clear { .. }) { variants::Z_ROUNDS } else { variants::Z_ONCE };
    let table = table(&entries, &records);
    let (winner, lines, best) = variants::standings(&table, z);
    for (i, e) in entries.iter().enumerate() {
        let error = live.lock().unwrap().rows[i].error.clone();
        let mut row = CompareRow { id: e.id, name: e.name.clone(), vs_best: lines[i].clone(), error, result: None };
        if let (Some(r), false) = (&ready[i], records[i].is_empty()) {
            let mut spec = e.spec.clone();
            if kind == Kind::Levels {
                // "Variant 1 · Level 45" under History.
                spec.name = format!("{} · {}", spec.name, e.name);
            }
            spec.runs = records[i].len() as u64;
            spec.use_ci = false;
            let summary = sim::stats::summarize(&r.game, &r.strategy, &records[i]);
            let source = if kind == Kind::Levels { "levels" } else { "compare" };
            let meta = result_meta(&spec, source, &summary, records[i].len() as u64, started.elapsed().as_secs_f64());
            let dir = library::save_result(&meta, &records[i]).unwrap_or_default();
            let res = VariantResult::from_summary(&summary, records[i].len() as u64, spec.settings_text(), dir, &e.spec.strategy, e.spec.mon.as_ref());
            results.push((e.id, res.clone()));
            row.result = Some(res);
        }
        rows.push(row);
    }
    if rows.iter().all(|r| r.result.is_none()) {
        anyhow::bail!("stopped before any battle finished");
    }
    let name = |i: usize| entries[i].name.clone();
    let each = records.iter().map(|r| r.len() as u64).max().unwrap_or(0);
    if kind == Kind::Levels {
        let verdict = levels_verdict(&rows, best.map(|b| entries[b].id));
        let verdict = if stopped { format!("Stopped early. {verdict}") } else { verdict };
        let first = entries.first().map(|e| e.id).unwrap_or(0);
        let last = entries.last().map(|e| e.id).unwrap_or(0);
        let settings = format!("{} · levels {first}–{last} · {} · {} · seed {}", spec0.name, until.text(), if spec0.ideal { "ideal" } else { "authentic" }, spec0.seed);
        let comparison = Comparison { finished: crate::issues::now(), settings, rows, winner: None, verdict };
        return Ok(Finished { comparison, results: Vec::new() });
    }
    let verdict = match (winner, best) {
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
    let settings = format!("{} · {} · seed {}", until.text(), if spec0.ideal { "ideal" } else { "authentic" }, spec0.seed);
    let comparison = Comparison { finished: crate::issues::now(), settings, rows, winner: winner.map(|w| entries[w].id), verdict };
    Ok(Finished { comparison, results })
}

/// One line on a test across levels: the win rate at the lowest and highest level, the best, and
/// the lowest level as good as the best within chance. Each row's id is its level.
fn levels_verdict(rows: &[CompareRow], best: Option<u64>) -> String {
    let ran: Vec<(&CompareRow, &VariantResult)> = rows.iter().filter_map(|r| r.result.as_ref().map(|x| (r, x))).collect();
    let (Some(lo), Some(hi), Some(best)) = (ran.first(), ran.last(), best) else { return "Nothing to compare.".into() };
    let Some((_, b)) = ran.iter().find(|(r, _)| r.id == best) else { return "Nothing to compare.".into() };
    let pct = |x: &VariantResult| format!("{:.1}%", x.win_rate * 100.0);
    if ran.len() == 1 {
        return format!("{} at level {}.", pct(lo.1), lo.0.id);
    }
    let mut line = format!("{} at level {}, {} at level {}. Best: level {} ({})", pct(lo.1), lo.0.id, pct(hi.1), hi.0.id, best, pct(b));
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
        line += &format!("; from level {from} on, within chance of it");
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
