//! The simulator: load the game, prepare the battle snapshot, drive battles, run them in
//! parallel, and summarize. Generation-specific behavior lives behind [`backend::Backend`]
//! ([`gen1`] for Red, Blue and Yellow, [`gen2`] for Crystal, [`gen3`] for Emerald and FireRed,
//! [`gen4`] for Platinum and HeartGold/SoulSilver).

pub mod backend;
pub mod calibrate;
pub mod driver;
pub mod edit;
pub mod export;
pub mod from_replay;
pub mod game;
mod gb_mon;
pub mod gen1;
pub mod gen2;
pub mod gen3;
pub mod gen4;
pub mod native;
pub mod new_battle;
pub mod order;
pub mod prepare;
pub mod replay;
pub mod reset;
pub mod rng;
pub mod roms;
pub mod runner;
pub mod sha1;
pub mod stats;
pub mod symconv;
pub mod video;
pub mod view;

use backend::BattleInfo;
use game::Game;
use strategy::ast::Stat;

pub use driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
pub use game::{GameKind, GamePaths, read_state};
pub use prepare::{Prepared, SetupOptions, prepare};

/// What validation checks a strategy against: this ROM and this battle.
pub struct Info<'a> {
    pub game: &'a Game,
    pub battle: &'a BattleInfo,
}

impl strategy::GameInfo for Info<'_> {
    fn generation(&self) -> u8 {
        self.game.backend.generation()
    }

    fn move_id(&self, name: &str) -> Option<u16> {
        self.game.data.find_move(name).map(|m| m.id)
    }

    fn move_name(&self, id: u16) -> String {
        self.game.data.move_name(id).to_string()
    }

    fn species_id(&self, name: &str) -> Option<u16> {
        self.game.data.find_species(name)
    }

    fn species_name(&self, id: u16) -> String {
        self.game.data.species_name(id).to_string()
    }

    fn raised_stat(&self, move_id: u16) -> Option<Stat> {
        self.game.backend.raised_stat(move_id)
    }

    fn lowered_stat(&self, move_id: u16) -> Option<Stat> {
        self.game.backend.lowered_stat(move_id)
    }

    fn damage_supported(&self, move_id: u16) -> Result<(), String> {
        self.game.backend.damage_supported(move_id)
    }

    fn my_moves(&self) -> Vec<u16> {
        self.battle.me.moves.to_vec()
    }

    fn foe_party(&self) -> Vec<(u16, Vec<u16>)> {
        self.battle.foe_party.iter().map(|m| (m.species, m.moves.iter().copied().filter(|&x| x != 0).collect())).collect()
    }

    fn my_level(&self) -> u8 {
        self.battle.me.level
    }

    fn learnset(&self) -> Vec<(u8, u16)> {
        self.game.backend.learnset(self.battle.me.species, 0)
    }

    fn can_forget_moves(&self) -> bool {
        self.game.backend.can_forget_moves()
    }
}

/// Parse and validate a strategy for this battle. Errors are returned as one message.
pub fn load_strategy(text: &str, game: &Game, battle: &BattleInfo) -> anyhow::Result<(strategy::Strategy, Vec<strategy::Problem>)> {
    let mut s = strategy::parse(text).map_err(|e| anyhow::anyhow!("{e}"))?;
    let problems = strategy::validate(&mut s, &Info { game, battle });
    let errors: Vec<String> = problems.iter().filter(|p| !p.warning).map(|p| p.to_string()).collect();
    if !errors.is_empty() {
        anyhow::bail!("the strategy has problems:\n  {}", errors.join("\n  "));
    }
    Ok((s, problems))
}
