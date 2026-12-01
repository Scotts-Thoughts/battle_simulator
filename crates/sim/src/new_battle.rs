//! A trainer battle without a save state of yours: "Duskull against Falkner in HeartGold".
//!
//! The game itself sets the battle up, so everything is as the ROM has it (the trainer's party,
//! AI, items, the badge boosts): a new game is played on the ROM until the player can walk (once
//! per ROM; the state is kept under the app's folder), your Pokémon is put in the party, the
//! badges are set, and the battle with the trainer is started from the ROM's trainer data
//! ([`Backend::fixture`]). The state that makes is an ordinary start-of-battle save state: it
//! loads, tests and plays natively like any other, and 2 Configure changes your Pokémon on it.

use crate::backend::FixtureSpec;
use crate::from_replay::Major;
use crate::game::{Game, GameKind};
use crate::roms;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

/// A trainer the ROM has, as [`trainers`] lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trainer {
    /// What [`Backend::fixture`] takes: `CLASS:ID` on the Game Boy, the trainer's number after.
    pub key: String,
    /// Class and name ("LEADER FALKNER").
    pub label: String,
    /// The party as text ("PIDGEY L7, PIDGEOTTO L9").
    pub party: String,
    pub major: Option<Major>,
}

/// Every single-battle trainer in the ROM, the major battles (gym leaders, the Elite Four,
/// champions, rivals, bosses) first, each group in the ROM's order.
///
/// [`Backend::fixture`]: crate::backend::Backend::fixture
pub fn trainers(game: &Game) -> Vec<Trainer> {
    let mut out: Vec<Trainer> = game
        .backend
        .trainers()
        .into_iter()
        .filter(|(_, label, _)| !label.to_uppercase().ends_with("(DOUBLE)"))
        .map(|(key, label, party)| {
            let major = Major::of(&label, &key);
            Trainer { key, label, party, major }
        })
        .collect();
    out.sort_by_key(|t| t.major.is_none());
    out
}

/// How many badges a battle against `major` is usually fought with: none before the gyms are
/// done, every one for the Elite Four, champions and the post-game (Crystal's and HeartGold's
/// sixteen for Red). The app lets you change it.
pub fn default_badges(kind: GameKind, major: Option<Major>) -> u8 {
    let both_regions = matches!(kind, GameKind::Crystal | GameKind::HeartGold | GameKind::SoulSilver);
    match major {
        Some(Major::PostGame) if both_regions => 16,
        Some(Major::EliteFour | Major::Champion | Major::PostGame) => 8,
        _ => 0,
    }
}

/// The most badges a game has: 16 where Kanto's come after the region's own.
pub fn max_badges(kind: GameKind) -> u8 {
    if matches!(kind, GameKind::Crystal | GameKind::HeartGold | GameKind::SoulSilver) { 16 } else { 8 }
}

/// The species' last four level-up moves at `level` (as a wild one of that level knows them).
pub fn default_moves(game: &Game, species: u16, level: u8) -> [u16; 4] {
    let mut moves: Vec<u16> = Vec::new();
    for (lv, mv) in game.backend.learnset(species, 0) {
        if lv <= level && mv != 0 {
            moves.retain(|&m| m != mv);
            moves.push(mv);
        }
    }
    let start = moves.len().saturating_sub(4);
    let moves = &moves[start..];
    std::array::from_fn(|k| moves.get(k).copied().unwrap_or(0))
}

/// The new game's state for this ROM, played once and kept (`new-game\` in the app's folder).
pub fn base_state(game: &Game) -> Result<Vec<u8>> {
    let kind = game.default_machine_kind();
    let cache = roms::data_dir().map(|d| d.join("new-game").join(format!("{}-{}.save_state", game.kind.id(), rom_tag(&game.rom))));
    if let Some(state) = cache.as_ref().and_then(|p| std::fs::read(p).ok()) {
        return Ok(state);
    }
    let state = game.backend.new_game(kind).context("playing a new game to the overworld")?;
    if let Some(p) = &cache {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, &state);
    }
    Ok(state)
}

/// A short tag for a ROM build, so each build gets its own new game.
fn rom_tag(rom: &[u8]) -> String {
    let h = crate::sha1::sha1(rom);
    h.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

/// What to build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewBattle {
    pub trainer: Trainer,
    pub species: u16,
    pub level: u8,
    /// Move ids; 0 for an empty slot.
    pub moves: [u16; 4],
    pub badges: u8,
}

impl NewBattle {
    /// Your Pokémon as `fixture --mon` takes it.
    fn mon_spec(&self, game: &Game) -> Result<String> {
        let moves: Vec<&str> = self.moves.iter().filter(|&&m| m != 0).map(|&m| game.data.move_name(m)).collect();
        if moves.is_empty() {
            bail!("your Pokémon needs at least one move");
        }
        Ok(format!("{}:{}:{}", game.data.species_name(self.species), self.level.clamp(1, 100), moves.join(",")))
    }

    /// A file name for the battle's state.
    pub fn file_name(&self, game: &Game) -> String {
        let clean = |s: &str| s.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>();
        let name = format!(
            "{}-{}-{}-l{}-{}b",
            game.kind.id(),
            clean(&self.trainer.label),
            clean(game.data.species_name(self.species)),
            self.level,
            self.badges
        );
        let mut parts: Vec<&str> = name.split('-').filter(|p| !p.is_empty()).collect();
        parts.dedup();
        format!("{}-{}.save_state", parts.join("-"), clean(&self.trainer.key))
    }
}

/// Make the battle's start state (see the module notes). Takes as long as the game's new-game
/// intro the first time for a ROM, a few seconds after.
pub fn make(game: &Game, battle: &NewBattle) -> Result<Vec<u8>> {
    let base = base_state(game)?;
    let spec = FixtureSpec { mons: vec![battle.mon_spec(game)?], trainer: Some(battle.trainer.key.clone()), badges: false, badge_count: Some(battle.badges) };
    game.backend.fixture(&base, &spec).with_context(|| format!("starting the battle with {}", battle.trainer.label))
}

/// Where the app keeps the states it makes (`battles\` in the app's folder).
pub fn states_dir() -> Option<PathBuf> {
    Some(roms::data_dir()?.join("battles"))
}

/// [`make`] and keep the state under [`states_dir`]; its path.
pub fn make_file(game: &Game, battle: &NewBattle) -> Result<PathBuf> {
    let state = make(game, battle)?;
    let dir = states_dir().context("no folder for the app's files (APPDATA is not set)")?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let path = dir.join(battle.file_name(game));
    std::fs::write(&path, state).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badges_by_battle() {
        assert_eq!(default_badges(GameKind::HeartGold, Some(Major::GymLeader)), 0);
        assert_eq!(default_badges(GameKind::HeartGold, Some(Major::EliteFour)), 8);
        assert_eq!(default_badges(GameKind::Crystal, Some(Major::PostGame)), 16);
        assert_eq!(default_badges(GameKind::Emerald, Some(Major::PostGame)), 8);
        assert_eq!(max_badges(GameKind::Platinum), 8);
        let s = FixtureSpec { badge_count: Some(10), ..Default::default() };
        assert_eq!(s.badge_sets(), Some((0xff, 0b11)));
        let s = FixtureSpec { badge_count: Some(3), ..Default::default() };
        assert_eq!(s.badge_sets(), Some((0b111, 0)));
        assert_eq!(FixtureSpec { badges: true, ..Default::default() }.badge_sets(), Some((0xff, 0xff)));
        assert_eq!(FixtureSpec::default().badge_sets(), None);
    }
}
