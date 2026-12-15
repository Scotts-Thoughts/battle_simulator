//! Emulator-backed tests, for every game. They need the ROMs at their default paths (and the
//! shipped symbol files) and skip a game whose ROM is missing. No save is needed: every fixture is
//! built from a new game with a party made to order.

use sim::backend::FixtureSpec;
use sim::driver::{Driver, Outcome, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::runner::{Runner, StopRule};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};

fn game(kind: GameKind) -> Option<&'static Game> {
    static GAMES: OnceLock<Mutex<HashMap<GameKind, Option<&'static Game>>>> = OnceLock::new();
    let mut games = GAMES.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
    *games.entry(kind).or_insert_with(|| match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => Some(Box::leak(Box::new(g))),
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            None
        }
    })
}

/// Power-on to the player's room once per game; every fixture starts from this.
fn new_game_state(game: &Game) -> Vec<u8> {
    static STATES: OnceLock<Mutex<HashMap<GameKind, Vec<u8>>>> = OnceLock::new();
    let mut states = STATES.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
    states
        .entry(game.kind)
        .or_insert_with(|| game.backend.new_game(game.default_machine_kind()).expect("new game"))
        .clone()
}

/// A state where the battle against `trainer` (CLASS:ID or a unique name) starts by itself.
fn fixture(game: &Game, mons: &[&str], trainer: &str) -> Vec<u8> {
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some(trainer.into()), badges: true, badge_count: None };
    game.backend.fixture(&new_game_state(game), &spec).expect("fixture")
}

/// One fight decided by a single 70%-accurate move: a mon at 1 HP and poisoned, faster than a lone
/// enemy mon it knocks out with Thunder. If Thunder hits, the battle is won; if it misses, poison
/// (or the enemy) finishes the user. So with a perfect RNG the win rate is Thunder's hit chance:
/// 178/256 on the Game Boy (the accuracy byte of 70 percent), and in Generation 3, which hits when
/// `Random() % 100 + 1 <= 70`, 45886/65536 (65536 is not a multiple of 100).
///
/// Ideal mode is a perfect RNG and must give exactly `ideal`. Authentic mode is the game's own RNG,
/// which in Generation 1 runs the damage roll's rejection loop right before the accuracy roll; with
/// every RNG state and divider phase equally likely, a 70% move there hits about 71.2% of the time
/// (docs/verification.md). So authentic mode is held to `authentic` (expected rate, tolerance), and
/// must give the same answer whether the waits at menus are short or long.
fn analytic(kind: GameKind, mon: &str, trainer: &str, ideal: f64, authentic: (f64, f64)) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &[mon], trainer);
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    assert_eq!(p.info.foe_party.len(), 1, "the trainer should have one PokÃ©mon");
    let (s, _) = sim::load_strategy("default: Thunder", game, &p.info).unwrap();
    let run = |mode: RngMode, max_delay: Option<u16>, seed: u64| -> (f64, f64) {
        let config = RunConfig { rng: mode, keep_log: false, max_delay, ..Default::default() };
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: seed };
        let runner = Runner { driver: &driver, threads: 8, stop: StopRule { max_runs: 3000, until_ci: None, first: 0 } };
        let recs = runner.run(&AtomicBool::new(false), &|_| {});
        assert!(recs.iter().all(|r| r.outcome != Outcome::Stalled), "{kind:?} {mode:?}: stalled runs");
        assert!(recs.iter().all(|r| r.turns == 1), "{kind:?} {mode:?}: every battle should last one turn");
        let n = recs.len() as f64;
        (recs.iter().filter(|r| r.outcome == Outcome::Win).count() as f64, n)
    };
    let z_of = |wins: f64, n: f64, p0: f64| (wins - n * p0) / (n * p0 * (1.0 - p0)).sqrt();

    let p0 = ideal;
    let (wins, n) = run(RngMode::Ideal, None, 42);
    let z = z_of(wins, n, p0);
    eprintln!("{kind:?} Ideal: {wins} wins of {n} = {:.4} (expected {p0:.4}, z {z:+.2})", wins / n);
    assert!(z.abs() < 3.5, "{kind:?} Ideal: win rate {:.4} is not Thunder's {p0:.4} (z {z:.2})", wins / n);

    let (expected, tolerance) = authentic;
    let (w1, n1) = run(RngMode::Authentic, None, 42);
    let (w2, n2) = run(RngMode::Authentic, Some(300), 43);
    let (r1, r2) = (w1 / n1, w2 / n2);
    let pooled = (w1 + w2) / (n1 + n2);
    let z_waits = (r1 - r2) / (pooled * (1.0 - pooled) * (1.0 / n1 + 1.0 / n2)).sqrt();
    eprintln!("{kind:?} Authentic: {r1:.4} with waits up to 120 frames, {r2:.4} up to 300 (z {z_waits:+.2}); expected {expected:.4}");
    assert!(z_waits.abs() < 3.5, "{kind:?} Authentic depends on the wait length: {r1:.4} vs {r2:.4}");
    assert!((r1 - expected).abs() < tolerance, "{kind:?} Authentic: win rate {r1:.4}, expected {expected:.4} Â± {tolerance}");
}

/// A 70% move's hit chance on the Game Boy (an accuracy byte of 178 out of 256).
const GB_THUNDER: f64 = 178.0 / 256.0;
/// In Generation 3: `Random() % 100 + 1 <= 70`, with 65536 = 655 * 100 + 36.
const GBA_THUNDER: f64 = (36.0 * 656.0 + 34.0 * 655.0) / 65536.0;

#[test]
fn emerald_analytic_win_rate_matches_thunder_accuracy() {
    // Youngster Calvin has a lone Poochyena.
    analytic(GameKind::Emerald, "Raichu:100:Thunder::1:psn", "318", GBA_THUNDER, (GBA_THUNDER, 0.03));
}

#[test]
fn firered_analytic_win_rate_matches_thunder_accuracy() {
    // Bug Catcher Sammy has a lone Weedle.
    analytic(GameKind::FireRed, "Raichu:100:Thunder::1:psn", "104", GBA_THUNDER, (GBA_THUNDER, 0.03));
}

fn joey(game: &Game) -> String {
    let t = game
        .backend
        .trainers()
        .into_iter()
        .find(|(_, class, party)| class.ends_with("JOEY") && !party.contains(','))
        .expect("Youngster Joey");
    t.0
}

#[test]
fn crystal_analytic_win_rate_matches_thunder_accuracy() {
    let Some(game) = game(GameKind::Crystal) else { return };
    analytic(GameKind::Crystal, "Raichu:100:Thunder::1:psn", &joey(game), GB_THUNDER, (GB_THUNDER, 0.03));
}

#[test]
fn red_analytic_win_rate_matches_thunder_accuracy() {
    // Youngster 1:2 has a lone Spearow.
    analytic(GameKind::Red, "Raichu:100:Thunder::1:psn", "1:2", GB_THUNDER, (0.712, 0.03));
}

#[test]
fn blue_analytic_win_rate_matches_thunder_accuracy() {
    analytic(GameKind::Blue, "Raichu:100:Thunder::1:psn", "1:2", GB_THUNDER, (0.712, 0.03));
}

#[test]
fn yellow_analytic_win_rate_matches_thunder_accuracy() {
    let Some(game) = game(GameKind::Yellow) else { return };
    let t = game.backend.trainers().into_iter().find(|(_, class, party)| class == "YOUNGSTER" && !party.contains(',') && !party.contains("SANDSHREW"));
    analytic(GameKind::Yellow, "Raichu:100:Thunder::1:psn", &t.expect("a lone-mon Youngster").0, GB_THUNDER, (0.712, 0.03));
}

/// The Nidorina strategy from the brief (independent of strategies/, which users edit).
const NIDORINA: &str = "Pikachu:\n  when in_ko_range(Thunder): Rest\n  when my.atk < +2 and foe.used(Charm): Curse\n  Attract, Curse to +2, Return\nEspeon:    Return\nSnorlax:\n  when paralyzed or in_ko_range(Body Slam): Rest\n  Curse to +6\n  Curse until not foe.reflect\n  Return\nVenusaur:  Return\nCharizard: Return\nBlastoise: Return\n";

/// Same seed and index reproduce a battle bit for bit on another emulator instance; different
/// indices differ.
fn determinism(game: &Game, state: &[u8], strategy: &str) {
    let p = sim::prepare(game, state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    for mode in [RngMode::Authentic, RngMode::Ideal] {
        let driver = Driver {
            game,
            strategy: &s,
            snapshot: &p.snapshot,
            machine: p.machine,
            config: RunConfig { rng: mode, ..Default::default() },
            master_seed: 7,
        };
        let mut emu = driver.emulator();
        let a = serde_json::to_string(&driver.run(emu.as_mut(), 3, None)).unwrap();
        let mut emu2 = driver.emulator();
        let _ = driver.run(emu2.as_mut(), 0, None);
        let b = serde_json::to_string(&driver.run(emu2.as_mut(), 3, None)).unwrap();
        assert_eq!(a, b, "{:?} {mode:?}: replaying run 3 gave a different battle", game.kind);
        let logs: std::collections::HashSet<String> =
            (10..20).map(|i| serde_json::to_string(&driver.run(emu.as_mut(), i, None).log).unwrap()).collect();
        assert!(logs.len() >= 8, "{:?} {mode:?}: different runs should play out differently ({} distinct of 10)", game.kind, logs.len());
    }
}

/// Every run finishes, and the damage calculator gives exactly the game's number on every hit.
fn calculator_matches(game: &Game, state: &[u8], strategy: &str, min_hits: u64) {
    let p = sim::prepare(game, state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 99 };
    let (damage, gate, records) = sim::calibrate::collect(&driver, 96, 8).unwrap();
    assert_eq!(records.len(), 96);
    let stalled: Vec<u64> = records.iter().filter(|r| r.outcome == Outcome::Stalled).map(|r| r.run).collect();
    assert!(stalled.is_empty(), "{:?}: stalled runs: {stalled:?}", game.kind);
    assert!(damage.matched > min_hits, "{:?}: too few hits compared: {}", game.kind, damage.matched);
    assert_eq!(damage.mismatched, 0, "{:?}: calculator mismatches: {:#?}", game.kind, damage.mismatches);
    assert!(gate.crit.iter().all(|c| c.z.abs() < 4.0), "{:?}: crit rates off: {:?}", game.kind, gate.crit);
}

#[test]
fn crystal_same_seed_same_battle() {
    let Some(game) = game(GameKind::Crystal) else { return };
    determinism(game, &fixture(game, &["Nidorina:78:Return,Curse,Rest,Attract:Leftovers"], "RED"), NIDORINA);
}

#[test]
fn crystal_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::Crystal) else { return };
    calculator_matches(game, &fixture(game, &["Nidorina:78:Return,Curse,Rest,Attract:Leftovers"], "RED"), NIDORINA, 300);
}

const RED_CHAMPION: &str = "Pidgeot: Thunderbolt\nAlakazam: Earthquake\nRhydon: Ice Beam\nArcanine: Earthquake\nExeggutor: Ice Beam\nBlastoise: Thunderbolt\n";

#[test]
fn red_same_seed_same_battle() {
    let Some(game) = game(GameKind::Red) else { return };
    determinism(game, &fixture(game, &["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam"], "43:1"), RED_CHAMPION);
}

#[test]
fn red_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::Red) else { return };
    calculator_matches(game, &fixture(game, &["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam"], "43:1"), RED_CHAMPION, 300);
}

#[test]
fn yellow_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::Yellow) else { return };
    let strat = "Sandslash: Surf\nAlakazam: Body Slam\nExeggutor: Blizzard\nCloyster: Thunderbolt\nNinetales: Surf\nJolteon: Surf\n";
    calculator_matches(game, &fixture(game, &["Lapras:65:Blizzard,Surf,Thunderbolt,Body Slam"], "43:1"), strat, 300);
}

#[test]
fn blue_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::Blue) else { return };
    let strat = "Pidgeot: Thunderbolt\nAlakazam: Surf\nRhydon: Surf\nGyarados: Thunderbolt\nArcanine: Surf\nVenusaur: Psychic\n";
    calculator_matches(game, &fixture(game, &["Starmie:62:Psychic,Surf,Thunderbolt,Recover"], "43:2"), strat, 300);
}

#[test]
fn crystal_inspect_reads_the_battle() {
    let Some(game) = game(GameKind::Crystal) else { return };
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

#[test]
fn red_inspect_reads_the_battle() {
    let Some(game) = game(GameKind::Red) else { return };
    let state = fixture(game, &["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam"], "43:1");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let names: Vec<&str> = p.info.foe_party.iter().map(|m| m.species_name.as_str()).collect();
    assert_eq!(names, ["PIDGEOT", "ALAKAZAM", "RHYDON", "ARCANINE", "EXEGGUTOR", "BLASTOISE"]);
    assert_eq!(p.info.me.species_name, "NIDOKING");
    assert_eq!(p.info.me.level, 65);
    assert!(sim::load_strategy("default: Surf", game, &p.info).is_err());
    assert!(sim::load_strategy("Mewtwo: Earthquake\ndefault: Earthquake", game, &p.info).is_err());
    assert!(sim::load_strategy("Blastoise:\n  when in_ko_range(Hydro Pump): Earthquake\n  Thunderbolt\ndefault: Earthquake", game, &p.info).is_ok());
    assert!(sim::load_strategy("Blastoise:\n  when in_ko_range(Thunder): Earthquake\n  Thunderbolt\ndefault: Earthquake", game, &p.info).is_err());
}

#[test]
fn red_mimic_copies_the_move_the_strategy_names() {
    // Youngster 1:2's Spearow knows Peck, Growl and Leer; Mimic(Leer) picks the third in the
    // game's "WHICH TECHNIQUE?" menu, which then takes Mimic's slot.
    let Some(game) = game(GameKind::Red) else { return };
    let state = fixture(game, &["Clefairy:40:Mimic,Pound"], "1:2");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    assert!(sim::load_strategy("default: Mimic(Thunder), Pound", game, &p.info).is_err(), "Spearow has no Thunder");
    assert!(sim::load_strategy("default: Pound(Leer)", game, &p.info).is_err(), "only Mimic copies");
    assert!(sim::load_strategy("default: Leer, Pound", game, &p.info).is_ok(), "with Mimic, the enemy's moves count as mine");
    let (s, _) = sim::load_strategy("default: Mimic(Leer) until my.pp(Leer) > 0, Leer x2, Pound", game, &p.info).unwrap();
    let leer = game.data.find_move("Leer").unwrap().id;
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
    let mut emu = driver.emulator();
    for i in 0..12 {
        let r = driver.run(emu.as_mut(), i, None);
        assert_eq!(r.outcome, Outcome::Win, "run {i}: {:?}", r.stall_reason);
        let mine: Vec<u16> = r.log.iter().map(|l| l.my_move).collect();
        assert_eq!(mine.iter().filter(|&&m| m == leer).count(), 2, "run {i}: {mine:?}");
    }
}

#[test]
fn red_runs_on_every_game_boy_model() {
    // Super Shuckie can run Red as a Game Boy, a Super Game Boy 2 or (this PC's setting) a Game
    // Boy Color; a state from any of them must work.
    let Some(game) = game(GameKind::Red) else { return };
    for kind in [sim::backend::MachineKind::Dmg, sim::backend::MachineKind::Sgb2] {
        let base = game.backend.new_game(kind).unwrap();
        let spec = FixtureSpec { mons: vec!["Raichu:100:Thunder::1:psn".into()], trainer: Some("1:2".into()), badges: true, badge_count: None };
        let state = game.backend.fixture(&base, &spec).unwrap();
        let p = sim::prepare(game, &state, &Default::default()).unwrap();
        assert_eq!(p.machine, kind);
        let (s, _) = sim::load_strategy("default: Thunder", game, &p.info).unwrap();
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 1 };
        let mut emu = driver.emulator();
        for i in 0..20 {
            let r = driver.run(emu.as_mut(), i, None);
            assert!(matches!(r.outcome, Outcome::Win | Outcome::Loss), "{kind:?}: run {i} {:?}", r.stall_reason);
        }
    }
}

/// Champion Wallace's team: rain, Water Spout, Dragon Dance, Amnesia, recoil, Hyper Beam.
const WALLACE: &str = "default:\n  Body Slam x1, Earthquake x1, Shadow Ball x1, Brick Break x1\n  Body Slam\n";
const WALLACE_MON: &str = "Snorlax:60:Body Slam,Earthquake,Shadow Ball,Brick Break:Leftovers";
/// Lance: Dragon Rage (fixed damage), Outrage, Hyper Beam, Twister, Safeguard, Thunder Wave.
const LANCE: &str = "default:\n  Ice Beam x1, Surf x1, Thunderbolt x1\n  Ice Beam\n";
const LANCE_MON: &str = "Lapras:58:Ice Beam,Surf,Thunderbolt,Confuse Ray:Never-Melt Ice";

#[test]
fn emerald_same_seed_same_battle() {
    let Some(game) = game(GameKind::Emerald) else { return };
    determinism(game, &fixture(game, &[WALLACE_MON], "335"), WALLACE);
}

#[test]
fn firered_same_seed_same_battle() {
    let Some(game) = game(GameKind::FireRed) else { return };
    determinism(game, &fixture(game, &[LANCE_MON], "413"), LANCE);
}

#[test]
fn emerald_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::Emerald) else { return };
    calculator_matches(game, &fixture(game, &[WALLACE_MON], "335"), WALLACE, 300);
}

#[test]
fn firered_driver_finishes_every_run_and_calculator_matches_the_game() {
    let Some(game) = game(GameKind::FireRed) else { return };
    calculator_matches(game, &fixture(game, &[LANCE_MON], "413"), LANCE, 300);
}

#[test]
fn emerald_inspect_reads_the_battle() {
    let Some(game) = game(GameKind::Emerald) else { return };
    let p = sim::prepare(game, &fixture(game, &[WALLACE_MON], "335"), &Default::default()).unwrap();
    assert_eq!(p.info.trainer_name, "WALLACE");
    assert_eq!(p.info.class_name, "CHAMPION");
    let names: Vec<&str> = p.info.foe_party.iter().map(|m| m.species_name.as_str()).collect();
    assert_eq!(names, ["WAILORD", "TENTACRUEL", "LUDICOLO", "WHISCASH", "GYARADOS", "MILOTIC"]);
    assert_eq!(p.info.foe_party[5].level, 58);
    assert_eq!(p.info.me.species_name, "SNORLAX");
    assert_eq!((p.info.me.level, p.info.me.item), (60, game.backend.dex().find_item("Leftovers").unwrap()));
    assert_eq!(p.info.badges, "8");
    assert!(sim::load_strategy("default: Thunder", game, &p.info).is_err());
    assert!(sim::load_strategy("Mewtwo: Body Slam\ndefault: Body Slam", game, &p.info).is_err());
    assert!(sim::load_strategy("Wailord:\n  when in_ko_range(Water Spout): Earthquake\n  Body Slam\ndefault: Body Slam", game, &p.info).is_ok());
    assert!(sim::load_strategy("Wailord:\n  when in_ko_range(Thunder): Earthquake\n  Body Slam\ndefault: Body Slam", game, &p.info).is_err());
}

#[test]
fn firered_inspect_reads_the_battle() {
    let Some(game) = game(GameKind::FireRed) else { return };
    let p = sim::prepare(game, &fixture(game, &[LANCE_MON], "413"), &Default::default()).unwrap();
    assert_eq!(p.info.trainer_name, "LANCE");
    let names: Vec<&str> = p.info.foe_party.iter().map(|m| m.species_name.as_str()).collect();
    assert_eq!(names, ["GYARADOS", "DRAGONAIR", "DRAGONAIR", "AERODACTYL", "DRAGONITE"]);
    assert_eq!(p.info.me.species_name, "LAPRAS");
    assert_eq!(p.info.me.level, 58);
    assert!(sim::load_strategy("Gyarados:\n  when in_ko_range(Dragon Rage): Surf\n  Ice Beam\ndefault: Ice Beam", game, &p.info).is_ok());
}

/// A battle exported as input frames (what a Super Shuckie replay holds) plays back to the same
/// end from the run's start state on a fresh machine: the inputs alone reproduce it.
fn inputs_reproduce_the_run(game: &Game, state: &[u8], strategy: &str) {
    let p = sim::prepare(game, state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let config = RunConfig { keep_inputs: true, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 11 };
    let mut emu = driver.emulator();
    for index in [0, 5] {
        let rec = driver.run(emu.as_mut(), index, None);
        let start = driver.start_state(emu.as_mut(), index);
        let mut fresh = game.machine(p.machine).unwrap();
        game.backend.load_state(fresh.as_mut(), &start).unwrap();
        for &b in rec.inputs.as_ref().unwrap() {
            fresh.run_frame(emu::Buttons(b));
        }
        let fi = game.backend.frame(fresh.as_ref());
        assert_eq!((fi.my_hp, fi.foes_left), (rec.my_hp, rec.foes_left), "{:?}: run {index} did not replay from its inputs", game.kind);
        if rec.outcome == Outcome::Win {
            assert!(!game.backend.foe_pic_shown(fresh.as_ref()), "{:?}: run {index} ends before the enemy has slid off", game.kind);
        }
        if rec.outcome == Outcome::Loss && rec.gave_up.is_none() {
            assert!(!game.backend.my_pic_shown(fresh.as_ref()), "{:?}: run {index} ends before the player's Pokémon has slid off", game.kind);
        }
    }
}

/// A won battle's inputs play on past the KO until the enemy's picture has slid off the screen
/// (the run itself stops at the KO, while the HP bar is still draining), and still reproduce it.
fn win_inputs_reach_the_faint_slide(game: &Game, trainer: &str) {
    let state = fixture(game, &["Raichu:100:Thunderbolt"], trainer);
    inputs_reproduce_the_run(game, &state, "default: Thunderbolt");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("default: Thunderbolt", game, &p.info).unwrap();
    let run = |keep_inputs: bool| {
        let config = RunConfig { keep_inputs, ..Default::default() };
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 11 };
        driver.run(driver.emulator().as_mut(), 0, None)
    };
    let (with, without) = (run(true), run(false));
    assert_eq!(with.outcome, Outcome::Win);
    // The record describes the battle, padding or not.
    assert_eq!((with.frames, with.turns, with.my_hp), (without.frames, without.turns, without.my_hp));
    assert!(with.inputs.unwrap().len() as u64 > with.frames + 60, "{:?}: the inputs were not padded", game.kind);
}

/// A lost battle's inputs likewise play on past the player's knockout until its picture has slid
/// off the screen, and still reproduce it.
fn loss_inputs_reach_the_faint_slide(game: &Game, trainer: &str) {
    let state = fixture(game, &["Magikarp:5:Splash::1"], trainer);
    inputs_reproduce_the_run(game, &state, "default: Splash");
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("default: Splash", game, &p.info).unwrap();
    let config = RunConfig { keep_inputs: true, ..Default::default() };
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 11 };
    let mut emu = driver.emulator();
    let rec = driver.run(emu.as_mut(), 0, None);
    assert_eq!(rec.outcome, Outcome::Loss);
    let inputs = rec.inputs.unwrap();
    assert!(inputs.len() as u64 > rec.frames + 20, "{:?}: the inputs were not padded", game.kind);
    // The picture is on screen at the knockout, so the padding waited for it to leave.
    let start = driver.start_state(emu.as_mut(), 0);
    let mut fresh = game.machine(p.machine).unwrap();
    game.backend.load_state(fresh.as_mut(), &start).unwrap();
    for &b in &inputs[..rec.frames as usize] {
        fresh.run_frame(emu::Buttons(b));
    }
    assert!(game.backend.my_pic_shown(fresh.as_ref()), "{:?}: the player's picture is not seen at the knockout", game.kind);
}

#[test]
fn red_loss_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::Red) else { return };
    loss_inputs_reach_the_faint_slide(game, "1:2");
}

#[test]
fn crystal_loss_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::Crystal) else { return };
    loss_inputs_reach_the_faint_slide(game, &joey(game));
}

#[test]
fn emerald_loss_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::Emerald) else { return };
    loss_inputs_reach_the_faint_slide(game, "335");
}

#[test]
fn firered_loss_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::FireRed) else { return };
    loss_inputs_reach_the_faint_slide(game, "413");
}

#[test]
fn red_win_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::Red) else { return };
    win_inputs_reach_the_faint_slide(game, "1:2");
}

#[test]
fn crystal_win_inputs_reach_the_faint_slide() {
    let Some(game) = game(GameKind::Crystal) else { return };
    win_inputs_reach_the_faint_slide(game, &joey(game));
}

#[test]
fn emerald_inputs_reproduce_the_run() {
    let Some(game) = game(GameKind::Emerald) else { return };
    inputs_reproduce_the_run(game, &fixture(game, &[WALLACE_MON], "335"), WALLACE);
}

#[test]
fn firered_inputs_reproduce_the_run() {
    let Some(game) = game(GameKind::FireRed) else { return };
    inputs_reproduce_the_run(game, &fixture(game, &[LANCE_MON], "413"), LANCE);
}

/// `fixture --sav`: a save the game itself wrote (a party, then START > SAVE) continues to the
/// overworld with that party; a battery save with nothing saved in it is refused.
fn continue_save(kind: GameKind) {
    let Some(game) = game(kind) else { return };
    let syms = gen3::Syms::load(&game.paths.sym).unwrap();
    let data = gen3::RomData::load(&game.rom, &syms).unwrap();
    let addrs = gen3::Addrs::resolve(&syms, &game.rom, kind == GameKind::Emerald).unwrap();
    let mut gba = emu::gba::Gba::new(&game.rom).unwrap();
    gba.load_state(&new_game_state(game)).unwrap();
    let mut fb = gen3::fixture::FixtureBuilder { gba: &mut gba, addrs: &addrs, rom: &data, syms: &syms, verbose: false };
    fb.set_party(&[gen3::fixture::MonSpec::parse("Swampert:50:Surf,Earthquake", &data).unwrap()]).unwrap();
    fb.save_game(6000).unwrap();
    let sav = gba.savedata();
    assert_eq!(sav.len(), 128 * 1024, "{kind:?}: a 1 Mbit flash save");

    let state = game.backend.continue_save(&sav).unwrap();
    let mut m = game.machine(game.default_machine_kind()).unwrap();
    game.backend.load_state(m.as_mut(), &state).unwrap();
    let (lead, size) = game.backend.lead(m.as_ref());
    assert_eq!((lead.species_name.as_str(), lead.level, size), ("SWAMPERT", 50, 1), "{kind:?}: the continued game's party");

    let err = game.backend.continue_save(&vec![0xff; 128 * 1024]).unwrap_err();
    assert!(format!("{err:#}").contains("no saved game"), "{kind:?}: {err:#}");
}

#[test]
fn emerald_continues_a_battery_save() {
    continue_save(GameKind::Emerald);
}

#[test]
fn firered_continues_a_battery_save() {
    continue_save(GameKind::FireRed);
}

/// A state saved in the overworld one step from a trainer, facing them, the way you would save
/// one: the opener talks to the trainer, and the battle runs. (The player gets there through the
/// game's own continue warp, the one it uses after the Hall of Fame: set it, save in the game,
/// continue. That loads the trainer's map with its people.)
fn from_the_overworld(kind: GameKind, map: (u8, u8), at: (i16, i16), trainer: u16, foe: &str) {
    let Some(game) = game(kind) else { return };
    let syms = gen3::Syms::load(&game.paths.sym).unwrap();
    let data = gen3::RomData::load(&game.rom, &syms).unwrap();
    let addrs = gen3::Addrs::resolve(&syms, &game.rom, kind == GameKind::Emerald).unwrap();
    let mut gba = emu::gba::Gba::new(&game.rom).unwrap();
    gba.load_state(&new_game_state(game)).unwrap();
    let mut fb = gen3::fixture::FixtureBuilder { gba: &mut gba, addrs: &addrs, rom: &data, syms: &syms, verbose: false };
    fb.set_party(&[gen3::fixture::MonSpec::parse("Swampert:50:Surf,Earthquake", &data).unwrap()]).unwrap();
    fb.set_badges(0xff).unwrap();
    fb.set_continue_warp(map.0, map.1, at.0, at.1).unwrap();
    fb.save_game(6000).unwrap();
    let continued = game.backend.continue_save(&gba.savedata()).unwrap();

    // Turn to face the trainer, who stands one step down (their tile stops the step).
    let mut m = game.machine(game.default_machine_kind()).unwrap();
    game.backend.load_state(m.as_mut(), &continued).unwrap();
    for f in 0..20 {
        m.run_frame(if f < 3 { emu::Buttons::DOWN } else { emu::Buttons::NONE });
    }
    let facing = m.save_state();
    if let Some(dir) = std::env::var_os("BATTLESIM_TEST_STATES") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{}-facing-trainer.state", kind.id())), &facing).unwrap();
    }

    let p = sim::prepare(game, &facing, &Default::default()).unwrap();
    assert!(!p.started_mid_battle);
    assert_eq!(p.info.trainer_id, trainer, "{kind:?}: the battle should be against the trainer faced");
    let names: Vec<&str> = p.info.foe_party.iter().map(|m| m.species_name.as_str()).collect();
    assert_eq!(names, [foe]);
    let (s, _) = sim::load_strategy("default: Surf", game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
    let mut emu = driver.emulator();
    for i in 0..10 {
        let r = driver.run(emu.as_mut(), i, None);
        assert_eq!(r.outcome, Outcome::Win, "{kind:?}: run {i} {:?}", r.stall_reason);
    }
}

#[test]
fn emerald_battle_starts_from_the_overworld() {
    // Route 102 (group 0, map 17): Youngster Calvin at (33, 14), facing down.
    from_the_overworld(GameKind::Emerald, (0, 17), (33, 13), 318, "POOCHYENA");
}

#[test]
fn firered_battle_starts_from_the_overworld() {
    // Viridian Forest (group 1, map 0): Bug Catcher Sammy at (7, 22), facing left.
    from_the_overworld(GameKind::FireRed, (1, 0), (7, 21), 104, "WEEDLE");
}

/// `Wrap retrap`: Wrap again whenever the enemy gets free, and only then. In Generation 2 the
/// player picks moves while the enemy is held (Leer here), so this also checks the hold is read
/// right; in Generation 1 the game picks Wrap for me while it lasts, so the next menu is a retrap.
fn retrap(kind: GameKind, trainer: &str, leer_while_bound: bool) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &["Ekans:12:Wrap,Leer"], trainer);
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("default: Wrap retrap, Leer", game, &p.info).unwrap();
    let wrap = game.data.find_move("Wrap").unwrap().id;
    let leer = game.data.find_move("Leer").unwrap().id;
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
    let mut emu = driver.emulator();
    let (mut retraps, mut leers) = (0, 0);
    for i in 0..6 {
        let r = driver.run(emu.as_mut(), i, None);
        assert_ne!(r.outcome, Outcome::Stalled, "{:?} run {i}: {:?}", kind, r.stall_reason);
        for t in &r.log {
            let why = t.reason.as_deref().unwrap_or("");
            if why.contains("again (the trap wore off)") {
                assert_eq!(t.my_move, wrap, "{:?} run {i} turn {}", kind, t.turn);
                retraps += 1;
            }
            if t.my_move == leer {
                leers += 1;
            }
        }
    }
    assert!(retraps > 0, "{kind:?}: Wrap was never used again");
    if leer_while_bound {
        assert!(leers > 0, "{kind:?}: the hold was never seen, so Leer was never used");
    }
}

#[test]
fn red_retrap_reuses_wrap_when_the_hold_ends() {
    retrap(GameKind::Red, "1:2", false);
}

#[test]
fn crystal_retrap_reuses_wrap_when_the_hold_ends() {
    let Some(game) = game(GameKind::Crystal) else { return };
    retrap(GameKind::Crystal, &joey(game), true);
}

#[test]
fn firered_retrap_reuses_wrap_when_the_hold_ends() {
    retrap(GameKind::FireRed, "104", true);
}

/// Your Pokémon changed without a new save state (`sim::edit`): another move, a higher level, IVs
/// and EVs (the stats worked out again), a held item and an ability where the game has them. From an overworld
/// state the change goes into the party and the game builds the battle from it; from a state saved
/// after the send-out (the snapshot itself) the battle data is patched instead.
fn configure(kind: GameKind, mon: &str, trainer: &str, new_move: &str, item: Option<&str>) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &[mon], trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    assert_eq!((lead.species, lead.level, lead.moves), (p0.info.me.species, p0.info.me.level, p0.info.me.moves), "{kind:?}");
    let rules = game.backend.edit_rules();
    let mut cfg = lead.clone();
    let mv = game.data.find_move(new_move).expect("the new move");
    cfg.moves[1] = mv.id;
    cfg.pp[1] = mv.pp;
    cfg.ivs[1] = 0;
    cfg.evs[3] = 252;
    cfg.level = lead.level + 2;
    if let Some(i) = item {
        cfg.item = game.data.find_item(i).expect("the item");
    }
    if rules.abilities {
        let own = game.backend.species_abilities(cfg.species);
        cfg.ability = own.iter().copied().find(|&a| a != lead.ability).unwrap_or(own[0]);
    }
    cfg.normalize(&rules);
    cfg.stats = game.backend.calc_stats(&cfg);
    // Started hurt: a third of the new maximum.
    cfg.hp = Some(cfg.stats[0] / 3);
    assert_eq!(game.backend.calc_stats(&lead), lead.stats, "{kind:?}: the stat formula reproduces the game's");
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };

    let p = sim::prepare(game, &state, &opts).unwrap();
    assert_eq!(p.mon_note, None, "{kind:?}: built by the game from the party");
    assert_eq!((p.info.me.level, p.info.me.moves, p.info.me.max_hp, p.info.me.item), (cfg.level, cfg.moves, cfg.stats[0], cfg.item), "{kind:?}");
    assert_eq!(p.info.me.hp, cfg.stats[0] / 3, "{kind:?}: HP now");
    assert!(p.info.me.stats[0] < p0.info.me.stats[0], "{kind:?}: Attack IV 0 lowers Attack");
    if game.backend.generation() >= 3 {
        assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..], "{kind:?}");
    }
    sim::load_strategy(&format!("default: {new_move}"), game, &p.info).expect("the new move is usable");

    let p2 = sim::prepare(game, &p0.snapshot, &opts).unwrap();
    assert!(p2.mon_note.is_some(), "{kind:?}: the snapshot's battle data needed patching");
    assert_eq!((p2.info.me.level, p2.info.me.moves, p2.info.me.max_hp, p2.info.me.item), (cfg.level, cfg.moves, cfg.stats[0], cfg.item), "{kind:?}");
    assert_eq!(p2.info.me.hp, cfg.stats[0] / 3, "{kind:?}: HP now, patched");
    assert_eq!(p2.info.me.stats[..3], p.info.me.stats[..3], "{kind:?}: patched as the game builds it");

    // Battles run on the changed Pokémon.
    let (s, _) = sim::load_strategy(&format!("default: {new_move}"), game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 3 };
    let mut emu = driver.emulator();
    for i in 0..5 {
        let r = driver.run(emu.as_mut(), i, None);
        assert!(matches!(r.outcome, Outcome::Win | Outcome::Loss), "{kind:?}: run {i} {:?}", r.stall_reason);
    }
}

#[test]
fn red_configured_pokemon_reaches_the_battle() {
    configure(GameKind::Red, "Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam", "43:1", "Surf", None);
}

#[test]
fn crystal_configured_pokemon_reaches_the_battle() {
    configure(GameKind::Crystal, "Jigglypuff:78:Curse,Return,Rest,Attract:Leftovers", "RED", "Body Slam", Some("Quick Claw"));
}

#[test]
fn emerald_configured_pokemon_reaches_the_battle() {
    configure(GameKind::Emerald, WALLACE_MON, "335", "Rock Slide", Some("Choice Band"));
}

#[test]
fn firered_configured_pokemon_reaches_the_battle() {
    configure(GameKind::FireRed, LANCE_MON, "413", "Blizzard", Some("Leftovers"));
}

/// Party members left out (`MonConfig::benched`): their HP is 0 in the prepared battle, the lead
/// and its battle data stay as they were, the party is reported as the state had it, and the lead
/// itself cannot be left out.
fn bench(kind: GameKind, mons: &[&str], trainer: &str) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, mons, trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    assert_eq!(p0.party.len(), mons.len(), "{kind:?}");
    assert!(p0.party.iter().all(|m| m.can_fight()), "{kind:?}: {:?}", p0.party);
    let mut cfg = p0.lead.clone().expect("the lead's settings");
    cfg.benched = vec![1, 2];
    let p = sim::prepare(game, &state, &sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() }).unwrap();
    assert_eq!(p.mon.as_ref().map(|m| m.benched.clone()), Some(vec![1, 2]), "{kind:?}");
    assert_eq!(p.party, p0.party, "{kind:?}: the party as the state has it");
    assert_eq!((p.info.me.species, p.info.me.hp, p.info.me.moves), (p0.info.me.species, p0.info.me.hp, p0.info.me.moves), "{kind:?}");
    let mut m = game.machine(p.machine).unwrap();
    game.backend.load_state(m.as_mut(), &p.snapshot).unwrap();
    let hp: Vec<u16> = game.backend.party(m.as_ref()).iter().map(|m| m.hp).collect();
    assert_eq!(hp, [p0.party[0].hp, 0, 0], "{kind:?}");

    cfg.benched = vec![0];
    let e = sim::prepare(game, &state, &sim::SetupOptions { mon: Some(cfg), ..Default::default() }).err().expect("the lead cannot be left out");
    assert!(format!("{e:#}").contains("leads the party"), "{kind:?}: {e:#}");
}

#[test]
fn red_party_members_can_be_left_out() {
    bench(GameKind::Red, &["Nidoking:65:Earthquake", "Tentacool:20:Surf", "Diglett:20:Cut"], "43:1");
}

#[test]
fn crystal_party_members_can_be_left_out() {
    let Some(game) = game(GameKind::Crystal) else { return };
    bench(GameKind::Crystal, &["Quagsire:40:Surf", "Sentret:10:Cut", "Pidgey:10:Fly"], &joey(game));
}

#[test]
fn emerald_party_members_can_be_left_out() {
    bench(GameKind::Emerald, &[WALLACE_MON, "Zigzagoon:10:Cut", "Tentacool:20:Surf"], "335");
}

#[test]
fn firered_party_members_can_be_left_out() {
    bench(GameKind::FireRed, &[LANCE_MON, "Rattata:10:Cut", "Tentacool:20:Surf"], "413");
}

/// Your Pokémon swapped for another species (`write_lead_species`, then the rest of the change):
/// from an overworld state the game builds the battle from the new species, its own stats, moves
/// and name; from a state saved after the send-out the swap is refused.
fn swap_species(kind: GameKind, mon: &str, trainer: &str, species: &str) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &[mon], trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    let rules = game.backend.edit_rules();
    let new = game.data.find_species(species).expect("the species");
    assert!(game.backend.species_list().iter().any(|(i, _)| *i == new), "{kind:?}: {species} is offered");
    let mut cfg = lead.clone();
    cfg.species = new;
    cfg.form = 0;
    if rules.abilities {
        cfg.ability = game.backend.species_abilities(new)[0];
    }
    cfg.exp = game.backend.exp_range(new, 0, cfg.level).map(|(lo, _)| lo);
    cfg.normalize(&rules);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.hp = Some(cfg.stats[0]);
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };

    let p = sim::prepare(game, &state, &opts).unwrap();
    assert_eq!(p.info.me.species, new, "{kind:?}: the battle has the new species");
    assert_eq!((p.info.me.level, p.info.me.moves, p.info.me.max_hp, p.info.me.hp), (cfg.level, cfg.moves, cfg.stats[0], cfg.stats[0]), "{kind:?}");
    if game.backend.generation() >= 3 {
        assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..], "{kind:?}");
    }
    let mut m = game.machine(p.machine).unwrap();
    m.restore(&p.snapshot);
    let after = game.backend.lead_config(m.as_ref());
    assert_eq!(after.map(|c| (c.species, c.level)), Some((new, cfg.level)), "{kind:?}: the party holds the new species");

    let err = sim::prepare(game, &p0.snapshot, &opts).err().expect("a state after the send-out cannot swap species");
    assert!(err.to_string().contains("already sent out"), "{kind:?}: {err}");

    let (s, _) = sim::load_strategy("default: best", game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 3 };
    let mut emu = driver.emulator();
    for i in 0..3 {
        let r = driver.run(emu.as_mut(), i, None);
        assert!(matches!(r.outcome, Outcome::Win | Outcome::Loss), "{kind:?}: run {i} {:?}", r.stall_reason);
    }
}

#[test]
fn red_swapped_species_reaches_the_battle() {
    swap_species(GameKind::Red, "Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam", "43:1", "Jolteon");
}

#[test]
fn crystal_swapped_species_reaches_the_battle() {
    swap_species(GameKind::Crystal, "Jigglypuff:78:Curse,Return,Rest,Attract:Leftovers", "RED", "Snorlax");
}

#[test]
fn emerald_swapped_species_reaches_the_battle() {
    swap_species(GameKind::Emerald, WALLACE_MON, "335", "Duskull");
}

#[test]
fn firered_swapped_species_reaches_the_battle() {
    swap_species(GameKind::FireRed, LANCE_MON, "413", "Gengar");
}

/// A Super Shuckie recording from the overworld into a battle, made here (keyframes every two
/// seconds, A until the battle starts, then B, and a RAM tool writing a byte of WRAM every frame
/// as Poke-A-Byte does): the replay reader finds the battle and its trainer, makes a state at its
/// start with the tool's writes applied, and a change to your Pokémon reaches the battle through
/// the party (the state is from before the send-out).
fn replay_battle(kind: GameKind, mon: &str, trainer: &str) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &[mon], trainer);
    let machine = game.backend.machine_kind_for_state(&state).unwrap();
    let mut m = game.machine(machine).unwrap();
    game.backend.load_state(m.as_mut(), &state).unwrap();
    let (mut keyframes, mut inputs, mut in_battle) = (Vec::new(), Vec::new(), 0);
    for f in 0..8000u64 {
        if f % 120 == 0 {
            keyframes.push((f, m.save_state()));
        }
        let button = if in_battle == 0 { emu::Buttons::A } else { emu::Buttons::B };
        let b = if f % 12 < 6 { button } else { emu::Buttons::NONE };
        inputs.push(b.0);
        m.run_frame(b);
        if game.backend.in_battle(m.as_ref()) {
            in_battle += 1;
            if in_battle > 700 {
                break;
            }
        }
    }
    assert!(in_battle > 0, "{kind:?}: the battle never started");
    let path = std::env::temp_dir().join(format!("battlesim-test-{kind:?}.replay"));
    // A byte the battle does not write: on the Game Boy the high byte of your trainer ID (from the
    // symbols; WRAM below 0xE000 has Super Shuckie's address as it is), on the GBA the last byte
    // of EWRAM.
    let (tool_address, check): (u64, Box<dyn Fn(&[u8]) -> u8>) = if game.backend.generation() <= 2 {
        let syms = std::fs::read_to_string(&game.paths.sym).unwrap();
        let line = syms.lines().find(|l| l.ends_with(" wPlayerID")).expect("wPlayerID");
        let (bank, addr) = line.split_whitespace().next().unwrap().split_once(':').unwrap();
        let (bank, addr) = (u8::from_str_radix(bank, 16).unwrap(), u16::from_str_radix(addr, 16).unwrap());
        assert!(bank <= 1 && (0xC000..0xE000).contains(&addr));
        (addr as u64, Box::new(move |s: &[u8]| {
            use emu::Mem;
            let mut m = game.machine(machine).unwrap();
            game.backend.load_state(m.as_mut(), s).unwrap();
            m.as_any().downcast_ref::<emu::Emulator>().unwrap().read(bank, addr)
        }))
    } else {
        (0x0203_FFFF, Box::new(|s: &[u8]| {
            use emu::gba::GbaMem;
            let mut m = game.machine(machine).unwrap();
            game.backend.load_state(m.as_mut(), s).unwrap();
            m.as_any().downcast_ref::<emu::gba::Gba>().unwrap().read_u8(0x0203_FFFF)
        }))
    };
    let writes: Vec<(u64, u64, Vec<u8>)> = (0..inputs.len() as u64).map(|f| (f, tool_address, vec![0x5A])).collect();
    sim::replay::write_recording(&path, game, machine, &game.paths.rom, &keyframes, &inputs, &writes).unwrap();
    let mut player = sim::from_replay::open(&path).unwrap();
    let found = sim::from_replay::battles(game, &mut player, &|_| {}).unwrap();
    let listed = sim::from_replay::describe(game, &found);
    assert_eq!(listed.len(), 1, "{kind:?}: {listed:?}");
    let start = sim::from_replay::battle_state(game, &mut player, &found[0]).unwrap();
    drop(player);
    assert_eq!(check(&start), 0x5A, "{kind:?}: the RAM tool's write was applied");
    let _ = std::fs::remove_file(&path);

    let p0 = sim::prepare(game, &start, &Default::default()).unwrap();
    assert_eq!(listed[0].key, sim::from_replay::trainer_key(game, found[0].trainer));
    let id = if game.backend.generation() <= 2 { p0.info.trainer_class << 8 | p0.info.trainer_id } else { p0.info.trainer_id };
    assert_eq!(found[0].trainer, id, "{kind:?}: the battle's trainer");
    let mut cfg = p0.lead.clone().unwrap();
    cfg.moves[1] = game.data.find_move("Tackle").unwrap().id;
    cfg.pp[1] = 1;
    let p = sim::prepare(game, &start, &sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() }).unwrap();
    assert_eq!((p.mon_note.as_deref(), p.info.me.moves, p.info.me.pp[1]), (None, cfg.moves, 1), "{kind:?}");
}

#[test]
fn red_replay_battles_are_found_and_started() {
    replay_battle(GameKind::Red, "Raichu:100:Thunder", "1:2");
}

#[test]
fn crystal_replay_battles_are_found_and_started() {
    let Some(game) = game(GameKind::Crystal) else { return };
    replay_battle(GameKind::Crystal, "Raichu:100:Thunder", &joey(game));
}

#[test]
fn emerald_replay_battles_are_found_and_started() {
    replay_battle(GameKind::Emerald, WALLACE_MON, "335");
}

#[test]
fn firered_replay_battles_are_found_and_started() {
    replay_battle(GameKind::FireRed, "Raichu:100:Thunder", "104");
}

/// One battle of `mon` against `trainer`, with my PP set to `pp` first.
fn run_with_pp(game: &Game, mon: &str, trainer: &str, pp: [u8; 4], strategy: &str) -> sim::RunRecord {
    let state = fixture(game, &[mon], trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    let mut cfg = p0.lead.clone().unwrap();
    cfg.pp = pp;
    let p = sim::prepare(game, &state, &sim::SetupOptions { mon: Some(cfg), ..Default::default() }).unwrap();
    assert_eq!(p.info.me.pp, pp, "{:?}: the PP were set", game.kind);
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 11 };
    driver.run(driver.emulator().as_mut(), 0, None)
}

/// A battle fought with no PP at all comes to Struggle from turn 1, and one that runs out of its
/// only attack and is knocked out while it still has Splash to use is lost out of attacks, before
/// Struggle.
fn out_of_moves(game: &Game, trainer: &str) {
    let kind = game.kind;
    let struggle = game.data.find_move("Struggle").unwrap().id;
    // A level-100 Raichu knocks out a starting trainer's Pokémon with Struggle alone.
    let r = run_with_pp(game, "Raichu:100:Thunderbolt", trainer, [0; 4], "default: Thunderbolt");
    assert_eq!((r.outcome, r.out_of_attacks, r.struggled), (Outcome::Win, Some(1), Some(1)), "{kind:?}");
    assert!(r.decided_by_struggle() && !r.lost_out_of_attacks(), "{kind:?}");
    assert_eq!(r.log[0].my_move, struggle, "{kind:?}: the log shows the move the game used");
    // One Tackle, then only Splash (40 PP): out of attacks from turn 2, and a level-5 Magikarp is
    // knocked out long before Splash runs out too.
    let r = run_with_pp(game, "Magikarp:5:Tackle,Splash", trainer, [1, 40, 0, 0], "default: Tackle");
    assert_eq!((r.outcome, r.out_of_attacks, r.struggled), (Outcome::Loss, Some(2), None), "{kind:?}");
    assert!(r.lost_out_of_attacks() && !r.decided_by_struggle(), "{kind:?}");
}

#[test]
fn red_out_of_moves_is_reported() {
    let Some(game) = game(GameKind::Red) else { return };
    out_of_moves(game, "1:2");
}

#[test]
fn crystal_out_of_moves_is_reported() {
    let Some(game) = game(GameKind::Crystal) else { return };
    out_of_moves(game, &joey(game));
}

#[test]
fn emerald_out_of_moves_is_reported() {
    let Some(game) = game(GameKind::Emerald) else { return };
    out_of_moves(game, "318");
}

#[test]
fn firered_out_of_moves_is_reported() {
    let Some(game) = game(GameKind::FireRed) else { return };
    out_of_moves(game, "104");
}

/// One battle of `mon` (its experience one point short of the next level) against `trainer`.
fn run_one_short(game: &Game, mon: &str, trainer: &str, strategy: &str) -> sim::RunRecord {
    let state = fixture(game, &[mon], trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    let mut cfg = p0.lead.clone().unwrap();
    let (_, hi) = game.backend.exp_range(cfg.species, cfg.form, cfg.level).unwrap();
    cfg.exp = Some(hi);
    let p = sim::prepare(game, &state, &sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() }).unwrap();
    assert_eq!(p.mon.as_ref().and_then(|m| m.exp), Some(hi), "{:?}: the experience was set", game.kind);
    let (s, _) = sim::load_strategy(strategy, game, &p.info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
    driver.run(driver.emulator().as_mut(), 0, None)
}

/// A level-25 Pikachu one experience point short of level 26, where it learns `new`, against a
/// trainer with two Pokémon: knocking out the first levels it up, the `learn` rule picks the slot,
/// and the new move is used on the second. `don't learn` and no rule leave the moves as they were.
fn learns_mid_battle(game: &Game, trainer: &str, moves: &str, new: &str, first: &str, second: &str) {
    let kind = game.kind;
    let id = |m: &str| game.data.find_move(m).unwrap().id;
    let mon = format!("Pikachu:25:{moves}");
    let (shock, quick) = (moves.split(',').next().unwrap(), "Quick Attack");
    let r = run_one_short(game, &mon, trainer, &format!("learn {new} over {quick}\n{first}: {shock}\n{second}: {new}\n"));
    assert_eq!(r.outcome, Outcome::Win, "{kind:?}");
    assert_eq!(r.level_ups.len(), 1, "{kind:?}: {:?}", r.level_ups);
    let l = &r.level_ups[0];
    assert_eq!((l.turn, l.from, l.level, l.foe_slot), (1, 25, 26, 0), "{kind:?}");
    assert_eq!(l.learned, vec![(3, id(quick), id(new))], "{kind:?}");
    assert_eq!(r.log[1].my_move, id(new), "{kind:?}: the new move is used once learned");

    let r = run_one_short(game, &mon, trainer, &format!("learn {new} in slot 1\n{first}: {shock}\n{second}: {new}\n"));
    assert_eq!(r.level_ups[0].learned, vec![(0, id(shock), id(new))], "{kind:?}");

    for rule in [format!("don't learn {new}\n"), String::new()] {
        let r = run_one_short(game, &mon, trainer, &format!("{rule}{first}: {shock}\ndefault: {shock}\n"));
        assert_eq!(r.outcome, Outcome::Win, "{kind:?}");
        let l = &r.level_ups[0];
        assert!(l.learned.is_empty(), "{kind:?}");
        assert_eq!(l.declined, vec![id(new)], "{kind:?}");
    }
}

#[test]
fn red_learns_a_move_mid_battle() {
    let Some(game) = game(GameKind::Red) else { return };
    learns_mid_battle(game, "1:1", "Thunder Shock,Growl,Thunder Wave,Quick Attack", "Swift", "Rattata", "Ekans");
}

#[test]
fn crystal_learns_a_move_mid_battle() {
    let Some(game) = game(GameKind::Crystal) else { return };
    learns_mid_battle(game, "22:3", "Thundershock,Growl,Tail Whip,Quick Attack", "Thunderbolt", "Rattata", "Zubat");
}

/// `best` in the real game: a level-100 Raichu against a lone low-level Pokémon. Thunder and
/// Thunderbolt both knock it out, but Thunderbolt never misses, so `best` uses Thunderbolt (never
/// Growl); given Quick Attack, which knocks it out just as surely and moves first, Quick Attack.
fn best_picks_the_sure_and_first_knockout(kind: GameKind, trainer: impl Fn(&Game) -> String) {
    let Some(game) = game(kind) else { return };
    let trainer = trainer(game);
    for (moves, want) in [("Thunder,Growl,Thunderbolt", "Thunderbolt"), ("Thunder,Growl,Thunderbolt,Quick Attack", "Quick Attack")] {
        let state = fixture(game, &[&format!("Raichu:100:{moves}")], &trainer);
        let p = sim::prepare(game, &state, &Default::default()).unwrap();
        let (s, _) = sim::load_strategy("default: best", game, &p.info).unwrap();
        let want = game.data.find_move(want).unwrap().id;
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig { keep_log: true, ..Default::default() }, master_seed: 5 };
        let mut emu = driver.emulator();
        for i in 0..3 {
            let r = driver.run(emu.as_mut(), i, None);
            assert_eq!(r.outcome, Outcome::Win, "{kind:?} {moves}");
            for t in r.log.iter().filter(|t| t.reason.is_some()) {
                assert_eq!(game.data.move_name(t.my_move), game.data.move_name(want), "{kind:?} {moves}: turn {}", t.turn);
            }
        }
    }
}

#[test]
fn red_best_picks_the_sure_and_first_knockout() {
    best_picks_the_sure_and_first_knockout(GameKind::Red, |_| "1:2".into());
}

#[test]
fn crystal_best_picks_the_sure_and_first_knockout() {
    best_picks_the_sure_and_first_knockout(GameKind::Crystal, joey);
}

#[test]
fn emerald_best_picks_the_sure_and_first_knockout() {
    best_picks_the_sure_and_first_knockout(GameKind::Emerald, |_| "318".into());
}

/// A new nature on your Pokémon (`MonConfig::nature`): the party gets a personality with that
/// nature, and the battle's stats are the ones the formula gives for it, one raised by a tenth and
/// one lowered, whether the game builds the battle or a state saved after the send-out is patched.
fn change_nature(kind: GameKind, mon: &str, trainer: &str) {
    let Some(game) = game(kind) else { return };
    let state = fixture(game, &[mon], trainer);
    let p0 = sim::prepare(game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    let old = lead.nature.expect("a Gen 3 lead has a nature");
    // Adamant (+Attack, -Sp.Atk), or Modest (+Sp.Atk, -Attack) if it already is Adamant.
    let new = if old == 3 { 15 } else { 3 };
    let (up, down) = sim::edit::nature_effect(new).unwrap();
    let mut cfg = lead.clone();
    cfg.nature = Some(new);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.hp = Some(cfg.stats[0]);
    let mut neutral = cfg.clone();
    neutral.nature = Some(0);
    let neutral = game.backend.calc_stats(&neutral);
    assert!(cfg.stats[1 + up] > neutral[1 + up] && cfg.stats[1 + down] < neutral[1 + down], "{kind:?}: {:?} vs neutral {:?}", cfg.stats, neutral);
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };

    let p = sim::prepare(game, &state, &opts).unwrap();
    assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..], "{kind:?}: the battle's stats follow the new nature");
    assert_eq!(p.info.me.max_hp, cfg.stats[0], "{kind:?}");
    let mut m = game.machine(p.machine).unwrap();
    m.restore(&p.snapshot);
    let after = game.backend.lead_config(m.as_ref()).unwrap();
    assert_eq!((after.nature, after.species, after.level), (Some(new), lead.species, lead.level), "{kind:?}: the party holds the new nature");

    let p2 = sim::prepare(game, &p0.snapshot, &opts).unwrap();
    assert_eq!(p2.info.me.stats.as_slice(), &cfg.stats[1..], "{kind:?}: patched with the new nature");
}

#[test]
fn emerald_nature_reaches_the_battle() {
    change_nature(GameKind::Emerald, WALLACE_MON, "335");
}

#[test]
fn firered_nature_reaches_the_battle() {
    change_nature(GameKind::FireRed, LANCE_MON, "413");
}
