//! Trace a Generation 3 run (development check): `debug_gen3 STATE STRATEGY [INDEX] [FROM_FRAME]`.
//! Prints the battle's progress whenever it changes, and from FROM_FRAME on every 600 frames what
//! the game is waiting on (main function, the player's controller, the battle script).
use emu::gba::{Gba, GbaMem};
use sim::driver::{Driver, RunConfig};
use sim::game::{Game, GamePaths};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = std::fs::read(&args[1])?;
    let strat = std::fs::read_to_string(&args[2])?;
    let index: u64 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(0);
    let from: u64 = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(u64::MAX);
    let paths = GamePaths::resolve(None, None, None, None, Some(&state))?;
    let game = Game::load(&paths)?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strat, &game, &p.info)?;
    let config = RunConfig { keep_log: true, max_frames: from.saturating_add(6000).min(200_000), ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
    let mut emu = driver.emulator();
    let backend = &*game.backend;
    let syms = gen3::Syms::load(&game.paths.sym)?;
    let a = |n: &str| syms.require(n).unwrap().addr;
    let (main_func, controllers, instr, outcome) = (a("gBattleMainFunc"), a("gBattlerControllerFuncs"), a("gBattlescriptCurrInstr"), a("gBattleOutcome"));
    let (cb2, exec_flags) = (a("gMain") + 4, a("gBattleControllerExecFlags"));
    let name = |addr: u32| syms.name_at(addr).map(|s| s.to_string()).unwrap_or_else(|| format!("{addr:08x}"));
    let mut last = String::new();
    let mut hook = |m: &dyn emu::Machine, pr: &sim::driver::RunProgress| -> bool {
        let fi = backend.frame(m);
        let g = m.as_any().downcast_ref::<Gba>().unwrap();
        let line = format!(
            "turn {} my_hp {} foe_hp {} slot {} foes_left {} ended {:?} outcome {} screen {:?}",
            pr.turn,
            fi.my_hp,
            fi.foe_hp,
            fi.foe_slot,
            fi.foes_left,
            fi.ended,
            g.read_u8(outcome),
            backend.screen(m).0
        );
        if line != last {
            println!("frame {}: {line}", pr.frame);
            last = line;
        }
        if pr.frame >= from && pr.frame.is_multiple_of(600) {
            let ip = g.read_u32(instr);
            println!(
                "  frame {}: callback2 {} main {} controller0 {} controller1 {} exec flags {:08x} script {} op {:02x} (at {})",
                pr.frame,
                name(g.read_u32(cb2)),
                name(g.read_u32(main_func)),
                name(g.read_u32(controllers)),
                name(g.read_u32(controllers + 4)),
                g.read_u32(exec_flags),
                ip,
                g.read_u8(ip),
                syms.name_at(ip).unwrap_or("?")
            );
        }
        true
    };
    let rec = driver.run(emu.as_mut(), index, Some(&mut hook));
    println!("{:?} after {} turns, {} frames ({:?})", rec.outcome, rec.turns, rec.frames, rec.stall_reason);
    Ok(())
}
