//! FireRed's names for the `void f(void)` functions it reaches through pointers, where they differ
//! from Emerald's (or exist only in FireRed): (C name, object file of a static, the port). Kept by
//! the part that ports the functions.

use crate::battle::Battle;

pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[
    // gBattleMainFunc (battle_main.c's intro; FireRed has one function per side).
    ("BattleIntroOpponentSendsOutMonAnimation", Some("battle_main.o"), |b| b.battle_intro_opponent_sends_out_mon_animation()),
    ("BattleIntroPlayerSendsOutMonAnimation", Some("battle_main.o"), |b| b.battle_intro_player_sends_out_mon_animation()),
    // sTurnActionsFuncsTable (FireRed keeps the HandleAction_* in battle_main.c).
    ("HandleAction_ThrowBait", Some("battle_main.o"), |b| b.handle_action_throw_bait()),
    ("HandleAction_ThrowRock", Some("battle_main.o"), |b| b.handle_action_throw_rock()),
    ("HandleAction_OldManBallThrow", Some("battle_main.o"), |b| b.handle_action_old_man_ball_throw()),
];
