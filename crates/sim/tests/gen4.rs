//! Generation 4 emulator tests. They need the ROM at its default path and the battle states made
//! from your Super Shuckie replays in `tests/fixtures/gen4` (git-ignored), and skip when either is
//! missing. `BATTLESIM_TEST_RUNS` lowers the number of battles for a quick check, and
//! `BATTLESIM_TEST_THREADS` the threads of the long runs.

use emu::nds::Nds;
use sim::backend::MachineKind;
use sim::driver::{Driver, Outcome, RngMode, RunConfig};
use sim::game::{Game, GameKind, GamePaths};
use sim::runner::{Runner, StopRule};
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn game(kind: GameKind) -> Option<Game> {
    match Game::load(&GamePaths::for_game(kind)) {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("skipping {}: {e:#}", kind.title());
            None
        }
    }
}

fn fixture(name: &str) -> Option<Vec<u8>> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gen4").join(name);
    match std::fs::read(&p) {
        Ok(b) => Some(b),
        Err(_) => {
            eprintln!("skipping: {} is missing (make it from a replay; see PLAN-gen4.md)", p.display());
            None
        }
    }
}

fn runs(default: u64) -> u64 {
    std::env::var("BATTLESIM_TEST_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Thunder's hit chance in Generation 4: `RandNext() % 100 + 1 <= 70`, with 65536 = 655 * 100 + 36.
const THUNDER: f64 = (36.0 * 656.0 + 34.0 * 655.0) / 65536.0;

/// Picnicker Diana's lone Bidoof (from your Burmy run), with your battler made into a Thunder
/// user that is faster and far stronger, at 1 HP and poisoned: if Thunder hits, the battle is
/// won; if it misses, Bidoof or the poison finishes it. So the win rate is Thunder's hit chance.
/// The battler is edited at the top of turn 1, before anything random happens. Its ability
/// becomes Run Away: Burmy's Shed Skin can cure the poison at the end of a turn, which lets a
/// double miss carry the battle into turn 2.
fn analytic_snapshot(game: &Game) -> Option<(Vec<u8>, sim::backend::BattleInfo)> {
    let state = fixture("platinum-picnicker-diana.save_state")?;
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    assert_eq!(p.info.foe_party.len(), 1, "Diana should have one Pokémon");
    let syms = gen4::Syms::load(&game.paths.sym).unwrap();
    let a = gen4::Addrs::resolve(&syms, gen4::Version::Platinum).unwrap();
    let thunder = game.data.find_move("THUNDER").unwrap().id;
    let rom = std::fs::read(&game.paths.rom).unwrap();
    let data = gen4::RomData::load(&rom, &syms).unwrap();
    let run_away = data.find_ability("RUN AWAY").unwrap();
    let mut m = game.machine(MachineKind::Nds).unwrap();
    m.restore(&p.snapshot);
    let n = m.as_any_mut().downcast_mut::<Nds>().unwrap();
    let ptrs = gen4::state::battle_ptrs(n, &a).unwrap();
    let mon = ptrs.ctx + gen4::addrs::CTX_BATTLE_MONS;
    n.write_u16(mon + 0x0C, thunder);
    n.write_u8(mon + 0x2C, 10);
    n.write_u16(mon + 0x06, 999); // Speed
    n.write_u16(mon + 0x08, 999); // Sp. Atk
    n.write_u32(mon + 0x4C, 1); // HP
    n.write_u32(mon + 0x6C, 1 << 3); // poisoned
    n.write_u8(mon + 0x27, run_away);
    let info = game.backend.battle_info(m.as_ref());
    Some((m.save_state(), info))
}

#[test]
fn platinum_analytic_win_rate_matches_thunder_accuracy() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some((snapshot, info)) = analytic_snapshot(&game) else { return };
    let (s, _) = sim::load_strategy("default: Thunder", &game, &info).unwrap();
    let n_runs = runs(3000);
    let run = |mode: RngMode, max_delay: Option<u16>, seed: u64| {
        let config = RunConfig { rng: mode, keep_log: false, max_delay, ..Default::default() };
        let driver = Driver { game: &game, strategy: &s, snapshot: &snapshot, machine: MachineKind::Nds, config, master_seed: seed };
        let runner = Runner { driver: &driver, threads: 8, stop: StopRule { max_runs: n_runs, until_ci: None, first: 0 } };
        let mut recs = runner.run(&AtomicBool::new(false), &|_| {});
        recs.sort_by_key(|r| r.run);
        assert!(recs.iter().all(|r| r.outcome != Outcome::Stalled), "{mode:?}: stalled runs");
        for r in recs.iter().filter(|r| r.turns != 1).take(3) {
            eprintln!("{mode:?} run {}: {:?} after {} turns, my HP {}, foes left {}", r.run, r.outcome, r.turns, r.my_hp, r.foes_left);
        }
        assert!(recs.iter().all(|r| r.turns == 1), "{mode:?}: every battle should last one turn");
        recs
    };
    let rate = |recs: &[sim::RunRecord]| recs.iter().filter(|r| r.outcome == Outcome::Win).count() as f64 / recs.len() as f64;
    let z = |r: f64, n: usize| (r - THUNDER) / (THUNDER * (1.0 - THUNDER) / n as f64).sqrt();

    let ideal = run(RngMode::Ideal, None, 42);
    let r = rate(&ideal);
    eprintln!("Platinum Ideal: {r:.4} over {} (expected {THUNDER:.4}, z {:+.2})", ideal.len(), z(r, ideal.len()));
    assert!(z(r, ideal.len()).abs() < 3.5, "Ideal: win rate {r:.4} is not Thunder's {THUNDER:.4}");

    // The battle's RNG ignores time: the same seed gives the same battle whatever the waits.
    let quick = run(RngMode::Authentic, Some(0), 42);
    let slow = run(RngMode::Authentic, Some(300), 42);
    let r = rate(&quick);
    eprintln!("Platinum Authentic: {r:.4} over {} (expected {THUNDER:.4}, z {:+.2})", quick.len(), z(r, quick.len()));
    assert!(z(r, quick.len()).abs() < 3.5, "Authentic: win rate {r:.4} is not Thunder's {THUNDER:.4}");
    let differ = quick.iter().zip(&slow).filter(|(a, b)| a.outcome != b.outcome).count();
    assert_eq!(differ, 0, "Authentic: {differ} battles changed outcome when the menu waits changed");
    assert!(slow.iter().zip(&quick).any(|(a, b)| a.frames != b.frames), "the waits should have changed the timing");
}

#[test]
fn platinum_rival_battles_finish_and_replay_by_seed() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(state) = fixture("platinum-rival-burmy.save_state") else { return };
    let p = sim::prepare(&game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("Starly: Tackle\nChimchar: Tackle", &game, &p.info).unwrap();
    let config = RunConfig { keep_log: true, keep_inputs: true, max_delay: Some(0), ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 11 };
    let mut emu = driver.emulator();
    for index in [0, 5, 6] {
        let rec = driver.run(emu.as_mut(), index, None);
        assert!(matches!(rec.outcome, Outcome::Win | Outcome::Loss), "run {index}: {:?} ({:?})", rec.outcome, rec.stall_reason);
        // The recorded inputs alone replay the battle from its seeded start (what a Super
        // Shuckie replay does), on a fresh machine.
        let start = driver.start_state(emu.as_mut(), index);
        let mut fresh = game.machine(p.machine).unwrap();
        game.backend.load_state(fresh.as_mut(), &start).unwrap();
        for &b in rec.inputs.as_ref().unwrap() {
            fresh.run_frame(emu::Buttons(b));
        }
        let fi = game.backend.frame(fresh.as_ref());
        assert_eq!((fi.my_hp, fi.foes_left), (rec.my_hp, rec.foes_left), "run {index} did not replay from its inputs");
        // And the same seed and index give the same battle again.
        let again = driver.run(emu.as_mut(), index, None);
        assert_eq!((again.outcome, again.turns, again.frames, again.my_hp), (rec.outcome, rec.turns, rec.frames, rec.my_hp));
    }
}

/// A battle exported as a Super Shuckie replay reads back with Super Shuckie's own replay reader
/// (console, core, inputs) and plays on a fresh melonDS to the very RAM the simulation ended with.
#[test]
fn platinum_export_plays_back_to_the_same_ram() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(state) = fixture("platinum-rival-burmy.save_state") else { return };
    let p = sim::prepare(&game, &state, &Default::default()).unwrap();
    let (s, _) = sim::load_strategy("Starly: Tackle\nChimchar: Tackle", &game, &p.info).unwrap();
    let config = RunConfig { keep_inputs: true, ..Default::default() };
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 5 };
    let path = std::env::temp_dir().join("battlesim-gen4-export-test.replay");
    sim::replay::export_run(&driver, 3, &game.paths.rom, &path).unwrap();

    let mut emu = driver.emulator();
    let rec = driver.run(emu.as_mut(), 3, None);
    let simulated = emu.as_any().downcast_ref::<Nds>().unwrap().main_ram().to_vec();

    let mut player = sim::from_replay::open(&path).unwrap();
    let meta = player.get_replay_metadata().clone();
    assert_eq!(format!("{:?}", meta.console_type), "NintendoDS");
    assert_eq!(meta.emulator_core_name, emu::nds::CORE_NAME);
    assert_eq!(meta.rom_name, "4-Platinum v6.nds");
    let played = sim::from_replay::play(&game, &mut player).unwrap();
    let ram = played.as_any().downcast_ref::<Nds>().unwrap().main_ram().to_vec();
    let differing = ram.iter().zip(&simulated).filter(|(a, b)| a != b).count();
    assert_eq!(differing, 0, "{differing} bytes of main RAM differ after playing the export ({} frames)", rec.frames);
    let _ = std::fs::remove_file(&path);
}

/// Every Generation 4 battle state under `tests/fixtures/gen4` (made from your replays), in order.
fn all_states() -> Vec<std::path::PathBuf> {
    fn walk(d: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "save_state") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gen4"), &mut out);
    out
}

/// Every core, or `BATTLESIM_TEST_THREADS`.
fn threads() -> usize {
    std::env::var("BATTLESIM_TEST_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4))
}

/// The calculator against the game on every hit of every battle state made from your replays
/// (every damaging move of yours in turn, the enemies' own choices). A long run on every core:
/// `cargo test --release -p sim --test gen4 -- --ignored calibration_sweep`.
#[test]
#[ignore]
fn calibration_sweep() {
    let runs = runs(64);
    let mut games: std::collections::HashMap<GameKind, Option<Game>> = Default::default();
    let (mut hits, mut matched, mut mismatched, mut unsupported) = (0, 0, 0, 0);
    let mut crit = std::collections::BTreeMap::<u8, (u64, u64)>::new();
    for path in all_states() {
        let bytes = std::fs::read(&path).unwrap();
        let Some(kind) = GameKind::of_state(&bytes) else { continue };
        let Some(game) = games.entry(kind).or_insert_with(|| game(kind)).as_ref() else { continue };
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let p = match sim::prepare(game, &bytes, &Default::default()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{name}: skipped ({e:#})");
                continue;
            }
        };
        let moves: Vec<String> = p
            .info
            .me
            .moves
            .iter()
            .filter(|&&m| m != 0 && game.data.moves.get(m as usize).is_some_and(|d| d.power > 0) && game.backend.damage_supported(m).is_ok())
            .map(|&m| game.data.move_name(m).to_string())
            .collect();
        if moves.is_empty() {
            eprintln!("{name}: skipped (no damaging move)");
            continue;
        }
        let (s, _) = sim::load_strategy(&format!("default: {}", moves.join(", ")), game, &p.info).unwrap();
        let config = RunConfig { keep_log: false, ..Default::default() };
        let driver = Driver { game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 21 };
        let cal = game.backend.calibrate(&driver, runs, threads()).unwrap();
        let d = &cal.damage;
        eprintln!(
            "{name}: {} vs {} — {} hits, {} matched, {} mismatched, {} not compared",
            p.info.me.species_name, p.info.trainer_name, d.hits, d.matched, d.mismatched, d.unsupported
        );
        for m in d.mismatches.iter().take(3) {
            eprintln!("    run {} {} {}{}: game {} calculator {:?} ({})", m.run, if m.attacker_is_me { "my" } else { "foe" }, m.move_name, if m.crit { " (crit)" } else { "" }, m.game, m.calculator, m.detail);
        }
        for row in &cal.gate.crit {
            let e = crit.entry(row.stage).or_default();
            e.0 += row.trials;
            e.1 += row.crits;
        }
        assert!(cal.records.iter().all(|r| r.outcome != Outcome::Stalled), "{name}: stalled runs");
        hits += d.hits;
        matched += d.matched;
        mismatched += d.mismatched;
        unsupported += d.unsupported;
    }
    eprintln!("total: {hits} hits, {matched} matched, {mismatched} mismatched, {unsupported} not compared");
    for (stage, (t, n)) in &crit {
        eprintln!("crit stage {stage}: {n} of {t} = {:.2}%", *n as f64 * 100.0 / (*t).max(1) as f64);
    }
    assert_eq!(mismatched, 0);
    assert!(hits > 0);
}

/// 1,000 battles each on a few real battles end in a win or a loss, never a stall. A long run
/// on every core: `cargo test --release -p sim --test gen4 -- --ignored no_stalls`.
#[test]
#[ignore]
fn no_stalls_in_a_thousand_battles() {
    let n = runs(1000);
    for (file, strategy) in [
        ("platinum-rival-burmy.save_state", "Starly: Tackle\nChimchar: Tackle"),
        ("heartgold-bugsy-bayleef.save_state", "Scyther:\n  Reflect\n  Tackle\nKakuna: Razor Leaf\nMetapod: Razor Leaf"),
    ] {
        let Some(state) = fixture(file) else { continue };
        let kind = GameKind::of_state(&state).unwrap();
        let Some(game) = game(kind) else { continue };
        let p = sim::prepare(&game, &state, &Default::default()).unwrap();
        let (s, _) = sim::load_strategy(strategy, &game, &p.info).unwrap();
        let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 99 };
        let runner = Runner { driver: &driver, threads: threads(), stop: StopRule { max_runs: n, until_ci: None, first: 0 } };
        let recs = runner.run(&AtomicBool::new(false), &|_| {});
        let stalled: Vec<_> = recs.iter().filter(|r| r.outcome == Outcome::Stalled).map(|r| (r.run, r.stall_reason.clone())).collect();
        let wins = recs.iter().filter(|r| r.outcome == Outcome::Win).count();
        eprintln!("{file}: {} battles, {wins} wins, {} stalled", recs.len(), stalled.len());
        assert!(stalled.is_empty(), "{file}: stalled runs {stalled:?}");
    }
}

/// Reusing a core between runs (as every worker thread does, and the game's pool of cores across
/// runs) must not change a battle: the same run on a fresh core and on one that played other
/// battles first ends with identical RAM. (Super Shuckie found 9 bytes of HeartGold RAM that
/// depend on what a core ran before a state load.)
#[test]
fn reused_cores_play_like_fresh_ones() {
    for (file, strategy) in [
        ("heartgold-bugsy-bayleef.save_state", "Scyther:\n  Reflect\n  Tackle\nKakuna: Razor Leaf\nMetapod: Razor Leaf"),
        ("platinum-rival-burmy.save_state", "Starly: Tackle\nChimchar: Tackle"),
    ] {
        let Some(state) = fixture(file) else { continue };
        let kind = GameKind::of_state(&state).unwrap();
        let Some(game) = game(kind) else { continue };
        let p = sim::prepare(&game, &state, &Default::default()).unwrap();
        let (s, _) = sim::load_strategy(strategy, &game, &p.info).unwrap();
        let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 77 };
        let ram = |m: &dyn emu::Machine| m.as_any().downcast_ref::<Nds>().unwrap().main_ram().to_vec();
        // A core made for this (the game's machines come from its pool of used ones).
        let mut fresh: Box<dyn emu::Machine> = Box::new(Nds::new(&game.rom, &[]).unwrap());
        let a = driver.run(fresh.as_mut(), 3, None);
        let fresh_ram = ram(fresh.as_ref());
        let mut warm = driver.emulator();
        for i in 0..3 {
            driver.run(warm.as_mut(), i, None);
        }
        let b = driver.run(warm.as_mut(), 3, None);
        let warm_ram = ram(warm.as_ref());
        let differing: Vec<usize> = (0..fresh_ram.len()).filter(|&i| fresh_ram[i] != warm_ram[i]).collect();
        eprintln!("{file}: {} bytes of main RAM differ{}", differing.len(), if differing.is_empty() { String::new() } else { format!(" (first at {:#x})", 0x0200_0000 + differing[0]) });
        assert_eq!((a.outcome, a.turns, a.frames, a.my_hp), (b.outcome, b.turns, b.frames, b.my_hp), "{file}: a reused core played run 3 differently");
        assert!(differing.is_empty(), "{file}: {} bytes of RAM differ after the same run", differing.len());
    }
}

/// The trainer data of the ROM `game` was loaded from.
fn rom_data(game: &Game) -> gen4::RomData {
    let syms = gen4::Syms::load(&game.paths.sym).unwrap();
    gen4::RomData::load(&std::fs::read(&game.paths.rom).unwrap(), &syms).unwrap()
}

/// The battle the fixture set up against the ROM's trainer data: species, levels, items, and the
/// moves where the trainer data lists them (all zero means the game's level-up moves).
fn check_trainer_party(data: &gen4::RomData, info: &sim::backend::BattleInfo, id: u16) -> Result<(), String> {
    let t = data.trainers.iter().find(|t| t.id == id).ok_or(format!("no trainer {id}"))?;
    if info.trainer_id != id {
        return Err(format!("the battle is against trainer {}, not {id}", info.trainer_id));
    }
    if info.foe_party.len() != t.party.len() {
        return Err(format!("trainer {id}: {} Pokémon in battle, {} in the ROM", info.foe_party.len(), t.party.len()));
    }
    for (k, (got, want)) in info.foe_party.iter().zip(&t.party).enumerate() {
        let moves_ok = want.moves == [0; 4] || got.moves == want.moves;
        if got.species != want.species || got.level != want.level || got.item != want.item || !moves_ok {
            return Err(format!(
                "trainer {id} #{}: battle has {} L{} item {} {:?}, the ROM {} L{} item {} {:?}",
                k + 1,
                got.species,
                got.level,
                got.item,
                got.moves,
                want.species,
                want.level,
                want.item,
                want.moves
            ));
        }
    }
    Ok(())
}

/// The Generation 4 ROMs this PC has: your v6 builds and the original cartridges.
fn ds_roms() -> Vec<(&'static sim::game::KnownRom, Game)> {
    sim::game::KNOWN_ROMS
        .iter()
        .filter(|k| k.game.is_nds())
        .filter_map(|k| {
            let paths = GamePaths::for_known(k);
            if !paths.rom.exists() {
                eprintln!("skipping: {} is not on this PC", paths.rom.display());
                return None;
            }
            Some((k, Game::load(&paths).unwrap()))
        })
        .collect()
}

/// Fixtures without your states, on every Generation 4 ROM: a new game (and for your v6 builds
/// your battery save, `*-replay.sav` copied into `tests/fixtures/gen4`); a party built to order
/// and a trainer battle the game sets up itself. The trainer's party must be the ROM's, ours the
/// spec (with the stats the game's formula gives), the badges set, and the battles must run to the
/// end with the calculator matching every hit.
#[test]
fn fixtures_from_new_games_and_saves() {
    use sim::backend::FixtureSpec;
    for (k, game) in ds_roms() {
        let (sav, mons, trainer, strategy) = match k.game {
            GameKind::Platinum => (
                "platinum-replay.sav",
                vec!["Empoleon:40:Surf,Drill Peck,Metal Claw,Brine:Mystic Water", "Staravia:30:Wing Attack,Quick Attack::50:par"],
                246u16,
                "Geodude: Surf\nOnix: Surf\nCranidos: Surf",
            ),
            _ => ("heartgold-replay.sav", vec!["Quilava:20:Ember,Quick Attack,Smokescreen,Flame Wheel"], 20, "Pidgey: Flame Wheel\nPidgeotto: Flame Wheel"),
        };
        let label = format!("{} {}", k.game.title(), k.version);
        let data = rom_data(&game);
        let mut bases = vec![("new game", game.backend.new_game(MachineKind::Nds).unwrap())];
        if k.version == "v6"
            && let Some(s) = fixture(sav)
        {
            bases.push(("battery save", game.backend.continue_save(&s).unwrap()));
        }
        for (what, base) in bases {
            let spec = FixtureSpec { mons: mons.iter().map(|s| s.to_string()).collect(), trainer: Some(trainer.to_string()), badges: true, badge_count: None };
            let state = game.backend.fixture(&base, &spec).unwrap();
            // The state alone leads back to this ROM (the two Platinums share a game code).
            let resolved = GamePaths::resolve(None, None, None, None, Some(&state)).unwrap();
            assert_eq!(resolved.rom, game.paths.rom, "{label} {what}: the state resolves to another ROM");
            let p = sim::prepare(&game, &state, &Default::default()).unwrap();
            check_trainer_party(&data, &p.info, trainer).unwrap_or_else(|e| panic!("{label} {what}: {e}"));
            // Our lead as specified, with the formula's stats (31 IVs, no EVs, Hardy).
            let lead = gen4::fixture::MonSpec::parse(mons[0], &data).unwrap();
            let info = data.species_info(lead.species, 0).unwrap();
            let s = gen4::mon::calc_stats(info.stats, [31; 6], [0; 6], lead.level, 0, false);
            let me = &p.info.me;
            assert_eq!((me.species, me.level, me.item, me.moves), (lead.species, lead.level, lead.item, lead.moves), "{label} {what}");
            assert_eq!((me.max_hp, me.stats), (s[0], [s[1], s[2], s[3], s[4], s[5]]), "{label} {what}");
            assert_eq!(p.info.my_party_size as usize, mons.len(), "{label} {what}");
            assert!(p.info.badges.starts_with('8'), "{label} {what}: badges {}", p.info.badges);
            let (strat, _) = sim::load_strategy(strategy, &game, &p.info).unwrap();
            let driver = Driver { game: &game, strategy: &strat, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
            let cal = game.backend.calibrate(&driver, runs(8), 2).unwrap();
            let wins = cal.records.iter().filter(|r| r.outcome == Outcome::Win).count();
            eprintln!(
                "{label} {what}: trainer {trainer} after {} frames of opening; {wins}/{} won; calculator {}/{} hits",
                p.opening_frames,
                cal.records.len(),
                cal.damage.matched,
                cal.damage.hits
            );
            assert!(cal.records.iter().all(|r| r.outcome != Outcome::Stalled), "{label} {what}: a battle stalled");
            assert!(cal.damage.hits > 0 && cal.damage.mismatched == 0, "{label} {what}: {:?}", cal.damage.mismatches);
        }
    }
}

/// A lost battle's inputs play on past the player's knockout until the game's verdict, by which
/// the player's picture has slid off, and still reproduce the battle.
#[test]
fn loss_inputs_reach_the_faint_slide() {
    use sim::backend::FixtureSpec;
    for kind in [GameKind::Platinum, GameKind::HeartGold] {
        let Some(game) = game(kind) else { continue };
        let trainer = if kind == GameKind::Platinum { 246u16 } else { 20 };
        let spec = FixtureSpec { mons: vec!["Magikarp:5:Splash::1".into()], trainer: Some(trainer.to_string()), badges: true, badge_count: None };
        let state = game.backend.fixture(&game.backend.new_game(MachineKind::Nds).unwrap(), &spec).unwrap();
        let p = sim::prepare(&game, &state, &Default::default()).unwrap();
        let (strat, _) = sim::load_strategy("default: Splash", &game, &p.info).unwrap();
        let config = RunConfig { keep_inputs: true, ..Default::default() };
        let driver = Driver { game: &game, strategy: &strat, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 3 };
        let mut emu = driver.emulator();
        let rec = driver.run(emu.as_mut(), 0, None);
        assert_eq!(rec.outcome, Outcome::Loss, "{kind:?}");
        let inputs = rec.inputs.unwrap();
        assert!(inputs.len() as u64 > rec.frames + 20, "{kind:?}: the inputs were not padded");
        let start = driver.start_state(emu.as_mut(), 0);
        let mut fresh = game.machine(p.machine).unwrap();
        game.backend.load_state(fresh.as_mut(), &start).unwrap();
        for &b in &inputs {
            fresh.run_frame(emu::Buttons(b));
        }
        assert_eq!(game.backend.frame(fresh.as_ref()).ended, Some(Outcome::Loss), "{kind:?}: the replay ends before the verdict");
    }
}

/// Finding the battles in a replay reads the trainer straight from each keyframe's bytes, without
/// loading it: that must say what the machine with the state loaded says, in the overworld, as the
/// battle starts and once it runs.
#[test]
fn battle_read_from_a_state_matches_the_loaded_state() {
    use sim::backend::FixtureSpec;
    for kind in [GameKind::Platinum, GameKind::HeartGold] {
        let Some(game) = game(kind) else { continue };
        let trainer = if kind == GameKind::Platinum { 246u16 } else { 20 };
        let base = game.backend.new_game(MachineKind::Nds).unwrap();
        let spec = FixtureSpec { mons: vec!["Magikarp:5:Splash::1".into()], trainer: Some(trainer.to_string()), badges: true, badge_count: None };
        let start = game.backend.fixture(&base, &spec).unwrap();
        let mut m = game.machine(MachineKind::Nds).unwrap();
        let mut seen = Vec::new();
        for state in [&base, &start] {
            game.backend.load_state(m.as_mut(), state).unwrap();
            for f in 0..900 {
                if f % 30 == 0 {
                    let saved = m.save_state();
                    let loaded = (game.backend.battle_trainer(m.as_ref()), game.backend.in_battle(m.as_ref()));
                    assert_eq!(game.backend.battle_in_state(&saved), Some(loaded), "{kind:?}, frame {f}");
                    seen.push(loaded);
                }
                m.run_frame(if f % 4 < 2 { emu::Buttons::B } else { emu::Buttons::NONE });
            }
        }
        assert!(seen.contains(&(None, false)), "{kind:?}: never out of battle");
        assert!(seen.contains(&(Some(trainer), true)), "{kind:?}: never in the battle: {seen:?}");
    }
}

/// Every single-battle trainer in every Generation 4 ROM, set up by `fixture` on a new game: the
/// battle must start and its party be the ROM's. All threads; for a long run.
#[test]
#[ignore]
fn fixture_reaches_every_trainer() {
    use rayon::prelude::*;
    use sim::backend::FixtureSpec;
    for (k, game) in ds_roms() {
        let data = rom_data(&game);
        let base = game.backend.new_game(MachineKind::Nds).unwrap();
        let ids: Vec<u16> = data.trainers.iter().filter(|t| !t.double && !t.party.is_empty()).map(|t| t.id).collect();
        let t0 = std::time::Instant::now();
        let failures: Vec<String> = ids
            .par_iter()
            .filter_map(|&id| {
                let spec = FixtureSpec { mons: vec!["Garchomp:100:Earthquake,Dragon Claw".into()], trainer: Some(id.to_string()), badges: false, badge_count: None };
                let result = game
                    .backend
                    .fixture(&base, &spec)
                    .map_err(|e| format!("{e:#}"))
                    .and_then(|state| sim::prepare(&game, &state, &Default::default()).map_err(|e| format!("{e:#}")))
                    .and_then(|p| check_trainer_party(&data, &p.info, id));
                result.err().map(|e| format!("trainer {id}: {e}"))
            })
            .collect();
        eprintln!("{} {}: {} trainers in {:.0} s, {} failed", k.game.title(), k.version, ids.len(), t0.elapsed().as_secs_f64(), failures.len());
        for f in failures.iter().take(30) {
            eprintln!("  {f}");
        }
        assert!(failures.is_empty());
    }
}

/// Party members left out (`MonConfig::benched`) on a state made from a replay at the start of a
/// battle: their HP is 0 in every copy of the party the battle reads, the lead stays the lead.
#[test]
fn platinum_party_members_can_be_left_out() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(state) = fixture("platinum-roark-start.save_state") else { return };
    let p0 = sim::prepare(&game, &state, &Default::default()).unwrap();
    let lead = sim::backend::lead_slot(&p0.party).expect("a lead");
    let others: Vec<u8> = (0..p0.party.len()).filter(|&i| i != lead && p0.party[i].can_fight()).map(|i| i as u8).collect();
    assert!(!others.is_empty(), "the fixture's party: {:?}", p0.party);
    let cfg = sim::edit::MonConfig { benched: others.clone(), ..p0.lead.clone().unwrap() };
    let p = sim::prepare(&game, &state, &sim::SetupOptions { mon: Some(cfg), ..Default::default() }).unwrap();
    assert_eq!((p.info.me.species, p.info.me.hp), (p0.info.me.species, p0.info.me.hp));
    assert_eq!(p.party, p0.party, "the party as the state has it");
    let mut m = game.machine(p.machine).unwrap();
    game.backend.load_state(m.as_mut(), &p.snapshot).unwrap();
    let after = game.backend.party(m.as_ref());
    for &s in &others {
        assert_eq!(after[s as usize].hp, 0, "slot {s}: {:?}", after[s as usize]);
    }
    assert_eq!(after[lead].hp, p0.party[lead].hp);
    assert_eq!(p.info.my_party_size as usize, p0.party.len(), "the battle's party still lists them");
}

/// Your Pokémon changed without a new save state (`sim::edit`), on a state made from a replay at
/// the start of a battle: the change goes into the battle's copy of the party before the send-out,
/// so the game builds the battle from it (any ability: Generation 4 stores the ability itself).
/// From the snapshot (after the send-out) the battle data is patched instead.
#[test]
fn platinum_configured_pokemon_reaches_the_battle() {
    let Some(game) = game(GameKind::Platinum) else { return };
    // `battlesim from-replay --trainer 246` on your Torterra run (p-torterra-line-2-12904.replay).
    let Some(state) = fixture("platinum-roark-start.save_state") else { return };
    let p0 = sim::prepare(&game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    assert_eq!((lead.species, lead.moves), (p0.info.me.species, p0.info.me.moves));
    assert_eq!(game.backend.calc_stats(&lead), lead.stats, "the stat formula reproduces the game's");
    let mut cfg = lead.clone();
    let bite = game.data.find_move("Bite").unwrap();
    cfg.moves[3] = bite.id;
    cfg.pp[3] = bite.pp;
    cfg.ivs[1] = 0;
    cfg.evs[3] = 252;
    cfg.level = lead.level + 2;
    cfg.item = game.data.find_item("Choice Scarf").unwrap();
    cfg.ability = game.data.abilities.iter().position(|a| a.eq_ignore_ascii_case("Intimidate")).unwrap() as u16;
    cfg.stats = game.backend.calc_stats(&cfg);
    // Started hurt: a third of the new maximum.
    cfg.hp = Some(cfg.stats[0] / 3);
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };

    let p = sim::prepare(&game, &state, &opts).unwrap();
    assert_eq!(p.mon_note, None, "built by the game from the party");
    assert_eq!(p.info.me.hp, cfg.stats[0] / 3, "HP now");
    assert_eq!((p.info.me.level, p.info.me.moves, p.info.me.max_hp, p.info.me.item), (cfg.level, cfg.moves, cfg.stats[0], cfg.item));
    assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..]);
    sim::load_strategy("default: Bite", &game, &p.info).expect("the new move is usable");

    let p2 = sim::prepare(&game, &p0.snapshot, &opts).unwrap();
    assert!(p2.mon_note.is_some(), "the snapshot's battle data needed patching");
    assert_eq!((p2.info.me.level, p2.info.me.moves, p2.info.me.max_hp, p2.info.me.item, p2.info.me.stats), (cfg.level, cfg.moves, cfg.stats[0], cfg.item, p.info.me.stats));
    assert_eq!(p2.info.me.hp, cfg.stats[0] / 3, "HP now, patched");
}

/// Your Pokémon swapped for another species on a state made from a replay at the start of a
/// battle: every copy of the party (the save's and the battle's) holds the new species before the
/// send-out, so the game builds the battle from it. After the send-out the swap is refused.
#[test]
fn platinum_swapped_species_reaches_the_battle() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(state) = fixture("platinum-roark-start.save_state") else { return };
    let p0 = sim::prepare(&game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    let new = game.data.find_species("DUSKULL").unwrap();
    let mut cfg = lead.clone();
    cfg.species = new;
    cfg.form = 0;
    cfg.ability = game.backend.species_abilities(new)[0];
    cfg.exp = game.backend.exp_range(new, 0, cfg.level).map(|(lo, _)| lo);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.hp = Some(cfg.stats[0]);
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };
    let p = sim::prepare(&game, &state, &opts).unwrap();
    assert_eq!(p.info.me.species, new);
    assert_eq!((p.info.me.level, p.info.me.moves, p.info.me.max_hp, p.info.me.hp), (cfg.level, cfg.moves, cfg.stats[0], cfg.stats[0]));
    assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..]);
    let err = sim::prepare(&game, &p0.snapshot, &opts).err().expect("a state after the send-out cannot swap species");
    assert!(err.to_string().contains("already sent out"), "{err}");
    let (s, _) = sim::load_strategy("default: best", &game, &p.info).unwrap();
    let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 5 };
    let r = driver.run(driver.emulator().as_mut(), 0, None);
    assert!(matches!(r.outcome, Outcome::Win | Outcome::Loss), "{:?}", r.stall_reason);
}

/// Picnicker Diana's lone Bidoof, with your battler given `moves` with `pp` and the Attack and
/// Defense given, at the top of turn 1; it always moves first. Then one battle.
fn diana_with(game: &Game, moves: [&str; 4], pp: [u8; 4], attack: u16, defense: u16) -> Option<sim::RunRecord> {
    let state = fixture("platinum-picnicker-diana.save_state")?;
    let p = sim::prepare(game, &state, &Default::default()).unwrap();
    let syms = gen4::Syms::load(&game.paths.sym).unwrap();
    let a = gen4::Addrs::resolve(&syms, gen4::Version::Platinum).unwrap();
    let mut m = game.machine(MachineKind::Nds).unwrap();
    m.restore(&p.snapshot);
    let n = m.as_any_mut().downcast_mut::<Nds>().unwrap();
    let ptrs = gen4::state::battle_ptrs(n, &a).unwrap();
    let mon = ptrs.ctx + gen4::addrs::CTX_BATTLE_MONS;
    for (k, name) in moves.iter().enumerate() {
        let id = if name.is_empty() { 0 } else { game.data.find_move(name).unwrap().id };
        n.write_u16(mon + 0x0C + 2 * k as u32, id);
        n.write_u8(mon + 0x2C + k as u32, pp[k]);
    }
    n.write_u16(mon + 0x02, attack);
    n.write_u16(mon + 0x04, defense);
    n.write_u16(mon + 0x06, 999); // Speed
    let info = game.backend.battle_info(m.as_ref());
    let snapshot = m.save_state();
    let (s, _) = sim::load_strategy(&format!("default: {}", moves[0]), game, &info).unwrap();
    let driver = Driver { game, strategy: &s, snapshot: &snapshot, machine: MachineKind::Nds, config: RunConfig::default(), master_seed: 11 };
    Some(driver.run(driver.emulator().as_mut(), 0, None))
}

/// With no PP at all the game uses Struggle from turn 1 (and wins with it here); with only Splash
/// left to use, the battle is lost out of attacks, before Struggle.
#[test]
fn platinum_out_of_moves_is_reported() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(r) = diana_with(&game, ["THUNDER", "", "", ""], [0; 4], 999, 999) else { return };
    assert_eq!((r.outcome, r.out_of_attacks, r.struggled), (Outcome::Win, Some(1), Some(1)));
    assert_eq!(r.log[0].my_move, game.data.find_move("STRUGGLE").unwrap().id, "the log shows the move the game used");
    let Some(r) = diana_with(&game, ["TACKLE", "SPLASH", "", ""], [0, 40, 0, 0], 1, 1) else { return };
    assert_eq!((r.outcome, r.out_of_attacks, r.struggled), (Outcome::Loss, Some(1), None));
    assert!(r.lost_out_of_attacks());
}

/// A new nature on a state made from a replay at the start of a battle: the party gets a
/// personality with that nature and the battle's stats follow it, built by the game or patched
/// into a state saved after the send-out.
#[test]
fn platinum_nature_reaches_the_battle() {
    let Some(game) = game(GameKind::Platinum) else { return };
    let Some(state) = fixture("platinum-roark-start.save_state") else { return };
    let p0 = sim::prepare(&game, &state, &Default::default()).unwrap();
    let lead = p0.lead.clone().expect("the lead's settings");
    let old = lead.nature.expect("a Gen 4 lead has a nature");
    let new = if old == 3 { 15 } else { 3 };
    let (up, down) = sim::edit::nature_effect(new).unwrap();
    let mut cfg = lead.clone();
    cfg.nature = Some(new);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.hp = Some(cfg.stats[0]);
    let mut neutral = cfg.clone();
    neutral.nature = Some(0);
    let neutral = game.backend.calc_stats(&neutral);
    assert!(cfg.stats[1 + up] > neutral[1 + up] && cfg.stats[1 + down] < neutral[1 + down], "{:?} vs neutral {:?}", cfg.stats, neutral);
    let opts = sim::SetupOptions { mon: Some(cfg.clone()), ..Default::default() };

    let p = sim::prepare(&game, &state, &opts).unwrap();
    assert_eq!(p.info.me.stats.as_slice(), &cfg.stats[1..], "the battle's stats follow the new nature");
    let mut m = game.machine(p.machine).unwrap();
    m.restore(&p.snapshot);
    let after = game.backend.lead_config(m.as_ref()).unwrap();
    assert_eq!(after.nature, Some(new), "the party holds the new nature");

    let p2 = sim::prepare(&game, &p0.snapshot, &opts).unwrap();
    assert_eq!(p2.info.me.stats.as_slice(), &cfg.stats[1..], "patched with the new nature");
}
