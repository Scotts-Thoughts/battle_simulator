//! Tests of `commands2.rs` on blank battle memory, with the v2.2.1 ROM (skipped without it).

use crate::consts::*;
use crate::{Battle, Engine};

const ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";

fn engine() -> Option<Engine> {
    let rom = std::fs::read(ROM).ok()?;
    let syms = crystal::Symbols::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../syms/crystal-v2.2.1.sym")).ok()?;
    Some(Engine::new(&rom, &syms).expect("the engine"))
}

/// A battle on blank memory: both sides at stage 7 in every stat.
fn battle(e: &Engine, seed: u64) -> Battle<'_> {
    let mut b = Battle::new(e, &[0u8; 0x2000], &[0u8; 0x7f], seed);
    let r = &e.ram;
    b.fill(r.wPlayerStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
    b.fill(r.wEnemyStatLevels, NUM_LEVEL_STATS as u16, BASE_STAT_LEVEL);
    b
}

fn script_ptr(b: &Battle) -> u16 {
    let a = b.e.ram.wBattleScriptBufferAddress;
    u16::from_le_bytes([b.r(a), b.r(a + 1)])
}

/// The battle commands of `effect_commands.asm` from `BattleCommand_SleepTarget` on, outside the
/// INCLUDEd move effect files and the routines `commands.rs` has.
const MINE: &[&str] = &[
    "BattleCommand_SleepTarget", "BattleCommand_PoisonTarget", "BattleCommand_Poison", "BattleCommand_DrainTarget",
    "BattleCommand_EatDream", "BattleCommand_BurnTarget", "BattleCommand_FreezeTarget", "BattleCommand_ParalyzeTarget",
    "BattleCommand_AttackUp", "BattleCommand_DefenseUp", "BattleCommand_SpeedUp", "BattleCommand_SpecialAttackUp",
    "BattleCommand_SpecialDefenseUp", "BattleCommand_AccuracyUp", "BattleCommand_EvasionUp", "BattleCommand_AttackUp2",
    "BattleCommand_DefenseUp2", "BattleCommand_SpeedUp2", "BattleCommand_SpecialAttackUp2", "BattleCommand_SpecialDefenseUp2",
    "BattleCommand_AccuracyUp2", "BattleCommand_EvasionUp2", "BattleCommand_StatUp", "BattleCommand_AttackDown",
    "BattleCommand_DefenseDown", "BattleCommand_SpeedDown", "BattleCommand_SpecialAttackDown", "BattleCommand_SpecialDefenseDown",
    "BattleCommand_AccuracyDown", "BattleCommand_EvasionDown", "BattleCommand_AttackDown2", "BattleCommand_DefenseDown2",
    "BattleCommand_SpeedDown2", "BattleCommand_SpecialAttackDown2", "BattleCommand_SpecialDefenseDown2",
    "BattleCommand_AccuracyDown2", "BattleCommand_EvasionDown2", "BattleCommand_StatDown", "BattleCommand_StatUpMessage",
    "BattleCommand_StatDownMessage", "BattleCommand_StatUpFailText", "BattleCommand_StatDownFailText", "BattleCommand_AllStatsUp",
    "BattleCommand_TriStatusChance", "BattleCommand_CheckRampage", "BattleCommand_Rampage", "BattleCommand_ForceSwitch",
    "BattleCommand_EndLoop", "BattleCommand_FakeOut", "BattleCommand_FlinchTarget", "BattleCommand_HeldFlinch",
    "BattleCommand_OHKO", "BattleCommand_CheckCharge", "BattleCommand_Charge", "BattleCommand_Unused3C",
    "BattleCommand_TrapTarget", "BattleCommand_Recoil", "BattleCommand_ConfuseTarget", "BattleCommand_Confuse",
    "BattleCommand_Paralyze", "BattleCommand_RechargeNextTurn", "BattleCommand_DoubleFlyingDamage",
    "BattleCommand_DoubleUndergroundDamage", "BattleCommand_ResetStats", "BattleCommand_Heal", "BattleCommand_Screen",
    "BattleCommand_ArenaTrap", "BattleCommand_Defrost", "BattleCommand_CheckSafeguard", "BattleCommand_Unused5D",
    "BattleCommand_HealMorn", "BattleCommand_HealDay", "BattleCommand_HealNite", "BattleCommand_DoubleMinimizeDamage",
    "BattleCommand_SkipSunCharge",
];

#[test]
fn command_ids_and_handlers() {
    let Some(e) = engine() else { return };
    let b = battle(&e, 1);
    let s = &e.commands2;
    assert_eq!(b.command_id(s.BattleCommand_Critical), Some(0x05));
    assert_eq!(b.command_id(s.BattleCommand_Charge), Some(0x39));
    assert_eq!(b.command_id(s.BattleCommand_Rampage), Some(0x3d));
    // The table's routines from BattleCommand_SleepTarget on (in the bank the routines are in)
    // all have a handler, except the move effect files' and the first half's.
    let t = e.romsym.BattleCommandPointers;
    let code = s.BattleCommand_Critical.bank;
    let first = e.syms.get("BattleCommand_SleepTarget").unwrap().addr;
    let mut mine = 0;
    for id in 1..=0xafu16 {
        let ptr = e.rom_word(t.bank, t.addr + 2 * (id - 1));
        let name = e.syms.name_at(code, ptr).unwrap_or("?");
        let theirs = super::super::commands::lookup(name).is_some() || name.starts_with("BattleCommand_") && ptr < first;
        if ptr >= first && !theirs && super::lookup(name).is_none() {
            // Move effect routines live in their own files, INCLUDEd among these.
            assert!(!MINE.contains(&name), "{name} has no handler");
        }
        if super::lookup(name).is_some() {
            mine += 1;
        }
    }
    assert_eq!(mine, MINE.len(), "handlers found in the table");
    for name in MINE {
        assert!(super::lookup(name).is_some(), "{name}");
    }
}

#[test]
fn calc_battle_stats_matches_the_ratios() {
    let Some(e) = engine() else { return };
    let mut b = battle(&e, 1);
    let r = &e.ram;
    let ratios = [(25u32, 100u32), (28, 100), (33, 100), (40, 100), (50, 100), (66, 100), (1, 1), (15, 10), (2, 1), (25, 10), (3, 1), (35, 10), (4, 1)];
    for (lvl, raw) in [(1u8, 3u16), (1, 400), (4, 250), (7, 123), (8, 500), (13, 300), (13, 999), (2, 1)] {
        for i in 0..5u16 {
            b.w(r.wPlayerAtkLevel + i, lvl);
            b.w16(r.wPlayerStats + 2 * i, raw + i);
        }
        b.calc_battle_stats(r.wPlayerAtkLevel, r.wPlayerStats, r.wBattleMonAttack, 5);
        let (n, d) = ratios[lvl as usize - 1];
        for i in 0..5u16 {
            let want = ((raw + i) as u32 * n / d).clamp(1, 999) as u16;
            assert_eq!(b.r16(r.wBattleMonAttack + 2 * i), want, "stage {lvl}, stat {}", raw + i);
        }
    }
}

#[test]
fn raise_stat_limits() {
    let Some(e) = engine() else { return };
    let mut b = battle(&e, 1);
    let r = &e.ram;
    let failed = e.commands2.wFailedMessage.addr;
    // Evasion +2 from 12: capped at 13, no stat recalculation.
    b.w(r.wPlayerStatLevels + EVASION as u16, 12);
    b.raise_stat(0x10 | EVASION);
    assert_eq!(b.r(r.wPlayerStatLevels + EVASION as u16), 13);
    assert_eq!(b.r(failed), 0);
    // And no further.
    b.raise_stat(EVASION);
    assert_eq!((b.r(failed), b.r(r.wAttackMissed)), (2, 1));
    // A stat already at 999 keeps its stage.
    b.w(r.wAttackMissed, 0);
    b.w16(r.wBattleMonAttack + 2 * SPEED as u16, 999);
    b.raise_stat(SPEED);
    assert_eq!(b.r(r.wPlayerStatLevels + SPEED as u16), 7);
    assert_eq!(b.r(failed), 2);
    // A missed move fails with 1.
    b.w(r.wAttackMissed, 1);
    b.raise_stat(ACCURACY);
    assert_eq!(b.r(failed), 1);
    assert!(b.stopped().is_none());
    // Minimize marks the user.
    let mut b = battle(&e, 1);
    b.w(r.wPlayerMoveStructAnimation, MINIMIZE);
    b.battle_command_stat_up(0x10 | EVASION);
    assert_eq!(b.r(r.wPlayerMinimized), 1);
}

#[test]
fn stat_down_ai_roll_and_floor() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    let failed = e.commands2.wFailedMessage.addr;
    // The enemy's Accuracy -1 on the player's turn: no roll.
    let mut b = battle(&e, 3);
    b.battle_command_stat_down(ACCURACY);
    assert_eq!((b.random_calls, b.r(r.wEnemyStatLevels + ACCURACY as u16), b.r(failed)), (0, 6, 0));
    // At stage 1 it can't go lower.
    b.w(r.wEnemyStatLevels + EVASION as u16, 1);
    b.battle_command_stat_down(0x10 | EVASION);
    assert_eq!((b.r(failed), b.r(r.wAttackMissed)), (3, 1));
    // Mist.
    let mut b = battle(&e, 3);
    b.w(r.wPlayerMoveStructEffect, EFFECT_ATTACK_DOWN);
    b.set(r.wEnemySubStatus4, SUBSTATUS_MIST);
    b.battle_command_stat_down(ATTACK);
    assert_eq!((b.r(failed), b.r(r.wEnemyAtkLevel)), (2, 7));
    // The enemy's: one roll, and a 25% (65/256) failure.
    let mut fails = 0;
    for seed in 0..2000 {
        let mut b = battle(&e, seed);
        b.set_enemy_turn();
        b.battle_command_stat_down(EVASION);
        assert_eq!(b.random_calls, 1);
        if b.r(failed) == 1 {
            fails += 1;
            assert_eq!(b.r(r.wPlayerStatLevels + EVASION as u16), 7);
        } else {
            assert_eq!(b.r(r.wPlayerStatLevels + EVASION as u16), 6);
        }
    }
    assert!((400..620).contains(&fails), "{fails}");
    // Locked on: no roll.
    let mut b = battle(&e, 5);
    b.set_enemy_turn();
    b.set(r.wPlayerSubStatus5, SUBSTATUS_LOCK_ON);
    b.battle_command_stat_down(EVASION);
    assert_eq!(b.random_calls, 0);
}

#[test]
fn end_loop_counts_hits_and_loops_back() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    let critical = 0x05u8;
    let mut seen = [0u32; 8];
    for seed in 0..400 {
        let mut b = battle(&e, seed);
        b.w(r.wPlayerMoveStructEffect, EFFECT_MULTI_HIT);
        // A script: critical, something, endloop; the pointer is past endloop.
        let buf = r.wBattleScriptBuffer;
        b.w(buf, critical);
        b.w(buf + 1, 0x06);
        b.w(buf + 2, 0x40);
        b.set_script_ptr(buf + 3);
        b.battle_command_end_loop();
        // The rollout count holds the hits left after this one; the text's count is one more.
        let left = b.r(r.wPlayerRolloutCount);
        assert!((1..=4).contains(&left), "{left}");
        assert_eq!(b.r(r.wPlayerDamageTaken), left + 1);
        assert_eq!(script_ptr(&b), buf);
        assert!(if left >= 3 { b.random_calls == 2 } else { (1..=2).contains(&b.random_calls) });
        seen[left as usize + 1] += 1;
        let hits = left;
        // Later passes count down; the last one ends the loop.
        for left in (1..hits).rev() {
            b.set_script_ptr(buf + 3);
            b.battle_command_end_loop();
            assert_eq!(b.r(r.wPlayerRolloutCount), left);
            assert_eq!(script_ptr(&b), buf);
        }
        b.set_script_ptr(buf + 3);
        b.battle_command_end_loop();
        assert_eq!(script_ptr(&b), buf + 3);
        assert!(!b.bit(r.wPlayerSubStatus3, SUBSTATUS_IN_LOOP));
        assert_eq!(b.r(r.wPlayerDamageTaken), 0);
    }
    // 2 and 3 hits 3/8 each, 4 and 5 hits 1/8 each.
    assert!(seen[2] > 100 && seen[3] > 100 && seen[4] > 20 && seen[5] > 20, "{seen:?}");
}

#[test]
fn recoil_and_drain() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    let mut b = battle(&e, 1);
    b.w16(r.wBattleMonHP, 50);
    b.w16(r.wBattleMonMaxHP, 100);
    b.w16(r.wCurDamage, 3);
    b.battle_command_recoil();
    assert_eq!(b.r16(r.wBattleMonHP), 49);
    b.w16(r.wCurDamage, 100);
    b.battle_command_recoil();
    assert_eq!(b.r16(r.wBattleMonHP), 24);
    b.w16(r.wCurDamage, 400);
    b.battle_command_recoil();
    assert_eq!(b.r16(r.wBattleMonHP), 0);
    // Drain: half, at least 1, capped at the max.
    b.w16(r.wBattleMonHP, 10);
    b.w16(r.wCurDamage, 1);
    b.sap_health();
    assert_eq!(b.r16(r.wBattleMonHP), 11);
    b.w16(r.wCurDamage, 81);
    b.sap_health();
    assert_eq!(b.r16(r.wBattleMonHP), 51);
    b.w16(r.wCurDamage, 999);
    b.sap_health();
    assert_eq!(b.r16(r.wBattleMonHP), 100);
}

#[test]
fn sleep_counts_and_screens() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    let mut counts = [0u32; 8];
    for seed in 0..300 {
        let mut b = battle(&e, seed);
        b.w(r.wTypeModifier, EFFECTIVE);
        b.battle_command_sleep_target();
        // The healing item check is another module's: it stops the battle (after the roll).
        let s = b.r(r.wEnemyMonStatus);
        assert!((2..=7).contains(&s), "{s}");
        counts[s as usize] += 1;
    }
    assert!(counts[2..=7].iter().all(|&n| n > 20), "{counts:?}");

    let mut b = battle(&e, 1);
    b.w(r.wPlayerMoveStructEffect, EFFECT_LIGHT_SCREEN);
    b.battle_command_screen();
    assert!(b.bit(r.wPlayerScreens, SCREENS_LIGHT_SCREEN));
    assert_eq!(b.r(r.wPlayerLightScreenCount), 5);
    b.w(r.wPlayerMoveStructEffect, EFFECT_REFLECT);
    b.battle_command_screen();
    assert!(b.bit(r.wPlayerScreens, SCREENS_REFLECT));
    assert_eq!(b.r(r.wPlayerReflectCount), 5);
}

#[test]
fn rampage_and_confusion_lengths() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    for seed in 0..100 {
        let mut b = battle(&e, seed);
        b.battle_command_rampage();
        let n = b.r(r.wPlayerRolloutCount);
        assert!(n == 1 || n == 2);
        assert_eq!(b.r(r.wSomeoneIsRampaging), 1);
        // Count down to the end: the user is confused for 2-3 turns.
        b.w(r.wPlayerRolloutCount, 1);
        b.w(r.wBattleScriptBuffer, 0x3d);
        b.set_script_ptr(r.wBattleScriptBuffer);
        b.battle_command_check_rampage();
        assert!(b.bit(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED));
        let c = b.r(r.wPlayerConfuseCount);
        assert!(c == 2 || c == 3);
        assert_eq!(b.random_calls, 2);
        assert_eq!(script_ptr(&b), r.wBattleScriptBuffer + 1);
    }
}

#[test]
fn ohko_and_trap() {
    let Some(e) = engine() else { return };
    let r = &e.ram;
    // A lower-level user misses without a roll.
    let mut b = battle(&e, 1);
    b.w(r.wTypeModifier, EFFECTIVE);
    b.w(r.wBattleMonLevel, 40);
    b.w(r.wEnemyMonLevel, 50);
    b.battle_command_ohko();
    assert_eq!((b.r(r.wAttackMissed), b.r(r.wCriticalHit), b.random_calls), (1, 0xff, 0));
    // Ten levels above: accuracy + 20.
    let mut b = battle(&e, 1);
    b.w(r.wTypeModifier, EFFECTIVE);
    b.w(r.wBattleMonLevel, 60);
    b.w(r.wEnemyMonLevel, 50);
    b.w(r.wPlayerMoveStruct + MOVE_ACC as u16, 76);
    b.w(r.wPlayerMoveStructEffect, EFFECT_OHKO);
    b.battle_command_ohko();
    assert_eq!(b.r16(r.wCurDamage), 0xffff);
    assert_eq!(b.r(r.wCriticalHit), 2);
    assert_eq!(b.random_calls, 1);

    let mut b = battle(&e, 9);
    b.w(r.wPlayerMoveStructAnimation, FIRE_SPIN);
    b.battle_command_trap_target();
    let n = b.r(r.wEnemyWrapCount);
    assert!((3..=6).contains(&n));
    assert_eq!(b.r(e.commands2.wEnemyTrappingMove.addr), FIRE_SPIN);
}
