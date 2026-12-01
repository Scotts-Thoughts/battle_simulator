//! Phase 5 of the native engine (PLAN-native-gen2.md): for every trainer in the ROM, build a
//! battle against them (a fixture from a new game: a Pokémon a few levels above their best, with
//! the moves given) and compare `RUNS` battles on the native engine with the emulator's parity
//! battles (`sim::native::check`), with the strategy `default: best`.
//!
//! cargo run --release -p sim --example native_sweep -- [FIRST] [COUNT] [THREADS] [RUNS] [MON]
//!
//! MON is SPECIES:MOVE,MOVE,MOVE,MOVE:ITEM (the level is set per trainer); default
//! NIDOKING:EARTHQUAKE,ICE BEAM,THUNDERBOLT,TOXIC:LEFTOVERS. Several, joined with `+`, make a
//! party (each at the trainer's level).
//!
//! BATTLESIM_SWEEP_EDGES=1 draws boundary values half the time on both sides
//! (`sim::native::gen2::boundary_rolls`).
//!
//! BATTLESIM_SWEEP_ROM=PATH sweeps another Crystal ROM (for example the cartridge,
//! `originals/2-Crystal.gbc`) instead of the default build.

use rayon::prelude::*;
use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen2::{Native, Start};
use std::collections::BTreeMap;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: usize| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (first, count, threads, runs) = (arg(1, 0), arg(2, 10_000), arg(3, 4), arg(4, 3) as u64);
    let mon = args.get(5).cloned().unwrap_or_else(|| "NIDOKING:EARTHQUAKE,ICE BEAM,THUNDERBOLT,TOXIC:LEFTOVERS".into());
    let party: Vec<(String, String)> = mon
        .split('+')
        .map(|m| m.split_once(':').map(|(s, r)| (s.to_string(), r.to_string())).expect("SPECIES:MOVES:ITEM"))
        .collect();
    let paths = match std::env::var_os("BATTLESIM_SWEEP_ROM") {
        Some(rom) => GamePaths::resolve(Some(GameKind::Crystal), Some(rom.into()), None, None, None)?,
        None => GamePaths::for_game(GameKind::Crystal),
    };
    let game = Game::load(&paths)?;
    eprintln!("{}", paths.rom.display());
    let native = Native::load(&game)?;
    let base = game.backend.new_game(game.default_machine_kind())?;
    // BATTLESIM_SWEEP_ONLY=CLASS:ID,CLASS:ID picks trainers instead of FIRST/COUNT.
    let only: Option<Vec<String>> = std::env::var("BATTLESIM_SWEEP_ONLY").ok().map(|v| v.split(',').map(|x| x.trim().to_string()).collect());
    let trainers: Vec<_> = match &only {
        Some(o) => native.gen2.data.trainers.iter().filter(|t| o.contains(&format!("{}:{}", t.class, t.id))).cloned().collect(),
        None => native.gen2.data.trainers.iter().skip(first).take(count).cloned().collect(),
    };
    eprintln!("{} trainers, {runs} battles each, {threads} threads, party {mon}", trainers.len());

    let strategy_text = "default: best";
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    let results: Vec<(String, Result<Vec<Checked>, String>)> = pool.install(|| {
        trainers
            .par_iter()
            .map(|t| {
                let name = format!("{}:{} {} {}", t.class, t.id, native.gen2.data.trainer_class_name(t.class), t.name);
                let level = t.party.iter().map(|m| m.level).max().unwrap_or(10).saturating_add(3).min(100);
                let spec = FixtureSpec { mons: party.iter().map(|(species, rest)| format!("{species}:{level}:{rest}")).collect(), trainer: Some(format!("{}:{}", t.class, t.id)), badges: true, badge_count: None };
                let res = (|| -> anyhow::Result<Vec<Checked>> {
                    let state = game.backend.fixture(&base, &spec)?;
                    let p = sim::prepare(&game, &state, &Default::default())?;
                    let (s, _) = sim::load_strategy(strategy_text, &game, &p.info)?;
                    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
                    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
                    let start = Start::of(&driver);
                    let m = sim::native::gen2::check_mask(&native, &driver, &[0])?;
                    let map = std::env::var_os("BATTLESIM_SWEEP_EDGES").map(|_| sim::native::gen2::boundary_rolls as fn(u8, u8) -> u8);
                    (0..runs).map(|i| sim::native::gen2::check_with(&native, &driver, &start, &m, i, map)).collect()
                })();
                let r = res.map_err(|e| format!("{e:#}"));
                match &r {
                    Ok(v) => {
                        let same = v.iter().filter(|c| matches!(c, Checked::Same { .. })).count();
                        eprintln!("{name}: {same}/{} the same", v.len());
                    }
                    Err(e) => eprintln!("{name}: setup failed: {e}"),
                }
                (name, r)
            })
            .collect()
    });

    let (mut same, mut total, mut setup_failed) = (0, 0, 0);
    let mut unsupported: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut differs: Vec<String> = Vec::new();
    for (name, r) in &results {
        match r {
            Err(e) => {
                setup_failed += 1;
                println!("setup failed  {name}: {e}");
            }
            Ok(v) => {
                for c in v {
                    total += 1;
                    match c {
                        Checked::Same { .. } => same += 1,
                        Checked::Unsupported(why) => {
                            unsupported.entry(why.split(" (after ").next().unwrap_or(why).to_string()).or_default().push(name.clone())
                        }
                        Checked::Differs(d) => differs.push(format!("{name} run {}: {}", d.run, d.what)),
                    }
                }
            }
        }
    }
    println!("\n{same} of {total} battles the same; {} handed over; {} different; {setup_failed} trainers could not be set up", unsupported.values().map(|v| v.len()).sum::<usize>(), differs.len());
    let mut u: Vec<_> = unsupported.into_iter().collect();
    u.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    for (why, v) in u {
        println!("  unsupported {}x: {why} (e.g. {})", v.len(), v[0]);
    }
    for d in &differs {
        println!("  differs: {}", d.chars().take(400).collect::<String>());
    }
    Ok(())
}
