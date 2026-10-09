//! The strategy language. Simple strategies read like a list of moves per enemy Pokémon;
//! conditions (`when ...:` interrupts, `until ...` steps) add control where it is needed.
//! This crate knows nothing about the emulator: validation goes through [`validate::GameInfo`]
//! and execution through [`exec::BattleView`].

pub mod ast;
pub mod best;
pub mod exec;
pub mod parse;
pub mod print;
pub mod validate;

pub use ast::Strategy;
pub use exec::{BattleView, Decision, Executor, Reason};
pub use parse::{ParseError, parse};
pub use validate::{GameInfo, Problem, validate};
