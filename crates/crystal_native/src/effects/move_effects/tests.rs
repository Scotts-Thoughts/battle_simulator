//! Move effects on hand-made battle memory, against the asm worked by hand. They need the ROM
//! (`A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc`) and skip without it.

use crate::consts::*;
use crate::{Battle, Engine, Event};

const ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";
const SEED: u64 = 0x5eed_1234;

fn engine() -> Option<Engine> {
    let rom = std::fs::read(ROM).ok()?;
    let syms = concat!(env!("CARGO_MANIFEST_DIR"), "/../../syms/crystal-v2.2.1.sym");
    let syms = crystal::Symbols::load(syms).expect("the .sym file");
    let mut e = Engine::new(&rom, &syms).expect("the engine");
    fix_command_table(&mut e);
    Some(e)
}

/// `Engine::build_command_table` names each handler in the bank of `BattleCommandPointers`
/// (`$0f` in this build), but `DoMove` jumps to them in its own bank (`$0d`), so every name
/// comes out wrong. Until that is fixed in `effects/mod.rs`, name them here as `DoMove` sees
/// them (a no-op once it is fixed).
fn fix_command_table(e: &mut Engine) {
    let table = e.romsym.BattleCommandPointers;
    let bank = e.syms.require("DoMove").expect("DoMove").bank;
    for id in 1..e.command_names.len() {
        if e.command_names[id].is_empty() {
            continue;
        }
        let ptr = e.rom_word(table.bank, table.addr + 2 * (id as u16 - 1));
        let name = e.syms.name_at(bank, ptr).unwrap_or("?").to_string();
        e.commands[id] = crate::effects::handler(&name);
        e.command_names[id] = name;
    }
}

fn battle(e: &Engine) -> Battle<'_> {
    let wram = vec![0u8; 0x2000];
    let hram = vec![0u8; 0x7f];
    let mut b = Battle::new(e, &wram, &hram, SEED);
    b.log_random();
    b
}

/// The values `Random` will return, in order, from [`SEED`].
fn rolls(n: usize) -> Vec<(u8, u8)> {
    let mut s = SEED;
    (0..n).map(|_| emu::parity_draw(&mut s)).collect()
}

/// A move in the user's move struct, as `UpdateMoveData` leaves it.
fn use_move(b: &mut Battle, mv: u8) {
    let at = b.var_addr(BATTLE_VARS_MOVE);
    b.w(at, mv);
    b.update_move_data();
}

macro_rules! need_rom {
    () => {
        match engine() {
            Some(e) => e,
            None => {
                eprintln!("skipped: no ROM at {ROM}");
                return;
            }
        }
    };
}

#[test]
fn hidden_power_from_max_dvs_is_dark_70() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    use_move(&mut b, HIDDEN_POWER);
    b.w(r.wBattleMonDVs, 0xff);
    b.w(r.wBattleMonDVs + 1, 0xff);
    b.hidden_power_damage();
    assert_eq!(b.var(BATTLE_VARS_MOVE_TYPE), DARK);
    assert_eq!(b.regs.d, 70);
    // Attack 10 (bit 3 set) / Defense 2 / Speed 7 / Special 8: top bits 1001 = 9,
    // (45 + 0) / 2 + 31 = 53; type (2 | 2 << 2) + 1 = 11, + 1 past Bird, + 10 past the unused
    // types: 22.
    b.w(r.wBattleMonDVs, 0xa2);
    b.w(r.wBattleMonDVs + 1, 0x78);
    b.hidden_power_damage();
    assert_eq!(b.regs.d, 53);
    assert_eq!(b.var(BATTLE_VARS_MOVE_TYPE), 22);
}

#[test]
fn triple_kick_multiplies_and_caps() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.w16(r.wCurDamage, 100);
    b.w(r.wBattleAnimParam, 2);
    b.battle_command_triple_kick();
    assert_eq!(b.r16(r.wCurDamage), 300);
    b.w16(r.wCurDamage, 40000);
    b.w(r.wBattleAnimParam, 1);
    b.battle_command_triple_kick();
    assert_eq!(b.r16(r.wCurDamage), 0xffff);
}

#[test]
fn fury_cutter_and_rollout_double() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    // Third hit in a row: x4.
    b.w(r.wPlayerFuryCutterCount, 2);
    b.w16(r.wCurDamage, 10);
    b.battle_command_fury_cutter();
    assert_eq!(b.r(r.wPlayerFuryCutterCount), 3);
    assert_eq!(b.r16(r.wCurDamage), 40);
    // Capped at x16 from the fifth on.
    b.w(r.wPlayerFuryCutterCount, 9);
    b.w16(r.wCurDamage, 10);
    b.battle_command_fury_cutter();
    assert_eq!(b.r16(r.wCurDamage), 160);
    // A miss resets the count.
    b.w(r.wAttackMissed, 1);
    b.battle_command_fury_cutter();
    assert_eq!(b.r(r.wPlayerFuryCutterCount), 0);
    b.w(r.wAttackMissed, 0);

    // Rollout: first turn x1 and the flag set; after Defense Curl x2.
    use_move(&mut b, ROLLOUT);
    b.w16(r.wCurDamage, 10);
    b.battle_command_rollout_power();
    assert_eq!(b.r16(r.wCurDamage), 10);
    assert_eq!(b.r(r.wPlayerRolloutCount), 1);
    assert_eq!(b.r(r.wSomeoneIsRampaging), 1);
    assert!(b.bit(r.wPlayerSubStatus1, SUBSTATUS_ROLLOUT));
    b.set(r.wPlayerSubStatus2, SUBSTATUS_CURLED);
    b.w16(r.wCurDamage, 10);
    b.battle_command_rollout_power();
    assert_eq!(b.r16(r.wCurDamage), 40);
    // The fifth turn ends it (x16, x32 curled).
    b.w(r.wPlayerRolloutCount, 4);
    b.w16(r.wCurDamage, 10);
    b.battle_command_rollout_power();
    assert_eq!(b.r16(r.wCurDamage), 320);
    assert!(!b.bit(r.wPlayerSubStatus1, SUBSTATUS_ROLLOUT));
}

#[test]
fn pay_day_carries_through_three_bytes() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    let money = e.move_effects.wPayDayMoney.addr;
    b.set_enemy_turn();
    b.w(r.wEnemyMonLevel, 50);
    b.w(money, 0x01);
    b.w(money + 1, 0xff);
    b.w(money + 2, 0xf0);
    b.battle_command_pay_day();
    assert_eq!([b.r(money), b.r(money + 1), b.r(money + 2)], [0x02, 0x00, 0x54]);
}

#[test]
fn pain_split_averages_and_caps_at_max() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    use_move(&mut b, PAIN_SPLIT);
    b.w16(r.wBattleMonHP, 10);
    b.w16(r.wBattleMonMaxHP, 100);
    b.w16(r.wEnemyMonHP, 291);
    b.w16(r.wEnemyMonMaxHP, 300);
    b.battle_command_pain_split();
    assert!(b.stopped().is_none());
    // (10 + 291) / 2 = 150: the player is capped at its 100.
    assert_eq!(b.r16(r.wBattleMonHP), 100);
    assert_eq!(b.r16(r.wEnemyMonHP), 150);
    assert_eq!(b.r16(r.wCurDamage), 0);
    assert!(b.events.contains(&Event::Heal { on_player: true, hp_after: 100 }));
    assert!(b.events.iter().any(|ev| matches!(ev, Event::Damage { on_player: false, amount: 141, hp_after: 150, .. })));
}

#[test]
fn substitute_takes_a_quarter() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_enemy_turn();
    use_move(&mut b, SUBSTITUTE);
    b.w16(r.wEnemyMonMaxHP, 101);
    b.w16(r.wEnemyMonHP, 26);
    b.w(r.wEnemyWrapCount, 3);
    b.battle_command_substitute();
    assert_eq!(b.r(r.wEnemySubstituteHP), 25);
    assert_eq!(b.r16(r.wEnemyMonHP), 1);
    assert!(b.bit(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE));
    assert_eq!(b.r(r.wEnemyWrapCount), 0);
    // Too weak: the substitute's HP is still written, the HP is not.
    b.res(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE);
    b.w16(r.wEnemyMonHP, 25);
    b.w(r.wEnemySubstituteHP, 0);
    b.battle_command_substitute();
    assert_eq!(b.r(r.wEnemySubstituteHP), 25);
    assert_eq!(b.r16(r.wEnemyMonHP), 25);
    assert!(!b.bit(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE));
}

#[test]
fn disable_rolls_until_nonzero() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    use_move(&mut b, DISABLE);
    b.w(r.wEnemyMonMoves, TACKLE);
    b.w(r.wEnemyMonMoves + 1, EMBER);
    b.w(r.wEnemyMonPP + 1, 10);
    b.w(r.wLastEnemyCounterMove, EMBER);
    b.battle_command_disable();
    assert!(b.stopped().is_none());
    let n = rolls(32).iter().take_while(|(a, _)| a & 7 == 0).count() + 1;
    let a = rolls(n)[n - 1].0 & 7;
    assert_eq!(b.random_calls as usize, n);
    assert_eq!(b.r(r.wEnemyDisableCount), (2 << 4) + a + 1);
    assert_eq!(b.r(r.wEnemyDisabledMove), EMBER);
    assert!(b.random_log.as_ref().unwrap().iter().all(|f| *f == "BattleCommand_Disable"));
}

#[test]
fn spite_takes_2_to_5_pp_from_battle_and_party() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    b.w(r.wBattleMode, 2);
    use_move(&mut b, SPITE);
    b.w(r.wEnemyMonMoves + 2, EMBER);
    b.w(r.wEnemyMonPP + 2, 0x40 | 3);
    b.w(r.wLastEnemyCounterMove, EMBER);
    b.battle_command_spite();
    assert!(b.stopped().is_none());
    let want = ((rolls(1)[0].0 & 3) + 2).min(3);
    assert_eq!(b.r(r.wEnemyMonPP + 2), 0x40 | (3 - want));
    assert_eq!(b.r(b.ot_party_attr(MON_PP) + 2), 0x40 | (3 - want));
    assert_eq!(b.r(e.move_effects.wTextDecimalByte.addr), want);
}

#[test]
fn bide_stores_then_unleashes_double() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_enemy_turn();
    use_move(&mut b, BIDE);
    // A script: storeenergy, (x), unleashenergy, (y), endmove; just after storeenergy.
    let id = |n: &str| super::command_id(&b, n).unwrap();
    let (store, unleash) = (id("BattleCommand_StoreEnergy"), id("BattleCommand_UnleashEnergy"));
    let buf = r.wBattleScriptBuffer;
    let script = [store, 0x01, unleash, 0x02, 0xff];
    let load = |b: &mut Battle| {
        for (i, v) in script.into_iter().enumerate() {
            b.w(buf + i as u16, v);
        }
        b.set_script_ptr(buf + 1);
    };
    load(&mut b);
    // Starting: Bide for 2 or 3 turns, the damage taken cleared.
    b.w16(r.wEnemyDamageTaken, 7);
    b.battle_command_unleash_energy();
    assert!(b.bit(r.wEnemySubStatus3, SUBSTATUS_BIDE));
    assert_eq!(b.r(r.wEnemyRolloutCount), (rolls(1)[0].0 & 1) + 2);
    assert_eq!(b.r16(r.wEnemyDamageTaken), 0);
    assert_eq!(b.r(r.wEnemyMoveStructEffect), 0);
    // It ended the script.
    assert_eq!([b.r(buf + 1), b.r(buf + 2), b.r(buf + 3)], [0xff; 3]);
    // The last turn: twice the damage taken, the script on past unleashenergy.
    load(&mut b);
    b.w(r.wEnemyRolloutCount, 1);
    b.w16(r.wEnemyDamageTaken, 0x0123);
    b.w(r.wEnemyCharging, 1);
    b.battle_command_store_energy();
    assert_eq!(b.r16(r.wCurDamage), 0x0246);
    assert_eq!(b.r16(r.wEnemyDamageTaken), 0);
    assert_eq!(b.r(r.wEnemyCharging), 0);
    assert_eq!(b.r(r.wEnemyMoveStructPower), 1);
    assert_eq!(b.r(r.wEnemyMoveStructAnimation), BIDE);
    assert!(!b.bit(r.wEnemySubStatus3, SUBSTATUS_BIDE));
    let ptr = u16::from_le_bytes([b.r(r.wBattleScriptBufferAddress), b.r(r.wBattleScriptBufferAddress + 1)]);
    assert_eq!(ptr, buf + 3);
}

#[test]
fn conversion2_picks_a_type_that_resists() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    use_move(&mut b, CONVERSION2);
    b.w(r.wLastEnemyCounterMove, EMBER);
    b.w(r.wBattleMonType1, NORMAL);
    b.w(r.wBattleMonType2, NORMAL);
    let before = b.r(r.wEnemyMoveStructType);
    b.battle_command_conversion2();
    assert!(b.stopped().is_none(), "{:?}", b.stopped());
    let t = b.r(r.wBattleMonType1);
    assert_eq!(b.r(r.wBattleMonType2), t);
    assert!(matches!(t, FIRE | WATER | ROCK | DRAGON), "type {t}");
    assert!(b.player_turn());
    assert_eq!(b.r(r.wEnemyMoveStructType), before);
    // Each roll was masked to 0-31; the last one was the type.
    let n = b.random_calls as usize;
    assert_eq!(rolls(n)[n - 1].0 & 31, t);
}

#[test]
fn thief_takes_the_enemys_item() {
    let e = need_rom!();
    let mut b = battle(&e);
    let r = &e.ram;
    b.set_player_turn();
    b.w(r.wBattleMode, 2);
    b.w(r.wEnemyMonItem, LEFTOVERS);
    let ot = b.ot_party_attr(MON_ITEM);
    b.w(ot, LEFTOVERS);
    b.battle_command_thief();
    assert_eq!(b.r(r.wBattleMonItem), LEFTOVERS);
    assert_eq!(b.r(b.battle_party_attr(MON_ITEM)), LEFTOVERS);
    assert_eq!(b.r(r.wEnemyMonItem), 0);
    assert_eq!(b.r(ot), 0);
    // Not mail.
    b.w(r.wBattleMonItem, 0);
    b.w(r.wEnemyMonItem, FLOWER_MAIL);
    b.battle_command_thief();
    assert_eq!(b.r(r.wBattleMonItem), 0);
}

#[test]
fn magnitude_from_the_roll() {
    let e = need_rom!();
    let mut b = battle(&e);
    b.set_player_turn();
    use_move(&mut b, MAGNITUDE);
    b.battle_command_get_magnitude();
    let roll = rolls(1)[0].0;
    let (power, n) = [(13, 10, 4), (38, 30, 5), (89, 50, 6), (166, 70, 7), (217, 90, 8), (242, 110, 9), (255, 150, 10)]
        .into_iter()
        .find(|&(c, _, _)| c >= roll)
        .map(|(_, p, n)| (p, n))
        .unwrap();
    assert_eq!(b.regs.d, power);
    assert_eq!(b.r(e.move_effects.wTextDecimalByte.addr), n);
}

#[test]
fn psych_up_fails_on_base_stages() {
    let e = need_rom!();
    let mut b = battle(&e);
    b.set_player_turn();
    for i in 0..NUM_LEVEL_STATS as u16 {
        b.w(e.ram.wEnemyStatLevels + i, BASE_STAT_LEVEL);
    }
    let before: Vec<u8> = (0..NUM_LEVEL_STATS as u16).map(|i| b.r(e.ram.wPlayerStatLevels + i)).collect();
    b.battle_command_psych_up();
    // It fails ("But it failed!"): nothing is copied and the battle goes on.
    assert_eq!(b.stopped(), None);
    let after: Vec<u8> = (0..NUM_LEVEL_STATS as u16).map(|i| b.r(e.ram.wPlayerStatLevels + i)).collect();
    assert_eq!(before, after);
}

#[test]
fn every_routine_is_in_the_command_table() {
    let e = need_rom!();
    for n in [
        "BattleCommand_Splash", "BattleCommand_Metronome", "BattleCommand_SleepTalk", "BattleCommand_BeatUp",
        "BattleCommand_BeatUpFailText", "BattleCommand_TripleKick", "BattleCommand_KickCounter",
        "BattleCommand_CheckFutureSight", "BattleCommand_Present", "BattleCommand_ClearHazards",
    ] {
        let id = e.command_names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in the table"));
        assert!(e.commands[id].is_some(), "{n} has no handler");
    }
}

