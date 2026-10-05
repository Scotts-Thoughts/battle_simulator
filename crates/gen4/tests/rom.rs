//! The readers against the real ROMs on this PC (skipped when a ROM is missing).

use gen4::nitro::NdsRom;
use gen4::rom::normalize;
use gen4::{RomData, Syms};
use std::path::Path;

const ROMS: &str = "A:/Dropbox/stp-projects/programs/roms";

fn load(rom: &str, syms: &str) -> Option<(Vec<u8>, Syms)> {
    let path = Path::new(ROMS).join(rom);
    if !path.exists() {
        eprintln!("skipping: {} is not on this PC", path.display());
        return None;
    }
    let syms = Syms::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../syms").join(syms)).unwrap();
    Some((std::fs::read(path).unwrap(), syms))
}

#[test]
fn platinum_tables() {
    let Some((rom, syms)) = load("4-Platinum v6.nds", "platinum-v6.syms") else { return };
    let nds = NdsRom::parse(&rom).unwrap();
    assert_eq!((nds.title().as_str(), nds.game_code().as_str()), ("POKEMON PL", "CPUE"));
    let d = RomData::load(&rom, &syms).unwrap();
    assert_eq!(normalize(d.move_name(33)), normalize("Tackle"));
    assert_eq!(normalize(d.species_name(412)), normalize("Burmy"));
    assert_eq!(normalize(d.species_name(396)), normalize("Starly"));
    assert_eq!(normalize(&d.type_names[13]), "ELECTRIC");
    assert_eq!(normalize(d.ability_name(1)), normalize("Stench"));
    // Your build's Link Cable takes the unused item 113; Adamant Orb stays 135.
    assert_eq!(normalize(d.item_name(113)), normalize("Link Cable"));
    assert_eq!(normalize(d.item_name(135)), normalize("Adamant Orb"));
    assert_eq!(d.find_item("ADAMANT ORB").map(|i| i.hold_effect), d.items.get(135).map(|i| i.hold_effect));
    let roark = &d.trainers[246];
    assert_eq!(normalize(d.trainer_class_name(roark.class)), normalize("Leader"));
    assert_eq!(normalize(&roark.name), "ROARK");
    let party: Vec<(&str, u8)> = roark.party.iter().map(|m| (d.species_name(m.species), m.level)).collect();
    eprintln!("Roark: {party:?}");
    assert_eq!(party.last().map(|p| normalize(p.0)), Some("CRANIDOS".to_string()));
    assert_eq!(d.crit_rates, vec![16, 8, 4, 3, 2]);
    assert_eq!(d.stat_stage_ratios[6], (10, 10));
    assert_eq!(d.matchups.iter().filter(|m| m.attacker == 0xFE).count(), 1);
    assert_eq!(d.exp_at_level(0, 100), 1_000_000);
}

#[test]
fn heartgold_tables() {
    let Some((rom, syms)) = load("4-HeartGold v6.nds", "heartgold-v6.syms") else { return };
    let d = RomData::load(&rom, &syms).unwrap();
    assert_eq!(normalize(d.move_name(33)), normalize("Tackle"));
    assert_eq!(normalize(d.species_name(152)), normalize("Chikorita"));
    let falkner = d.find_trainers("FALKNER");
    eprintln!("Falkner: {:?}", falkner.iter().map(|t| (t.id, &t.party)).collect::<Vec<_>>());
    assert!(!falkner.is_empty());
    assert_eq!(d.crit_rates, vec![16, 8, 4, 3, 2]);
}

/// `mon::calc_stats` against every Pokémon the game built: the trainers' parties in all the
/// Generation 4 battle states under `tests/fixtures/gen4`, so base stats, forms, natures and the
/// formula are all checked at once. Your own Pokémon are listed, not checked: the game recomputes
/// stats only on level-ups (and a few other events), so EVs gained since show up as differences.
#[test]
fn party_stats_match_the_game() {
    use emu::nds::{NdsRamCopy, main_ram_of, state_info};
    use gen4::mon::{calc_stats, nature_of};
    use gen4::{Addrs, Version, state};

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gen4");
    let mut files = Vec::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "save_state") {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut games = std::collections::HashMap::new();
    let (mut checked, mut states) = (0usize, 0usize);
    let (mut wrong, mut stale) = (Vec::new(), Vec::new());
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let Some(info) = state_info(&bytes) else { continue };
        let Some(version) = Version::of_code(&info.code) else { continue };
        let (rom, syms) = match version {
            Version::Platinum => ("4-Platinum v6.nds", "platinum-v6.syms"),
            _ => ("4-HeartGold v6.nds", "heartgold-v6.syms"),
        };
        let entry = games.entry(info.code.clone()).or_insert_with(|| {
            load(rom, syms).map(|(r, s)| {
                let a = Addrs::resolve(&s, version).unwrap();
                (RomData::load(&r, &s).unwrap(), a)
            })
        });
        let Some((d, a)) = entry.as_ref() else { continue };
        let mem = NdsRamCopy(main_ram_of(&bytes).unwrap().to_vec());
        let Some(dto) = state::battle_setup(&mem, a) else { continue };
        let enemy = state::setup_party(&mem, a, dto, 1);
        let mine = state::player_party(&mem, a);
        states += 1;
        for (m, own) in enemy.iter().map(|m| (m, false)).chain(mine.iter().map(|m| (m, true))).filter(|(m, _)| m.species != 0 && !m.is_egg) {
            let info = d.species_info(m.species, m.form).unwrap();
            let shedinja = d.species_name(m.species) == "SHEDINJA";
            let got = calc_stats(info.stats, m.ivs, m.evs, m.level, nature_of(m.personality), shedinja);
            let want = [m.max_hp, m.stats[0], m.stats[1], m.stats[2], m.stats[3], m.stats[4]];
            let line = format!("{}: {} form {} L{}: computed {got:?}, the game has {want:?}", f.display(), d.species_name(m.species), m.form, m.level);
            match (own, got == want) {
                (false, ok) => {
                    checked += 1;
                    if !ok {
                        wrong.push(line);
                    }
                }
                (true, false) => stale.push(line),
                (true, true) => {}
            }
        }
    }
    eprintln!("{checked} trainers' Pokémon in {states} battle states; {} differ", wrong.len());
    for w in wrong.iter().take(20) {
        eprintln!("  {w}");
    }
    eprintln!("{} of your Pokémon have stats the game has not recomputed yet:", stale.len());
    for w in stale.iter().take(10) {
        eprintln!("  {w}");
    }
    assert!(checked > 0 && wrong.is_empty());
}

