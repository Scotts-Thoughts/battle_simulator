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
    load(GamePaths::for_game(GameKind::Crystal))
}

/// The cartridge (pret's Crystal 1.0), where the stp builds' battle code differs (the AI's view
/// of the player's party, no turn counter, no extra growth rates).
fn original() -> Option<Game> {
    let k = sim::game::KNOWN_ROMS.iter().find(|k| k.game == GameKind::Crystal && k.version == "original")?;
    let paths = GamePaths::for_known(k);
    if !paths.rom.is_file() {
        eprintln!("skipping: no {}", paths.rom.display());
        return None;
    }
    load(paths)
}

fn load(paths: GamePaths) -> Option<Game> {
    match Game::load(&paths) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping: {e:#}");
            None
        }
    }
}

fn check(game: &Game, native: &Native, base: &[u8], mon: &str, trainer: &str, strategy: &str, runs: u64) {
    check_party(game, native, base, &[mon], trainer, strategy, runs)
}

fn check_party(game: &Game, native: &Native, base: &[u8], mons: &[&str], trainer: &str, strategy: &str, runs: u64) {
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some(trainer.into()), badges: true, badge_count: None };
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

#[test]
fn native_battles_are_the_cartridge_s() {
    let Some(game) = original() else { return };
    let native = Native::load(&game).expect("native engine");
    let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
    check(&game, &native, &base, "JIGGLYPUFF:78:CURSE,RETURN,REST,ATTRACT:LEFTOVERS", "RED", "default: Return", 3);
    // Morty's ghosts know Mean Look and Curse: with two Pokémon in the party, the cartridge's AI
    // (which counts the whole party in AICheckLastPlayerMon) scores them differently from stp's.
    check_party(
        &game,
        &native,
        &base,
        &["NIDOKING:28:EARTHQUAKE,ICE BEAM,THUNDERBOLT,TOXIC:LEFTOVERS", "MACHOKE:26:KARATE CHOP,LEER,FOCUS ENERGY,SEISMIC TOSS"],
        "MORTY",
        "default: best",
        3,
    );
}

/// Roar and Whirlwind drag out another of the player's Pokémon (`SwitchPlayerMon`): Whitney's
/// Clefairy calls them with Metronome now and then. Those battles were handed to the emulator.
#[test]
fn a_dragged_out_pokemon_is_the_game_s() {
    let Some(game) = game() else { return };
    let native = Native::load(&game).expect("native engine");
    let base = game.backend.new_game(game.default_machine_kind()).expect("new game");
    let mons = ["UMBREON:20:TAIL WHIP,SAND-ATTACK,MUD-SLAP,HEADBUTT:LEFTOVERS", "PIDGEY:14:TACKLE,GUST:AMULET COIN", "GEODUDE:15:TACKLE,ROCK THROW"];
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some("WHITNEY".into()), badges: true, badge_count: None };
    let state = game.backend.fixture(&base, &spec).expect("fixture");
    let p = sim::prepare(&game, &state, &Default::default()).expect("prepare");
    let (s, _) = sim::load_strategy("default: Headbutt", &game, &p.info).expect("strategy");
    let config = RunConfig { rng: RngMode::Parity, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 5 };
    let start = Start::of(&driver);
    let mask = sim::native::gen2::check_mask(&native, &driver, &[0]).expect("mask");
    let dragged = |i: &u64| {
        let (_, calls) = sim::native::gen2::run_with(&native, &driver, &start, *i, |_| {}).unwrap_or_else(|e| panic!("run {i}: {e:?}"));
        calls.contains(&"BattleCommand_ForceSwitch")
    };
    let runs: Vec<u64> = (0..5_000).filter(dragged).take(8).collect();
    assert_eq!(runs.len(), 8, "battles with a forced switch");
    for i in runs {
        match sim::native::gen2::check(&native, &driver, &start, &mask, i).expect("check") {
            Checked::Same { .. } => {}
            other => panic!("run {i}: {other:?}"),
        }
    }
}
