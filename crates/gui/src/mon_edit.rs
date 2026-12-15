//! Your Pokémon on the Battle tab, and changing it: level, stats, moves, PP, IVs, EVs, held item
//! and ability, each one click to edit. The change is written into the save state before every test
//! (`sim::edit`), so trying another move or more Speed needs no new save state.
//!
//! Changes are kept per save state between launches (`mon-edits.json` next to the prefs) and go
//! with a test into the queue and its results.

use crate::theme::Bold;
use crate::form::display_name;
use crate::prefs;
use crate::theme;
use sim::edit::{BadgeBoosts, EditRules, MonConfig, NATURES, nature_effect};
use sim::game::Game;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn store_file() -> Option<PathBuf> {
    Some(prefs::dir()?.join("mon-edits.json"))
}

fn load_store() -> BTreeMap<String, MonConfig> {
    store_file().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The change kept for a save state, if any.
pub fn saved_for(state: &str) -> Option<MonConfig> {
    load_store().remove(state.trim())
}

/// Keep (or, with `None`, forget) the change for a save state.
pub fn save_for(state: &str, mon: Option<&MonConfig>) {
    let Some(path) = store_file() else { return };
    let mut all = load_store();
    match mon {
        Some(m) => {
            all.insert(state.trim().to_owned(), m.clone());
        }
        None => {
            if all.remove(state.trim()).is_none() {
                return;
            }
        }
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(&all) {
        let _ = std::fs::write(path, text);
    }
}

/// A dropdown with a search box, for long lists (moves, items, abilities). True when changed.
pub(crate) fn search_combo(ui: &mut egui::Ui, id: egui::Id, selected: &str, options: &[(u16, String)], value: &mut u16, width: f32, original: u16) -> bool {
    search_combo_chained(ui, id, selected, options, value, width, original, false).changed
}

/// What a [`search_combo_chained`] did this frame.
#[derive(Clone, Copy, Default)]
pub(crate) struct Picked {
    /// The value changed.
    pub changed: bool,
    /// A choice was made (Enter in the search box or a click), the same value or not: the next
    /// field can open.
    pub chosen: bool,
}

/// [`search_combo`], opened (its search box ready to type in) when `open` is set, and saying
/// when a choice was made, for moving on to the next field.
#[allow(clippy::too_many_arguments)]
pub(crate) fn search_combo_chained(ui: &mut egui::Ui, id: egui::Id, selected: &str, options: &[(u16, String)], value: &mut u16, width: f32, original: u16, open: bool) -> Picked {
    let mut picked = None;
    let changed = *value != original;
    let text = egui::RichText::new(selected).color(if changed { theme::accent() } else { theme::TEXT });
    let combo = egui::ComboBox::from_id_salt(id).selected_text(text).width(width).height(320.0).show_ui(ui, |ui| {
        let key = id.with("filter");
        let mut filter: String = ui.data_mut(|d| d.get_temp(key)).unwrap_or_default();
        let sel_key = id.with("highlight");
        let mut sel: usize = ui.data_mut(|d| d.get_temp(sel_key)).unwrap_or(0);
        let matches = |filter: &str| -> Vec<&(u16, String)> {
            let f = sim::backend::normalize(filter);
            let mut hits: Vec<(bool, &(u16, String))> = options
                .iter()
                .filter_map(|o| {
                    let n = sim::backend::normalize(&o.1);
                    (f.is_empty() || n.contains(&f)).then(|| (!f.is_empty() && n.starts_with(&f), o))
                })
                .collect();
            if !f.is_empty() {
                hits.sort_by_key(|(prefix, _)| !*prefix);
            }
            hits.into_iter().map(|(_, o)| o).collect()
        };
        let before = matches(&filter).len();
        let mut moved = false;
        if before > 0 {
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                    sel = (sel + 1).min(before - 1);
                    moved = true;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    sel = sel.saturating_sub(1);
                    moved = true;
                }
            });
        }
        let old = filter.clone();
        let r = ui.add(theme::text_field(&mut filter).hint_text("search").desired_width(width.max(140.0)));
        if !r.has_focus() && filter.is_empty() {
            r.request_focus();
        }
        if filter != old {
            sel = 0;
        }
        let shown = matches(&filter);
        sel = sel.min(shown.len().saturating_sub(1));
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some((v, _)) = shown.get(sel) {
                picked = Some(*v);
                ui.close();
            }
        }
        ui.data_mut(|d| {
            d.insert_temp(key, filter.clone());
            d.insert_temp(sel_key, sel);
        });
        for (n, (v, name)) in shown.iter().enumerate() {
            let resp = ui.selectable_label(n == sel, name);
            if moved && n == sel {
                resp.scroll_to_me(None);
            }
            if resp.clicked() {
                picked = Some(*v);
            }
        }
    });
    if open {
        // egui 0.33 keeps ComboBox::widget_to_popup_id private; it is `id.with("popup")`.
        egui::Popup::open_id(ui.ctx(), combo.response.id.with("popup"));
        ui.ctx().request_repaint();
    }
    match picked {
        Some(v) => {
            let changed = v != *value;
            *value = v;
            ui.data_mut(|d| {
                d.remove::<String>(id.with("filter"));
                d.remove::<usize>(id.with("highlight"));
            });
            Picked { changed, chosen: true }
        }
        None => Picked::default(),
    }
}

/// The fields Enter (or picking from a list) moves through on Your Pokémon, in order: species,
/// level, item, then the four moves; after the fourth, nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Species,
    Level,
    Item,
    Move(usize),
}

/// The field after `f` in the Enter order, skipping the item where the game has none.
fn after(f: Field, items: bool) -> Option<Field> {
    match f {
        Field::Species => Some(Field::Level),
        Field::Level if items => Some(Field::Item),
        Field::Level | Field::Item => Some(Field::Move(0)),
        Field::Move(k) if k < 3 => Some(Field::Move(k + 1)),
        Field::Move(_) => None,
    }
}

/// A number that is one click (or a drag) to edit, in the accent colour when changed. A typed
/// number takes effect when the typing ends (Enter, Tab or a click elsewhere): what is half typed
/// ("2" on the way to "200" HP) would otherwise work out the rest from it, and HP now with it.
fn number<T: egui::emath::Numeric>(ui: &mut egui::Ui, value: &mut T, range: std::ops::RangeInclusive<T>, original: T, width: f32) -> bool {
    let changed = *value != original;
    let w = egui::DragValue::new(value).range(range).speed(0.25).update_while_editing(false);
    let r = ui.scope(|ui| {
        if changed {
            ui.visuals_mut().override_text_color = Some(theme::accent());
        }
        ui.add_sized([width, theme::CONTROL_H], w)
    });
    r.inner.on_hover_text("Click to type a value, or drag").changed()
}

/// The experience points, within what the level allows, with how many are left to the next level
/// and a button for one short of it (so the first experience the battle gives levels it up).
fn exp_editor(ui: &mut egui::Ui, game: &Game, original: &MonConfig, cfg: &mut MonConfig) -> bool {
    let Some((lo, hi)) = game.backend.exp_range(cfg.species, cfg.form, cfg.level) else { return false };
    // A change saved before the experience was kept: as the game would write it.
    let Some(mut exp) = cfg.exp.or(if cfg.level == original.level && cfg.species == original.species { original.exp } else { Some(lo) }) else { return false };
    let before = cfg.exp.unwrap_or(exp);
    exp = exp.clamp(lo, hi);
    ui.add_space(8.0);
    theme::caption(ui, "Exp");
    let changed = exp != original.exp.unwrap_or(exp) || cfg.level != original.level;
    let r = ui.scope(|ui| {
        if changed {
            ui.visuals_mut().override_text_color = Some(theme::accent());
        }
        ui.add_sized([72.0, theme::CONTROL_H], egui::DragValue::new(&mut exp).range(lo..=hi).speed(1.0).update_while_editing(false))
    });
    let level_note = if cfg.level >= 100 {
        "the most there is".to_string()
    } else {
        format!("level {} takes {lo} to {hi}; {} more reaches level {}", cfg.level, hi + 1 - exp, cfg.level + 1)
    };
    r.inner.on_hover_text(format!("Experience points: {level_note}. Click to type a value, or drag"));
    if cfg.level < 100 {
        ui.label(egui::RichText::new(format!("{} to L{}", hi + 1 - exp, cfg.level + 1)).size(11.5).color(theme::FAINT));
        if ui
            .add(theme::ghost("1 short").small())
            .on_hover_text(format!("{hi}: one point short of level {}, so the first knockout's experience levels it up", cfg.level + 1))
            .clicked()
        {
            exp = hi;
        }
    }
    cfg.exp = Some(exp);
    exp != before
}

/// HP now, to start the battle hurt: a number up to the max HP, and buttons for full, a half and
/// a third (where Overgrow, Blaze, Torrent and Swarm start). True if it changed.
fn hp_now_editor(ui: &mut egui::Ui, rules: &EditRules, original: &MonConfig, cfg: &mut MonConfig) -> bool {
    let (Some(was), max) = (original.hp, cfg.stats[0].max(1)) else { return false };
    // What the battle will start with, as the game is written.
    let shown = sim::edit::hp_to_write(cfg, was, original.stats[0]);
    let mut hp = shown;
    let mut set = None;
    ui.horizontal(|ui| {
        theme::caption(ui, "HP now");
        let r = ui.scope(|ui| {
            if shown != sim::edit::hp_to_write(original, was, original.stats[0]) || cfg.hp != original.hp {
                ui.visuals_mut().override_text_color = Some(theme::accent());
            }
            ui.add_sized([56.0, theme::CONTROL_H], egui::DragValue::new(&mut hp).range(1..=max).speed(0.5).update_while_editing(false))
        });
        if r.inner.on_hover_text("The HP your Pokémon starts the battle with. Click to type a value, or drag").changed() {
            set = Some(hp);
        }
        ui.label(egui::RichText::new(format!("/ {max}")).size(12.5).color(theme::MUTED));
        for (label, v, tip) in [
            ("Full", max, "Full HP".to_string()),
            ("1/2", (max / 2).max(1), format!("{}: half", (max / 2).max(1))),
            ("1/3", (max / 3).max(1), format!("{}: a third, where Overgrow, Blaze, Torrent and Swarm power up", (max / 3).max(1))),
        ] {
            if ui.add(theme::ghost(label).small()).on_hover_text(tip).clicked() {
                set = Some(v);
            }
        }
        if rules.abilities {
            ui.label(egui::RichText::new("Overgrow, Blaze, Torrent, Swarm: a third or less").size(11.5).color(theme::FAINT));
        }
    });
    match set {
        Some(v) if v != shown => {
            cfg.hp = Some(v.clamp(1, max));
            true
        }
        _ => false,
    }
}

/// Make `cfg` a `species` instead: back to the save state's own values for its own species;
/// otherwise the same level, IVs, EVs, item and nature, the species' latest four level-up moves at
/// that level (full PP), its first ability, the least experience for the level and full HP.
pub fn set_species(game: &Game, rules: &EditRules, original: &MonConfig, cfg: &mut MonConfig, species: u16) {
    if species == original.species {
        *cfg = original.clone();
        return;
    }
    cfg.species = species;
    cfg.form = 0;
    let mut moves: Vec<u16> = Vec::new();
    for (level, mv) in game.backend.learnset(species, 0) {
        if level <= cfg.level && mv != 0 {
            moves.retain(|&m| m != mv);
            moves.push(mv);
        }
    }
    let start = moves.len().saturating_sub(4);
    let moves = &moves[start..];
    // A species that learns nothing by this level keeps the moves it had.
    if !moves.is_empty() {
        cfg.moves = std::array::from_fn(|k| moves.get(k).copied().unwrap_or(0));
        cfg.pp = std::array::from_fn(|k| if cfg.moves[k] == 0 { 0 } else { game.data.moves.get(cfg.moves[k] as usize).map(|m| m.pp).unwrap_or(0) });
    }
    if rules.abilities {
        cfg.ability = game.backend.species_abilities(species).first().copied().unwrap_or(0);
    }
    cfg.exp = game.backend.exp_range(species, 0, cfg.level).map(|(lo, _)| lo);
    cfg.normalize(rules);
    cfg.stats = game.backend.calc_stats(cfg);
    cfg.hp = Some(cfg.stats[0]);
}

/// What the editor did this frame.
#[derive(Default)]
pub struct Outcome {
    pub changed: bool,
    pub reset: bool,
}

/// The editor for `cfg`, starting from `original` (the save state's own values). `cfg` is kept
/// normalized; level, IV and EV changes work the stats out again.
/// `badges`: the boosts the battle gives your Pokémon, shown under the stats.
pub fn editor(ui: &mut egui::Ui, game: &Game, original: &MonConfig, cfg: &mut MonConfig, badges: Option<BadgeBoosts>) -> Outcome {
    let rules: EditRules = game.backend.edit_rules();
    let mut out = Outcome::default();
    let dvs = rules.uses_dvs();
    // Columns: HP, Atk, Def, Spe, SpA, SpD (Generation 1: Spc) as indices into the stat arrays.
    let cols: Vec<(usize, &str)> = if rules.split_special {
        vec![(0, "HP"), (1, "Atk"), (2, "Def"), (3, "Spe"), (4, "SpA"), (5, "SpD")]
    } else {
        vec![(0, "HP"), (1, "Atk"), (2, "Def"), (3, "Spe"), (4, "Spc")]
    };
    let nature = cfg.nature.and_then(nature_effect);
    let mut stats_by_hand = false;
    let mut recompute = false;
    // Enter (or picking from a list) moves on: species, level, item, the four moves. The field to
    // open this frame was set by the one before it last frame.
    let chain = ui.id().with("enter-chain");
    let open: Option<Field> = ui.data_mut(|d| {
        let f = d.get_temp::<Field>(chain);
        d.remove::<Field>(chain);
        f
    });
    let mut next: Option<Field> = None;
    let advance = |next: &mut Option<Field>, from: Field| *next = after(from, rules.items);

    // Species: another Pokémon in the same place, at the same level.
    let species = game.backend.species_list();
    if !species.is_empty() {
        ui.horizontal_wrapped(|ui| {
            theme::caption(ui, "Species");
            let mut list: Vec<(u16, String)> = species.iter().map(|(i, n)| (*i, display_name(n))).collect();
            list.sort_by(|a, b| a.1.cmp(&b.1));
            let mut picked = cfg.species;
            let label = display_name(game.data.species_name(cfg.species));
            let r = search_combo_chained(ui, ui.id().with("species"), &label, &list, &mut picked, 150.0, original.species, open == Some(Field::Species));
            if r.changed {
                set_species(game, &rules, original, cfg, picked);
                out.changed = true;
            }
            if r.chosen {
                advance(&mut next, Field::Species);
            }
            if cfg.species != original.species {
                ui.label(egui::RichText::new(format!("instead of {}", display_name(game.data.species_name(original.species)))).size(11.5).color(theme::FAINT))
                    .on_hover_text("Your Pokémon becomes this species at the same level, with its own latest level-up moves and the same IVs, EVs, item and nature. Works from a state saved in the overworld or at the start of a battle (as Load replay makes them)");
            }
        });
    }

    // Level, item, ability and nature.
    {
        ui.horizontal_wrapped(|ui| {
            theme::caption(ui, "Level");
            let mut level = cfg.level as i64;
            let r = ui.scope(|ui| {
                if cfg.level != original.level {
                    ui.visuals_mut().override_text_color = Some(theme::accent());
                }
                theme::stepper_focus(ui, &mut level, 1..=100, "", "", open == Some(Field::Level))
            });
            r.response.on_hover_text(format!("The stats are worked out again from the {} at the new level", if dvs { "DVs and stat exp" } else { "IVs, EVs and nature" }));
            if r.inner.entered {
                advance(&mut next, Field::Level);
            }
            if r.inner.changed && level as u8 != cfg.level {
                cfg.level = level as u8;
                // A new level starts at the least experience it takes; back at the save state's
                // level, at the save state's own experience again.
                cfg.exp = if cfg.level == original.level && cfg.species == original.species { original.exp } else { game.backend.exp_range(cfg.species, cfg.form, cfg.level).map(|(lo, _)| lo) };
                recompute = true;
            }
            out.changed |= exp_editor(ui, game, original, cfg);
            // Generation 2 keeps no gender: the game works it out from the Attack DV each time.
            if let Some(g) = game.backend.gender(cfg) {
                ui.add_space(8.0);
                theme::caption(ui, "Gender");
                let changed = game.backend.gender(original).is_some_and(|o| o != g);
                let color = if changed { theme::accent() } else { theme::MUTED };
                let tip = if dvs {
                    "From the Attack DV and the species' gender ratio, as the game works it out (female at an Attack DV of 1 or less for 87.5% male species, 3 or less for 75%, 7 or less for 50%, 11 or less for 25%). Change the Attack DV to change it"
                } else {
                    "As the game works it out"
                };
                ui.label(egui::RichText::new(format!("{} {}", g.symbol(), g.name())).size(12.5).color(color)).on_hover_text(tip);
            }
            if rules.items {
                ui.add_space(8.0);
                theme::caption(ui, "Item");
                let mut items: Vec<(u16, String)> = vec![(0, "(none)".into())];
                items.extend(game.data.items.iter().enumerate().skip(1).filter(|(_, n)| !n.is_empty() && *n != "?" && !n.starts_with("???")).map(|(i, n)| (i as u16, display_name(n))));
                let label = if cfg.item == 0 { "(none)".to_string() } else { display_name(game.data.item_name(cfg.item)) };
                let r = search_combo_chained(ui, ui.id().with("item"), &label, &items, &mut cfg.item, 150.0, original.item, open == Some(Field::Item));
                out.changed |= r.changed;
                if r.chosen {
                    advance(&mut next, Field::Item);
                }
            }
            if rules.abilities {
                ui.add_space(8.0);
                theme::caption(ui, "Ability");
                let own = game.backend.species_abilities(cfg.species);
                let mut list: Vec<(u16, String)> = own.iter().map(|&a| (a, display_name(game.data.ability_name(a)))).collect();
                if rules.any_ability {
                    let mut rest: Vec<(u16, String)> = game.data.abilities.iter().enumerate().skip(1).filter(|(i, n)| !n.is_empty() && !own.contains(&(*i as u16))).map(|(i, n)| (i as u16, display_name(n))).collect();
                    rest.sort_by(|a, b| a.1.cmp(&b.1));
                    list.extend(rest);
                }
                let label = display_name(game.data.ability_name(cfg.ability));
                let r = search_combo(ui, ui.id().with("ability"), &label, &list, &mut cfg.ability, 130.0, original.ability);
                out.changed |= r;
                if !rules.any_ability {
                    ui.label(egui::RichText::new("(the species' own)").size(11.5).color(theme::FAINT))
                        .on_hover_text("Generation 3 stores which of the species' two abilities it has, so only those can be picked");
                }
            }
            if let Some(n) = cfg.nature {
                ui.add_space(8.0);
                theme::caption(ui, "Nature");
                let name = |k: u8| match nature_effect(k) {
                    Some((up, down)) => {
                        const S: [&str; 5] = ["Atk", "Def", "Spe", "SpA", "SpD"];
                        format!("{} (+{} −{})", NATURES[k as usize % 25], S[up], S[down])
                    }
                    None => format!("{} (neutral)", NATURES[k as usize % 25]),
                };
                let mut list: Vec<(u16, String)> = (0..25u8).map(|k| (k as u16, name(k))).collect();
                list.sort_by(|a, b| a.1.cmp(&b.1));
                let mut v = n as u16 % 25;
                let was = original.nature.unwrap_or(n) as u16 % 25;
                if search_combo(ui, ui.id().with("nature"), &name(n), &list, &mut v, 170.0, was) {
                    cfg.nature = Some(v as u8);
                    recompute = true;
                }
            }
        });
        ui.add_space(4.0);
    }

    // Stats, IVs and EVs: one column per stat.
    let (iv_name, ev_name) = if dvs { ("DV", "Stat exp") } else { ("IV", "EV") };
    egui::Grid::new(ui.id().with("stats")).num_columns(cols.len() + 1).spacing([6.0, 3.0]).show(ui, |ui| {
        ui.label("");
        for &(k, name) in &cols {
            let tint = match nature {
                Some((up, _)) if k >= 1 && up == k - 1 => theme::GOOD,
                Some((_, down)) if k >= 1 && down == k - 1 => theme::BAD,
                _ => theme::MUTED,
            };
            ui.label(egui::RichText::new(name).size(12.0).bold().color(tint));
        }
        ui.end_row();

        ui.label(egui::RichText::new("Stat").size(12.0).color(theme::MUTED)).on_hover_text("Max HP and the stats as the party holds them, before badge boosts. Typing one sets it as it is; changing an IV or EV works them all out again.");
        for &(k, _) in &cols {
            let max = if rules.generation <= 2 { 999 } else { 9999 };
            if number(ui, &mut cfg.stats[k], 1..=max, original.stats[k], 46.0) {
                if !rules.split_special && k == 4 {
                    cfg.stats[5] = cfg.stats[4];
                }
                stats_by_hand = true;
            }
        }
        ui.end_row();

        // The same stats with this battle's badge boosts, greyed: what the battle works with.
        if let Some(b) = badges.filter(|b| b.any()) {
            let tip = if b.in_battle_stats() {
                "The stats with the badge boosts the battle gives them (an eighth more for each badge's stat, up to 999), as the game writes them when the battle starts"
            } else {
                "The stats with the badge boosts (a tenth more for each badge's stat). The game applies them in the damage formula and turn order; the stats themselves stay as above"
            };
            ui.label(egui::RichText::new("Badges").size(12.0).color(theme::FAINT)).on_hover_text(tip);
            let boosted = b.apply([cfg.stats[1], cfg.stats[2], cfg.stats[3], cfg.stats[4], cfg.stats[5]]);
            for &(k, _) in &cols {
                let text = if k == 0 { String::new() } else { boosted[k - 1].to_string() };
                ui.label(egui::RichText::new(text).size(12.5).color(theme::FAINT)).on_hover_text(tip);
            }
            ui.end_row();
        }

        ui.label(egui::RichText::new(iv_name).size(12.0).color(theme::MUTED))
            .on_hover_text(if dvs { "0-15. The HP DV is made of the others' lowest bits, and Special is one DV." } else { "0-31." });
        for &(k, _) in &cols {
            if dvs && k == 0 {
                ui.label(egui::RichText::new(cfg.ivs[0].to_string()).size(12.5).color(theme::FAINT)).on_hover_text("Follows from the other DVs");
                continue;
            }
            if number(ui, &mut cfg.ivs[k], 0..=rules.iv_max, original.ivs[k], 46.0) {
                recompute = true;
            }
        }
        ui.end_row();

        ui.label(egui::RichText::new(ev_name).size(12.0).color(theme::MUTED))
            .on_hover_text(if dvs { "0-65535 per stat; Special is one value." } else { "0-255 per stat, 510 in all." });
        for &(k, _) in &cols {
            if number(ui, &mut cfg.evs[k], 0..=rules.ev_max, original.evs[k], 46.0) {
                recompute = true;
            }
        }
        ui.end_row();
    });
    if let Some(cap) = rules.ev_total {
        let total: u32 = cfg.evs.iter().map(|&e| e as u32).sum();
        if total > cap {
            ui.label(egui::RichText::new(format!("EVs total {total}, more than the game's {cap}")).size(12.0).color(theme::WARN));
        }
    }
    ui.add_space(2.0);
    out.changed |= hp_now_editor(ui, &rules, original, cfg);
    ui.add_space(4.0);

    // Moves and PP.
    let mut moves: Vec<(u16, String)> = vec![(0, "(none)".into())];
    let mut named: Vec<(u16, String)> = game.data.moves.iter().skip(1).filter(|m| !m.name.is_empty()).map(|m| (m.id, display_name(&m.name))).collect();
    named.sort_by(|a, b| a.1.cmp(&b.1));
    moves.extend(named);
    ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let w = ((ui.available_width() - 3.0 * gap) / 4.0).max(90.0);
        for s in 0..4 {
            ui.vertical(|ui| {
                ui.set_width(w);
                let label = if cfg.moves[s] == 0 { "(none)".to_string() } else { display_name(game.data.move_name(cfg.moves[s])) };
                let before = cfg.moves[s];
                // The first slot always holds a move.
                let list = if s == 0 { &moves[1..] } else { &moves[..] };
                let r = search_combo_chained(ui, ui.id().with(("move", s)), &label, list, &mut cfg.moves[s], w - 8.0, original.moves[s], open == Some(Field::Move(s)));
                if r.changed {
                    // A new move starts with its full PP (without PP Ups).
                    cfg.pp[s] = if cfg.moves[s] == 0 { 0 } else { game.data.moves.get(cfg.moves[s] as usize).map(|m| m.pp).unwrap_or(0) };
                    out.changed |= cfg.moves[s] != before;
                }
                if r.chosen {
                    advance(&mut next, Field::Move(s));
                }
                if cfg.moves[s] != 0 {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("PP").size(12.0).color(theme::MUTED));
                        out.changed |= number(ui, &mut cfg.pp[s], 0..=if dvs { 63 } else { 64 }, original.pp[s], 40.0);
                    });
                }
            });
        }
    });

    if let Some(f) = next {
        ui.data_mut(|d| d.insert_temp(chain, f));
        ui.ctx().request_repaint();
    }
    if recompute {
        cfg.normalize(&rules);
        cfg.stats = game.backend.calc_stats(cfg);
        out.changed = true;
    }
    if stats_by_hand {
        out.changed = true;
    }
    if out.changed {
        cfg.normalize(&rules);
    }
    if cfg != original {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Changed values are in this colour; this variant's tests use them.").size(12.0).color(theme::accent()));
            if ui.add(theme::ghost("Reset to the save state")).clicked() {
                *cfg = original.clone();
                out.reset = true;
                out.changed = true;
            }
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::game::{GameKind, GamePaths};

    #[test]
    fn enter_moves_through_species_level_item_and_the_moves() {
        let mut order = vec![Field::Species];
        while let Some(f) = after(*order.last().unwrap(), true) {
            order.push(f);
        }
        assert_eq!(order, [Field::Species, Field::Level, Field::Item, Field::Move(0), Field::Move(1), Field::Move(2), Field::Move(3)]);
        assert_eq!(after(Field::Level, false), Some(Field::Move(0)), "no items in Generation 1");
    }

    /// Lay out the editor for one frame without a window (games whose ROM is on this PC).
    #[test]
    fn the_editor_lays_out_for_every_generation() {
        for kind in [GameKind::Red, GameKind::Crystal, GameKind::Emerald, GameKind::Platinum] {
            let Ok(game) = Game::load(&GamePaths::for_game(kind)) else { continue };
            let species = game.data.find_species(match kind {
                GameKind::Red => "NIDOKING",
                GameKind::Crystal => "JIGGLYPUFF",
                _ => "SNORLAX",
            });
            let rules = game.backend.edit_rules();
            let mut original = MonConfig {
                species: species.unwrap(),
                level: 50,
                exp: None,
                stats: [0; 6],
                hp: Some(1),
                moves: [game.data.find_move("Tackle").unwrap().id, 0, 0, 0],
                pp: [35, 0, 0, 0],
                ivs: [rules.iv_max; 6],
                evs: [0; 6],
                item: 0,
                ability: game.backend.species_abilities(species.unwrap()).first().copied().unwrap_or(0),
                nature: (rules.generation >= 3).then_some(3),
                form: 0,
                benched: Vec::new(),
            };
            original.normalize(&rules);
            original.stats = game.backend.calc_stats(&original);
            assert!(original.stats.iter().all(|&s| s > 0), "{kind:?}: {:?}", original.stats);
            let mut cfg = original.clone();
            cfg.ivs[1] = 0;
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 600.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let out = editor(ui, &game, &original, &mut cfg, Some(sim::edit::BadgeBoosts::Gen3 { badges: 0xff }));
                    assert!(!out.changed && !out.reset);
                });
            });
        }
    }
}
