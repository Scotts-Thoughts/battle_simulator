//! Where export candidates part from the parity battle (see `sim::export::diagnose`).
//!
//! cargo run --release -p sim --example export_diagnose -- STATE STRATEGY INDEX [SEEDS]

use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = emu::read_file(&args[1])?;
    let strategy = std::fs::read_to_string(&args[2])?;
    let index: u64 = args[3].parse()?;
    let seeds: u32 = args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(8);
    let game = Game::load(&GamePaths::for_game(GameKind::Crystal))?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
    for l in sim::export::diagnose(&driver, index, seeds)? {
        println!("{l}");
    }
    Ok(())
}
