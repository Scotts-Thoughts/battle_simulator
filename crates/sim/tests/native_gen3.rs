//! The native Emerald and FireRed engine against the emulator (PLAN-native-gen1-4.md, Generation
//! 3): battles built with `fixture` from a new game, played both ways from the same parity stream,
//! must be the same battle (the `Random` callers, the battle memory at every turn start, the turn
//! logs). Skips a game whose ROM is missing.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen3::{Native, Start};

fn game(kind: GameKind) -> Option<Game> {
    match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping: {e:#}");
            None
        }
    }
}

fn check(game: &Game, native: &Native, base: &[u8], mons: &[&str], trainer: u16, strategy: &str, runs: u64, edges: bool) {
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some(trainer.to_string()), badges: true, badge_count: None };
    let state = game.backend.fixture(base, &spec).unwrap();
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 7 };
    let start = Start::of(native, &driver).unwrap();
    for i in 0..runs {
        match sim::native::gen3::check_with(native, &driver, &start, &[], i, edges).unwrap() {
            Checked::Same { .. } => {}
            other => panic!("trainer {trainer}, run {i}: {other:?}"),
        }
    }
}

#[test]
fn emerald_native_battles_match_the_emulator() {
    let Some(game) = game(GameKind::Emerald) else { return };
    let native = Native::load(&game).unwrap();
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    // Roxanne (a switch-in after a knockout), and Wattson with a two-Pokémon party whose lead
    // protects, with boundary-heavy streams.
    check(&game, &native, &base, &["MARSHTOMP:20:MUD SHOT,WATER GUN,TACKLE,PROTECT:ORAN BERRY"], 265, "default: best", 2, false);
    check(&game, &native, &base, &["MARSHTOMP:24:MUD SHOT,WATER GUN,TACKLE,PROTECT:ORAN BERRY", "TAILLOW:20:WING ATTACK,QUICK ATTACK,GROWL,FOCUS ENERGY:QUICK CLAW"], 267, "default: best", 2, true);
}

#[test]
fn firered_native_battles_match_the_emulator() {
    let Some(game) = game(GameKind::FireRed) else { return };
    let native = Native::load(&game).unwrap();
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    check(&game, &native, &base, &["WARTORTLE:20:BITE,WATER GUN,TACKLE,PROTECT:ORAN BERRY"], 414, "default: best", 2, false);
    check(&game, &native, &base, &["IVYSAUR:24:RAZOR LEAF,VINE WHIP,LEECH SEED,SLEEP POWDER:MIRACLE SEED"], 415, "default: best", 2, true);
}
