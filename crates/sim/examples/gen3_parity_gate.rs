//! Generation 3's parity-mode timing gate (PLAN-native-gen1-4.md, 1.1): on the emulator alone,
//! the same stream with different waits at the menus must give the same battle-logic `Random`
//! calls (caller and value, in order) and the same record, and every call the hook leaves alone
//! must come from outside the battle logic (VBlank, animations).
//!
//! cargo run --release -p sim --example gen3_parity_gate -- [emerald|firered] [RUNS] [TRAINER...]
//!
//! BATTLESIM_SWEEP_ROM=PATH plays another ROM of the game (the cartridge); BATTLESIM_GATE_MON
//! (SPECIES:LEVEL:MOVES:ITEM) and BATTLESIM_GATE_STRATEGY change the player's side.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use std::collections::BTreeMap;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let kind = if args.get(1).map(String::as_str) == Some("firered") { GameKind::FireRed } else { GameKind::Emerald };
    let runs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let paths = match std::env::var_os("BATTLESIM_SWEEP_ROM") {
        Some(rom) => GamePaths::resolve(Some(kind), Some(rom.into()), None, None, None)?,
        None => GamePaths::for_game(kind),
    };
    let game = Game::load(&paths)?;
    let gen3 = sim::gen3::Gen3::load(kind, &game.rom, &game.paths)?;
    let base = game.backend.new_game(game.default_machine_kind())?;
    let (mon, default_trainers): (&str, &[&str]) = match kind {
        GameKind::Emerald => ("MARSHTOMP:20:MUD SHOT,WATER GUN,TACKLE,GROWL:ORAN BERRY", &["265", "266"]),
        _ => ("WARTORTLE:20:BITE,WATER GUN,TACKLE,TAIL WHIP:ORAN BERRY", &["414", "415"]),
    };
    let mon_env = std::env::var("BATTLESIM_GATE_MON").ok();
    let mon = mon_env.as_deref().unwrap_or(mon);
    let strat = std::env::var("BATTLESIM_GATE_STRATEGY").unwrap_or_else(|_| "default: best".into());
    let trainers: Vec<String> = if args.len() > 3 { args[3..].to_vec() } else { default_trainers.iter().map(|s| s.to_string()).collect() };
    let mut noise: BTreeMap<String, u64> = BTreeMap::new();
    let mut taken_by: BTreeMap<String, u64> = BTreeMap::new();
    let (mut same, mut total) = (0, 0);
    for t in &trainers {
        let spec = FixtureSpec { mons: vec![mon.into()], trainer: Some(t.clone()), badges: true, badge_count: None };
        let state = game.backend.fixture(&base, &spec)?;
        let p = sim::prepare(&game, &state, &Default::default())?;
        let (s, _) = sim::load_strategy(&strat, &game, &p.info)?;
        for i in 0..runs {
            let mut plays = Vec::new();
            for delay in [None, Some(120u16), Some(37)] {
                let config = RunConfig { rng: RngMode::Parity, keep_log: true, max_delay: delay, ..Default::default() };
                let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 3 };
                let mut m = driver.emulator();
                let g = m.as_any_mut().downcast_mut::<emu::gba::Gba>().unwrap();
                g.set_parity_log(true);
                let rec = driver.run(m.as_mut(), i, None);
                let calls = m.as_any_mut().downcast_mut::<emu::gba::Gba>().unwrap().take_parity_calls();
                let taken: Vec<(u32, u32)> = calls.iter().filter(|c| c.taken).map(|c| (c.lr, c.value)).collect();
                if delay.is_none() {
                    for c in &calls {
                        let name = gen3.function_at(c.lr);
                        let name = name.split('+').next().unwrap_or(&name).to_string();
                        *if c.taken { taken_by.entry(name).or_default() } else { noise.entry(name).or_default() } += 1;
                    }
                }
                plays.push((delay, rec, taken, rec_frames(&calls)));
            }
            total += 1;
            let (_, r0, t0, f0) = &plays[0];
            let mut ok = true;
            for (delay, r, tk, f) in &plays[1..] {
                let key = |r: &sim::driver::RunRecord| (r.outcome, r.turns, r.my_hp, r.foe_slot, r.foes_left, r.log.iter().map(|l| (l.my_move, l.foe_move, l.hits.iter().map(|h| (h.on_me, h.damage, h.crit)).collect::<Vec<_>>())).collect::<Vec<_>>());
                if tk != t0 || key(r) != key(r0) {
                    ok = false;
                    let first = tk.iter().zip(t0.iter()).position(|(a, b)| a != b);
                    let at = |v: &Vec<(u32, u32)>, k: Option<usize>| k.and_then(|k| v.get(k)).map(|c| gen3.function_at(c.0)).unwrap_or_default();
                    println!(
                        "{t} run {i}, wait {delay:?}: DIFFERENT ({} vs {} calls, first difference at {first:?}: {} vs {}; {:?}/{} turns vs {:?}/{})",
                        tk.len(), t0.len(), at(tk, first), at(t0, first), r.outcome, r.turns, r0.outcome, r0.turns
                    );
                }
                let _ = (f, f0);
            }
            if std::env::var_os("BATTLESIM_GATE_MOVES").is_some() {
                println!("  moves: {}", r0.log.iter().map(|l| format!("{}/{}", game.data.move_name(l.my_move), game.data.move_name(l.foe_move))).collect::<Vec<_>>().join(", "));
            }
            if ok {
                same += 1;
                println!("{t} run {i}: same ({} battle calls, {:?} in {} turns, frames {:?})", t0.len(), r0.outcome, r0.turns, plays.iter().map(|p| p.3).collect::<Vec<_>>());
            }
        }
    }
    println!("\n{same} of {total} runs the same with waits 0, 120 and 37 frames");
    println!("battle-logic callers: {}", taken_by.iter().map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    println!("left alone: {}", noise.iter().map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    Ok(())
}

fn rec_frames(calls: &[emu::gba::ParityCall]) -> u32 {
    calls.last().map_or(0, |c| c.frame) - calls.first().map_or(0, |c| c.frame)
}
