//! Routes from the XP router (`A:\pkmn_yellow_xp_router`): a route file is read by the router's
//! own engine, so your Pokémon at each trainer battle (level, experience, moves, DVs or IVs, stat
//! experience or EVs, held item, ability) is exactly what the router shows for it. With it come
//! the parts of the router's battle plan a strategy can use: how many times each setup move is
//! used against each enemy Pokémon, the order of the highlighted moves, and the setup done before
//! the fight.
//!
//! [`apply`] turns one of these battles into battlesim's terms for a loaded battle: the changes to
//! your Pokémon ([`sim::edit::MonConfig`]) and a strategy.

pub mod apply;
pub mod sent;

use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xpr_engine::Router;

/// A route, read: its trainer battles in route order.
#[derive(Clone, Debug)]
pub struct Route {
    pub path: PathBuf,
    /// The file name without `.json`.
    pub name: String,
    /// The router's game version ("Crystal", "Platinum", or a custom gen's name).
    pub version: String,
    /// 1 to 5.
    pub generation: u8,
    pub battles: Vec<RouteBattle>,
}

/// One trainer battle of the route.
#[derive(Clone, Debug)]
pub struct RouteBattle {
    /// Position among the route's trainer battles (0-based).
    pub index: usize,
    /// The router's trainer name ("Leader Whitney", "Rival1 2 Chikorita").
    pub trainer: String,
    pub class: String,
    pub trainer_id: i64,
    pub location: String,
    /// The folder the battle is in.
    pub folder: String,
    /// Turned off in the route (or in a turned-off folder).
    pub disabled: bool,
    /// A double battle (or a tag battle with a second trainer): the simulator does not run those.
    pub double: bool,
    /// The trainer's party in party order: species and level.
    pub party: Vec<(String, u8)>,
    /// Your Pokémon as the battle starts.
    pub mon: RouteMon,
    /// The plan for each enemy Pokémon, in party order.
    pub plan: Vec<MonPlan>,
    /// Setup moves used before the fight (older routes keep one list for the whole battle), in
    /// order, a move once per use.
    pub setup_before: Vec<String>,
}

/// Your Pokémon at a point of the route.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RouteMon {
    pub species: String,
    pub level: u8,
    pub exp: u32,
    /// Four slots; empty for none.
    pub moves: [String; 4],
    /// PP Ups used on each slot.
    pub pp_ups: [u8; 4],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def (DVs in Generations 1-2: Special in both).
    pub ivs: [u16; 6],
    /// Stat experience or EVs the stats already count (HP, Atk, Def, Spe, SpA, SpD).
    pub evs_counted: [u32; 6],
    /// All of it, including what is gained since the stats were last worked out (they are only
    /// worked out again at a level-up).
    pub evs: [u32; 6],
    pub held_item: Option<String>,
    pub ability: String,
    /// Nature (Generation 3 on): index 0-24 in the games' order, and its name.
    pub nature: Option<(u8, String)>,
}

/// The router's plan against one enemy Pokémon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonPlan {
    /// Setup moves and how many times each is used against this Pokémon, in the route's order.
    pub setup: Vec<(String, u32)>,
    /// Highlighted moves and their number (1 first): the order to use them in.
    pub highlights: Vec<(String, u32)>,
}

impl RouteBattle {
    /// "Leader Whitney (Goldenrod City)"
    pub fn label(&self) -> String {
        if self.location.is_empty() { self.trainer.clone() } else { format!("{} ({})", self.trainer, self.location) }
    }

    /// Whether the plan says anything for this battle (setup or highlights).
    pub fn has_plan(&self) -> bool {
        !self.setup_before.is_empty() || self.plan.iter().any(|p| !p.setup.is_empty() || !p.highlights.is_empty())
    }
}

/// The router's data folder (its `config.json`'s `user_data_location`), where its saved routes and
/// custom gens are.
pub fn router_data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    let config = base.join("pkmn_xp_router").join("pkmn_xp_router").join("config.json");
    let raw: Value = serde_json::from_slice(&std::fs::read(config).ok()?).ok()?;
    let dir = PathBuf::from(raw.get("user_data_location")?.as_str()?);
    dir.is_dir().then_some(dir)
}

/// Where the router saves routes, if it can be found.
pub fn saved_routes_dir() -> Option<PathBuf> {
    router_data_dir().map(|d| d.join("saved_routes")).filter(|d| d.is_dir())
}

fn registry() -> Arc<xpr_data::Registry> {
    // The built-in data is compiled in; the path only names it.
    let raw = PathBuf::from("A:/pkmn_yellow_xp_router/raw_pkmn_data");
    let custom = router_data_dir().map(|d| d.join("custom_gens")).unwrap_or_default();
    let reg = Arc::new(xpr_data::Registry::new(raw, custom));
    // A custom gen that does not load only matters to routes that use it.
    let _ = reg.reload_all_custom_gens();
    reg
}

/// Read a route file.
pub fn load(path: &Path) -> Result<Route> {
    let text = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let raw: Value = serde_json::from_slice(&text).with_context(|| format!("{} is not a route file (not JSON)", path.display()))?;
    if raw.get("events").is_none() || raw.get("Version").is_none() {
        bail!("{} is not a router route (no events or version)", path.display());
    }
    let mut router = Router::new(registry());
    router.load(path, false).map_err(|e| anyhow::anyhow!("the router could not load {}: {e}", path.display()))?;
    let data = router.r#gen().cloned().context("the route has no game version")?;
    let version = router.pkmn_version.clone().unwrap_or_else(|| data.version_name().to_string());
    let generation = data.r#gen.number();

    // What the router's engine does not keep (`move_highlights` from older routes) is read from
    // the file itself, battle by battle in the same order.
    let mut raw_fights = Vec::new();
    collect_raw_fights(raw.get("events"), &mut raw_fights);

    let mut battles = Vec::new();
    let mut raw_at = 0usize;
    for gid in router.all_groups() {
        let Some(group) = router.group(gid) else { continue };
        let ed = &group.event_definition;
        let Some(td) = &ed.trainer_def else { continue };
        // The file's fight with the same trainer, from where the last one matched.
        let raw_fight = raw_fights[raw_at.min(raw_fights.len())..]
            .iter()
            .position(|f| f.get("trainer_name").and_then(Value::as_str).is_some_and(|n| n == td.trainer_name))
            .map(|k| {
                raw_at += k + 1;
                &raw_fights[raw_at - 1]
            });
        let Ok(Some(trainer)) = ed.get_first_trainer_obj(&data) else { continue };
        let Some(state) = router.init_state_of(gid).cloned() else { continue };
        let folder = router.parent_of(gid).and_then(|p| router.folder(p)).map(|f| f.name.clone()).unwrap_or_default();
        let party: Vec<(String, u8)> = trainer.pkmn.iter().map(|m| (m.name.clone(), m.level.clamp(1, 100) as u8)).collect();

        // Per enemy Pokémon, in party order.
        let mut plan = vec![MonPlan::default(); party.len()];
        for (slot, p) in plan.iter_mut().enumerate() {
            if let Some(c) = td.stat_stage_setup.get(slot) {
                p.setup = c.player.iter().filter_map(|(m, n)| n.trim().parse::<u32>().ok().filter(|&n| n > 0).map(|n| (m.clone(), n))).collect();
            }
        }
        // Highlights are kept in the order the router shows the enemies (its `mon_order`).
        if let Some(Value::Array(hl)) = raw_fight.and_then(|f| f.get("move_highlights")) {
            let order = display_order(&td.mon_order, party.len());
            for (display, entry) in hl.iter().enumerate() {
                let Some(&slot) = order.get(display) else { continue };
                if let Some(Value::Object(player)) = entry.get("player") {
                    let mut moves: Vec<(String, u32)> =
                        player.iter().filter_map(|(m, n)| n.as_u64().filter(|&n| n > 0).map(|n| (m.clone(), n as u32))).collect();
                    moves.sort_by_key(|(_, n)| *n);
                    plan[slot].highlights = moves;
                }
            }
        }
        let mon = route_mon(&state.solo_pkmn, generation);
        battles.push(RouteBattle {
            index: battles.len(),
            trainer: td.trainer_name.clone(),
            class: trainer.trainer_class.clone(),
            trainer_id: trainer.trainer_id,
            location: trainer.location.clone(),
            folder,
            disabled: !router.is_enabled(gid),
            double: trainer.double_battle || td.second_trainer_name_str().is_some(),
            party,
            mon,
            plan,
            setup_before: td.setup_moves.clone(),
        });
    }
    let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    Ok(Route { path: path.to_path_buf(), name, version, generation, battles })
}

/// Party slots in the order the router lists the enemies: `mon_order` gives each party slot's
/// place (1-based); empty means party order.
fn display_order(mon_order: &[i64], n: usize) -> Vec<usize> {
    if mon_order.len() != n || mon_order.iter().any(|&o| o < 1 || o as usize > n) {
        return (0..n).collect();
    }
    let mut slots: Vec<usize> = (0..n).collect();
    slots.sort_by_key(|&s| mon_order[s]);
    slots
}

/// Every `Fight Trainer` definition in the file's event tree, in order.
fn collect_raw_fights<'a>(events: Option<&'a Value>, out: &mut Vec<&'a Value>) {
    let Some(Value::Array(list)) = events else { return };
    for e in list {
        if e.get("Event Folder Name").is_some() || (e.get("events").is_some() && e.get("Fight Trainer").is_none()) {
            collect_raw_fights(e.get("events"), out);
        } else if let Some(f @ Value::Object(_)) = e.get("Fight Trainer") {
            out.push(f);
        }
    }
}

fn route_mon(p: &xpr_engine::SoloPokemon, generation: u8) -> RouteMon {
    let six = |s: &xpr_data::model::StatBlock| [s.hp, s.attack, s.defense, s.speed, s.special_attack, s.special_defense];
    let clamp_u32 = |v: i64| v.clamp(0, u32::MAX as i64) as u32;
    let mut moves: [String; 4] = Default::default();
    for (k, m) in p.move_list.iter().take(4).enumerate() {
        moves[k] = m.clone().unwrap_or_default();
    }
    let ivs = six(&p.dvs).map(|v| v.clamp(0, 31) as u16);
    let counted = six(&p.realized_stat_xp).map(clamp_u32);
    // The router's "unrealized" is the running total, the counted part included.
    let evs = six(&p.unrealized_stat_xp).map(clamp_u32);
    RouteMon {
        species: p.species_def.name.clone(),
        level: p.cur_level.clamp(1, 100) as u8,
        exp: clamp_u32(p.cur_xp),
        moves,
        pp_ups: p.pp_ups,
        ivs,
        evs_counted: counted,
        evs,
        held_item: p.held_item.clone().filter(|i| !i.trim().is_empty()),
        ability: p.ability.clone(),
        nature: (generation >= 3).then(|| (p.nature.value().clamp(0, 24) as u8, p.nature.display_name())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_order_follows_mon_order() {
        assert_eq!(display_order(&[], 3), vec![0, 1, 2]);
        assert_eq!(display_order(&[2, 1], 2), vec![1, 0]);
        // Broken orders fall back to party order.
        assert_eq!(display_order(&[1, 0], 2), vec![0, 1]);
    }

    /// Reads a real route when this PC has the router's data (skipped elsewhere).
    #[test]
    fn reads_a_saved_route() {
        let Some(dir) = saved_routes_dir() else { return };
        let path = dir.join("c-suicune-4-11829r.json");
        if !path.exists() {
            return;
        }
        let r = load(&path).unwrap();
        assert_eq!(r.generation, 2);
        let bugsy = r.battles.iter().find(|b| b.trainer == "Leader Bugsy").expect("Bugsy");
        assert!(bugsy.mon.level > 5 && !bugsy.mon.moves[0].is_empty(), "{:?}", bugsy.mon);
        assert!(bugsy.plan.iter().any(|p| p.highlights.iter().any(|(m, _)| m == "BubbleBeam")), "{:?}", bugsy.plan);
        let rival = r.battles.iter().find(|b| b.trainer == "Rival1 3 Chikorita").expect("rival");
        assert_eq!(rival.plan[0].highlights, vec![("Rain Dance".to_string(), 1), ("Surf".to_string(), 2)]);
    }
}
