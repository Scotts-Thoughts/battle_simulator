//! A route's battle in battlesim's terms, for a loaded battle: which of the route's battles it is,
//! your Pokémon as the route has it there ([`MonConfig`]), and a strategy from the route's plan.

use crate::{Route, RouteBattle, RouteMon};
use anyhow::{Result, bail};
use sim::backend::{BattleInfo, normalize};
use sim::edit::MonConfig;
use sim::game::Game;

/// A species name as both sides spell it: letters and digits, upper case, with the Nidoran signs
/// and the router's "F"/"M" spellings dropped.
fn species_key(name: &str) -> String {
    let n = normalize(name);
    match n.as_str() {
        "NIDORANF" | "NIDORANM" => "NIDORAN".into(),
        _ => n,
    }
}

/// The game's number for a species the router names, `ours` when that is the one it names (the
/// Nidoran are told apart by their sign, or the router's F or M).
pub fn species_id(game: &Game, name: &str, ours: u16) -> Option<u16> {
    // Letters and digits, and which Nidoran.
    let key = |name: &str| {
        let female = name.contains('♀') || normalize(name) == "NIDORANF";
        (species_key(name), species_key(name) == "NIDORAN" && female)
    };
    let want = key(name);
    if key(game.data.species_name(ours)) == want {
        return Some(ours);
    }
    game.backend.species_list().into_iter().find(|(_, n)| key(n) == want).map(|(i, _)| i)
}

/// How sure a match is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fit {
    /// The same Pokémon at the same levels, in the same order.
    Exact,
    /// The same Pokémon in the same order, at other levels (a patched build, a rematch).
    Species,
}

/// The route's battles against `party` (species and level, in party order), in route order and
/// turned-on ones only if there are any, and how sure the match is.
pub fn candidates(route: &Route, party: &[(String, u8)]) -> Option<(Vec<usize>, Fit)> {
    let ours: Vec<(String, u8)> = party.iter().map(|(s, l)| (species_key(s), *l)).collect();
    let pick = |fit: Fit| -> Vec<usize> {
        let same = |b: &RouteBattle| {
            b.party.len() == ours.len()
                && b.party.iter().zip(&ours).all(|((s, l), (os, ol))| species_key(s) == *os && (fit == Fit::Species || l == ol))
        };
        let on: Vec<usize> = route.battles.iter().filter(|b| same(b) && !b.disabled).map(|b| b.index).collect();
        if on.is_empty() { route.battles.iter().filter(|b| same(b)).map(|b| b.index).collect() } else { on }
    };
    [Fit::Exact, Fit::Species].into_iter().map(|f| (pick(f), f)).find(|(l, _)| !l.is_empty())
}

/// Which of the route's battles a battle against `info`'s trainer is: the first in the route
/// with this party. `None` if the route has no battle with this party.
pub fn find_battle(route: &Route, game: &Game, info: &BattleInfo) -> Option<(usize, Fit)> {
    let party: Vec<(String, u8)> = info.foe_party.iter().map(|m| (game.data.species_name(m.species).to_string(), m.level)).collect();
    candidates(route, &party).map(|(l, f)| (l[0], f))
}

/// The route's battle for each of a replay's battles (their parties, in the order they were
/// fought). The route and the replay go the same way, so each takes the first fitting battle at or
/// after the one before; a battle fought again (a retry) maps back to the same one.
pub fn match_in_order(route: &Route, parties: &[Vec<(String, u8)>]) -> Vec<Option<(usize, Fit)>> {
    let mut at = 0usize;
    parties
        .iter()
        .map(|party| {
            let (list, fit) = candidates(route, party)?;
            let i = list.iter().copied().find(|&i| i >= at).unwrap_or_else(|| *list.last().unwrap());
            at = at.max(i);
            Some((i, fit))
        })
        .collect()
}

/// A party as `battles` lists it ("PIDGEY L7, PIDGEOTTO L9") as species and levels.
pub fn parse_party(text: &str) -> Vec<(String, u8)> {
    text.split(", ")
        .filter_map(|m| {
            let (name, level) = m.trim().rsplit_once(" L")?;
            Some((name.trim().to_string(), level.trim().parse().ok()?))
        })
        .collect()
}

/// Your Pokémon as the route has it, over `lead` (the state's own, which keeps what the route does
/// not say: nature, form, the PP of a move the route agrees on). Notes say what could not be done.
pub fn mon_config(game: &Game, lead: &MonConfig, m: &RouteMon) -> Result<(MonConfig, Vec<String>)> {
    let dex = &game.data;
    let b = &*game.backend;
    let rules = b.edit_rules();
    let mut notes = Vec::new();
    let ours = dex.species_name(lead.species);
    if species_key(ours) != species_key(&m.species) {
        bail!("the route has {} here, but this battle's Pokémon is {}", m.species, ours);
    }
    let mut cfg = lead.clone();
    cfg.level = m.level;
    // Experience as the route has it, kept within the level.
    cfg.exp = Some(match b.exp_range(cfg.species, cfg.form, cfg.level) {
        Some((lo, hi)) => m.exp.clamp(lo, hi),
        None => m.exp,
    });
    for k in 0..4 {
        let name = m.moves[k].trim();
        if name.is_empty() {
            cfg.moves[k] = 0;
            cfg.pp[k] = 0;
            continue;
        }
        let Some(info) = dex.find_move(name) else {
            notes.push(format!("the route's move {name} is not in this game; slot {} kept as it was", k + 1));
            continue;
        };
        let full = full_pp(info.pp, m.pp_ups[k], rules.generation);
        cfg.moves[k] = info.id;
        cfg.pp[k] = full;
    }
    // DVs/IVs; stat experience/EVs: the stats count what had been gained at the last level-up,
    // the Pokémon carries all of it.
    for k in 0..6 {
        cfg.ivs[k] = m.ivs[k].min(rules.iv_max as u16) as u8;
        cfg.evs[k] = m.evs_counted[k].min(rules.ev_max as u32) as u16;
    }
    if rules.items {
        cfg.item = match &m.held_item {
            None => 0,
            Some(name) => match dex.find_item(name) {
                Some(id) => id,
                None => {
                    notes.push(format!("the route's held item {name} is not in this game; kept {}", dex.item_name(lead.item)));
                    lead.item
                }
            },
        };
    }
    if rules.abilities && !m.ability.trim().is_empty() {
        let want = normalize(&m.ability);
        let found = dex.abilities.iter().position(|a| normalize(a) == want).map(|i| i as u16);
        match found {
            Some(id) if rules.any_ability || b.species_abilities(cfg.species).contains(&id) => cfg.ability = id,
            Some(_) => notes.push(format!("{} cannot have {} here; ability kept", ours, m.ability)),
            None => notes.push(format!("the route's ability {} is not in this game; ability kept", m.ability)),
        }
    }
    if let (Some((route_nature, name)), Some(ours)) = (&m.nature, cfg.nature)
        && *route_nature != ours
    {
        notes.push(format!("the route's nature is {name}, this Pokémon's is another (the nature cannot be changed); stats use this Pokémon's"));
    }
    cfg.normalize(&rules);
    cfg.stats = b.calc_stats(&cfg);
    for k in 0..6 {
        cfg.evs[k] = m.evs[k].min(rules.ev_max as u32) as u16;
    }
    cfg.normalize(&rules);
    Ok((cfg, notes))
}

/// A move's PP with `ups` PP Ups: a fifth of the base more each (61 at most in Generations 1-2,
/// whose PP byte keeps the ups in its top bits).
fn full_pp(base: u8, ups: u8, generation: u8) -> u8 {
    let pp = base as u32 + (base as u32 / 5) * ups.min(3) as u32;
    pp.min(if generation <= 2 { 61 } else { 64 }) as u8
}

/// "Pikachu", "Body Slam": a name as the app writes it (as `gui::form::display_name`).
fn title(name: &str) -> String {
    let mut out = String::new();
    let mut start = true;
    for c in name.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.extend(c.to_lowercase());
        }
        start = c == ' ' || c == '-';
    }
    out
}

/// A strategy for `info` from the route's plan for `battle`, one section per enemy Pokémon: the
/// setup moves the route uses against it (and, against the first, the setup done before the
/// fight), then its highlighted moves in their order, then `best`: the best attack each turn (see
/// `strategy::best`). `my_moves` are your Pokémon's moves as it will fight. Notes say what was left
/// out. The text has no header line.
pub fn strategy_text(game: &Game, info: &BattleInfo, battle: &RouteBattle, my_moves: [u16; 4]) -> (String, Vec<String>) {
    let dex = &game.data;
    let mut notes = Vec::new();
    let n = info.foe_party.len();
    let order: Vec<usize> = {
        let o: Vec<usize> = info.foe_order.iter().map(|&i| i as usize).filter(|&i| i < n).collect();
        if o.len() == n { o } else { (0..n).collect() }
    };
    // A move of mine by the route's name for it.
    let mine = |name: &str| -> Option<String> {
        let m = dex.find_move(name)?;
        my_moves.contains(&m.id).then(|| title(&m.name))
    };
    let damaging = |name: &str| dex.find_move(name).is_some_and(|m| m.power > 0 || m.variable_power);
    let mut lines = vec![format!("# from the route \"{}\": {}", battle.trainer, battle.label())];
    let mut done = std::collections::HashSet::new();
    for (pos, &slot) in order.iter().enumerate() {
        let species = info.foe_party[slot].species;
        let duplicate = info.foe_party.iter().filter(|m| m.species == species).count() > 1;
        let target = if duplicate { format!("#{}", slot + 1) } else { title(dex.species_name(species)) };
        if !duplicate && !done.insert(species) {
            continue;
        }
        let plan = battle.plan.get(slot).cloned().unwrap_or_default();
        let mut steps: Vec<String> = Vec::new();
        let mut setup: Vec<(String, u32)> = Vec::new();
        if pos == 0 {
            for m in &battle.setup_before {
                match setup.iter_mut().find(|(x, _)| x == m) {
                    Some(e) => e.1 += 1,
                    None => setup.push((m.clone(), 1)),
                }
            }
        }
        setup.extend(plan.setup.iter().cloned());
        let mut used = Vec::new();
        for (m, count) in &setup {
            match mine(m) {
                Some(name) => {
                    steps.push(if *count > 1 { format!("{name} x{count}") } else { name.clone() });
                    used.push(normalize(m));
                }
                None => notes.push(format!("{target}: the route sets up with {m}, which your Pokémon does not know here; left out")),
            }
        }
        let mut last_damaging = false;
        for (m, _) in &plan.highlights {
            if used.contains(&normalize(m)) {
                continue;
            }
            match mine(m) {
                Some(name) => {
                    steps.push(name);
                    last_damaging = damaging(m);
                }
                None => notes.push(format!("{target}: the route highlights {m}, which your Pokémon does not know here; left out")),
            }
        }
        if !last_damaging {
            steps.push("best".into());
        }
        lines.push(format!("{target}: {}", steps.join(", ")));
    }
    (lines.join("\n") + "\n", notes)
}

/// The battles of the route as a short list, for a picker: "12. Leader Whitney (Goldenrod City)".
pub fn battle_list(route: &Route) -> Vec<String> {
    route.battles.iter().map(|b| format!("{}. {}", b.index + 1, b.label())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battle(index: usize, party: &[(&str, u8)]) -> RouteBattle {
        RouteBattle {
            index,
            trainer: format!("T{index}"),
            class: String::new(),
            trainer_id: 0,
            location: String::new(),
            folder: String::new(),
            disabled: false,
            double: false,
            party: party.iter().map(|(s, l)| (s.to_string(), *l)).collect(),
            mon: RouteMon::default(),
            plan: vec![],
            setup_before: vec![],
        }
    }

    #[test]
    fn replay_battles_match_in_route_order() {
        let rival = [("Gastly", 12), ("Zubat", 14)];
        let route = Route {
            path: Default::default(),
            name: String::new(),
            version: String::new(),
            generation: 2,
            battles: vec![battle(0, &rival), battle(1, &[("Pidgey", 7)]), battle(2, &rival), battle(3, &[("Onix", 10)])],
        };
        let p = |x: &[(&str, u8)]| x.iter().map(|(s, l)| (s.to_string(), *l)).collect::<Vec<_>>();
        // The rival twice (a retry), Pidgey, the rival again (the route's second rival battle),
        // an Onix at another level, and someone not in the route.
        let got = match_in_order(&route, &[p(&rival), p(&rival), p(&[("Pidgey", 7)]), p(&rival), p(&[("Onix", 12)]), p(&[("Mew", 5)])]);
        assert_eq!(got, vec![Some((0, Fit::Exact)), Some((0, Fit::Exact)), Some((1, Fit::Exact)), Some((2, Fit::Exact)), Some((3, Fit::Species)), None]);
        assert_eq!(parse_party("PIDGEY L7, MR.MIME L12"), vec![("PIDGEY".to_string(), 7), ("MR.MIME".to_string(), 12)]);
    }

    #[test]
    fn names_and_pp() {
        assert_eq!(title("BODY SLAM"), "Body Slam");
        assert_eq!(title("NIDORAN♀"), "Nidoran♀");
        assert_eq!(species_key("Nidoran F"), species_key("NIDORAN♀"));
        assert_eq!(full_pp(40, 3, 1), 61);
        assert_eq!(full_pp(35, 3, 3), 56);
        assert_eq!(full_pp(15, 0, 2), 15);
    }
}
