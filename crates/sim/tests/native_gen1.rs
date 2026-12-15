//! The native Generation 1 engine against the emulator (PLAN-native-gen1-4.md): battles built from
//! a new game must play the same on both, from the same random stream, on Red and Yellow. Needs
//! the ROMs at their default paths; skips a game without its ROM. The long check over every
//! trainer is `examples/gen1_native_sweep.rs`.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen1::{Native, Start};

fn game(kind: GameKind) -> Option<Game> {
    match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            None
        }
    }
}

fn check(game: &Game, native: &Native, base: &[u8], mons: &[&str], trainer: &str, strategy: &str, runs: u64) {
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some(trainer.into()), badges: true, badge_count: None };
    let state = game.backend.fixture(base, &spec).expect("fixture");
    let p = sim::prepare(game, &state, &Default::default()).expect("prepare");
    let (s, _) = sim::load_strategy(strategy, game, &p.info).expect("strategy");
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 5 };
    let start = Start::of(&driver);
    let mask = sim::native::gen1::check_mask(native, &driver, &[0]).expect("mask");
    for i in 0..runs {
        match sim::native::gen1::check(native, &driver, &start, &mask, i).expect("check") {
            Checked::Same { .. } => {}
            other => panic!("{trainer} run {i}: {other:?}"),
        }
    }
}

#[test]
fn native_gen1_battles_are_the_game_s() {
    if let Some(game) = game(GameKind::Red) {
        let native = Native::load(&game).expect("native engine");
        let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
        check(&game, &native, &base, &["NIDOKING:20:THRASH,DOUBLE KICK,THUNDERBOLT,TOXIC"], "BROCK", "default: best", 3);
        check(&game, &native, &base, &["JOLTEON:55:THUNDERBOLT,DOUBLE KICK,PIN MISSILE,THUNDER WAVE", "PIDGEY:5:TACKLE"], "LORELEI", "default: best", 3);
    }
    if let Some(game) = game(GameKind::Yellow) {
        let native = Native::load(&game).expect("native engine");
        let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
        check(&game, &native, &base, &["JOLTEON:55:THUNDERBOLT,DOUBLE KICK,PIN MISSILE,THUNDER WAVE"], "LORELEI", "default: best", 3);
    }
}

/// The analytic test natively: Raichu L100 at 1 HP and poisoned against a lone Rattata wins
/// exactly when Thunder hits, so the win rate must be Thunder's accuracy byte, 178/256 (the roll
/// is compared with a 0-255 value), and the native battles must be the emulator's.
#[test]
fn native_gen1_thunder_hits_178_of_256() {
    let Some(game) = game(GameKind::Red) else { return };
    let native = Native::load(&game).expect("native engine");
    let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
    let spec = FixtureSpec { mons: vec!["Raichu:100:Thunder::1:psn".into()], trainer: Some("1:2".into()), badges: true, badge_count: None };
    let state = game.backend.fixture(&base, &spec).expect("fixture");
    let p = sim::prepare(&game, &state, &Default::default()).expect("prepare");
    let (s, _) = sim::load_strategy("default: Thunder", &game, &p.info).expect("strategy");
    let config = RunConfig { rng: RngMode::Parity, keep_log: false, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 42 };
    let start = Start::of(&driver);
    let mask = sim::native::gen1::check_mask(&native, &driver, &[0]).expect("mask");
    for i in 0..4 {
        assert!(matches!(sim::native::gen1::check(&native, &driver, &start, &mask, i).expect("check"), Checked::Same { .. }));
    }
    let n = 20_000u64;
    let wins = (0..n)
        .filter(|&i| sim::native::gen1::run(&native, &driver, &start, i).expect("native run").outcome == sim::driver::Outcome::Win)
        .count() as f64;
    let p0 = 178.0 / 256.0;
    let z = (wins - n as f64 * p0) / (n as f64 * p0 * (1.0 - p0)).sqrt();
    eprintln!("native Thunder: {wins} wins of {n} = {:.4} (expected {p0:.4}, z {z:+.2})", wins / n as f64);
    assert!(z.abs() < 3.5, "native Thunder win rate {:.4} is not 178/256", wins / n as f64);
}

/// The player's Mimic opens the game's "WHICH TECHNIQUE?" menu: `Mimic(Leer)` picks Leer there
/// natively as the emulator's driver does, the copied move is used against the next enemy, and
/// `mimicked(...)` conditions follow it.
#[test]
fn native_gen1_mimic_picks_the_move_the_strategy_names() {
    let Some(game) = game(GameKind::Red) else { return };
    let native = Native::load(&game).expect("native engine");
    let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
    // Youngster 1:2's Spearow knows Peck, Growl and Leer.
    check(&game, &native, &base, &["CLEFAIRY:40:MIMIC,POUND"], "1:2", "default: Mimic(Leer) until my.pp(Leer) > 0, Leer x2, Pound", 6);
    // Brock: Geodude's Tackle, copied, then used on Onix.
    check(&game, &native, &base, &["CLEFAIRY:30:MIMIC,POUND"], "BROCK", "Geodude: Mimic(Tackle), Pound\nOnix:\n  when mimicked(Tackle): Tackle\n  Pound\n", 6);
    // And natively on its own: Tackle (copied from Geodude) is what Clefairy uses on Onix.
    let spec = FixtureSpec { mons: vec!["CLEFAIRY:30:MIMIC,POUND".into()], trainer: Some("BROCK".into()), badges: true, badge_count: None };
    let p = sim::prepare(&game, &game.backend.fixture(&base, &spec).unwrap(), &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("Geodude: Mimic(Tackle), Pound\nOnix:\n  when mimicked(Tackle): Tackle\n  Pound\n", &game, &p.info).unwrap();
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 9 };
    let start = Start::of(&driver);
    let (tackle, mimic) = (game.data.find_move("Tackle").unwrap().id, game.data.find_move("Mimic").unwrap().id);
    for i in 0..6 {
        let r = sim::native::gen1::run(&native, &driver, &start, i).expect("native run");
        let on_onix: Vec<u16> = r.log.iter().filter(|l| l.foe_slot == 1).map(|l| l.my_move).collect();
        assert!(r.log.iter().any(|l| l.my_move == mimic), "run {i}: no Mimic");
        assert!(!on_onix.is_empty() && on_onix.iter().all(|&m| m == tackle), "run {i}: {on_onix:?}");
    }
}
