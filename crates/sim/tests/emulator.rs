//! Emulator-backed tests. They need the ROM, its .sym and the boot ROM at the default paths
//! (or BATTLESIM_ROM / BATTLESIM_SYM / BATTLESIM_BOOT_ROM) and skip themselves otherwise. No save
//! is needed: every fixture is built from a new game with a party made to order.

use crystal::fixture::{FixtureBuilder, MonSpec};
use sim::driver::{Driver, Outcome, RngMode, RunConfig};
use sim::game::{Game, GamePaths};
use sim::runner::{Runner, StopRule};
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

fn game() -> Option<&'static Game> {
    static GAME: OnceLock<Option<Game>> = OnceLock::new();
    GAME.get_or_init(|| {
        let mut paths = GamePaths::default();
        if let Ok(p) = std::env::var("BATTLESIM_ROM") {
            paths.rom = p.into();
        }
        if let Ok(p) = std::env::var("BATTLESIM_SYM") {
            paths.sym = p.into();
        }
        if let Ok(p) = std::env::var("BATTLESIM_BOOT_ROM") {
            paths.boot_rom = p.into();
        }
        match Game::load(&paths) {
            Ok(g) => Some(g),
            Err(e) => {
                eprintln!("skipping emulator tests: {e:#}");
                None
            }
        }
    })
    .as_ref()
}

/// Power-on to the player's room once; every fixture starts from this.
fn new_game_state(game: &Game) -> &'static [u8] {
    static STATE: OnceLock<Vec<u8>> = OnceLock::new();
    STATE.get_or_init(|| {
        let mut emu = game.emulator();
        let mut fb = FixtureBuilder { emu: &mut emu, addrs: &game.addrs, rom: &game.data, syms: &game.syms, verbose: false };
        fb.new_game(30_000).expect("new game");
        emu.save_state()
    })
}

/// A state where the battle against `trainer` (CLASS:ID or a unique name) starts by itself.
fn fixture(game: &Game, mons: &[&str], trainer: &str) -> Vec<u8> {
    let mut emu = game.emulator();
    emu.load_state(new_game_state(game)).unwrap();
    let mut fb = FixtureBuilder { emu: &mut emu, addrs: &game.addrs, rom: &game.data, syms: &game.syms, verbose: false };
    let specs: Vec<MonSpec> = mons.iter().map(|m| MonSpec::parse(m, &game.data).unwrap()).collect();
    fb.set_party(&specs, &game.rom).unwrap();
    fb.set_badges(0xff, 0xff);
    let t = game.data.find_trainers(trainer);
    let t = t.first().unwrap_or_else(|| panic!("no trainer {trainer}"));
    fb.queue_trainer_battle(t.class, t.id);
    emu.save_state()
}

fn joey(game: &Game) -> String {
    let t = game.data.trainers.iter().find(|t| t.name == "JOEY" && t.party.len() == 1).expect("Youngster Joey");
    format!("{}:{}", t.class, t.id)
}

const NIDORINA: &str = include_str!("../../../strategies/nidorina-vs-red.strat");

#[test]
fn analytic_win_rate_matches_thunder_accuracy() {
    // Raichu at 1 HP and poisoned, faster than Joey's Rattata: if Thunder hits, Rattata faints
    // and the battle is won; if it misses, poison finishes Raichu before Rattata moves. So the
    // win rate is exactly Thunder's hit chance, 178/256 (accuracy byte 70 percent = 178).
    let Some(game) = game() else { return };
    let state = fixture(game, &["Raichu:100:Thunder::1:psn"], &joey(game));
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("default: Thunder", game, &p.info).unwrap();
    for mode in [RngMode::Authentic, RngMode::Ideal] {
        let config = RunConfig { rng: mode, keep_log: false, ..Default::default() };
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, config, master_seed: 42 };
        let runner = Runner { driver: &driver, threads: 8, stop: StopRule { max_runs: 3000, until_ci: None } };
        let recs = runner.run(&AtomicBool::new(false), &|_| {});
        assert!(recs.iter().all(|r| r.outcome != Outcome::Stalled), "{mode:?}: stalled runs");
        assert!(recs.iter().all(|r| r.turns == 1), "{mode:?}: every battle should last one turn");
        let n = recs.len() as f64;
        let wins = recs.iter().filter(|r| r.outcome == Outcome::Win).count() as f64;
        let p0 = 178.0 / 256.0;
        let z = (wins - n * p0) / (n * p0 * (1.0 - p0)).sqrt();
        eprintln!("{mode:?}: {wins} wins of {n} = {:.4} (expected {p0:.4}, z {z:+.2})", wins / n);
        assert!(z.abs() < 3.5, "{mode:?}: win rate {:.4} is not Thunder's 178/256 (z {z:.2})", wins / n);
    }
}

#[test]
fn same_seed_same_battle_different_seed_different_battle() {
    let Some(game) = game() else { return };
    let state = fixture(game, &["Nidorina:78:Return,Curse,Rest,Attract:Leftovers"], "RED");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(NIDORINA, game, &p.info).unwrap();
    for mode in [RngMode::Authentic, RngMode::Ideal] {
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, config: RunConfig { rng: mode, ..Default::default() }, master_seed: 7 };
        let mut emu = driver.emulator();
        let a = serde_json::to_string(&driver.run(&mut emu, 3, None)).unwrap();
        // A different emulator instance, after other runs, must reproduce it exactly.
        let mut emu2 = driver.emulator();
        let _ = driver.run(&mut emu2, 0, None);
        let b = serde_json::to_string(&driver.run(&mut emu2, 3, None)).unwrap();
        assert_eq!(a, b, "{mode:?}: replaying run 3 gave a different battle");
        let logs: std::collections::HashSet<String> =
            (10..20).map(|i| serde_json::to_string(&driver.run(&mut emu, i, None).log).unwrap()).collect();
        assert!(logs.len() >= 8, "{mode:?}: different runs should play out differently ({} distinct of 10)", logs.len());
    }
}

#[test]
fn driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game() else { return };
    let state = fixture(game, &["Nidorina:78:Return,Curse,Rest,Attract:Leftovers"], "RED");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(NIDORINA, game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, config: RunConfig::default(), master_seed: 99 };
    let (damage, gate, records) = sim::calibrate::collect(&driver, 96, 8).unwrap();
    assert_eq!(records.len(), 96);
    let stalled: Vec<u64> = records.iter().filter(|r| r.outcome == Outcome::Stalled).map(|r| r.run).collect();
    assert!(stalled.is_empty(), "stalled runs: {stalled:?}");
    assert!(damage.matched > 300, "too few hits compared: {}", damage.matched);
    assert_eq!(damage.mismatched, 0, "calculator mismatches: {:#?}", damage.mismatches);
    assert!(gate.crit.iter().all(|c| c.z.abs() < 4.0), "crit rates off: {:?}", gate.crit);
}

#[test]
fn inspect_reads_the_battle() {
    let Some(game) = game() else { return };
    let state = fixture(game, &["Jigglypuff:78:Curse,Return,Rest,Attract"], "RED");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    assert_eq!(p.info.trainer_name, "RED");
    let names: Vec<&str> = p.info.foe_party.iter().map(|m| m.species_name.as_str()).collect();
    assert_eq!(names, ["PIKACHU", "ESPEON", "SNORLAX", "VENUSAUR", "CHARIZARD", "BLASTOISE"]);
    assert_eq!(p.info.me.species_name, "JIGGLYPUFF");
    assert_eq!(p.info.me.level, 78);
    // Validation catches a move the mon does not know and a mon the trainer does not have.
    assert!(sim::load_strategy("default: Thunder", game, &p.info).is_err());
    assert!(sim::load_strategy("Mewtwo: Return\ndefault: Return", game, &p.info).is_err());
    assert!(sim::load_strategy("Snorlax:\n  when in_ko_range(Thunder): Rest\n  Return\ndefault: Return", game, &p.info).is_err());
    assert!(sim::load_strategy("Snorlax:\n  when in_ko_range(Body Slam): Rest\n  Return\ndefault: Return", game, &p.info).is_ok());
}
