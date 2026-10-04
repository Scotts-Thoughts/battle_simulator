//! Development check on a real ROM: `explore ROM SYMS [TRAINER]`. Loads the tables, plays a new
//! game to the overworld, builds a party, starts a trainer battle and reads the battle at the
//! first menu.
use emu::Buttons;
use emu::gba::{Gba, GbaMem};
use gen3::fixture::{FixtureBuilder, MonSpec};
use gen3::{Addrs, BattleState, RomData, Syms};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = emu::read_file(&args[1])?;
    let syms = Syms::load(&args[2])?;
    let emerald = &rom[0xAC..0xAF] == b"BPE";
    let t = std::time::Instant::now();
    let data = RomData::load(&rom, &syms)?;
    let addrs = Addrs::resolve(&syms, &rom, emerald)?;
    println!(
        "tables in {:?}: {} moves, {} species, {} items, {} trainers, {} type-chart rows (foresight at {}), crit chances {:?}, flail {:?}, weights {:?}",
        t.elapsed(),
        data.moves.len(),
        data.species_names.len(),
        data.items.len(),
        data.trainers.len(),
        data.matchups.len(),
        data.foresight_index,
        data.crit_chances,
        data.flail_table,
        data.weight_table
    );
    println!("script commands: typecalc {} adjustnormaldamage {} yesnoboxlearnmove {}", addrs.cmd_typecalc, addrs.cmd_adjustnormaldamage, addrs.cmd_yesnoboxlearnmove);
    for name in ["ROXANNE", "BROCK", "WALLACE", "LANCE"] {
        for tr in data.find_trainers(name).iter().take(2) {
            println!(
                "{} #{} {} {}: {}",
                data.trainer_class_name(tr.class),
                tr.id,
                tr.name,
                if tr.double { "(double)" } else { "" },
                tr.party.iter().map(|m| format!("{} L{} {:?}", data.species_name(m.species), m.level, m.moves.map(|x| data.move_name(x).to_string()))).collect::<Vec<_>>().join(", ")
            );
        }
    }

    let mut gba = Gba::new(&rom)?;
    let t = std::time::Instant::now();
    let mut fb = FixtureBuilder { gba: &mut gba, addrs: &addrs, rom: &data, syms: &syms, verbose: true };
    fb.new_game(30_000)?;
    println!("new game reached the overworld in {:?} ({} frames)", t.elapsed(), fb.gba.frames());
    let specs = [MonSpec::parse("Swampert:50:Surf,Earthquake,Ice Beam,Protect:Leftovers", &data)?];
    fb.set_party(&specs)?;
    {
        let raw = fb.gba.read_bytes(addrs.gPlayerParty, 100);
        let m = gen3::mon::Mon::read(&raw, addrs.mon_codec);
        println!("codec {:?}", addrs.mon_codec);
        println!("party[0] after write: species {} ({}) checksum_ok {} personality {:08x} ot {:08x} moves {:?} ivs {:?} exp {} raw {:02x?}", m.species, data.species_name(m.species), m.checksum_ok, m.personality, m.ot_id, m.moves, m.ivs, m.experience, &raw[..40]);
    }
    fb.set_badges(0xff)?;
    let trainer = args.get(3).map(|s| s.as_str()).unwrap_or(if emerald { "ROXANNE" } else { "BROCK" });
    let tr = data.find_trainers(trainer)[0].id;
    fb.start_trainer_battle(tr)?;
    let a = &addrs;
    let mut last_cb = 0;
    for f in 0..5000u32 {
        let cb = gba.read_u32(a.gMain + 4);
        if cb != last_cb {
            println!("frame {f}: callback2 {}", syms.name_at(cb).unwrap_or("?"));
            last_cb = cb;
        }
        let main = gba.read_u32(a.gBattleMainFunc);
        if main == a.HandleTurnActionSelectionState {
            println!("frame {f}: HandleTurnActionSelectionState");
            break;
        }
        gba.run_frame(if f % 4 < 2 { Buttons::B } else { Buttons::NONE });
    }
    for f in 0..600u32 {
        let s = gen3::screen::read(&gba.view(), a);
        if !matches!(s, gen3::screen::Screen::Other) {
            println!("frame +{f}: {s:?}");
            break;
        }
        gba.run_frame(Buttons::NONE);
    }
    {
        let raw = gba.read_bytes(addrs.gPlayerParty, 100);
        let m = gen3::mon::Mon::read(&raw, addrs.mon_codec);
        println!("party[0] in battle: species {} checksum_ok {} personality {:08x} ot {:08x} moves {:?} raw {:02x?}", m.species, m.checksum_ok, m.personality, m.ot_id, m.moves, &raw[..40]);
        println!("battle mon 0 raw {:02x?}", gba.read_bytes(addrs.gBattleMons, 0x58));
        println!("party indexes {:?} party count {}", gba.read_bytes(addrs.gBattlerPartyIndexes, 8), gba.read_u8(addrs.gPlayerPartyCount));
    }
    let st = BattleState::read(&gba.view(), a);
    let show = |b: &gen3::state::Battler| {
        format!(
            "{} L{} HP {}/{} stats {:?} stages {:?} ability {} types {:?} item {} moves {:?} ivs {:?}",
            data.species_name(b.mon.species),
            b.mon.level,
            b.mon.hp,
            b.mon.max_hp,
            b.mon.stats,
            b.mon.stat_stages,
            data.ability_name(b.mon.ability),
            b.mon.types,
            data.item_name(b.mon.item),
            b.mon.moves.map(|m| data.move_name(m).to_string()),
            b.mon.ivs
        )
    };
    println!("me:  {}", show(&st.me));
    println!("foe: {}", show(&st.foe));
    println!(
        "badges {:08b}, battle type {:#x}, trainer {}, foe party {:?}, turn counter {}",
        st.badges,
        st.battle_type,
        st.trainer_a,
        st.foe_party_species.iter().zip(&st.foe_party_hp).map(|(s, h)| format!("{} {}", data.species_name(*s), h)).collect::<Vec<_>>(),
        gba.read_u8(a.gBattleResults + 0x13)
    );
    for who in [true, false] {
        let atk = gen3::damage::Attack::new(&data, &st, who, emerald);
        let b = if who { &st.me } else { &st.foe };
        for &m in b.mon.moves.iter().filter(|&&m| m != 0) {
            println!("  {} {}: {:?} crit {:?} stage {:?}", if who { "me " } else { "foe" }, data.move_name(m), atk.range(m, false), atk.range(m, true), atk.crit_stage(m));
        }
    }
    std::fs::write(std::env::temp_dir().join(format!("gen3-{}.state", if emerald { "emerald" } else { "firered" })), gba.save_state())?;
    Ok(())
}
