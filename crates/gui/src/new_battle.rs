//! New battle, on 1 Load: any Pokémon against any trainer, with no save state of yours ("Duskull
//! against Falkner in HeartGold"). Pick a ROM from the library, a trainer (the major battles
//! first, in the router's colours), your Pokémon, its level and the badges; the game then sets the
//! battle up itself (`sim::new_battle`): a new game played once per ROM, your Pokémon in the
//! party, the battle started from the ROM's trainer data. The state that makes loads like any
//! other, so 2 Configure changes your Pokémon further (IVs, EVs, moves, item, species again).

use crate::form::display_name;
use crate::mon_edit::search_combo;
use crate::theme;
use crate::theme::Bold;
use anyhow::Result;
use sim::game::Game;
use sim::new_battle::{self, NewBattle, Trainer};
use sim::roms;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

#[derive(Default)]
pub struct NewBattleView {
    /// The ROM picked, and its game once loaded.
    rom: Option<PathBuf>,
    game: Option<Arc<Game>>,
    loading: Option<JoinHandle<Result<Arc<Game>>>>,
    scanning: Option<JoinHandle<Arc<roms::Library>>>,
    trainers: Vec<Trainer>,
    trainer: Option<usize>,
    filter: String,
    all_trainers: bool,
    species: u16,
    level: u8,
    moves: [u16; 4],
    badges: u8,
    making: Option<JoinHandle<Result<PathBuf>>>,
    error: Option<String>,
}

impl NewBattleView {
    pub fn busy(&self) -> bool {
        self.loading.is_some() || self.making.is_some() || self.scanning.is_some()
    }

    fn pick_rom(&mut self, path: PathBuf, entry: &roms::Entry) {
        if self.rom.as_ref() == Some(&path) {
            return;
        }
        self.rom = Some(path);
        self.game = None;
        self.trainers.clear();
        self.trainer = None;
        self.error = None;
        let paths = entry.paths();
        self.loading = Some(std::thread::spawn(move || {
            let paths = paths.ok_or_else(|| anyhow::anyhow!("no symbols for this ROM"))?;
            Ok(Arc::new(Game::load(&paths)?))
        }));
    }

    fn poll(&mut self) {
        if self.scanning.as_ref().is_some_and(|h| h.is_finished()) {
            if let Ok(lib) = self.scanning.take().unwrap().join() {
                roms::set_current(lib);
            }
        }
        if self.loading.as_ref().is_some_and(|h| h.is_finished()) {
            match self.loading.take().unwrap().join() {
                Ok(Ok(game)) => {
                    self.trainers = new_battle::trainers(&game);
                    if self.species == 0 || game.data.species.get(self.species as usize).is_none_or(|s| s.is_empty()) {
                        self.species = game.backend.species_list().first().map(|s| s.0).unwrap_or(1);
                    }
                    if self.level == 0 {
                        self.level = 20;
                    }
                    self.moves = new_battle::default_moves(&game, self.species, self.level);
                    self.game = Some(game);
                }
                Ok(Err(e)) => self.error = Some(format!("{e:#}")),
                Err(_) => self.error = Some("loading the game crashed".into()),
            }
        }
    }

    /// The card. Returns the state to load once one is made.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        self.poll();
        let mut made = None;
        if self.making.as_ref().is_some_and(|h| h.is_finished()) {
            match self.making.take().unwrap().join() {
                Ok(Ok(path)) => made = Some(path),
                Ok(Err(e)) => self.error = Some(format!("{e:#}")),
                Err(_) => self.error = Some("making the battle crashed".into()),
            }
        }
        if self.busy() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("New battle").bold().size(13.0));
            if self.busy() {
                ui.spinner();
            }
        });
        ui.label(
            egui::RichText::new("Any Pokémon against any trainer, no save state needed: the game sets the battle up from its own trainer data. Change your Pokémon further on 2 Configure.")
                .size(12.5)
                .color(theme::MUTED),
        );
        ui.add_space(4.0);

        // The ROM.
        let lib = roms::current();
        if lib.is_none() && self.scanning.is_none() {
            self.scanning = Some(std::thread::spawn(roms::ensure_current));
        }
        let entries: Vec<roms::Entry> = lib.map(|l| l.entries.iter().filter(|e| e.usable()).cloned().collect()).unwrap_or_default();
        let mut pick: Option<roms::Entry> = None;
        ui.horizontal_wrapped(|ui| {
            theme::caption(ui, "Game");
            let label = self
                .rom
                .as_ref()
                .and_then(|r| entries.iter().find(|e| &e.file.path == r))
                .map(|e| format!("{} ({})", e.file.game.title(), e.file.name()))
                .unwrap_or_else(|| if entries.is_empty() { "no ROMs found (Settings → ROMs)".into() } else { "pick a ROM".into() });
            egui::ComboBox::from_id_salt("new-battle-rom").selected_text(label).width(320.0).show_ui(ui, |ui| {
                for e in &entries {
                    if ui.selectable_label(self.rom.as_ref() == Some(&e.file.path), format!("{} ({})", e.file.game.title(), e.file.name())).on_hover_text(e.file.path.display().to_string()).clicked() {
                        pick = Some(e.clone());
                    }
                }
            });
        });
        if let Some(e) = pick {
            self.pick_rom(e.file.path.clone(), &e);
        }
        if let Some(e) = &self.error {
            ui.colored_label(theme::BAD, e);
        }
        let Some(game) = self.game.clone() else { return made };

        ui.columns(2, |cols| {
            // The trainer.
            let ui = &mut cols[0];
            ui.horizontal(|ui| {
                theme::caption(ui, "Trainer");
                ui.add(theme::text_field(&mut self.filter).hint_text("search: name, class or Pokémon").desired_width(200.0));
                ui.checkbox(&mut self.all_trainers, "all trainers").on_hover_text("Off: only the major battles (rivals, gym leaders, the Elite Four, champions, bosses and admins)");
            });
            let f = sim::backend::normalize(&self.filter);
            let shown: Vec<usize> = (0..self.trainers.len())
                .filter(|&i| {
                    let t = &self.trainers[i];
                    (self.all_trainers || t.major.is_some() || !f.is_empty())
                        && (f.is_empty() || sim::backend::normalize(&t.label).contains(&f) || sim::backend::normalize(&t.party).contains(&f) || t.key == self.filter.trim())
                })
                .collect();
            let mut picked = None;
            egui::ScrollArea::vertical().id_salt("new-battle-trainers").max_height(260.0).show(ui, |ui| {
                for &i in &shown {
                    if row(ui, &self.trainers[i], self.trainer == Some(i)).clicked() {
                        picked = Some(i);
                    }
                }
                if shown.is_empty() {
                    ui.label(egui::RichText::new("no trainer matches").color(theme::FAINT));
                }
            });
            if let Some(i) = picked {
                self.trainer = Some(i);
                self.badges = new_battle::default_badges(game.kind, self.trainers[i].major);
            }

            // Your Pokémon.
            let ui = &mut cols[1];
            theme::caption(ui, "Your Pokémon");
            ui.horizontal(|ui| {
                crate::sprites::show(ui, game.data.species_name(self.species), 56.0);
                ui.vertical(|ui| {
                    let mut list: Vec<(u16, String)> = game.backend.species_list().into_iter().map(|(i, n)| (i, display_name(&n))).collect();
                    list.sort_by(|a, b| a.1.cmp(&b.1));
                    let label = display_name(game.data.species_name(self.species));
                    let mut species = self.species;
                    if search_combo(ui, ui.id().with("new-battle-species"), &label, &list, &mut species, 160.0, self.species) {
                        self.species = species;
                        self.moves = new_battle::default_moves(&game, self.species, self.level);
                    }
                    ui.horizontal(|ui| {
                        theme::caption(ui, "Level");
                        let mut level = self.level as i64;
                        if theme::stepper(ui, &mut level, 1..=100, "", "") && level as u8 != self.level {
                            self.level = level as u8;
                            self.moves = new_battle::default_moves(&game, self.species, self.level);
                        }
                    });
                    ui.horizontal(|ui| {
                        theme::caption(ui, "Badges");
                        let mut b = self.badges as i64;
                        if theme::stepper(ui, &mut b, 0..=new_battle::max_badges(game.kind) as i64, "", "") {
                            self.badges = b as u8;
                        }
                        ui.label(egui::RichText::new("the first ones, in order").size(11.5).color(theme::FAINT))
                            .on_hover_text("Badges boost stats in the older games and decide up to which level your Pokémon obeys");
                    });
                });
            });
            let names: Vec<String> = self.moves.iter().filter(|&&m| m != 0).map(|&m| display_name(game.data.move_name(m))).collect();
            ui.label(egui::RichText::new(if names.is_empty() { "no moves at this level".into() } else { names.join(" · ") }).size(12.5).color(theme::TEXT2))
                .on_hover_text("The species' latest level-up moves at this level; change them, the IVs, EVs and item on 2 Configure");
            ui.add_space(6.0);
            let ready = self.trainer.is_some() && self.making.is_none() && self.moves.iter().any(|&m| m != 0);
            let why = if self.trainer.is_none() { "Pick a trainer first" } else { "The game plays a new game once per ROM (the first time takes a while), then starts the battle" };
            if ui.add_enabled(ready, theme::action("Make this battle")).on_hover_text(why).on_disabled_hover_text(why).clicked() {
                if let Some(t) = self.trainer.and_then(|i| self.trainers.get(i)).cloned() {
                    let battle = NewBattle { trainer: t, species: self.species, level: self.level, moves: self.moves, badges: self.badges };
                    let g = game.clone();
                    self.error = None;
                    self.making = Some(std::thread::spawn(move || new_battle::make_file(&g, &battle)));
                }
            }
            if self.making.is_some() {
                ui.label(egui::RichText::new("Setting the battle up in the game…").size(12.5).color(theme::MUTED));
            }
        });
        made
    }
}

/// A trainer in the list: the major ones in the router's colours.
fn row(ui: &mut egui::Ui, t: &Trainer, here: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
    let base = t.major.map(theme::major_fill);
    let fill = match (base, resp.hovered()) {
        (Some(c), true) => Some(theme::lighten(c, 0.12)),
        (Some(c), false) => Some(c),
        (None, true) => Some(theme::PANEL2),
        (None, false) => None,
    };
    let p = ui.painter();
    if let Some(f) = fill {
        p.rect_filled(rect, 4.0, f);
    }
    if here {
        p.rect_stroke(rect, 4.0, egui::Stroke::new(1.5, theme::accent()), egui::StrokeKind::Inside);
    }
    let text = if t.major.is_some() { egui::Color32::WHITE } else { theme::TEXT2 };
    let clip = p.with_clip_rect(rect.shrink2(egui::vec2(8.0, 0.0)));
    let y = rect.center().y;
    let r = clip.text(egui::pos2(rect.left() + 8.0, y), egui::Align2::LEFT_CENTER, display_name(&t.label), egui::FontId::proportional(13.0), text);
    clip.text(
        egui::pos2(r.right() + 10.0, y),
        egui::Align2::LEFT_CENTER,
        &t.party,
        egui::FontId::proportional(11.5),
        if t.major.is_some() { egui::Color32::from_white_alpha(150) } else { theme::MUTED },
    );
    resp.on_hover_text(format!("{} (trainer {}): {}", t.label, t.key, t.party)).on_hover_cursor(egui::CursorIcon::PointingHand)
}
