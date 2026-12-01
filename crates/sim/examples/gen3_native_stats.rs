//! Generation 3 native engine: win rate and speed natively (parity streams), the win rate on the
//! emulator in ideal mode for comparison, and the hit rate of one of the player's moves (the
//! Thunder test: with the move's accuracy known, the native hit rate must match it).
//!
//! cargo run --release -p sim --example gen3_native_stats -- GAME TRAINER MON STRATEGY RUNS THREADS [EMU_RUNS] [MOVE]
//!
//! GAME is emerald or firered; MON is SPECIES:LEVEL:MOVES:ITEM (several joined with `+`);
//! BATTLESIM_SWEEP_ROM=PATH plays another ROM of the game (the cartridge).

use rayon::prelude::*;
use sim::backend::FixtureSpec;
use sim::driver::{Driver, Outcome, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::gen3::{Native, Start};
use sim::stats::wilson;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let kind = if a[1] == "firered" { GameKind::FireRed } else { GameKind::Emerald };
    let (trainer, mons, strategy) = (a[2].clone(), a[3].split('+').map(|s| s.to_string()).collect::<Vec<_>>(), a[4].clone());
    let runs: u64 = a[5].parse()?;
    let threads: usize = a[6].parse()?;
    let emu_runs: u64 = a.get(7).and_then(|s| s.parse().ok()).unwrap_or(0);
    let move_name = a.get(8).cloned();
    let paths = match std::env::var_os("BATTLESIM_SWEEP_ROM") {
        Some(rom) => GamePaths::resolve(Some(kind), Some(rom.into()), None, None, None)?,
        None => GamePaths::for_game(kind),
    };
    let game = Game::load(&paths)?;
    let native = Native::load(&game)?;
    let base = game.backend.new_game(game.default_machine_kind())?;
    let state = game.backend.fixture(&base, &FixtureSpec { mons, trainer: Some(trainer), badges: true, badge_count: None })?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let config = RunConfig { rng: RngMode::Parity, keep_log: move_name.is_some(), ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: config.clone(), master_seed: 5 };
    let start = Start::of(&native, &driver)?;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    let t0 = Instant::now();
    let recs: Vec<_> = pool.install(|| (0..runs).into_par_iter().map(|i| sim::native::gen3::run(&native, &driver, &start, i)).collect());
    let secs = t0.elapsed().as_secs_f64();
    let handed = recs.iter().filter(|r| r.is_err()).count();
    let ok: Vec<_> = recs.into_iter().filter_map(|r| r.ok()).collect();
    let wins = ok.iter().filter(|r| r.outcome == Outcome::Win).count() as u64;
    let decided = ok.iter().filter(|r| matches!(r.outcome, Outcome::Win | Outcome::Loss)).count() as u64;
    let (lo, hi) = wilson(wins, decided);
    let turns: u64 = ok.iter().map(|r| r.turns as u64).sum();
    println!(
        "native: {:.1}% ({:.1}-{:.1}) of {decided} decided, {handed} handed over; {:.0} battles/s on {threads} threads ({:.1} turns a battle)",
        100.0 * wins as f64 / decided.max(1) as f64, 100.0 * lo, 100.0 * hi, runs as f64 / secs, turns as f64 / ok.len().max(1) as f64
    );
    if let Some(m) = move_name {
        let id = game.data.find_move(&m).map(|m| m.id).ok_or_else(|| anyhow::anyhow!("no move {m}"))?;
        let (mut used, mut hit) = (0u64, 0u64);
        for r in &ok {
            for l in &r.log {
                if l.my_move == id {
                    used += 1;
                    if l.hits.iter().any(|h| !h.on_me && h.move_id == id) {
                        hit += 1;
                    }
                }
            }
        }
        let (lo, hi) = wilson(hit, used);
        println!("{m}: hit {hit} of {used}: {:.1}% ({:.1}-{:.1})", 100.0 * hit as f64 / used.max(1) as f64, 100.0 * lo, 100.0 * hi);
    }
    if emu_runs > 0 {
        let d = Driver { config: RunConfig { rng: RngMode::Ideal, keep_log: false, ..config }, ..driver };
        let t0 = Instant::now();
        let chunks: Vec<Vec<u64>> = (0..emu_runs).collect::<Vec<_>>().chunks((emu_runs as usize).div_ceil(threads)).map(|c| c.to_vec()).collect();
        let recs: Vec<_> = pool.install(|| {
            chunks
                .par_iter()
                .flat_map(|c| {
                    let mut m = d.emulator();
                    c.iter().map(|&i| d.run(m.as_mut(), i, None)).collect::<Vec<_>>()
                })
                .collect()
        });
        let secs = t0.elapsed().as_secs_f64();
        let wins = recs.iter().filter(|r| r.outcome == Outcome::Win).count() as u64;
        let decided = recs.iter().filter(|r| matches!(r.outcome, Outcome::Win | Outcome::Loss)).count() as u64;
        let (lo, hi) = wilson(wins, decided);
        let frames: u64 = recs.iter().map(|r| r.frames).sum();
        println!(
            "emulator (ideal mode): {:.1}% ({:.1}-{:.1}) of {decided} decided; {:.2} battles/s on {threads} threads ({:.0} frames a battle)",
            100.0 * wins as f64 / decided.max(1) as f64, 100.0 * lo, 100.0 * hi, emu_runs as f64 / secs, frames as f64 / recs.len().max(1) as f64
        );
    }
    Ok(())
}
