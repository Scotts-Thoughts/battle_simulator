//! FireRed's names for the `void f(void)` functions it reaches through pointers, where they differ
//! from Emerald's (or exist only in FireRed): (C name, object file of a static, the port). Kept by
//! the part that ports the functions.

use crate::battle::Battle;

const AI: Option<&str> = Some("battle_ai_script_commands.o");

pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[
    // The AI script commands FireRed names otherwise (sBattleAICmdTable, the same opcodes).
    ("Cmd_if_would_go_first", AI, |b| b.cmd_if_user_goes()),          // 0x28
    ("Cmd_if_would_not_go_first", AI, |b| b.cmd_if_user_doesnt_go()), // 0x29
    ("Cmd_nullsub_2A", AI, |b| b.cmd_nop_2_a()),
    ("Cmd_nullsub_2B", AI, |b| b.cmd_nop_2_b()),
    ("Cmd_count_alive_pokemon", AI, |b| b.cmd_count_usable_party_mons()), // 0x2C
    ("Cmd_nullsub_32", AI, |b| b.cmd_nop_32()),
    ("Cmd_nullsub_33", AI, |b| b.cmd_nop_33()),
    ("Cmd_nullsub_52", AI, |b| b.cmd_nop_52()),
    ("Cmd_nullsub_53", AI, |b| b.cmd_nop_53()),
    ("Cmd_nullsub_54", AI, |b| b.cmd_nop_54()),
    ("Cmd_nullsub_55", AI, |b| b.cmd_nop_55()),
    ("Cmd_nullsub_56", AI, |b| b.cmd_nop_56()),
    ("Cmd_nullsub_57", AI, |b| b.cmd_nop_57()),
    ("Cmd_if_level_compare", AI, |b| b.cmd_if_level_cond()), // 0x5B
];
