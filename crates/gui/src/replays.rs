//! Battles from a Super Shuckie replay, on the Battle tab: load a `.replay`, and the app finds every
//! trainer battle in it and makes a save state at the start of each (`sim::from_replay`), on a
//! background thread. The list shows them as they are made, the major battles in the router's
//! colours; a click loads that battle's state for a test.
//!
//! The states go under `%APPDATA%\battlesim\replays\<replay>-<hash>\` with an `index.json`, so a
//! replay opened again (unchanged) lists at once and only makes the states still missing.

use crate::theme::Bold;
use crate::prefs;
use crate::theme;
use crate::variants::Brief;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sim::from_replay::{self, ReplayBattle};
use sim::game::Game;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Opening,
    /// Reading the keyframes for battles: the share done.
    Scanning(f64),
    /// Making the battles' states: how many are made.
    Making(usize),
    Done,
    Failed(String),
}

/// What the background thread shares with the window.
struct Shared {
    phase: Phase,
    game: String,
    fps: f64,
    dir: Option<PathBuf>,
    battles: Vec<ReplayBattle>,
    /// A battle clicked before its state was made: made next.
    priority: Option<usize>,
    /// The replay was recorded on another build of the ROM: which.
    other_rom: Option<String>,
}

/// The cache of one replay: its battles and their states.
#[derive(Serialize, Deserialize)]
struct Index {
    replay: String,
    size: u64,
    modified: u64,
    game: String,
    /// The states were made on the ROM the replay was recorded on, so the list needs no warning
    /// and shows again without the replay being opened (false in an index from before this was
    /// kept, which is then opened once more to tell).
    #[serde(default)]
    same_rom: bool,
    battles: Vec<ReplayBattle>,
}

/// The replay a save state is a battle of: the one its folder of states was made from (the
/// folder's index names it), if it is in such a folder.
pub fn replay_of_state(state: &Path) -> Option<PathBuf> {
    let dir = state.parent()?;
    if dir.parent()?.file_name()? != "replays" {
        return None;
    }
    let index: Index = serde_json::from_slice(&std::fs::read(dir.join("index.json")).ok()?).ok()?;
    Some(PathBuf::from(index.replay))
}

pub struct ReplayView {
    pub path: PathBuf,
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    major_only: bool,
    /// The battle a category chip last went to (outlined in the list), and whether the list
    /// still has to scroll to it.
    jumped: Option<(usize, bool)>,
}

impl Drop for ReplayView {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// The ROM, symbols and boot ROM set by hand (else found from the replay's first state).
pub struct Paths {
    pub rom: Option<PathBuf>,
    pub sym: Option<PathBuf>,
    pub boot_rom: Option<PathBuf>,
}

impl ReplayView {
    /// Start reading `path` (reusing `game` if the replay is for it).
    pub fn open(path: PathBuf, paths: Paths, game: Option<Arc<Game>>) -> ReplayView {
        let shared = Arc::new(Mutex::new(Shared { phase: Phase::Opening, game: String::new(), fps: 59.7275, dir: None, battles: Vec::new(), priority: None, other_rom: None }));
        let cancel = Arc::new(AtomicBool::new(false));
        let handle = {
            let (path, shared, cancel) = (path.clone(), shared.clone(), cancel.clone());
            std::thread::spawn(move || {
                if let Err(e) = work(&path, paths, game, &shared, &cancel) {
                    let mut s = shared.lock().unwrap();
                    if !cancel.load(Ordering::Relaxed) {
                        s.phase = Phase::Failed(format!("{e:#}"));
                    }
                }
            })
        };
        ReplayView { path, shared, cancel, handle: Some(handle), major_only: false, jumped: None }
    }

    /// The battles found so far, in the order they were fought, and the folder their states are
    /// in (a battle's state is there once its `file` is set).
    pub fn battles(&self) -> (Option<PathBuf>, Vec<ReplayBattle>) {
        let s = self.shared.lock().unwrap();
        (s.dir.clone(), s.battles.clone())
    }

    /// Still reading or making states.
    pub fn busy(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished())
    }

    /// The card: the replay, its progress, and its battles. A battle whose state is ready, when
    /// clicked, is returned to be loaded. `current` is the state loaded now (its row is marked).
    pub fn ui(&mut self, ui: &mut egui::Ui, current: &str, briefs: &HashMap<String, Brief>, close: &mut bool) -> Option<PathBuf> {
        let mut pick = None;
        let (phase, game, fps, dir, battles, other_rom) = {
            let s = self.shared.lock().unwrap();
            (s.phase.clone(), s.game.clone(), s.fps, s.dir.clone(), s.battles.clone(), s.other_rom.clone())
        };
        let made = battles.iter().filter(|b| b.file.is_some()).count();
        let majors = battles.iter().filter(|b| b.major.is_some()).count();
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Replay").bold().size(13.0));
                ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&self.path.display().to_string())).monospace().size(12.5).color(theme::TEXT2)).truncate())
                    .on_hover_text(self.path.display().to_string());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(theme::ghost("×")).on_hover_text("Close the replay (its states stay on disk)").clicked() {
                        *close = true;
                    }
                    if let Some(d) = &dir
                        && ui.add(theme::ghost("Open folder")).on_hover_text(d.display().to_string()).clicked()
                    {
                        let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                if !game.is_empty() {
                    ui.label(egui::RichText::new(&game).size(12.5).color(theme::MUTED));
                }
                match &phase {
                    Phase::Opening => {
                        ui.spinner();
                        ui.label(egui::RichText::new("Opening the replay…").size(12.5).color(theme::MUTED));
                    }
                    Phase::Scanning(f) => {
                        ui.spinner();
                        ui.label(egui::RichText::new(format!("Finding the battles… {:.0}%", f * 100.0)).size(12.5).color(theme::MUTED));
                    }
                    Phase::Making(_) => {
                        ui.spinner();
                        ui.label(egui::RichText::new(format!("Making each battle's save state: {made} of {}", battles.len())).size(12.5).color(theme::MUTED))
                            .on_hover_text("Click a battle to make its state next");
                    }
                    Phase::Done => {
                        ui.label(egui::RichText::new(format!("{} battles, {majors} major", battles.len())).size(12.5).color(theme::MUTED));
                    }
                    Phase::Failed(e) => {
                        ui.colored_label(theme::BAD, e);
                    }
                }
            });
            if let Some(rom) = &other_rom {
                ui.label(
                    egui::RichText::new(format!("Recorded on {rom}, which is not in your ROM folders: the states are made by playing it on another build of the game, so a battle can differ from the recording. Add the folder with that ROM in Settings > ROMs."))
                        .size(12.0)
                        .color(theme::WARN),
                );
            }
            if battles.is_empty() {
                if phase == Phase::Done {
                    ui.label(egui::RichText::new("No trainer battles in this replay.").color(theme::FAINT));
                }
                return;
            }
            ui.horizontal(|ui| {
                if let Some(i) = theme::segmented(ui, &[("All".into(), !self.major_only), (format!("Major ({majors})"), self.major_only)], 26.0) {
                    self.major_only = i == 1;
                }
                // The categories in this replay, as a legend.
                let mut seen = Vec::new();
                for m in battles.iter().filter_map(|b| b.major) {
                    if !seen.contains(&m) {
                        seen.push(m);
                    }
                }
                // Each one, clicked, goes to the next battle of its kind: after the one it went
                // to last, else after the battle loaded now, round to the first again.
                let loaded = battles.iter().position(|b| dir.as_ref().zip(b.file.as_ref()).is_some_and(|(d, f)| Path::new(current) == d.join(f)));
                for m in seen {
                    let chip = egui::Frame::new().fill(theme::major_fill(m)).stroke(egui::Stroke::new(1.0, theme::BORDER2)).corner_radius(2).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| {
                        ui.label(egui::RichText::new(m.label()).size(11.0).color(egui::Color32::WHITE));
                    });
                    let n = battles.iter().filter(|b| b.major == Some(m)).count();
                    let r = ui
                        .interact(chip.response.rect, ui.id().with(("major-chip", m.label())), egui::Sense::click())
                        .on_hover_text(format!("{n} {} battle{}: click to go to the next one in the list", m.label(), if n == 1 { "" } else { "s" }))
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if r.hovered() {
                        ui.painter().rect_stroke(chip.response.rect, 4.0, egui::Stroke::new(1.0, egui::Color32::WHITE), egui::StrokeKind::Inside);
                    }
                    if r.clicked() {
                        let majors: Vec<_> = battles.iter().map(|b| b.major).collect();
                        if let Some(i) = next_of(&majors, m, self.jumped.map(|(i, _)| i).or(loaded)) {
                            self.jumped = Some((i, true));
                        }
                    }
                }
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt("replay-battles").max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
                for (i, b) in battles.iter().enumerate() {
                    if self.major_only && b.major.is_none() {
                        continue;
                    }
                    let path = dir.as_ref().zip(b.file.as_ref()).map(|(d, f)| d.join(f));
                    let here = path.as_ref().is_some_and(|p| Path::new(current) == p);
                    let brief = path.as_ref().and_then(|p| briefs.get(&p.display().to_string().to_lowercase()));
                    let r = row(ui, b, fps, here, path.is_some(), brief);
                    if let Some((j, scroll)) = self.jumped.as_mut()
                        && *j == i
                    {
                        ui.painter().rect_stroke(r.rect, 4.0, egui::Stroke::new(2.0, egui::Color32::WHITE), egui::StrokeKind::Inside);
                        if *scroll {
                            r.scroll_to_me(Some(egui::Align::Center));
                            *scroll = false;
                        }
                    }
                    if r.clicked() {
                        self.jumped = None;
                        match path {
                            Some(p) => pick = Some(p),
                            None if b.error.is_none() => self.shared.lock().unwrap().priority = Some(i),
                            None => {}
                        }
                    }
                }
            });
        });
        if self.busy() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        pick
    }
}

/// The first battle of kind `m` after `after` (from the start if none), going round to the first
/// again after the last.
fn next_of(majors: &[Option<from_replay::Major>], m: from_replay::Major, after: Option<usize>) -> Option<usize> {
    let start = after.map_or(0, |a| a + 1);
    (start..majors.len()).chain(0..start.min(majors.len())).find(|&i| majors[i] == Some(m))
}

/// One battle: when, who (in the router's colour if major), the party; dim until its state is made.
fn row(ui: &mut egui::Ui, b: &ReplayBattle, fps: f64, here: bool, ready: bool, brief: Option<&Brief>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::click());
    let base = b.major.map(theme::major_fill);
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
    let text = if b.major.is_some() { egui::Color32::WHITE } else { theme::TEXT2 };
    let dim = |c: egui::Color32| if ready { c } else { c.gamma_multiply(0.5) };
    let at = b.frame as f64 / fps;
    let when = format!("{}:{:02}:{:02}", (at / 3600.0) as u64, (at / 60.0) as u64 % 60, at as u64 % 60);
    let clip = p.with_clip_rect(rect.shrink2(egui::vec2(8.0, 0.0)));
    let y = rect.center().y;
    clip.text(egui::pos2(rect.left() + 8.0, y), egui::Align2::LEFT_CENTER, when, egui::FontId::monospace(11.5), dim(if b.major.is_some() { text } else { theme::FAINT }));
    let who = format!("{}{}", crate::form::display_name(&b.label), if b.nth > 1 { format!(" #{}", b.nth) } else { String::new() });
    let r = clip.text(egui::pos2(rect.left() + 70.0, y), egui::Align2::LEFT_CENTER, who, egui::FontId::proportional(13.0), dim(text));
    let mut x = r.right() + 10.0;
    if let Some(m) = b.major {
        let r = clip.text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, m.label(), egui::FontId::proportional(11.0), dim(egui::Color32::from_white_alpha(170)));
        x = r.right() + 10.0;
    }
    clip.text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, &b.party, egui::FontId::proportional(11.5), dim(if b.major.is_some() { egui::Color32::from_white_alpha(150) } else { theme::MUTED }));
    // Variants made for this battle, and the best of them.
    if let Some(v) = brief.filter(|_| b.error.is_none()) {
        let text = match v.best {
            Some(w) => format!("{} variant{} · best {:.1}%", v.count, if v.count == 1 { "" } else { "s" }, w * 100.0),
            None => format!("{} variant{}", v.count, if v.count == 1 { "" } else { "s" }),
        };
        clip.text(egui::pos2(rect.right() - 8.0, y), egui::Align2::RIGHT_CENTER, text, egui::FontId::proportional(11.5), if b.major.is_some() { egui::Color32::WHITE } else { theme::accent() });
    }
    let resp = if let Some(e) = &b.error {
        clip.text(egui::pos2(rect.right() - 8.0, y), egui::Align2::RIGHT_CENTER, "no state", egui::FontId::proportional(11.5), theme::BAD);
        resp.on_hover_text(format!("No save state could be made: {e}"))
    } else if ready {
        resp.on_hover_text(format!("Load this battle ({}, trainer {})", b.label, b.key))
    } else {
        resp.on_hover_text("Its save state is not made yet; click to make it next")
    };
    if ready { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// Where a replay's states go: `replays\<name>-<hash of its path>` next to the prefs.
fn cache_dir(replay: &Path) -> Result<PathBuf> {
    let base = prefs::dir().context("no folder for the app's files (APPDATA)")?;
    let name: String = replay.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(60).collect();
    let hash = replay.display().to_string().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    Ok(base.join("replays").join(format!("{name}-{:08x}", hash as u32)))
}

/// A battle's state file name: "035 Leader Roark (246).save_state".
fn file_name(i: usize, b: &ReplayBattle) -> String {
    let label: String = crate::form::display_name(&b.label).chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).collect();
    let nth = if b.nth > 1 { format!(" #{}", b.nth) } else { String::new() };
    format!("{:03} {}{nth} ({}).save_state", i + 1, label.trim(), b.key.replace(':', "-"))
}

fn work(path: &Path, paths: Paths, game: Option<Arc<Game>>, shared: &Mutex<Shared>, cancel: &AtomicBool) -> Result<()> {
    let dir = cache_dir(path)?;
    let meta = std::fs::metadata(path).with_context(|| format!("opening {}", path.display()))?;
    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let index_path = dir.join("index.json");
    // The battles as they were listed before, if the replay is the same file still.
    let mut cached = std::fs::read_to_string(&index_path).ok().and_then(|t| serde_json::from_str::<Index>(&t).ok()).filter(|i| i.size == meta.len() && i.modified == modified);
    if let Some(i) = &mut cached {
        // A state deleted since is made again, and one that failed is tried again (the app may
        // have learned to make it since).
        for b in i.battles.iter_mut() {
            if b.file.as_ref().is_some_and(|f| !dir.join(f).exists()) {
                b.file = None;
            }
            b.error = None;
        }
    }
    // They show at once; and with every state made, that is all: the replay is not opened (a
    // long one takes a while to map and index) and no game is loaded. Not with a ROM set by
    // hand, which can be another game's than the list was made with.
    if let Some(i) = cached.as_ref().filter(|i| i.same_rom && paths.rom.is_none())
        && let Some(kind) = sim::game::GameKind::parse(&i.game)
    {
        let mut s = shared.lock().unwrap();
        s.game = i.game.clone();
        s.fps = from_replay::frame_rate_of(kind);
        s.dir = Some(dir.clone());
        s.battles = i.battles.clone();
        if i.battles.iter().all(|b| b.file.is_some()) {
            s.phase = Phase::Done;
            return Ok(());
        }
    }
    let mut player = from_replay::open(path)?;
    let first = from_replay::first_state(&mut player)?;
    let resolved = from_replay::replay_paths(&player, &first, paths.rom, paths.sym, paths.boot_rom)?;
    let game = match game.filter(|g| g.paths.rom == resolved.rom && g.paths.sym == resolved.sym && g.paths.boot_rom == resolved.boot_rom) {
        Some(g) => g,
        None => Arc::new(Game::load(&resolved)?),
    };
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let (same_rom, recorded) = from_replay::recorded_rom(&game, &player);
    {
        let mut s = shared.lock().unwrap();
        s.other_rom = (!same_rom).then_some(recorded);
        s.game = game.kind.title().to_string();
        s.fps = from_replay::frame_rate(&game);
        s.dir = Some(dir.clone());
    }
    let mut index = match cached.filter(|i| i.game == game.kind.title()) {
        Some(i) => Index { same_rom, ..i },
        None => {
            shared.lock().unwrap().phase = Phase::Scanning(0.0);
            let found = from_replay::battles_until(&game, &mut player, &|f| shared.lock().unwrap().phase = Phase::Scanning(f), cancel)?;
            Index { replay: path.display().to_string(), size: meta.len(), modified, game: game.kind.title().to_string(), same_rom, battles: from_replay::describe(&game, &found) }
        }
    };
    let save = |index: &Index| -> Result<()> {
        std::fs::write(&index_path, serde_json::to_string_pretty(index)?).with_context(|| format!("writing {}", index_path.display()))
    };
    save(&index)?;
    shared.lock().unwrap().battles = index.battles.clone();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let missing = |b: &ReplayBattle| b.file.is_none() && b.error.is_none();
        let next = {
            let mut s = shared.lock().unwrap();
            let wanted = s.priority.take().filter(|&i| index.battles.get(i).is_some_and(missing));
            let next = wanted.or_else(|| index.battles.iter().position(missing));
            s.phase = match next {
                Some(_) => Phase::Making(index.battles.iter().filter(|b| b.file.is_some()).count()),
                None => Phase::Done,
            };
            next
        };
        let Some(i) = next else { return Ok(()) };
        let b = &mut index.battles[i];
        match from_replay::battle_state(&game, &mut player, &b.battle_seen()) {
            Ok(state) => {
                let name = file_name(i, b);
                std::fs::write(dir.join(&name), state).with_context(|| format!("writing {name}"))?;
                b.file = Some(name);
            }
            Err(e) => b.error = Some(format!("{e:#}")),
        }
        save(&index)?;
        shared.lock().unwrap().battles = index.battles.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::next_of;
    use sim::from_replay::Major;

    /// Issue 42: a category chip goes to the next battle of its kind, round to the first.
    #[test]
    fn chips_go_to_the_next_battle_of_their_kind() {
        let g = Some(Major::GymLeader);
        let r = Some(Major::Rival);
        let list = [None, g, None, r, g, None, g];
        assert_eq!(next_of(&list, Major::GymLeader, None), Some(1));
        assert_eq!(next_of(&list, Major::GymLeader, Some(1)), Some(4));
        assert_eq!(next_of(&list, Major::GymLeader, Some(4)), Some(6));
        assert_eq!(next_of(&list, Major::GymLeader, Some(6)), Some(1));
        assert_eq!(next_of(&list, Major::Rival, Some(3)), Some(3), "the only one, again");
        assert_eq!(next_of(&list, Major::Champion, Some(2)), None);
        assert_eq!(next_of(&[], Major::Champion, None), None);
    }

    use super::*;
    use sim::backend::FixtureSpec;
    use sim::game::GameKind;

    fn wait(v: &ReplayView) {
        let start = std::time::Instant::now();
        while v.busy() {
            assert!(start.elapsed().as_secs() < 300, "the replay never finished");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    /// A recording into Youngster 1:2's battle: the worker finds it, writes its state and the
    /// index, and a second open lists it from the index without reading the replay again.
    #[test]
    fn a_replays_battles_get_states_and_are_cached() {
        let Ok(game) = Game::load(&sim::game::GamePaths::for_game(GameKind::Red)) else { return };
        let tmp = prefs::use_temp_dir().join("replays-test");
        std::fs::create_dir_all(&tmp).unwrap();

        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = FixtureSpec { mons: vec!["Raichu:100:Thunder".into()], trainer: Some("1:2".into()), badges: true };
        let state = game.backend.fixture(&base, &spec).unwrap();
        let machine = game.backend.machine_kind_for_state(&state).unwrap();
        let mut m = game.machine(machine).unwrap();
        game.backend.load_state(m.as_mut(), &state).unwrap();
        let (mut keyframes, mut inputs, mut in_battle) = (Vec::new(), Vec::new(), 0);
        for f in 0..6000u64 {
            if f % 120 == 0 {
                keyframes.push((f, m.save_state()));
            }
            let b = if f % 12 < 6 { if in_battle == 0 { emu::Buttons::A } else { emu::Buttons::B } } else { emu::Buttons::NONE };
            inputs.push(b.0);
            m.run_frame(b);
            if game.backend.in_battle(m.as_ref()) {
                in_battle += 1;
                if in_battle > 400 {
                    break;
                }
            }
        }
        let replay = tmp.join("red-test.replay");
        sim::replay::write_recording(&replay, &game, machine, &game.paths.rom, &keyframes, &inputs, &[]).unwrap();

        let game = Arc::new(game);
        let paths = || Paths { rom: None, sym: None, boot_rom: None };
        let v = ReplayView::open(replay.clone(), paths(), Some(game.clone()));
        wait(&v);
        let (phase, battles, dir) = {
            let s = v.shared.lock().unwrap();
            (s.phase.clone(), s.battles.clone(), s.dir.clone().unwrap())
        };
        assert_eq!(phase, Phase::Done);
        assert_eq!(battles.len(), 1, "{battles:?}");
        assert_eq!((battles[0].key.as_str(), battles[0].major), ("1:2", None));
        let file = dir.join(battles[0].file.as_ref().expect("a state"));
        assert!(file.exists() && dir.join("index.json").exists());
        let made = std::fs::metadata(&file).unwrap().modified().unwrap();

        // Opened again: from the index, the state as it was.
        let v2 = ReplayView::open(replay.clone(), paths(), Some(game));
        wait(&v2);
        assert_eq!(v2.shared.lock().unwrap().battles.len(), 1);
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), made);

        // The card draws, with the loaded state's row marked.
        let mut v2 = v2;
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 500.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut close = false;
                assert_eq!(v2.ui(ui, &file.display().to_string(), &HashMap::new(), &mut close), None);
                assert!(!close);
            });
        });
        assert_eq!(replay_of_state(&file), Some(replay.clone()));
        assert_eq!(replay_of_state(&replay), None);

        // With every state made, the list comes from the index alone: the replay is not read
        // (its bytes are no replay's now, under the same size and time).
        let (len, time) = (std::fs::metadata(&replay).unwrap().len(), std::fs::metadata(&replay).unwrap().modified().unwrap());
        std::fs::write(&replay, vec![0u8; len as usize]).unwrap();
        std::fs::File::options().write(true).open(&replay).unwrap().set_modified(time).unwrap();
        let v3 = ReplayView::open(replay.clone(), paths(), None);
        wait(&v3);
        assert_eq!(v3.shared.lock().unwrap().phase, Phase::Done);
        assert_eq!(v3.battles().1.len(), 1);
        // A state gone missing is made again, which does read it.
        std::fs::remove_file(&file).unwrap();
        let v4 = ReplayView::open(replay, paths(), None);
        wait(&v4);
        assert!(matches!(v4.shared.lock().unwrap().phase, Phase::Failed(_)));
        assert_eq!(v4.battles().1.len(), 1, "still listed");
        drop((v, v2, v3, v4));
    }
}
