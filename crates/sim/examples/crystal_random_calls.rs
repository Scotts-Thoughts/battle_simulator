//! Phase 0 of the native engine (PLAN-native-gen2.md): plays battles in parity mode with every
//! `Random` call logged, then
//! - checks that each battle is the same with and without random waits at the menus (the stream,
//!   not timing, decides it), and
//! - lists who called `Random` (through `BattleRandom` and `RandomRange` to their own callers),
//!   with how many calls a battle makes.
//!
//! cargo run --release -p sim --example crystal_random_calls -- STATE STRATEGY [BATTLES] [THREADS]

use rayon::prelude::*;
use sim::driver::{Driver, RngMode, RunConfig, RunRecord};
use sim::game::{Game, GameKind, GamePaths};
use std::collections::BTreeMap;

/// The routine a logged call comes from, with the wrappers looked through.
fn attribute(syms: &crystal::Symbols, c: &emu::RandomCall) -> String {
    let in_routine = |name: &str, addr: u16| {
        syms.get(name).is_some_and(|s| addr >= s.addr && syms.next_after(s).is_some_and(|e| addr < e.addr))
    };
    let (bank, addr, via) = if in_routine("BattleRandom", c.caller) {
        ((c.deeper[0] >> 8) as u8, c.deeper[1], "BattleRandom <- ")
    } else if in_routine("RandomRange", c.caller) {
        (c.bank, c.deeper[1], "RandomRange <- ")
    } else {
        (c.bank, c.caller, "")
    };
    // The return address is just after the `call`: name the instruction before it.
    let name = syms.name_at(bank, addr.wrapping_sub(1)).unwrap_or("?");
    format!("{via}{name}")
}

fn same(a: &RunRecord, b: &RunRecord) -> bool {
    let hits = |r: &RunRecord| r.log.iter().map(|l| (l.turn, l.my_move, l.foe_move, l.hits.iter().map(|h| (h.on_me, h.damage, h.crit)).collect::<Vec<_>>())).collect::<Vec<_>>();
    a.outcome == b.outcome && a.turns == b.turns && a.my_hp == b.my_hp && a.foe_slot == b.foe_slot && hits(a) == hits(b)
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = emu::read_file(&args[1])?;
    let strategy = std::fs::read_to_string(&args[2])?;
    let battles: u64 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(20);
    let threads: usize = args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(4);
    let game = Game::load(&GamePaths::for_game(GameKind::Crystal))?;
    let gen2 = sim::gen2::Gen2::load(&game.rom, &game.paths)?;
    let syms = crystal::Symbols::load(&game.paths.sym)?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let driver = |max_delay| Driver {
        game: &game,
        strategy: &s,
        snapshot: &p.snapshot,
        machine: p.machine,
        config: RunConfig { rng: RngMode::Parity, max_delay, ..Default::default() },
        master_seed: 7,
    };
    let (quick, slow) = (driver(None), driver(Some(120)));
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
    let results: Vec<_> = pool.install(|| {
        (0..battles)
            .into_par_iter()
            .map(|i| {
                let play = |d: &Driver| {
                    let mut m = d.emulator();
                    let e = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap();
                    e.set_random_override(Some(gen2.random_override(true).unwrap()));
                    let rec = d.run(m.as_mut(), i, None);
                    let calls = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap().take_random_calls();
                    (rec, calls)
                };
                let (a, ca) = play(&quick);
                let (b, cb) = play(&slow);
                let values = |c: &[emu::RandomCall]| c.iter().map(|x| (x.value, attribute(&syms, x))).collect::<Vec<_>>();
                let ok = same(&a, &b) && values(&ca) == values(&cb);
                (i, ok, a, ca)
            })
            .collect()
    });

    let mut by: BTreeMap<String, u64> = BTreeMap::new();
    let mut total = 0u64;
    let mut turns = 0u64;
    let mut differ = Vec::new();
    for (i, ok, rec, calls) in &results {
        if !ok {
            differ.push(*i);
        }
        turns += rec.turns as u64;
        total += calls.len() as u64;
        for c in calls {
            *by.entry(attribute(&syms, c)).or_default() += 1;
        }
    }
    println!("{battles} battles, {turns} turns, {total} Random calls ({:.1} per turn)", total as f64 / turns.max(1) as f64);
    println!("battles that changed with menu waits: {}", if differ.is_empty() { "none".to_string() } else { format!("{differ:?}") });
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    for (name, c) in v {
        println!("{c:>8}  {name}");
    }
    Ok(())
}
