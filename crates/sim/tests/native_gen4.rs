//! The native Platinum engine against the emulator (PLAN-native-gen1-4.md): battles built with
//! `fixture` from a new game, played both ways from the same seed, must be the same battle (the
//! battle context, the LCG and the parties at every turn start, and the turn logs). Skips when the
//! ROM is missing.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::Checked;
use sim::native::gen4::{Native, Start};

fn game() -> Option<Game> {
    match Game::load(&GamePaths::for_game(GameKind::Platinum)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping: {e:#}");
            None
        }
    }
}

fn check(game: &Game, native: &Native, base: &[u8], mon: &str, trainer: u16, strategy: &str, runs: u64) {
    let spec = FixtureSpec { mons: vec![mon.into()], trainer: Some(trainer.to_string()), badges: true, badge_count: None };
    let state = game.backend.fixture(base, &spec).unwrap();
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 7 };
    let start = Start::of(native, &driver).unwrap();
    for i in 0..runs {
        match sim::native::gen4::check(native, &driver, &start, i).unwrap() {
            Checked::Same { .. } => {}
            other => panic!("trainer {trainer}, run {i}: {other:?}"),
        }
    }
}

#[test]
fn platinum_native_battles_match_the_emulator() {
    let Some(game) = game() else { return };
    let native = Native::load(&game).unwrap();
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    // Two enemy Pokémon (a switch-in after a knockout), and a gym leader.
    check(&game, &native, &base, "STARAPTOR:20:WING ATTACK,QUICK ATTACK,DOUBLE TEAM,ENDEAVOR:SITRUS BERRY", 4, "default: best", 3);
    check(&game, &native, &base, "MONFERNO:16:EMBER,MACH PUNCH,TAUNT,FURY SWIPES:ORAN BERRY", 246, "default: best", 3);
}

/// Recoil from the last knockout fells the player's only Pokémon: no one is left to gain experience, and
/// `BtlCmd_CalcExpGain` divides by zero. The native engine plays it as the game does.
#[test]
fn platinum_native_double_knockout_matches_the_emulator() {
    let Some(game) = game() else { return };
    let native = Native::load(&game).unwrap();
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    let one = native.gen4.data.trainers.iter().find(|t| t.party.len() == 1 && !t.double && t.party[0].level < 20).expect("a trainer with one Pokémon");
    check(&game, &native, &base, "SHEDINJA:60:DOUBLE-EDGE,SCRATCH,HARDEN,LEER:LEFTOVERS", one.id, "default: Double-Edge", 2);
}
