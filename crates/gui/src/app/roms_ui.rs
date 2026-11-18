//! ROMs in the app (`sim::roms`): the folders the ROM library looks in and every ROM found there
//! with where its symbols come from (Settings → ROMs), and the wizard that adds a build of your
//! own hack from the files its decomp makes. A save state or replay finds the ROM it was made on
//! by itself; nothing here is needed for the shipped builds and the original games.

use crate::theme::Bold;
use super::{App, PathBuf, Screen};
use crate::theme;
use sim::game::GameKind;
use sim::roms::{self, Library, Symbols};
use std::path::Path;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Default)]
pub(super) struct RomsState {
    /// The library as last scanned.
    pub lib: Option<Arc<Library>>,
    scanning: Option<JoinHandle<Arc<Library>>>,
    pub wizard: Option<HackWizard>,
    pub(super) show_all: bool,
    /// Reload the battle once the scan running now is done (the state's ROM may be in it).
    reload_after_scan: bool,
}

impl RomsState {
    /// Read the ROM folders on a thread.
    pub fn start() -> RomsState {
        RomsState { scanning: Some(std::thread::spawn(roms::ensure_current)), ..Default::default() }
    }

    pub fn busy(&self) -> bool {
        self.scanning.is_some()
    }
}

/// The "Add your own hack" wizard.
#[derive(Default)]
pub(super) struct HackWizard {
    decomp: String,
    /// Builds found in the decomp folder: (ROM, the file its symbols come from).
    found: Vec<(PathBuf, Option<PathBuf>)>,
    rom: String,
    build: String,
    name: String,
    adding: Option<JoinHandle<anyhow::Result<(roms::Hack, Arc<Library>)>>>,
    /// The last attempt: what was added, or why not.
    result: Option<Result<String, String>>,
}

impl HackWizard {
    fn for_rom(rom: &Path) -> HackWizard {
        let mut w = HackWizard { rom: rom.display().to_string(), ..Default::default() };
        w.guess_build();
        w
    }

    /// The symbol file next to the ROM, if the build left it there.
    fn guess_build(&mut self) {
        let rom = PathBuf::from(self.rom.trim());
        if let Some(dir) = rom.parent()
            && let Some((_, Some(b))) = roms::find_build_files(dir).into_iter().find(|(r, _)| *r == rom)
        {
            self.build = b.display().to_string();
        }
    }
}

/// The decomps and what each build leaves for the wizard.
const BUILD_FILES: &[(&str, &str, &str)] = &[
    ("Red, Blue, Yellow, Crystal", "pokered, pokeyellow, pokecrystal", "the .gbc and the .sym with the same name, both in the decomp folder"),
    ("Emerald, FireRed", "pokeemerald, pokefirered", "the .gba and the .elf with the same name, both in the decomp folder"),
    ("Platinum", "pokeplatinum", "build/pokeplatinum.us.nds and build/main.nef.xMAP"),
    ("HeartGold, SoulSilver", "pokeheartgold", "build/heartgold.us/pokeheartgold.us.nds and build/heartgold.us/main.elf.xMAP (soulsilver.us for SoulSilver)"),
];

fn ago(secs: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let d = now.saturating_sub(secs);
    match d {
        0..=89 => "just now".into(),
        90..=5399 => format!("{} minutes ago", (d + 30) / 60),
        5400..=129_599 => format!("{} hours ago", (d + 1800) / 3600),
        _ => format!("{} days ago", (d + 43_200) / 86_400),
    }
}

fn short_game(g: GameKind) -> &'static str {
    g.title().trim_start_matches("Pokémon ")
}

impl App {
    pub(super) fn poll_roms(&mut self, ctx: &egui::Context) {
        if self.roms.scanning.as_ref().is_some_and(|h| h.is_finished()) {
            let lib = self.roms.scanning.take().unwrap().join().ok();
            self.roms.lib = lib;
            if std::mem::take(&mut self.roms.reload_after_scan) && !self.state.trim().is_empty() && self.loading.is_none() {
                self.load_setup();
            }
        }
        if let Some(w) = &mut self.roms.wizard
            && w.adding.as_ref().is_some_and(|h| h.is_finished())
        {
            match w.adding.take().unwrap().join() {
                Ok(Ok((hack, lib))) => {
                    w.result = Some(Ok(format!(
                        "Added \"{}\" ({}). Its save states and replays now load with it, wherever the ROM is.",
                        hack.name,
                        hack.game.title()
                    )));
                    self.roms.lib = Some(lib);
                    if self.setup_error.is_some() && !self.state.trim().is_empty() && self.loading.is_none() {
                        self.load_setup();
                    }
                }
                Ok(Err(e)) => w.result = Some(Err(format!("{e:#}"))),
                Err(_) => w.result = Some(Err("adding the hack crashed".into())),
            }
        }
        if self.roms.busy() || self.roms.wizard.as_ref().is_some_and(|w| w.adding.is_some()) {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        self.hack_wizard(ctx);
    }

    /// Read the ROM folders again (after they change), and reload the battle after if asked.
    pub(super) fn rescan_roms(&mut self, reload: bool) {
        if self.roms.scanning.is_none() {
            self.roms.scanning = Some(std::thread::spawn(roms::rescan));
        }
        self.roms.reload_after_scan |= reload;
    }

    pub(super) fn add_rom_folder_dialog(&mut self, reload: bool) {
        let Some(dir) = rfd::FileDialog::new().set_title("A folder with your ROMs (subfolders included)").pick_folder() else { return };
        let mut folders = roms::folders();
        if !folders.contains(&dir) {
            folders.push(dir);
        }
        match roms::set_folders(&folders) {
            Ok(()) => self.rescan_roms(reload),
            Err(e) => self.say(format!("Could not save the ROM folders: {e:#}")),
        }
    }

    pub(super) fn open_hack_wizard(&mut self, rom: Option<&Path>) {
        self.roms.wizard = Some(rom.map(HackWizard::for_rom).unwrap_or_default());
    }

    /// Under a load error: what fixes it (a ROM folder, or the hack wizard for a ROM without
    /// symbols).
    pub(super) fn rom_problem_actions(&mut self, ui: &mut egui::Ui, error: &str) {
        let no_rom = error.contains("add the folder with your ROMs");
        let no_syms = error.contains("no symbols for this build");
        if !no_rom && !no_syms {
            return;
        }
        ui.horizontal(|ui| {
            if no_rom && ui.add(theme::ghost("Add a ROM folder…")).on_hover_text("The folder with your ROMs; the save state finds its own ROM in it").clicked() {
                self.add_rom_folder_dialog(true);
            }
            if no_syms {
                // "the save state was made on PATH: no symbols …"
                let rom = error.split_once("made on ").and_then(|(_, r)| r.split_once(": ")).map(|(p, _)| PathBuf::from(p));
                if ui.add(theme::ghost("Add your own hack…")).on_hover_text("Give the app the symbol file from the build that made this ROM").clicked() {
                    self.open_hack_wizard(rom.as_deref());
                }
            }
            if self.roms.busy() {
                ui.spinner();
                ui.label(egui::RichText::new("reading the ROM folders…").color(theme::MUTED).size(12.5));
            }
        });
    }

    // ---------------------------------------------------------------------------------------------
    // Settings → ROMs

    pub(super) fn roms_card(&mut self, ui: &mut egui::Ui) {
        let lib = self.roms.lib.clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("ROMs").bold().size(14.0));
            if self.roms.busy() {
                ui.spinner();
                ui.label(egui::RichText::new("reading…").color(theme::MUTED).size(12.5));
            } else if let Some(l) = &lib {
                let ready = l.entries.iter().filter(|e| e.usable()).count();
                theme::pill(ui, &format!("{ready} ready"), theme::GOOD, theme::GOOD_BG);
            }
        });
        ui.label(
            egui::RichText::new("The folders with your ROMs (subfolders included). A save state or replay finds the ROM it was made on in them by itself; the stp releases and the original games need nothing else.")
                .color(theme::MUTED)
                .size(12.5),
        );
        ui.add_space(4.0);
        let folders = roms::folders();
        let mut remove = None;
        for (i, f) in folders.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(f.display().to_string()).monospace().size(12.5).color(theme::TEXT2));
                if ui.add(theme::ghost("Remove").small()).clicked() {
                    remove = Some(i);
                }
            });
        }
        if folders.is_empty() {
            ui.label(egui::RichText::new("No ROM folders yet.").color(theme::WARN));
        }
        if let Some(i) = remove {
            let mut f = folders.clone();
            f.remove(i);
            if let Err(e) = roms::set_folders(&f) {
                self.say(format!("Could not save the ROM folders: {e:#}"));
            }
            self.rescan_roms(false);
        }
        ui.horizontal(|ui| {
            if ui.add(theme::ghost("Add folder…")).clicked() {
                self.add_rom_folder_dialog(false);
            }
            if ui.add_enabled(!self.roms.busy(), theme::ghost("Read again")).on_hover_text("After adding or rebuilding ROMs in the folders").clicked() {
                self.rescan_roms(false);
            }
            if ui.add(theme::ghost("Add your own hack…")).on_hover_text("A build of your own hack: its ROM and the symbol file its decomp made").clicked() {
                self.open_hack_wizard(None);
            }
        });
        let Some(lib) = lib else { return };
        ui.add_space(6.0);
        let ready = lib.entries.iter().filter(|e| e.usable()).count();
        let without = lib.entries.len() - ready;
        ui.horizontal(|ui| {
            let mut text = format!("{} ROMs: {ready} ready", lib.entries.len());
            if without > 0 {
                text.push_str(&format!(", {without} without symbols"));
            }
            if lib.other_games > 0 {
                text.push_str(&format!(" ({} of other games)", lib.other_games));
            }
            ui.label(egui::RichText::new(text).color(theme::TEXT2).size(12.5));
            let label = if self.roms.show_all { "Hide the list" } else { "Show the list" };
            if ui.add(theme::ghost(label).small()).clicked() {
                self.roms.show_all = !self.roms.show_all;
            }
        });
        for e in &lib.errors {
            ui.label(egui::RichText::new(e).color(theme::BAD).size(12.0));
        }
        if self.roms.show_all {
            let mut wizard_for = None;
            egui::Grid::new("rom-list").num_columns(3).spacing([12.0, 4.0]).striped(true).show(ui, |ui| {
                for e in &lib.entries {
                    let name = e.file.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    ui.add(egui::Label::new(egui::RichText::new(name).monospace().size(12.0).color(theme::TEXT2)).truncate()).on_hover_text(e.file.path.display().to_string());
                    ui.label(egui::RichText::new(short_game(e.file.game)).size(12.0).color(theme::MUTED));
                    ui.horizontal(|ui| {
                        match &e.symbols {
                            Symbols::Shipped { .. } => theme::pill(ui, "built in", theme::GOOD, theme::GOOD_BG),
                            Symbols::Hack { .. } => theme::pill(ui, "your hack", theme::BLUE, theme::PANEL2),
                            Symbols::Borrowed { .. } => theme::pill(ui, "borrowed", theme::WARN, theme::WARN_BG),
                            Symbols::Missing(_) => theme::pill(ui, "no symbols", theme::BAD, theme::BAD_BG),
                        }
                        .on_hover_text(e.symbols.describe());
                        if matches!(e.symbols, Symbols::Missing(_)) && ui.add(theme::ghost("Add as my hack…").small()).clicked() {
                            wizard_for = Some(e.file.path.clone());
                        }
                    });
                    ui.end_row();
                }
            });
            if let Some(p) = wizard_for {
                self.open_hack_wizard(Some(&p));
            }
        }
        let hacks = roms::hacks();
        if !hacks.is_empty() {
            ui.add_space(6.0);
            theme::caption(ui, "Your hacks");
            let mut remove = None;
            for h in &hacks {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&h.name).bold().size(12.5));
                    ui.label(egui::RichText::new(format!("{} · added {}", short_game(h.game), ago(h.added))).color(theme::MUTED).size(12.0));
                    if ui.add(theme::ghost("Remove").small()).on_hover_text(format!("ROM: {}\nSymbols from: {}", h.rom.display(), h.source.display())).clicked() {
                        remove = Some(h.sha1.clone());
                    }
                });
            }
            if let Some(sha1) = remove {
                if let Err(e) = roms::remove_hack(&sha1) {
                    self.say(format!("Could not remove the hack: {e:#}"));
                }
                self.rescan_roms(false);
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // The hack wizard

    pub(super) fn hack_wizard(&mut self, ctx: &egui::Context) {
        let Some(w) = &mut self.roms.wizard else { return };
        let mut close = false;
        let mut go_settings = false;
        let busy = w.adding.is_some();
        let modal = egui::Modal::new(egui::Id::new("hack-wizard")).frame(theme::modal_frame().inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(640.0);
            ui.label(egui::RichText::new("Add your own hack").bold().size(17.0));
            ui.label(
                egui::RichText::new(
                    "The simulator reads the game's memory by name, so for a build of your own it needs the symbol file the decomp made alongside the ROM. The stp releases and the original games need none of this.",
                )
                .color(theme::MUTED)
                .size(12.5),
            );
            ui.add_space(10.0);

            step(ui, "1", "Build your hack in its decomp", |ui| {
                ui.label(egui::RichText::new("Run make as usual. Keep the ROM and, from that same build:").size(12.5).color(theme::TEXT2));
                egui::Grid::new("build-files").num_columns(2).spacing([12.0, 3.0]).show(ui, |ui| {
                    for (games, decomps, files) in BUILD_FILES {
                        ui.label(egui::RichText::new(*games).size(12.0).bold()).on_hover_text(*decomps);
                        ui.label(egui::RichText::new(*files).size(12.0).color(theme::MUTED));
                        ui.end_row();
                    }
                });
                ui.label(egui::RichText::new("Each new build is added again (it takes a moment). A later build that leaves the battle code alone uses the last one's symbols by itself.").size(12.0).color(theme::FAINT));
            });

            step(ui, "2", "Pick the decomp folder, or the two files", |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Decomp").color(theme::MUTED));
                    let shown = if w.decomp.is_empty() { "—".to_string() } else { w.decomp.clone() };
                    ui.add(egui::Label::new(egui::RichText::new(shown).monospace().size(12.0)).truncate());
                    if ui.add_enabled(!busy, theme::ghost("Browse…").small()).clicked()
                        && let Some(d) = rfd::FileDialog::new().set_title("Your hack's decomp folder").pick_folder()
                    {
                        w.decomp = d.display().to_string();
                        w.found = roms::find_build_files(&d);
                        if let Some((r, b)) = w.found.iter().find(|(_, b)| b.is_some()).or(w.found.first()) {
                            w.rom = r.display().to_string();
                            w.build = b.as_ref().map(|b| b.display().to_string()).unwrap_or_default();
                        }
                        w.result = None;
                    }
                });
                if !w.decomp.is_empty() && w.found.is_empty() {
                    ui.label(egui::RichText::new("No ROM in that folder or its build folder: build it first, or pick the files below.").color(theme::WARN).size(12.0));
                }
                if w.found.len() > 1 {
                    ui.label(egui::RichText::new("Builds found (newest first):").size(12.0).color(theme::MUTED));
                    let found = w.found.clone();
                    for (r, b) in found {
                        let mtime = std::fs::metadata(&r).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                        let name = r.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        let text = match &b {
                            Some(b) => format!("{name} + {} · built {}", b.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), ago(mtime)),
                            None => format!("{name} · no symbol file beside it · built {}", ago(mtime)),
                        };
                        let on = w.rom == r.display().to_string();
                        if ui.add_enabled(!busy, egui::RadioButton::new(on, egui::RichText::new(text).size(12.0))).clicked() {
                            w.rom = r.display().to_string();
                            w.build = b.map(|b| b.display().to_string()).unwrap_or_default();
                            w.result = None;
                        }
                    }
                }
                ui.add_space(4.0);
                let ext = Path::new(w.rom.trim()).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let (sym_label, sym_ext): (&str, &[&str]) = match ext.as_str() {
                    "gb" | "gbc" => (".sym file", &["sym"]),
                    "gba" => (".elf file", &["elf"]),
                    "nds" => ("linker map", &["xMAP", "xmap"]),
                    _ => ("symbol file", &["sym", "elf", "xMAP", "xmap"]),
                };
                egui::Grid::new("hack-files").num_columns(3).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(egui::RichText::new("ROM").color(theme::MUTED));
                    ui.add_enabled(!busy, theme::text_field(&mut w.rom).font(egui::TextStyle::Monospace).desired_width(470.0));
                    if ui.add_enabled(!busy, theme::ghost("…").small()).clicked()
                        && let Some(p) = rfd::FileDialog::new().add_filter("ROM", &roms::ROM_EXTENSIONS).pick_file()
                    {
                        w.rom = p.display().to_string();
                        w.build.clear();
                        w.guess_build();
                        w.result = None;
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new(sym_label).color(theme::MUTED));
                    ui.add_enabled(!busy, theme::text_field(&mut w.build).font(egui::TextStyle::Monospace).desired_width(470.0));
                    if ui.add_enabled(!busy, theme::ghost("…").small()).clicked()
                        && let Some(p) = rfd::FileDialog::new().add_filter(sym_label, sym_ext).pick_file()
                    {
                        w.build = p.display().to_string();
                        w.result = None;
                    }
                    ui.end_row();
                });
            });

            step(ui, "3", "Name it", |ui| {
                ui.add_enabled(!busy, theme::text_field(&mut w.name).hint_text("e.g. Red v2.1 test (default: the ROM's file name)").desired_width(470.0));
            });

            ui.add_space(8.0);
            match &w.result {
                Some(Ok(m)) => {
                    ui.colored_label(theme::GOOD, m);
                }
                Some(Err(e)) => {
                    ui.colored_label(theme::BAD, e);
                }
                None => {}
            }
            ui.horizontal(|ui| {
                let ready = !w.rom.trim().is_empty() && !w.build.trim().is_empty() && !busy;
                if ui.add_enabled(ready, theme::action("Add hack")).clicked() {
                    let (rom, build, name) = (PathBuf::from(w.rom.trim()), PathBuf::from(w.build.trim()), w.name.clone());
                    w.result = None;
                    w.adding = Some(std::thread::spawn(move || {
                        let hack = roms::add_hack(&rom, &build, &name)?;
                        Ok((hack, roms::rescan()))
                    }));
                }
                if busy {
                    ui.spinner();
                    ui.label(egui::RichText::new("checking the symbols against the ROM…").color(theme::MUTED).size(12.5));
                }
                let done = matches!(w.result, Some(Ok(_)));
                if ui.add_enabled(!busy, theme::ghost(if done { "Done" } else { "Cancel" })).clicked() {
                    close = true;
                }
                if done && ui.add(theme::ghost("See your ROMs")).clicked() {
                    close = true;
                    go_settings = true;
                }
            });
        });
        theme::dialog_top_line(ctx, modal.response.layer_id, modal.response.rect);
        if (modal.should_close() && !busy) || close {
            self.roms.wizard = None;
        }
        if go_settings {
            self.screen = Screen::Settings;
            self.roms.show_all = true;
        }
    }
}

/// One numbered step of the wizard.
fn step(ui: &mut egui::Ui, n: &str, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_top(|ui| {
        ui.label(egui::RichText::new(n).bold().size(15.0).color(theme::accent()));
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).bold().size(13.5));
            body(ui);
        });
    });
    ui.add_space(8.0);
}
