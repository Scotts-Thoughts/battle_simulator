//! The simulator: load the game, prepare the battle snapshot, drive battles, run them in
//! parallel, and summarize.

pub mod calibrate;
pub mod driver;
pub mod game;
pub mod prepare;
pub mod replay;
pub mod rng;
pub mod runner;
pub mod stats;
pub mod view;

use game::Game;
use prepare::BattleInfo;
use strategy::ast::Stat;

pub use driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
pub use game::{GamePaths, read_state};
pub use prepare::{Prepared, SetupOptions, prepare};

/// What validation checks a strategy against: this ROM and this battle.
pub struct Info<'a> {
    pub game: &'a Game,
    pub battle: &'a BattleInfo,
}

impl strategy::GameInfo for Info<'_> {
    fn move_id(&self, name: &str) -> Option<u8> {
        self.game.data.find_move(name).map(|m| m.id)
    }

    fn move_name(&self, id: u8) -> String {
        self.game.data.move_name(id).to_string()
    }

    fn species_id(&self, name: &str) -> Option<u8> {
        self.game.data.find_species(name).map(|s| s.species)
    }

    fn species_name(&self, id: u8) -> String {
        self.game.data.species_name(id).to_string()
    }

    fn raised_stat(&self, move_id: u8) -> Option<Stat> {
        let effect = self.game.data.moves.get(move_id as usize)?.effect;
        Some(match effect {
            10 | 50 | 109 | 142 => Stat::Atk, // Attack up (2), Curse, Belly Drum
            11 | 51 | 156 => Stat::Def,       // Defense up (2), Defense Curl
            12 | 52 => Stat::Spe,
            13 | 53 => Stat::Spa,
            14 | 54 => Stat::Spd,
            15 | 55 => Stat::Acc,
            16 | 56 => Stat::Eva,
            _ => return None,
        })
    }

    fn damage_supported(&self, move_id: u8) -> Result<(), String> {
        crystal::damage::is_supported(&self.game.data, move_id).map_err(|e| e.to_string())
    }

    fn my_moves(&self) -> Vec<u8> {
        self.battle.me.moves.to_vec()
    }

    fn foe_party(&self) -> Vec<(u8, Vec<u8>)> {
        self.battle.foe_party.iter().map(|m| (m.species, m.moves.iter().copied().filter(|&x| x != 0).collect())).collect()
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
