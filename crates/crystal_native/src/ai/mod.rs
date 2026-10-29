//! `engine/battle/ai/*.asm`: the enemy trainer's AI.
//!
//! - `scoring.rs`, `moves.rs`, `redundant.rs`: choosing a move (`AIChooseMove` and the scoring
//!   layers of `ai/scoring.asm`).
//! - `items.rs`, `switch.rs`: using an item or switching instead (`AI_SwitchOrTryItem`).

mod items;
mod moves;
mod redundant;
mod scoring;
mod switch;

pub(crate) use items::AiItemSyms;
pub(crate) use moves::AiSyms;
