//! Your Pokémon sent over by the running XP router (the button on its Pre-Event State): the JSON it
//! posts to the app, and that Pokémon put in the place of a loaded battle's.

use crate::RouteMon;
use crate::apply::{mon_config, species_id};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sim::backend::normalize;
use sim::edit::{MonConfig, NATURES};
use sim::game::Game;

/// What the router sends. Fields may be added; ones this build doesn't know are ignored.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sent {
    /// The router's game version ("Crystal", or a custom gen's name) and its generation.
    pub version: String,
    pub generation: u8,
    /// The event this is the state before ("Leader Whitney"), for the messages.
    pub before: String,
    pub pokemon: RouteMon,
    /// The PP each slot has left there, where the router knows it.
    pub pp: [Option<u8>; 4],
}

impl Sent {
    /// "Quilava L17"
    pub fn name(&self) -> String {
        format!("{} L{}", self.pokemon.species, self.pokemon.level)
    }

    /// Read what was posted; an error says what is wrong with it.
    pub fn parse(body: &[u8]) -> Result<Sent> {
        let s: Sent = serde_json::from_slice(body).context("not a Pokémon from the router")?;
        if s.pokemon.species.trim().is_empty() || s.pokemon.level == 0 || s.pokemon.level > 100 {
            bail!("the Pokémon has no species or level");
        }
        if s.pokemon.moves.iter().all(|m| m.trim().is_empty()) {
            bail!("{} has no moves", s.pokemon.species);
        }
        Ok(s)
    }

    /// The change that makes `lead` (the save state's own Pokémon) this one: its species if it is
    /// another, and everything the router knows. Notes say what could not be done.
    pub fn config(&self, game: &Game, lead: &MonConfig) -> Result<(MonConfig, Vec<String>)> {
        if self.generation != game.generation() {
            bail!("{} is from Generation {}, the loaded battle is {}", self.name(), self.generation, game.kind.title());
        }
        let m = &self.pokemon;
        let (name, form) = match game.generation() {
            4 => gen4_form(&m.species),
            _ => (m.species.as_str(), 0),
        };
        let species = species_id(game, name, lead.species).with_context(|| format!("{} is not in {}", m.species, game.kind.title()))?;
        let mut base = lead.clone();
        let other = species != lead.species;
        // The form stays the save state's (`MonConfig::form`); another species comes in its first.
        if form != if other { 0 } else { lead.form } {
            bail!("a Pokémon's form can't be changed here: load a battle that has {}", m.species);
        }
        if other {
            base.species = species;
            base.form = 0;
            base.moves = [0; 4];
            base.pp = [0; 4];
            base.ability = game.backend.species_abilities(species).first().copied().unwrap_or(0);
        }
        // The nature by its name (the router's number only where the name is unknown).
        if let (Some(_), Some((number, name))) = (base.nature, &m.nature) {
            let named = NATURES.iter().position(|n| normalize(n) == normalize(name)).map(|n| n as u8);
            base.nature = Some(named.unwrap_or(*number).min(24));
        }
        // With the species and nature in place, the rest is as for a route's battle.
        let nature = base.nature.map(|n| (n, String::new()));
        let species = game.data.species_name(species).to_string();
        let (mut cfg, notes) = mon_config(game, &base, &RouteMon { nature, species, ..m.clone() })?;
        if cfg.moves.iter().all(|&x| x == 0) {
            bail!("none of {}'s moves are in {}", m.species, game.kind.title());
        }
        for k in 0..4 {
            if let (Some(pp), true) = (self.pp[k], cfg.moves[k] != 0) {
                cfg.pp[k] = cfg.pp[k].min(pp);
            }
        }
        if other {
            cfg.hp = Some(cfg.stats[0]);
        }
        Ok((cfg, notes))
    }
}

/// A Generation 4 species as the router names its forms ("Rotom (Wash)"): the species and the
/// game's number for the form.
fn gen4_form(name: &str) -> (&str, u8) {
    let Some((species, form)) = name.split_once(" (") else { return (name, 0) };
    let forms: &[&str] = match species {
        "Deoxys" => &["Normal", "Attack", "Defense", "Speed"],
        "Wormadam" => &["Plant Cloak", "Sandy Cloak", "Trash Cloak"],
        "Rotom" => &["", "Heat", "Wash", "Frost", "Fan", "Mow"],
        "Giratina" => &["Altered", "Origin"],
        "Shaymin" => &["Land", "Sky"],
        _ => return (name, 0),
    };
    match forms.iter().position(|f| *f == form.trim_end_matches(')')) {
        Some(n) => (species, n as u8),
        None => (name, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::game::{GameKind, GamePaths};

    /// As the router posts it (its test `sends_the_pokemon_before_the_event` checks the same shape).
    const POSTED: &str = r#"{"version":"Crystal","generation":2,"before":"Leader Whitney","route":"c-quilava",
        "pokemon":{"species":"Quilava","level":17,"exp":3121,"moves":["Tackle","Smokescreen","Ember",""],"pp_ups":[0,0,1,0],
        "ivs":[15,15,15,15,15,15],"evs_counted":[900,800,700,600,500,500],"evs":[1000,900,800,700,600,600],
        "held_item":"Charcoal","ability":"","nature":null},"pp":[30,null,20,null],"new_field":1}"#;

    #[test]
    fn reads_what_the_router_posts() {
        let s = Sent::parse(POSTED.as_bytes()).unwrap();
        assert_eq!((s.name().as_str(), s.generation, s.pp), ("Quilava L17", 2, [Some(30), None, Some(20), None]));
        assert_eq!((s.pokemon.evs_counted[0], s.pokemon.evs[0], s.pokemon.held_item.as_deref()), (900, 1000, Some("Charcoal")));
        assert!(Sent::parse(b"{}").is_err());
        assert!(Sent::parse(b"nonsense").is_err());
    }

    fn lead(game: &Game, species: &str) -> MonConfig {
        let rules = game.backend.edit_rules();
        let species = game.data.find_species(species).unwrap();
        let mut c = MonConfig {
            species,
            level: 50,
            exp: None,
            stats: [0; 6],
            hp: Some(20),
            moves: [game.data.find_move("Tackle").unwrap().id, 0, 0, 0],
            pp: [35, 0, 0, 0],
            ivs: [3; 6],
            evs: [0; 6],
            item: 0,
            ability: game.backend.species_abilities(species).first().copied().unwrap_or(0),
            nature: (rules.generation >= 3).then_some(0),
            form: 0,
            benched: Vec::new(),
        };
        c.normalize(&rules);
        c.stats = game.backend.calc_stats(&c);
        c
    }

    /// Another species, in the place of the save state's (with the ROM on this PC).
    #[test]
    fn becomes_the_battles_pokemon() {
        let sent = Sent::parse(POSTED.as_bytes()).unwrap();
        if let Ok(game) = Game::load(&GamePaths::for_game(GameKind::Crystal)) {
            let (c, notes) = sent.config(&game, &lead(&game, "SNORLAX")).unwrap();
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(game.data.species_name(c.species), "QUILAVA");
            assert_eq!((c.level, c.exp, game.data.item_name(c.item)), (17, Some(3121), "CHARCOAL"));
            // 30 left of 35; Smokescreen's full 20; Ember has 25 + a PP Up's 5, 20 left.
            assert_eq!((c.pp, c.moves[3]), ([30, 20, 20, 0], 0));
            assert_eq!(c.evs, [1000, 900, 800, 700, 600, 600]);
            // The stats count only what was gained by the last level-up.
            let counted = MonConfig { evs: [900, 800, 700, 600, 500, 500], ..c.clone() };
            assert_eq!(c.stats, game.backend.calc_stats(&counted));
            assert_eq!(c.hp, Some(c.stats[0]), "another species starts at full HP");
        }
        if let Ok(game) = Game::load(&GamePaths::for_game(GameKind::Platinum)) {
            assert!(sent.config(&game, &lead(&game, "SNORLAX")).unwrap_err().to_string().contains("Generation 2"));
            let mut s = sent.clone();
            s.generation = 4;
            s.pokemon.nature = Some((3, "Adamant".into()));
            s.pokemon.ability = "Blaze".into();
            s.pokemon.evs_counted = [10; 6];
            s.pokemon.evs = [20; 6];
            let (c, notes) = s.config(&game, &lead(&game, "SNORLAX")).unwrap();
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!((c.nature, sim::backend::normalize(game.data.ability_name(c.ability)).as_str()), (Some(3), "BLAZE"));
            assert_eq!(c.evs, [20; 6]);
            // Forms: the first one of another species, else only the save state's own.
            s.pokemon.ability = String::new();
            s.pokemon.species = "Rotom (Wash)".into();
            assert!(s.config(&game, &lead(&game, "SNORLAX")).is_err());
            assert!(s.config(&game, &lead(&game, "ROTOM")).is_err());
            let wash = MonConfig { form: 2, ..lead(&game, "ROTOM") };
            assert_eq!(s.config(&game, &wash).unwrap().0.form, 2);
            s.pokemon.species = "Giratina (Altered)".into();
            assert_eq!(game.data.species_name(s.config(&game, &lead(&game, "SNORLAX")).unwrap().0.species), "GIRATINA");
        }
    }

    /// Every species and move the router has for a game is found in it by name, and held items.
    #[test]
    fn the_routers_names_are_the_games() {
        let reg = crate::registry();
        for (kind, version) in [
            (GameKind::Red, "Red"),
            (GameKind::Yellow, "Yellow"),
            (GameKind::Crystal, "Crystal"),
            (GameKind::Emerald, "Emerald"),
            (GameKind::FireRed, "FireRed"),
            (GameKind::Platinum, "Platinum"),
            (GameKind::HeartGold, "HeartGold"),
        ] {
            let (Ok(game), Ok(data)) = (Game::load(&GamePaths::for_game(kind)), reg.get_version(version)) else {
                eprintln!("{version}: skipped");
                continue;
            };
            let species: Vec<String> = data.pkmn_db.get_all_names(None).into_iter().filter(|n| species_id(&game, n, 1).is_none()).collect();
            let moves: Vec<String> = data.move_db.iter().map(|m| m.name.clone()).filter(|n| game.data.find_move(n).is_none()).collect();
            let species: Vec<String> = if kind.generation() == 4 { species.into_iter().filter(|n| species_id(&game, gen4_form(n).0, 1).is_none()).collect() } else { species };
            // Generation 3's Deoxys forms are one per game, not the Pokémon's own.
            assert!(species.iter().all(|n| n.starts_with("Deoxys (")), "{version}: {species:?}");
            assert!(moves.is_empty(), "{version}: {moves:?}");
            // What can be held by name: held items and berries, a sample from each game.
            for item in ["Leftovers", "Quick Claw", "Charcoal", "Mystic Water", "Amulet Coin"] {
                assert!(kind.generation() == 1 || game.data.find_item(item).is_some(), "{version}: {item}");
            }
        }
    }
}
