//! Where a Crystal battle's CPU time goes: plays a few battles in parity mode with an instruction
//! count per address, then sums the counts by routine (the nearest symbol) and prints the top
//! routines and the total per battle.
//!
//! cargo run --release -p sim --example crystal_profile -- STATE STRATEGY [BATTLES]

use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = emu::read_file(&args[1])?;
    let strategy = std::fs::read_to_string(&args[2])?;
    let battles: u64 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(5);
    let game = Game::load(&GamePaths::for_game(GameKind::Crystal))?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let config = RunConfig { rng: RngMode::Parity, keep_log: false, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
    let mut m = driver.emulator();
    let profile = Arc::new(Mutex::new(vec![0u32; emu::profile_len(game.rom.len())]));
    let emu = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap();
    emu.set_profile(Some(profile.clone()), 0x1d);
    let mut frames = 0;
    let mut turns = 0;
    for i in 0..battles {
        let r = driver.run(m.as_mut(), i, None);
        frames += r.frames;
        turns += r.turns as u64;
        println!("battle {i}: {:?} in {} turns, {} frames", r.outcome, r.turns, r.frames);
    }
    let emu = m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap();
    let calls = emu.div_overrides();
    emu.set_profile(None, 0x1d);

    let syms = crystal::Symbols::load(&game.paths.sym)?;
    let counts = profile.lock().unwrap();
    let rom_len = counts.len() - 0x8000;
    let mut by: HashMap<String, u64> = HashMap::new();
    let mut total = 0u64;
    for (i, &c) in counts.iter().enumerate() {
        if c == 0 {
            continue;
        }
        total += c as u64;
        let name = if i >= rom_len {
            format!("RAM {:04X}", 0x8000 + i - rom_len)
        } else {
            let (bank, addr) = if i < 0x4000 { (0u8, i as u16) } else { ((i / 0x4000) as u8, (0x4000 + i % 0x4000) as u16) };
            let n = syms.name_at(bank, addr).unwrap_or("?");
            // Local labels (`Routine.loop`) count toward their routine.
            n.split('.').next().unwrap().to_string()
        };
        *by.entry(name).or_default() += c as u64;
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    println!(
        "\n{battles} battles, {turns} turns, {frames} frames, {calls} Random calls; {total} instructions ({} per battle, {} per turn)",
        total / battles,
        total / turns.max(1)
    );
    for (name, c) in v.iter().take(60) {
        println!("{:>12} {:5.1}%  {name}", c, *c as f64 * 100.0 / total as f64);
    }
    Ok(())
}
