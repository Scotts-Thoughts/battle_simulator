//! The native Generation 1 engine against the emulator over every trainer in a ROM
//! (PLAN-native-gen1-4.md): for each trainer, a battle from a new game (a fixture: the player's
//! Pokémon a few levels above the trainer's best), `RUNS` battles compared with the emulator's
//! parity battles (`sim::native::gen1::check`), strategy `default: best`.
//!
//! cargo run --release -p sim --example gen1_native_sweep -- ROM [FIRST] [COUNT] [THREADS] [RUNS] [PARTY]
//!
//! PARTY is SPECIES:MOVE,MOVE,MOVE,MOVE (several separated by `/`; the level is set per trainer),
//! or `random`: a different random Pokémon with four random moves for every trainer (the player's
//! side of the coverage). Default NIDOKING:THRASH,DOUBLE KICK,THUNDERBOLT,EARTHQUAKE.
//!
//! BATTLESIM_SWEEP_ONLY=CLASS:ID,... picks trainers; BATTLESIM_SWEEP_EDGES=1 uses the boundary
//! test streams (`native::gen1::boundary_roll`). At the end: how often each move effect was used
//! in a battle that matched, and the effects never checked.

use rayon::prelude::*;
use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GamePaths};
use sim::native::Checked;
use sim::native::gen1::{Native, Start};
use std::collections::BTreeMap;

fn splitmix(s: &mut u64) -> u64 {
    native_core::splitmix64(s)
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::path::PathBuf::from(args.get(1).expect("ROM"));
    let arg = |i: usize, d: usize| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (first, count, threads, runs) = (arg(2, 0), arg(3, 10_000), arg(4, 4), arg(5, 3) as u64);
    let party = args.get(6).cloned().unwrap_or_else(|| "NIDOKING:THRASH,DOUBLE KICK,THUNDERBOLT,EARTHQUAKE".into());
    let rom_bytes = std::fs::read(&rom)?;
    let kind = sim::game::GameKind::of_rom(&rom_bytes).ok_or_else(|| anyhow::anyhow!("not a known game"))?;
    let paths = GamePaths::resolve(Some(kind), Some(rom.clone()), None, None, None)?;
    let game = Game::load(&paths)?;
    let native = Native::load(&game)?;
    let data = &native.gen1.data;
    let base = game.backend.new_game(game.default_machine_kind())?;
    let edges = std::env::var_os("BATTLESIM_SWEEP_EDGES").is_some();
    let roll_map: Option<fn(u8, u8) -> u8> = if edges { Some(sim::native::gen1::boundary_roll) } else { None };
    let only: Option<Vec<String>> = std::env::var("BATTLESIM_SWEEP_ONLY").ok().map(|v| v.split(',').map(|x| x.trim().to_string()).collect());
    let trainers: Vec<_> = match &only {
        Some(o) => data.trainers.iter().filter(|t| o.contains(&format!("{}:{}", t.class, t.id))).cloned().collect(),
        None => data.trainers.iter().skip(first).take(count).cloned().collect(),
    };
    let struggle = native.engine.ids.STRUGGLE;
    // Species with base data, and every move but Struggle.
    let species: Vec<u8> = (1..data.species_names.len() as u8).filter(|&s| data.base_of(s).is_some() && !data.species_name(s).starts_with("MISSINGNO")).collect();
    let moves: Vec<u8> = (1..struggle).collect();
    eprintln!("{}: {} trainers, {runs} battles each, {threads} threads, party {party}{}", kind.title(), trainers.len(), if edges { ", boundary streams" } else { "" });

    let strategy_text = "default: best";
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    type Out = (String, Result<Vec<(Checked, Vec<u16>)>, String>);
    let results: Vec<Out> = pool.install(|| {
        trainers
            .par_iter()
            .enumerate()
            .map(|(_, t)| {
                let name = format!("{}:{} {}", t.class, t.id, data.trainer_class_name(t.class));
                let level = t.party.iter().map(|m| m.0).max().unwrap_or(10).saturating_add(3).min(100);
                let mons: Vec<String> = if party == "random" {
                    let mut s = 0x5eed_0000 + ((t.class as u64) << 8 | t.id as u64);
                    let sp = species[(splitmix(&mut s) % species.len() as u64) as usize];
                    let mut ms: Vec<u8> = Vec::new();
                    while ms.len() < 4 {
                        let m = moves[(splitmix(&mut s) % moves.len() as u64) as usize];
                        if !ms.contains(&m) {
                            ms.push(m);
                        }
                    }
                    let names: Vec<String> = ms.iter().map(|&m| data.move_name(m).to_string()).collect();
                    vec![format!("{}:{level}:{}", data.species_name(sp), names.join(","))]
                } else {
                    party
                        .split('/')
                        .map(|m| {
                            let (sp, mv) = m.split_once(':').expect("SPECIES:MOVES");
                            format!("{sp}:{level}:{mv}")
                        })
                        .collect()
                };
                let label = format!("{name} [{}]", mons.join(" / "));
                let spec = FixtureSpec { mons: mons.clone(), trainer: Some(format!("{}:{}", t.class, t.id)), badges: true, badge_count: None };
                let res = (|| -> anyhow::Result<Vec<(Checked, Vec<u16>)>> {
                    let state = game.backend.fixture(&base, &spec)?;
                    let p = sim::prepare(&game, &state, &Default::default())?;
                    let (s, _) = sim::load_strategy(strategy_text, &game, &p.info)?;
                    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
                    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
                    let start = Start::of(&driver);
                    let m = sim::native::gen1::check_mask(&native, &driver, &[0])?;
                    (0..runs)
                        .map(|i| {
                            let c = sim::native::gen1::check_with(&native, &driver, &start, &m, i, roll_map)?;
                            // The moves both sides used, for the coverage count.
                            let used = match &c {
                                Checked::Same { .. } => sim::native::gen1::run_with(&native, &driver, &start, i, roll_map, |_| {})
                                    .map(|(r, _)| r.log.iter().flat_map(|l| [l.my_move, l.foe_move]).filter(|&m| m != 0).collect())
                                    .unwrap_or_default(),
                                _ => Vec::new(),
                            };
                            Ok((c, used))
                        })
                        .collect()
                })();
                let r = res.map_err(|e| format!("{e:#}"));
                match &r {
                    Ok(v) => {
                        let same = v.iter().filter(|c| matches!(c.0, Checked::Same { .. })).count();
                        eprintln!("{label}: {same}/{} the same", v.len());
                    }
                    Err(e) => eprintln!("{label}: setup failed: {e}"),
                }
                (label, r)
            })
            .collect()
    });

    let (mut same, mut total, mut setup_failed) = (0, 0, 0);
    let mut unsupported: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut differs: Vec<String> = Vec::new();
    let mut effects: BTreeMap<u8, u64> = BTreeMap::new();
    for (name, r) in &results {
        match r {
            Err(e) => {
                setup_failed += 1;
                println!("setup failed  {name}: {e}");
            }
            Ok(v) => {
                for (c, used) in v {
                    total += 1;
                    match c {
                        Checked::Same { .. } => same += 1,
                        Checked::Unsupported(why) => unsupported.entry(why.split(" (after ").next().unwrap_or(why).to_string()).or_default().push(name.clone()),
                        Checked::Differs(d) => differs.push(format!("{name} run {}: {}", d.run, d.what)),
                    }
                    for &m in used {
                        if let Some(md) = data.moves.get(m as usize) {
                            *effects.entry(md.effect).or_default() += 1;
                        }
                    }
                }
            }
        }
    }
    println!(
        "\n{same} of {total} battles the same; {} handed over; {} different; {setup_failed} trainers could not be set up",
        unsupported.values().map(|v| v.len()).sum::<usize>(),
        differs.len()
    );
    let mut u: Vec<_> = unsupported.into_iter().collect();
    u.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    for (why, v) in u {
        println!("  unsupported {}x: {why} (e.g. {})", v.len(), v[0]);
    }
    for d in &differs {
        println!("  differs: {}", d.chars().take(500).collect::<String>());
    }
    // Coverage: effects by how often a move with it was chosen in a matching battle.
    let names = &native.engine.effect_names;
    let mut never = Vec::new();
    println!("\nmove effects used in matching battles (effect: times):");
    for e in 0..=0x56u8 {
        let n = effects.get(&e).copied().unwrap_or(0);
        let label = if e == 0 { "none (plain damage)".to_string() } else { names.get(e as usize).cloned().unwrap_or_default() };
        let exists = e == 0 || data.moves.iter().any(|m| m.effect == e && m.id != 0);
        if !exists {
            continue;
        }
        if n == 0 {
            never.push(format!("{e:#04x} {label}"));
        } else {
            println!("  {e:#04x} {label}: {n}");
        }
    }
    println!("never checked: {}", if never.is_empty() { "none".into() } else { never.join(", ") });
    Ok(())
}
