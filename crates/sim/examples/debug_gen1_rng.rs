//! Development check: the accuracy roll of a Generation 1 fight, run by run (state and strategy
//! paths as arguments). Prints the RNG bytes at the roll and the value rolled.
use emu::{Breakpoint, Emulator, Mem};
use sim::driver::{Driver, RunConfig};
use sim::game::{Game, GamePaths, GameKind};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = std::fs::read(&args[1])?;
    let strat = std::fs::read_to_string(&args[2])?;
    let delay: u16 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(0);
    let game = Game::load(&GamePaths::for_game(GameKind::Red))?;
    let p = sim::prepare(&game, &state, &Default::default())?;
    let (s, _) = sim::load_strategy(&strat, &game, &p.info)?;
    let driver = Driver {
        game: &game,
        strategy: &s,
        snapshot: &p.snapshot,
        machine: p.machine,
        config: RunConfig { max_delay: Some(delay), ..Default::default() },
        master_seed: 9,
    };
    let syms = gen1::Symbols::load(&game.paths.sym)?;
    let at = syms.require("MoveHitTest.doAccuracyCheck")?;
    let rnd = syms.require("Random_")?;
    let hra = syms.require("hRandomAdd")?;
    let hrs = syms.require("hRandomSub")?;
    let bank_hram = (syms.require("hLoadedROMBank")?.addr - 0xFF80) as usize;
    let mut m = driver.emulator();
    let emu = m.as_any_mut().downcast_mut::<Emulator>().unwrap();
    emu.set_breakpoints(
        vec![Breakpoint { bank: at.bank, addr: at.addr }, Breakpoint { bank: at.bank, addr: at.addr + 3 }, Breakpoint { bank: rnd.bank, addr: rnd.addr }],
        bank_hram,
    );
    let mut hits = 0;
    let n = 64;
    for i in 0..n {
        driver.begin(m.as_mut(), i);
        let e = m.as_any().downcast_ref::<Emulator>().unwrap();
        let (sa, ss) = (e.read(hra.bank, hra.addr), e.read(hrs.bank, hrs.addr));
        if i < 3 {
            println!("divider after begin: {:04x?}", e.div_counter());
        }
        let rec = driver.run(m.as_mut(), i, None);
        let e = m.as_any_mut().downcast_mut::<Emulator>().unwrap();
        let bps = e.take_hits();
        let calls_before = bps.iter().position(|(b, _)| *b == 0).map(|p| bps[..p].iter().filter(|(b, _)| *b == 2).count());
        let roll = bps.iter().find(|(b, _)| *b == 1).map(|(_, r)| (r.regs[0] >> 8) as u8);
        let before = bps.iter().find(|(b, _)| *b == 0).map(|(_, r)| (r.read(hra.bank, hra.addr), r.read(hrs.bank, hrs.addr)));
        if rec.outcome == sim::Outcome::Win {
            hits += 1;
        }
        println!("run {i:2}: seed {sa:02x}/{ss:02x}  Random calls before the roll {calls_before:?}  RNG before {before:02x?}  rolled {roll:02x?}  {:?}", rec.outcome);
    }
    println!("{hits}/{n} hit");
    Ok(())
}
