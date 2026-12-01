//! `outspeeds` against each game's own turn order. The strategy picks one move when it says I move
//! first, another when it says the enemy does, a third on a tie; then, in every turn where both
//! sides hit with a move, the side hit second must be the one the condition said moves first.
//! Needs the ROMs at their default paths; skips a game whose ROM is missing.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, RunConfig};
use sim::game::{Game, GameKind, GamePaths};

/// Moves that go before (or after) others whatever the speed.
const PRIORITY: [&str; 26] = [
    "Quick Attack", "Mach Punch", "ExtremeSpeed", "Extreme Speed", "Bullet Punch", "Ice Shard", "Shadow Sneak",
    "Vacuum Wave", "Aqua Jet", "Sucker Punch", "Fake Out", "Counter", "Mirror Coat", "Vital Throw", "Focus Punch",
    "Revenge", "Avalanche", "Whirlwind", "Roar", "Protect", "Detect", "Endure", "Trick Room", "Magic Coat",
    "Snatch", "Helping Hand",
];

fn game(kind: GameKind) -> Option<Game> {
    match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            None
        }
    }
}

/// Run `runs` battles of `mon` against `trainer` with `default: when outspeeds: fast / when
/// foe.outspeeds: slow / tie` and check every turn where both sides hit with a move. Returns how
/// many turns each verdict was checked in (I first, the enemy first).
fn check(game: &Game, mon: &str, trainer: &str, [fast, slow, tie]: [&str; 3], runs: u64) -> (u32, u32) {
    let spec = FixtureSpec { mons: vec![mon.into()], trainer: Some(trainer.into()), badges: true, badge_count: None };
    let state = game.backend.fixture(&game.backend.new_game(game.default_machine_kind()).unwrap(), &spec).unwrap();
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let text = format!("default:\n  when outspeeds: {fast}\n  when foe.outspeeds: {slow}\n  {tie}\n");
    let (s, _) = sim::load_strategy(&text, game, &p.info).unwrap();
    let id = |n: &str| game.data.find_move(n).map(|m| m.id);
    let (fast, slow) = (id(fast).unwrap(), id(slow).unwrap());
    let priority: Vec<u16> = PRIORITY.iter().filter_map(|n| id(n)).collect();
    let config = RunConfig { keep_log: true, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 11 };
    let mut emu = driver.emulator();
    let (mut first, mut second) = (0, 0);
    for i in 0..runs {
        let r = driver.run(emu.as_mut(), i, None);
        for t in &r.log {
            if priority.contains(&t.foe_move) || (t.my_move != fast && t.my_move != slow) {
                continue;
            }
            // The first two move hits, one on each side: the second one landed on the side that
            // moved first.
            let hits: Vec<_> = t.hits.iter().filter(|h| h.move_id != 0).collect();
            let Some(i_hit) = hits.iter().position(|h| !h.on_me) else { continue };
            let Some(foe_hit) = hits.iter().position(|h| h.on_me) else { continue };
            let i_went_first = i_hit < foe_hit;
            let said_i_first = t.my_move == fast;
            assert_eq!(
                i_went_first,
                said_i_first,
                "{}: run {i} turn {}: the condition said {} moves first, the game disagreed (my move {}, foe move {})",
                game.kind.title(),
                t.turn,
                if said_i_first { "I" } else { "the enemy" },
                game.data.move_name(t.my_move),
                game.data.move_name(t.foe_move),
            );
            if said_i_first { first += 1 } else { second += 1 }
        }
    }
    eprintln!("{}: checked {first} turns where I moved first, {second} where the enemy did", game.kind.title());
    eprintln!("  ({mon} against {trainer})");
    (first, second)
}

/// [`check`] for several Pokémon against one trainer: between them, both verdicts must come up.
fn check_all(kind: GameKind, trainer: &str, mons: &[&str], runs: u64) {
    let Some(game) = game(kind) else { return };
    let (mut first, mut second) = (0, 0);
    for mon in mons {
        let (a, b) = check(&game, mon, trainer, ["Thunderbolt", "Ice Beam", "Body Slam"], runs);
        first += a;
        second += b;
    }
    assert!(first > 0 && second > 0, "{}: only one side ever moved first ({first}, {second})", kind.title());
}

const NIDOKING: &str = "Earthquake,Thunderbolt,Ice Beam,Body Slam";

#[test]
fn red_outspeeds_matches_the_game() {
    // The rival's last team: faster than a level-65 Nidoking, slower than most of it at 50.
    check_all(GameKind::Red, "43:1", &[&format!("Nidoking:65:{NIDOKING}"), &format!("Snorlax:50:{NIDOKING}")], 20);
}

#[test]
fn crystal_outspeeds_matches_the_game() {
    check_all(GameKind::Crystal, "RED", &[&format!("Nidoking:70:{NIDOKING}"), &format!("Snorlax:70:{NIDOKING}")], 20);
}

#[test]
fn emerald_outspeeds_matches_the_game() {
    // Wallace: Rain Dance doubles Ludicolo's speed (Swift Swim); the Dynamo Badge boosts mine.
    check_all(GameKind::Emerald, "335", &[&format!("Snorlax:60:{NIDOKING}:Leftovers"), &format!("Nidoking:62:{NIDOKING}")], 20);
}

#[test]
fn firered_outspeeds_matches_the_game() {
    check_all(GameKind::FireRed, "413", &[&format!("Nidoking:60:{NIDOKING}")], 30);
}

#[test]
fn platinum_outspeeds_matches_the_game() {
    // Cynthia: a level-60 Nidoking outruns her team, a level-60 Snorlax does not.
    check_all(GameKind::Platinum, "267", &[&format!("Nidoking:60:{NIDOKING}"), &format!("Snorlax:60:{NIDOKING}")], 20);
}

#[test]
fn heartgold_outspeeds_matches_the_game() {
    // Lance: Aerodactyl and Charizard outrun a level-50 Nidoking; the Dragonite do not.
    check_all(GameKind::HeartGold, "244", &[&format!("Nidoking:50:{NIDOKING}")], 20);
}
