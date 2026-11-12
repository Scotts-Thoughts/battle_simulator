//! Generation 1 parity mode (PLAN-native-gen1-4.md): plays battles in parity mode with every
//! `Random` call logged, then
//! - checks that each battle is the same with no waits and with random waits at the menus (the
//!   stream, not timing, decides it; VBlank's own call every frame draws nothing), and with the
//!   game's own text speed, animations and battle style, and
//! - lists who called `Random`, with how many calls a battle makes.
//!
//! cargo run --release -p sim --example gen1_random_calls -- ROM STATE STRATEGY [BATTLES] [THREADS]

use rayon::prelude::*;
use sim::driver::{Driver, RngMode, RunConfig, RunRecord};
use sim::game::{Game, GameKind, GamePaths};
use std::collections::BTreeMap;

fn same(a: &RunRecord, b: &RunRecord) -> bool {
    let hits = |r: &RunRecord| r.log.iter().map(|l| (l.turn, l.my_move, l.foe_move, l.hits.iter().map(|h| (h.on_me, h.damage, h.crit)).collect::<Vec<_>>())).collect::<Vec<_>>();
    a.outcome == b.outcome && a.turns == b.turns && a.my_hp == b.my_hp && a.foe_slot == b.foe_slot && hits(a) == hits(b)
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::path::PathBuf::from(&args[1]);
    let state = emu::read_file(&args[2])?;
    let strategy = std::fs::read_to_string(&args[3])?;
    let battles: u64 = args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(20);
    let threads: usize = args.get(5).map(|s| s.parse()).transpose()?.unwrap_or(4);
    let kind = GameKind::of_state(&state).ok_or_else(|| anyhow::anyhow!("not a Game Boy state"))?;
    let paths = GamePaths::resolve(Some(kind), Some(rom), None, None, Some(&state))?;
    let game = Game::load(&paths)?;
    let gen1 = sim::gen1::Gen1::load(kind, &game.rom, &game.paths)?;
    let syms = &gen1.syms;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let driver = |max_delay| Driver {
        game: &game,
        strategy: &s,
        snapshot: &p.snapshot,
        machine: p.machine,
        config: RunConfig { rng: RngMode::Parity, max_delay, keep_log: true, ..Default::default() },
        master_seed: 7,
    };
    // The same battles with the game's own text speed and animations (and battle style).
    let slow = sim::prepare(&game, &state, &sim::prepare::SetupOptions { fast: false, ..Default::default() })?;
    let slow_driver = Driver {
        game: &game,
        strategy: &s,
        snapshot: &slow.snapshot,
        machine: slow.machine,
        config: RunConfig { rng: RngMode::Parity, max_delay: Some(60), keep_log: true, ..Default::default() },
        master_seed: 7,
    };
    let plays = [driver(None), driver(Some(120)), driver(Some(37)), slow_driver];
    let name = |c: &emu::RandomCall| syms.name_at(c.bank, c.caller.wrapping_sub(1)).unwrap_or("?").to_string();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    let results: Vec<_> = pool.install(|| {
        (0..battles)
            .into_par_iter()
            .map(|i| {
                let play = |d: &Driver| {
                    let mut m = d.emulator();
                    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap();
                    e.set_random_override(Some(gen1.random_override(true).unwrap()));
                    let rec = d.run(m.as_mut(), i, None);
                    let calls = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap().take_random_calls();
                    (rec, calls)
                };
                let runs: Vec<_> = plays.iter().map(play).collect();
                let values = |c: &[emu::RandomCall]| c.iter().map(|x| (x.value, name(x))).collect::<Vec<_>>();
                let ok = runs[1..].iter().all(|(r, c)| same(&runs[0].0, r) && values(&runs[0].1) == values(c));
                let (a, ca) = runs.into_iter().next().unwrap();
                (i, ok, a, ca)
            })
            .collect()
    });

    let mut by: BTreeMap<String, u64> = BTreeMap::new();
    let (mut total, mut turns, mut wins) = (0u64, 0u64, 0u64);
    let mut differ = Vec::new();
    for (i, ok, rec, calls) in &results {
        if !ok {
            differ.push(*i);
        }
        wins += (rec.outcome == sim::driver::Outcome::Win) as u64;
        turns += rec.turns as u64;
        total += calls.len() as u64;
        for c in calls {
            *by.entry(name(c)).or_default() += 1;
        }
    }
    println!("{battles} battles ({wins} won), {turns} turns, {total} Random calls ({:.1} per turn)", total as f64 / turns.max(1) as f64);
    println!("battles that changed with menu waits: {}", if differ.is_empty() { "none".to_string() } else { format!("{differ:?}") });
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    for (name, c) in v {
        println!("{c:>8}  {name}");
    }
    Ok(())
}
