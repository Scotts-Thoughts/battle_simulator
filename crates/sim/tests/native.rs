//! The native Crystal engine against the emulator (PLAN-native-gen2.md): battles built from a new
//! game must play the same on both, from the same random stream, and the native runner must give
//! the same records. Needs the Crystal ROM at its default path; skips without it. The long check
//! over every trainer is `examples/native_sweep.rs`.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen2::{Native, Start};

fn game() -> Option<Game> {
    match Game::load(&GamePaths::for_game(GameKind::Crystal)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping: {e:#}");
            None
        }
    }
}

fn check(game: &Game, native: &Native, base: &[u8], mon: &str, trainer: &str, strategy: &str, runs: u64) {
    let spec = FixtureSpec { mons: vec![mon.into()], trainer: Some(trainer.into()), badges: true };
    let state = game.backend.fixture(base, &spec).expect("fixture");
    let p = sim::prepare(game, &state, &Default::default()).expect("prepare");
    let (s, _) = sim::load_strategy(strategy, game, &p.info).expect("strategy");
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 5 };
    let start = Start::of(&driver);
    let mask = sim::native::gen2::check_mask(native, &driver, &[0]).expect("mask");
    for i in 0..runs {
        match sim::native::gen2::check(native, &driver, &start, &mask, i).expect("check") {
            Checked::Same { .. } => {}
            other => panic!("{trainer} run {i}: {other:?}"),
        }
    }
}

#[test]
fn native_battles_are_the_game_s() {
    let Some(game) = game() else { return };
    let native = Native::load(&game).expect("native engine");
    let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
    check(&game, &native, &base, "NIDOKING:20:EARTHQUAKE,ICE BEAM,THUNDERBOLT,TOXIC:LEFTOVERS", "FALKNER", "default: best", 3);
    check(&game, &native, &base, "JIGGLYPUFF:78:CURSE,RETURN,REST,ATTRACT:LEFTOVERS", "RED", "default: Return", 3);
}
