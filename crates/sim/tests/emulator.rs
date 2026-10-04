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
    let spec = FixtureSpec { mons: mons.iter().map(|m| m.to_string()).collect(), trainer: Some(trainer.into()), badges: true };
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
    assert_eq!(p.info.foe_party.len(), 1, "the trainer should have one Pokémon");
    let (s, _) = sim::load_strategy("default: Thunder", game, &p.info).unwrap();
    let run = |mode: RngMode, max_delay: Option<u16>, seed: u64| -> (f64, f64) {
        let config = RunConfig { rng: mode, keep_log: false, max_delay, ..Default::default() };
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: seed };
        let runner = Runner { driver: &driver, threads: 8, stop: StopRule { max_runs: 3000, until_ci: None } };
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
    assert!((r1 - expected).abs() < tolerance, "{kind:?} Authentic: win rate {r1:.4}, expected {expected:.4} ± {tolerance}");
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
fn red_runs_on_every_game_boy_model() {
    // Super Shuckie can run Red as a Game Boy, a Super Game Boy 2 or (this PC's setting) a Game
    // Boy Color; a state from any of them must work.
    let Some(game) = game(GameKind::Red) else { return };
    for kind in [sim::backend::MachineKind::Dmg, sim::backend::MachineKind::Sgb2] {
        let base = game.backend.new_game(kind).unwrap();
        let spec = FixtureSpec { mons: vec!["Raichu:100:Thunder::1:psn".into()], trainer: Some("1:2".into()), badges: true };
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
    }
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
