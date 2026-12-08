//! A move's starting PP (what a test across PP changes) in every generation: your Pokémon starts
//! with the PP asked for, uses the move until it runs out and Struggle from the next turn on, on
//! the emulator and natively, and the native battles are the emulator's. Skips a game whose ROM is
//! missing.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::{Checked, Native};

/// A level-100 Raichu that knows Growl and Thunder, with no PP for Thunder and 0 to 3 for Growl.
fn growl_then_struggle(kind: GameKind, trainer: &str) {
    let game = match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            return;
        }
    };
    let native = Native::supports(&game).then(|| Native::load(&game).unwrap());
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    let spec = FixtureSpec { mons: vec!["RAICHU:100:GROWL,THUNDER".into()], trainer: Some(trainer.into()), badges: true, badge_count: None };
    let state = game.backend.fixture(&base, &spec).unwrap();
    let lead = sim::prepare(&game, &state, &Default::default()).unwrap().lead.unwrap();
    for pp in 0..=3u8 {
        let mut mon = lead.clone();
        mon.pp = [pp, 0, 0, 0];
        let p = sim::prepare(&game, &state, &sim::SetupOptions { mon: Some(mon), ..Default::default() }).unwrap();
        assert_eq!(p.info.me.pp, [pp, 0, 0, 0], "{kind:?}: the PP were set");
        let (s, _) = sim::load_strategy("default: Growl", &game, &p.info).unwrap();
        let driver = |rng| Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig { rng, ..Default::default() }, master_seed: 7 };
        let first = Some(pp as u32 + 1);
        let d = driver(RngMode::Authentic);
        let r = d.run(d.emulator().as_mut(), 0, None);
        assert_eq!(r.struggled, first, "{kind:?}, {pp} PP, emulator: {:?}", r.stall_reason);
        let Some(native) = &native else { continue };
        let d = driver(RngMode::Parity);
        let start = native.start(&d);
        for i in 0..2 {
            let r = native.run(&d, &start, i).unwrap_or_else(|e| panic!("{kind:?}, {pp} PP, run {i}: {e:?}"));
            assert_eq!(r.struggled, first, "{kind:?}, {pp} PP, native run {i}");
        }
        for (i, c) in native.check_many(&d, &start, 0..2, 2).unwrap() {
            assert!(matches!(c, Checked::Same { .. }), "{kind:?}, {pp} PP, run {i}: {c:?}");
        }
    }
}

#[test]
fn red_starting_pp() {
    growl_then_struggle(GameKind::Red, "1:2");
}

#[test]
fn yellow_starting_pp() {
    growl_then_struggle(GameKind::Yellow, "1:2");
}

#[test]
fn crystal_starting_pp() {
    growl_then_struggle(GameKind::Crystal, "FALKNER");
}

#[test]
fn emerald_starting_pp() {
    growl_then_struggle(GameKind::Emerald, "318");
}

#[test]
fn firered_starting_pp() {
    growl_then_struggle(GameKind::FireRed, "104");
}

#[test]
fn platinum_starting_pp() {
    growl_then_struggle(GameKind::Platinum, "4");
}

#[test]
fn heartgold_starting_pp() {
    growl_then_struggle(GameKind::HeartGold, "4");
}
