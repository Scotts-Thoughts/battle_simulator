//! Trace a WRAM byte through a parity battle: its value at every breakpoint hit.
//!
//! cargo run --release -p sim --example trace_var -- STATE STRATEGY INDEX VAR ROUTINE...

use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = emu::read_file(&args[1])?;
    let strategy = std::fs::read_to_string(&args[2])?;
    let index: u64 = args[3].parse()?;
    let game = Game::load(&GamePaths::for_game(GameKind::Crystal))?;
    let syms = crystal::Symbols::load(&game.paths.sym)?;
    let var = syms.require(&args[4])?;
    let routines: Vec<&String> = args[5..].iter().collect();
    let bps: Vec<emu::Breakpoint> = routines.iter().map(|r| syms.require(r).map(|s| emu::Breakpoint { bank: s.bank, addr: s.addr })).collect::<anyhow::Result<_>>()?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig { rng: RngMode::Parity, ..Default::default() }, master_seed: 1 };
    let mut m = driver.emulator();
    m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap().set_breakpoints(bps, 0x1d);
    driver.run(m.as_mut(), index, None);
    for (i, c) in m.as_any_mut().downcast_mut::<emu::Emulator>().unwrap().take_hits() {
        use emu::Mem;
        println!("{:<40} {} = {:02x}", routines[i], args[4], c.read(var.bank, var.addr));
    }
    Ok(())
}
