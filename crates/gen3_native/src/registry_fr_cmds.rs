//! FireRed's names for the `void f(void)` functions it reaches through pointers, where they differ
//! from Emerald's (or exist only in FireRed): (C name, object file of a static, the port). Kept by
//! the part that ports the functions.

use crate::battle::Battle;

///
/// FireRed's battle script commands (`gBattleScriptingCommandsTable`, 0x00-0xF8) all have
/// Emerald's names, so `registry::FUNCS` covers them; nothing else in cmds1-3 is reached through a
/// pointer under another name.
pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[];
