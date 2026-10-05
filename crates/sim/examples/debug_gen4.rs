//! Development check for Generation 4: play one battle and print what the driver sees every N
//! frames (screen, turn counter, the controller's command and states, the touch-screen menu).
//! `debug_gen4 STATE STRATEGY_TEXT [frames] [every]`

use emu::nds::{Nds, NdsMem};
use sim::driver::{Driver, RunConfig, RunProgress};
use sim::game::{Game, GameKind, GamePaths};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = std::fs::read(&args[1])?;
    let strategy = args[2].replace("\\n", "\n");
    let frames: u64 = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(3000);
    let every: u64 = args.get(4).and_then(|a| a.parse().ok()).unwrap_or(100);
    let kind = GameKind::of_state(&state).expect("a known game");
    let game = Game::load(&GamePaths::for_game(kind))?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strategy, &game, &p.info)?;
    let config = RunConfig { max_frames: frames, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
    let syms = gen4::Syms::load(&game.paths.sym)?;
    let version = if kind == GameKind::Platinum { gen4::Version::Platinum } else { gen4::Version::HeartGold };
    let a = gen4::Addrs::resolve(&syms, version)?;
    let mut emu = driver.emulator();
    let mut hook = |m: &dyn emu::Machine, pr: &RunProgress| -> bool {
        if pr.frame.is_multiple_of(every) {
            let n = m.as_any().downcast_ref::<Nds>().unwrap();
            let (screen, _) = game.backend.screen(m);
            let fi = game.backend.frame(m);
            let ptrs = gen4::state::battle_ptrs(n, &a);
            let (cmd, st, menu, sliding, task) = match ptrs {
                Some(p) if p.ctx != 0 => {
                    let sub = n.read_u32(p.bs + gen4::addrs::BS_SUBSCREEN);
                    (
                        n.read_u32(p.ctx + 8),
                        (0..4).map(|i| n.read_u8(p.ctx + i)).collect::<Vec<_>>(),
                        n.read_u8(sub + 0x68B) as i8,
                        n.read_u8(sub + 0x68E),
                        n.read_u32(sub + 0x0C),
                    )
                }
                _ => (0, vec![], 0, 0, 0),
            };
            println!(
                "frame {:>6} turn {} {:?} | cmd {cmd} states {st:?} menu {menu} sliding {sliding} task {task:#x} | my {} foe {} ended {:?}",
                pr.frame, pr.turn, screen, fi.my_hp, fi.foe_hp, fi.ended
            );
        }
        true
    };
    let rec = driver.run(emu.as_mut(), 0, Some(&mut hook));
    println!("{:?} after {} turns, {} frames ({:?})", rec.outcome, rec.turns, rec.frames, rec.stall_reason);
    Ok(())
}
