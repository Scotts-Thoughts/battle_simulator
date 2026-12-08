//! `Move to foe.acc -6` in every generation: the step goes on until the enemy's stat is that low,
//! then the next one starts, on the emulator and natively, and the native battles are the
//! emulator's. Skips a game whose ROM is missing.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RngMode, RunConfig, RunRecord};
use sim::game::{Game, GameKind, GamePaths};
use sim::native::{Checked, Native};
use strategy::ast::Stat;

/// The first enemy's Accuracy goes down one stage a turn (Sand-Attack, which doesn't miss here),
/// so a goal of -N takes N turns, and turn N + 1 is Thunder's.
fn check_turns(r: &RunRecord, goal: usize, sand: u16, thunder: u16, what: &str) {
    let used: Vec<u16> = r.log.iter().map(|t| t.my_move).take(goal + 1).collect();
    let mut want = vec![sand; goal];
    want.push(thunder);
    assert_eq!(used, want, "{what}");
}

fn sand_attack_then_thunder(kind: GameKind, trainer: &str, lowers: &[(&str, Stat)]) {
    let game = match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            return;
        }
    };
    let id = |n: &str| game.data.find_move(n).unwrap_or_else(|| panic!("{kind:?} has no {n}")).id;
    for &(name, stat) in lowers {
        assert_eq!(game.backend.lowered_stat(id(name)), Some(stat), "{kind:?}: {name}");
    }
    for name in ["Tackle", "Swords Dance", "Thunder", "Toxic", "Haze"] {
        assert_eq!(game.backend.lowered_stat(id(name)), None, "{kind:?}: {name}");
    }
    let (sand, thunder) = (id("Sand-Attack"), id("Thunder"));
    let native = Native::supports(&game).then(|| Native::load(&game).unwrap());
    let base = game.backend.new_game(game.default_machine_kind()).unwrap();
    // Crystal: a trainer's name (Youngster Joey's lone Rattata can't make Sand-Attack miss, as
    // Falkner's Mud-Slap does).
    let trainer = match kind {
        GameKind::Crystal => game.backend.trainers().into_iter().find(|(_, class, party)| class.ends_with(trainer) && !party.contains(',')).unwrap().0,
        _ => trainer.to_string(),
    };
    let spec = FixtureSpec { mons: vec!["RAICHU:100:SAND-ATTACK,THUNDER".into()], trainer: Some(trainer), badges: true, badge_count: None };
    let state = game.backend.fixture(&base, &spec).unwrap();
    let p = sim::prepare(&game, &state, &Default::default()).unwrap();
    for (text, goal) in [("default: Sand-Attack to foe.acc -6, Thunder", 6), ("default: Sand-Attack to -2, Thunder", 2)] {
        let (s, _) = sim::load_strategy(text, &game, &p.info).unwrap();
        let driver = |rng| Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig { rng, ..Default::default() }, master_seed: 7 };
        let d = driver(RngMode::Authentic);
        check_turns(&d.run(d.emulator().as_mut(), 0, None), goal, sand, thunder, &format!("{kind:?}, {text}, emulator"));
        let Some(native) = &native else { continue };
        let d = driver(RngMode::Parity);
        let start = native.start(&d);
        for i in 0..2 {
            let r = native.run(&d, &start, i).unwrap_or_else(|e| panic!("{kind:?}, {text}, run {i}: {e:?}"));
            check_turns(&r, goal, sand, thunder, &format!("{kind:?}, {text}, native run {i}"));
        }
        for (i, c) in native.check_many(&d, &start, 0..2, 2).unwrap() {
            assert!(matches!(c, Checked::Same { .. }), "{kind:?}, {text}, run {i}: {c:?}");
        }
    }
}

const GEN1: &[(&str, Stat)] = &[
    ("Growl", Stat::Atk),
    ("Aurora Beam", Stat::Atk),
    ("Leer", Stat::Def),
    ("Screech", Stat::Def),
    ("Acid", Stat::Def),
    ("String Shot", Stat::Spe),
    ("BubbleBeam", Stat::Spe),
    ("Psychic", Stat::Spa), // Special
    ("Flash", Stat::Acc),
];

/// Moves that lower the same stat from Generation 2 on.
const LATER: &[(&str, Stat)] = &[
    ("Growl", Stat::Atk),
    ("Charm", Stat::Atk),
    ("Aurora Beam", Stat::Atk),
    ("Leer", Stat::Def),
    ("Screech", Stat::Def),
    ("Iron Tail", Stat::Def),
    ("Scary Face", Stat::Spe),
    ("Cotton Spore", Stat::Spe),
    ("Icy Wind", Stat::Spe),
    ("Psychic", Stat::Spd),
    ("Shadow Ball", Stat::Spd),
    ("Flash", Stat::Acc),
    ("Mud-Slap", Stat::Acc),
    ("Octazooka", Stat::Acc),
    ("Sweet Scent", Stat::Eva),
];

#[test]
fn red_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::Red, "1:2", GEN1);
}

#[test]
fn yellow_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::Yellow, "1:2", GEN1);
}

#[test]
fn crystal_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::Crystal, "JOEY", LATER);
}

#[test]
fn emerald_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::Emerald, "318", LATER);
}

#[test]
fn firered_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::FireRed, "104", LATER);
}

#[test]
fn platinum_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::Platinum, "4", LATER);
}

#[test]
fn heartgold_lowers_to_a_stage() {
    sand_attack_then_thunder(GameKind::HeartGold, "4", LATER);
}
