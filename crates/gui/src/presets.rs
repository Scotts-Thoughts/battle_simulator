//! Plans saved from one enemy's card to put on another later (this trainer's or any other's), kept
//! in `presets.json` next to the prefs (%APPDATA%\battlesim).
//!
//! A preset is the card's section as strategy text under `default:`, so it reads like a strategy
//! and survives changes to the syntax tree; putting it on a card parses it and gives it that
//! card's target.

use crate::form::{FormCtx, Icon, display_name, icon_button};
use crate::issues::now;
use crate::prefs;
use crate::theme;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use strategy::ast::{Interrupt, Section, Target};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    /// The enemy the plan was saved from ("Snorlax"; empty for the default card), to list it
    /// first on that species' cards.
    #[serde(default)]
    pub species: String,
    /// The section as text, under `default:`.
    pub plan: String,
    #[serde(default)]
    pub saved: String,
}

impl Preset {
    pub fn new(name: &str, species: &str, section: &Section) -> Preset {
        let plan = Section { target: Target::Default, ..section.clone() }.to_string();
        Preset { name: name.trim().to_string(), species: species.to_string(), plan: plan.trim_end().to_string(), saved: now() }
    }

    /// The plan as a section for `target`.
    pub fn section(&self, target: &Target) -> Result<Section> {
        let mut s = strategy::parse(&self.plan).map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut sec = s.sections.drain(..).next().context("the preset has no plan")?;
        sec.target = target.clone();
        sec.line = 0;
        Ok(sec)
    }

    /// The moves of mine it uses that this Pokémon can't (not its own, nor one Mimic can copy).
    pub fn missing_moves(&self, ctx: &FormCtx) -> Vec<String> {
        let Ok(sec) = self.section(&Target::Default) else { return vec![] };
        // `best` is whichever attack is best, so any Pokémon has it.
        let knows = |n: &str| strategy::ast::is_best(n) || ctx.my_moves.iter().chain(&ctx.mimic_moves).any(|m| m.eq_ignore_ascii_case(n));
        let mut out: Vec<String> = Vec::new();
        let used = sec.steps.iter().flat_map(|s| s.moves()).chain(sec.interrupts.iter().filter(|i| !i.off).map(|i| &i.action)).chain(sec.fallback.as_ref());
        for m in used {
            let name = display_name(&m.name);
            if !knows(&name) && !out.iter().any(|o| o.eq_ignore_ascii_case(&name)) {
                out.push(name);
            }
        }
        out
    }
}

fn file() -> Option<PathBuf> {
    let d = prefs::dir()?;
    std::fs::create_dir_all(&d).ok()?;
    Some(d.join("presets.json"))
}

pub fn load() -> Vec<Preset> {
    let Some(f) = file() else { return vec![] };
    std::fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(presets: &[Preset]) -> Result<()> {
    let f = file().context("no folder for presets")?;
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(presets)?).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, &f).with_context(|| format!("writing {}", f.display()))?;
    Ok(())
}

/// Add a preset, replacing one with the same name (in its place in the list).
pub fn put(presets: &mut Vec<Preset>, p: Preset) {
    match presets.iter().position(|q| q.name.eq_ignore_ascii_case(&p.name)) {
        Some(i) => presets[i] = p,
        None => presets.push(p),
    }
}

pub enum Act {
    /// Put this preset's plan on the card (replacing what it had).
    Apply(usize),
    /// Save the card's plan under this name.
    Save(String),
    Delete(usize),
}

/// The Presets menu on an enemy's card: save the card's plan (when it has one) and put a saved
/// one on it. `species` is the card's enemy ("" for the default card).
pub fn menu(ui: &mut egui::Ui, id: egui::Id, presets: &[Preset], has_plan: bool, species: &str, ctx: &FormCtx) -> Option<Act> {
    let mut act = None;
    let r = theme::menu_button(ui, theme::ghost("Presets").small(), |ui| {
        ui.set_min_width(260.0);
        if has_plan {
            ui.label(egui::RichText::new("Save this card's plan as a preset").size(12.0).color(theme::MUTED));
            let name_id = id.with("preset-name");
            let mut name: String = ui.data(|d| d.get_temp(name_id)).unwrap_or_else(|| if species.is_empty() { "default".into() } else { species.to_string() });
            ui.horizontal(|ui| {
                let r = ui.add(theme::text_field(&mut name).hint_text("name").desired_width(170.0));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let exists = presets.iter().any(|p| p.name.eq_ignore_ascii_case(name.trim()));
                let label = if exists { "Replace" } else { "Save" };
                let ok = !name.trim().is_empty();
                let b = ui.add_enabled(ok, theme::ghost(label)).on_hover_text(if exists { "Replaces the preset with this name" } else { "Keep this plan to put on any card later" });
                if ok && (b.clicked() || enter) {
                    act = Some(Act::Save(name.trim().to_string()));
                    ui.close();
                }
            });
            ui.data_mut(|d| d.insert_temp(name_id, name));
            ui.separator();
        }
        if presets.is_empty() {
            ui.label(egui::RichText::new("No presets yet. Save one from a card that has a plan.").size(12.0).color(theme::FAINT));
            return;
        }
        // Those saved from this species first.
        let (this, other): (Vec<usize>, Vec<usize>) = (0..presets.len()).partition(|&i| !species.is_empty() && presets[i].species.eq_ignore_ascii_case(species));
        let confirm_id = id.with("preset-delete");
        let mut confirm: Option<usize> = ui.data(|d| d.get_temp(confirm_id));
        for (heading, list) in [(format!("Saved from {species}"), this), ("Other presets".to_string(), other)] {
            if list.is_empty() {
                continue;
            }
            let heading = if list.len() == presets.len() { if has_plan { "Put a preset on this card".into() } else { "Presets".into() } } else { heading };
            ui.label(egui::RichText::new(heading).size(12.0).color(theme::MUTED));
            for i in list {
                let p = &presets[i];
                let missing = p.missing_moves(ctx);
                ui.horizontal(|ui| {
                    let from = if p.species.is_empty() || p.species.eq_ignore_ascii_case(species) { String::new() } else { format!("  · from {}", p.species) };
                    let text = egui::RichText::new(format!("{}{from}", p.name)).color(if missing.is_empty() { theme::TEXT } else { theme::WARN });
                    let mut tip = p.plan.clone();
                    if !missing.is_empty() {
                        tip = format!("Uses moves this Pokémon doesn't have: {}\n\n{tip}", missing.join(", "));
                    }
                    tip.push_str(if has_plan { "\n\nReplaces this card's plan" } else { "\n\nGives this card this plan" });
                    if ui.add(egui::Button::new(text).frame(false)).on_hover_text(egui::RichText::new(tip).monospace()).clicked() {
                        act = Some(Act::Apply(i));
                        ui.close();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if confirm == Some(i) {
                            if ui.add(theme::danger("Delete").small()).clicked() {
                                act = Some(Act::Delete(i));
                                confirm = None;
                            }
                        } else if icon_button(ui, Icon::Cross, "Delete this preset") {
                            confirm = Some(i);
                        }
                    });
                });
            }
        }
        ui.data_mut(|d| d.insert_temp(confirm_id, confirm));
    });
    r.on_hover_text("Save this card's plan to reuse, or put a saved one on it");
    act
}

/// One `when … use` rule saved to put on any card with a click (its tile beside `+ when … use`),
/// kept in `rule_presets.json` next to `presets.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RulePreset {
    pub name: String,
    /// The rule as strategy text: `when <condition>: <move>` (always on).
    pub rule: String,
    #[serde(default)]
    pub saved: String,
}

impl RulePreset {
    pub fn new(name: &str, int: &Interrupt) -> RulePreset {
        let rule = Interrupt { off: false, line: 0, ..int.clone() }.to_string();
        RulePreset { name: name.trim().to_string(), rule, saved: now() }
    }

    /// The rule, ready to go on a card.
    pub fn interrupt(&self) -> Result<Interrupt> {
        let s = strategy::parse(&format!("default:\n  {}\n  best\n", self.rule)).map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut int = s.sections.into_iter().next().and_then(|sec| sec.interrupts.into_iter().next()).context("the preset has no rule")?;
        int.line = 0;
        Ok(int)
    }
}

fn rule_file() -> Option<PathBuf> {
    Some(file()?.with_file_name("rule_presets.json"))
}

pub fn load_rules() -> Vec<RulePreset> {
    let Some(f) = rule_file() else { return vec![] };
    std::fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save_rules(rules: &[RulePreset]) -> Result<()> {
    let f = rule_file().context("no folder for presets")?;
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(rules)?).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, &f).with_context(|| format!("writing {}", f.display()))?;
    Ok(())
}

/// Add a rule preset, replacing one with the same name (in its place in the list).
pub fn put_rule(rules: &mut Vec<RulePreset>, p: RulePreset) {
    match rules.iter().position(|q| q.name.eq_ignore_ascii_case(&p.name)) {
        Some(i) => rules[i] = p,
        None => rules.push(p),
    }
}

/// Asked for from a rule's Save button or a preset tile; carried out by the app once the form is
/// drawn (see [`take_rule_act`]).
#[derive(Clone, Debug)]
pub enum RuleAct {
    Save(RulePreset),
    Delete(String),
}

fn rule_act_id() -> egui::Id {
    egui::Id::new("rule-preset-act")
}

pub fn ask_rule_act(ctx: &egui::Context, act: RuleAct) {
    ctx.data_mut(|d| d.insert_temp(rule_act_id(), Some(act)));
}

pub fn take_rule_act(ctx: &egui::Context) -> Option<RuleAct> {
    ctx.data_mut(|d| d.remove_temp::<Option<RuleAct>>(rule_act_id())).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_preset_goes_back_on_any_card() {
        let s = strategy::parse("Snorlax:\n  off when in_ko_range(Body Slam) and my.hp% < 50: Rest\n  Return\n").unwrap();
        let p = RulePreset::new(" rest ", &s.sections[0].interrupts[0]);
        assert_eq!(p.name, "rest");
        assert!(p.rule.starts_with("when "));
        let int = p.interrupt().unwrap();
        assert!(!int.off);
        assert_eq!(int.action.name, "Rest");
        assert_eq!(int.cond, s.sections[0].interrupts[0].cond);
    }

    #[test]
    fn rule_presets_are_kept_between_launches() {
        prefs::use_temp_dir();
        let s = strategy::parse("Pikachu:\n  when my.hp% < 30: Rest\n  Return\n").unwrap();
        let mine = vec![RulePreset::new("heal", &s.sections[0].interrupts[0])];
        save_rules(&mine).unwrap();
        assert!(load_rules().iter().any(|p| p.name == "heal" && p.rule == mine[0].rule));
    }

    #[test]
    fn a_preset_goes_back_on_any_card() {
        let s = strategy::parse("Snorlax:\n  when in_ko_range(Body Slam): Rest\n  Attract\n  Curse to atk +6\n  Return\n  lose when my.hp% < 10\nPikachu: Return\n").unwrap();
        let p = Preset::new(" tank ", "Snorlax", &s.sections[0]);
        assert_eq!(p.name, "tank");
        assert!(p.plan.starts_with("default:"));
        let on = p.section(&Target::Slot(3)).unwrap();
        assert_eq!(on.target, Target::Slot(3));
        // The same plan as the card it came from.
        let again = Preset::new("tank", "Snorlax", &on);
        assert_eq!(again.plan, p.plan);
        assert_eq!(on.steps.len(), s.sections[0].steps.len());
        assert_eq!(on.interrupts.len(), 1);
        assert_eq!(on.lose.len(), 1);
    }

    #[test]
    fn saving_under_a_used_name_replaces_it() {
        let s = strategy::parse("Pikachu: Return\nEspeon: Attract, Return until KO\n").unwrap();
        let mut list = vec![];
        put(&mut list, Preset::new("finish", "Pikachu", &s.sections[0]));
        put(&mut list, Preset::new("other", "Pikachu", &s.sections[0]));
        put(&mut list, Preset::new("Finish", "Espeon", &s.sections[1]));
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Finish");
        assert_eq!(list[0].species, "Espeon");
    }

    #[test]
    fn moves_it_lacks_are_named() {
        let s = strategy::parse("Snorlax:\n  when my.hp% < 50: Rest\n  Curse, Return\n").unwrap();
        let p = Preset::new("x", "Snorlax", &s.sections[0]);
        let ctx = FormCtx { my_moves: vec!["Return".into(), "Curse".into()], my_kinds: vec![], foes: vec![], mimic_moves: vec![], mimic_kinds: vec![], mimic_picks: false, ..Default::default() };
        assert_eq!(p.missing_moves(&ctx), vec!["Rest".to_string()]);
    }

    #[test]
    fn presets_are_kept_between_launches() {
        prefs::use_temp_dir();
        let s = strategy::parse("Pikachu: Return until KO\n").unwrap();
        let mine = vec![Preset::new("kept", "Pikachu", &s.sections[0])];
        save(&mine).unwrap();
        assert!(load().iter().any(|p| p.name == "kept" && p.plan == mine[0].plan));
    }
}
