//! FireRed's names for the `void f(void)` functions it reaches through pointers, where they differ
//! from Emerald's (or exist only in FireRed): (C name, object file of a static, the port). Kept by
//! the part that ports the functions.

use crate::battle::Battle;

pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[];
