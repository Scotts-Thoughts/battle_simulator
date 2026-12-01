//! The Generation 3 native engine's sweep (PLAN-native-gen1-4.md): for every trainer in the ROM,
//! build a battle against them (a fixture from a new game: a Pokémon a few levels above their
//! best, with the moves given) and compare `RUNS` battles on the native engine with the emulator's
//! (`sim::native::gen3::check_with`), with the strategy `default: best`.
//!
//! cargo run --release -p sim --example native_sweep_gen3 -- [FIRST] [COUNT] [THREADS] [RUNS] [MON]
//!
//! MON is SPECIES:MOVE,MOVE,MOVE,MOVE:ITEM (the level is set per trainer); default
//! SWAMPERT:EARTHQUAKE,SURF,ICE BEAM,PROTECT:LEFTOVERS. Several, joined with `+`,
//! make a party; several parties joined with `;` go to the trainers in turn.
//! BATTLESIM_SWEEP_ROM=PATH sweeps another ROM of the game (the cartridge); BATTLESIM_SWEEP_GAME=
//! firered the other game; BATTLESIM_SWEEP_ONLY=ID,ID picks trainers; BATTLESIM_SWEEP_EDGES=1 uses
//! boundary-heavy streams; BATTLESIM_SWEEP_NOISE=1 measures timing noise per trainer.

use rayon::prelude::*;
use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen3::{Native, Start};
use std::collections::BTreeMap;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: usize| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (first, count, threads, runs) = (arg(1, 0), arg(2, 10_000), arg(3, 4), arg(4, 3) as u64);
    let mon = args.get(5).cloned().unwrap_or_else(|| "SWAMPERT:EARTHQUAKE,SURF,ICE BEAM,PROTECT:LEFTOVERS".into());
    // Several parties, separated by `;`, are given to the trainers in turn (by trainer id).
    let parties: Vec<Vec<(String, String)>> = mon
        .split(';')
        .map(|p| p.split('+').map(|m| m.split_once(':').map(|(s, r)| (s.trim().to_string(), r.to_string())).expect("SPECIES:MOVES:ITEM")).collect())
        .collect();
    let kind = match std::env::var("BATTLESIM_SWEEP_GAME").as_deref() {
        Ok("firered") => GameKind::FireRed,
        _ => GameKind::Emerald,
    };
    let paths = match std::env::var_os("BATTLESIM_SWEEP_ROM") {
        Some(rom) => GamePaths::resolve(Some(kind), Some(rom.into()), None, None, None)?,
        None => GamePaths::for_game(kind),
    };
    let game = Game::load(&paths)?;
    let native = Native::load(&game)?;
    let base = game.backend.new_game(game.default_machine_kind())?;
    let only: Option<Vec<u16>> = std::env::var("BATTLESIM_SWEEP_ONLY").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    let trainers: Vec<_> = native
        .gen3
        .data
        .trainers
        .iter()
        .filter(|t| !t.party.is_empty() && !t.double)
        .filter(|t| only.as_ref().is_none_or(|o| o.contains(&t.id)))
        .skip(if only.is_some() { 0 } else { first })
        .take(count)
        .cloned()
        .collect();
    eprintln!("{} trainers, {runs} battles each, {threads} threads, {mon}", trainers.len());

    let edges = std::env::var_os("BATTLESIM_SWEEP_EDGES").is_some();
    let measure_noise = std::env::var_os("BATTLESIM_SWEEP_NOISE").is_some();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    let results: Vec<(String, Result<Vec<Checked>, String>)> = pool.install(|| {
        trainers
            .par_iter()
            .map(|t| {
                let name = format!("{} {} {}", t.id, native.gen3.data.trainer_class_name(t.class), t.name);
                let level = t.party.iter().map(|m| m.level).max().unwrap_or(10).saturating_add(3).min(100);
                let party = &parties[t.id as usize % parties.len()];
                let mons = party.iter().map(|(s, r)| format!("{s}:{level}:{r}")).collect();
                let spec = FixtureSpec { mons, trainer: Some(t.id.to_string()), badges: true, badge_count: None };
                let res = (|| -> anyhow::Result<Vec<Checked>> {
                    let state = game.backend.fixture(&base, &spec)?;
                    let p = sim::prepare(&game, &state, &Default::default())?;
                    let (s, _) = sim::load_strategy("default: best", &game, &p.info)?;
                    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
                    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
                    let start = Start::of(&native, &driver)?;
                    let noise = if measure_noise { sim::native::gen3::timing_noise(&native, &driver, &start, &[0])? } else { Vec::new() };
                    (0..runs).map(|i| sim::native::gen3::check_with(&native, &driver, &start, &noise, i, edges)).collect()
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
                        Checked::Unsupported(why) => unsupported.entry(why.split(" (after ").next().unwrap_or(why).to_string()).or_default().push(name.clone()),
                        Checked::Differs(d) => differs.push(format!("{name} run {}: {}", d.run, d.what)),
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
        println!("  differs: {}", d.chars().take(600).collect::<String>());
    }
    // Which commands the native battles ran (the emulator's halves of the checks do not count).
    use std::sync::atomic::Ordering::Relaxed;
    let never = |table: &[(Option<gen3_native::rom::Func>, String)], cov: &[std::sync::atomic::AtomicU32]| {
        let mut seen = std::collections::BTreeSet::new();
        let names: Vec<String> = table
            .iter()
            .enumerate()
            .filter(|(i, (_, n))| seen.insert(n.clone()) && cov[*i].load(Relaxed) == 0 && !table.iter().enumerate().any(|(j, (_, m))| m == n && cov[j].load(Relaxed) > 0))
            .map(|(_, (_, n))| n.clone())
            .collect();
        (seen.len(), names)
    };
    let (n, unused) = never(&native.engine.cmds, &gen3_native::COVERAGE);
    println!("
{} of {n} battle commands ran; never: {}", n - unused.len(), unused.join(", "));
    let (n, unused) = never(&native.engine.ai_cmds, &gen3_native::AI_COVERAGE);
    println!("{} of {n} AI commands ran; never: {}", n - unused.len(), unused.join(", "));
    Ok(())
}
