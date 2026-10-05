//! Development check: memory over repeated `prepare` and `calibrate` on a Generation 4 state, as
//! the calibration sweep does per state. `gen4_leak STATE STRATEGY_TEXT both|prepare|calibrate
//! ROUNDS RUNS THREADS`, or `gen4_leak --dir DIR RUNS THREADS [MAX]` to go through the states in DIR
//! as the sweep does (each with its own damaging moves).
use sim::driver::{Driver, RunConfig};
use sim::game::{Game, GamePaths};

#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCountersEx {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn K32GetProcessMemoryInfo(process: isize, counters: *mut ProcessMemoryCountersEx, cb: u32) -> i32;
}

fn private_mb() -> usize {
    let mut c = ProcessMemoryCountersEx { cb: std::mem::size_of::<ProcessMemoryCountersEx>() as u32, ..Default::default() };
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    c.private_usage >> 20
}

fn sweep_dir(dir: &str, runs: u64, threads: usize, max: usize) -> anyhow::Result<()> {
    let mut files: Vec<_> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "save_state")).collect();
    files.sort();
    let mut games: std::collections::HashMap<String, Game> = Default::default();
    println!("start: {} MB", private_mb());
    for path in files.iter().take(max) {
        let bytes = std::fs::read(path)?;
        let paths = GamePaths::resolve(None, None, None, None, Some(&bytes))?;
        let key = paths.rom.display().to_string();
        if !games.contains_key(&key) {
            games.insert(key.clone(), Game::load(&paths)?);
        }
        let game = &games[&key];
        let p = sim::prepare(game, &bytes, &Default::default())?;
        let moves: Vec<String> = p
            .info
            .me
            .moves
            .iter()
            .filter(|&&m| m != 0 && game.data.moves.get(m as usize).is_some_and(|d| d.power > 0) && game.backend.damage_supported(m).is_ok())
            .map(|&m| game.data.move_name(m).to_string())
            .collect();
        if moves.is_empty() {
            continue;
        }
        let (s, _) = sim::load_strategy(&format!("default: {}", moves.join(", ")), game, &p.info)?;
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 21 };
        let t = std::time::Instant::now();
        let cal = game.backend.calibrate(&driver, runs, threads)?;
        let frames: u64 = cal.records.iter().map(|r| r.frames).sum();
        println!(
            "{}: {} hits, {} frames in {:.1} s; {} MB",
            path.file_name().unwrap().to_string_lossy(),
            cal.damage.hits,
            frames,
            t.elapsed().as_secs_f64(),
            private_mb()
        );
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "--dir" {
        return sweep_dir(&args[2], args[3].parse()?, args[4].parse()?, args.get(5).and_then(|m| m.parse().ok()).unwrap_or(usize::MAX));
    }
    let state = std::fs::read(&args[1])?;
    let strategy = args[2].replace("\\n", "\n");
    let mode = args[3].as_str();
    let rounds: usize = args[4].parse()?;
    let runs: u64 = args[5].parse()?;
    let threads: usize = args[6].parse()?;
    let game = Game::load(&GamePaths::resolve(None, None, None, None, Some(&state))?)?;
    let first = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &first.info)?;
    println!("start: {} MB", private_mb());
    if mode == "runs" || mode == "runs-hook" {
        // One machine, `rounds` battles in a row on it (what each calibration worker does).
        let driver = Driver { game: &game, strategy: &s, snapshot: &first.snapshot, machine: first.machine, config: RunConfig::default(), master_seed: 21 };
        let mut m = driver.emulator();
        for r in 1..=rounds as u64 {
            let mut hook = |_: &dyn emu::Machine, _: &sim::driver::RunProgress| true;
            let rec = if mode == "runs-hook" { driver.run(m.as_mut(), r, Some(&mut hook)) } else { driver.run(m.as_mut(), r, None) };
            println!("battle {r} ({} frames): {} MB", rec.frames, private_mb());
        }
        return Ok(());
    }
    if mode == "thread" || mode == "pool" {
        // Per round: `threads` workers (plain threads, or a fresh rayon pool), each with its own
        // machine playing `runs` battles, then dropped.
        let driver = Driver { game: &game, strategy: &s, snapshot: &first.snapshot, machine: first.machine, config: RunConfig::default(), master_seed: 21 };
        let work = |w: u64| {
            let mut m = driver.emulator();
            for r in 0..runs {
                driver.run(m.as_mut(), w * 100 + r, None);
            }
        };
        for round in 1..=rounds {
            if mode == "thread" {
                std::thread::scope(|sc| {
                    for w in 0..threads as u64 {
                        sc.spawn(move || work(w));
                    }
                });
            } else {
                use rayon::prelude::*;
                let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
                pool.install(|| (0..threads as u64).into_par_iter().for_each(work));
            }
            println!("round {round}: {} MB", private_mb());
        }
        return Ok(());
    }
    for r in 1..=rounds {
        let p = if mode == "calibrate" { None } else { Some(sim::prepare(&game, &state, &Default::default())?) };
        if mode != "prepare" {
            let p = p.as_ref().unwrap_or(&first);
            let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 21 };
            let cal = game.backend.calibrate(&driver, runs, threads)?;
            assert_eq!(cal.damage.mismatched, 0);
        }
        drop(p);
        println!("after round {r}: {} MB", private_mb());
    }
    Ok(())
}
