//! The Issues screen: every reported issue, what was done about it, and the buttons that close
//! the loop. Claude moves an issue from Open to Fix applied (the `/issues` skill); a person
//! checks it here and presses Resolved, or Still broken to send it back. Resolved issues can be
//! reopened.

use crate::theme::Bold;
use crate::issues::{self, Issue, Status};
use crate::report::size_text;
use crate::theme;
use egui::{Color32, RichText, TextureHandle, vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// Look for changes the skill made this often.
const RESCAN: Duration = Duration::from_secs(2);

#[derive(Copy, Clone, PartialEq, Eq)]
enum Filter {
    Active,
    ToCheck,
    Open,
    Resolved,
    All,
}

impl Filter {
    fn admits(self, s: Status) -> bool {
        match self {
            Filter::Active => s != Status::Resolved,
            Filter::ToCheck => s == Status::FixApplied,
            Filter::Open => s == Status::Open,
            Filter::Resolved => s == Status::Resolved,
            Filter::All => true,
        }
    }
}

pub enum Action {
    None,
    Report,
    Say(String),
}

pub struct IssuesScreen {
    pub root: PathBuf,
    issues: Vec<Issue>,
    errors: Vec<String>,
    scanned: Option<Instant>,
    /// A rescan on another thread, and when it started.
    scan: Option<(Instant, std::thread::JoinHandle<(Vec<Issue>, Vec<String>)>)>,
    filter: Filter,
    selected: Option<String>,
    /// Why it is being sent back (Still broken / Reopen).
    note: String,
    textures: HashMap<PathBuf, (Option<SystemTime>, Option<TextureHandle>)>,
    error: Option<String>,
}

impl IssuesScreen {
    pub fn new() -> IssuesScreen {
        let mut s = IssuesScreen {
            root: issues::root(),
            issues: vec![],
            errors: vec![],
            scanned: None,
            scan: None,
            filter: Filter::Active,
            selected: None,
            note: String::new(),
            textures: HashMap::new(),
            error: None,
        };
        s.refresh(true);
        s
    }

    /// Read the folder again if it has been a while (or now, with `force`).
    /// The rescans every few seconds read on another thread, and are shown once done; `force`
    /// reads now, on this one (and drops a rescan started before it).
    pub fn refresh(&mut self, force: bool) {
        if force {
            self.scan = None;
            (self.issues, self.errors) = issues::scan(&self.root);
            self.scanned = Some(Instant::now());
            return;
        }
        if self.scan.as_ref().is_some_and(|(_, h)| h.is_finished()) {
            let (started, h) = self.scan.take().unwrap();
            if let Ok(found) = h.join() {
                (self.issues, self.errors) = found;
                self.scanned = Some(started);
            }
        }
        if self.scan.is_some() || self.scanned.is_some_and(|t| t.elapsed() < RESCAN) {
            return;
        }
        let root = self.root.clone();
        self.scan = Some((Instant::now(), std::thread::spawn(move || issues::scan(&root))));
    }

    /// Fixes waiting for a person to check them.
    pub fn to_check(&self) -> usize {
        self.issues.iter().filter(|i| i.file.status == Status::FixApplied).count()
    }

    pub fn select(&mut self, key: String) {
        self.selected = Some(key);
        self.note.clear();
        self.error = None;
        if self.filter == Filter::Resolved || self.filter == Filter::ToCheck {
            self.filter = Filter::Active;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> Action {
        ui.ctx().request_repaint_after(if self.scan.is_some() { Duration::from_millis(30) } else { RESCAN });
        let mut action = Action::None;
        let count = |f: Filter| self.issues.iter().filter(|i| f.admits(i.file.status)).count();
        let counts = [count(Filter::Active), count(Filter::ToCheck), count(Filter::Open), count(Filter::Resolved), count(Filter::All)];

        ui.horizontal(|ui| {
            ui.heading(RichText::new("Issues").bold());
            if ui.link(RichText::new("Open folder").size(12.0)).on_hover_text(self.root.display().to_string()).clicked() {
                let _ = std::fs::create_dir_all(&self.root);
                open_path(&self.root);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(theme::action("Report issue")).on_hover_text("F12, from anywhere in the app").clicked() {
                    action = Action::Report;
                }
                let filters = [(Filter::All, "All"), (Filter::Resolved, "Resolved"), (Filter::Open, "Open"), (Filter::ToCheck, "To check"), (Filter::Active, "Active")];
                let items: Vec<(String, bool)> = filters.iter().map(|(f, name)| (format!("{name} {}", counts[*f as usize]), self.filter == *f)).collect();
                if let Some(i) = theme::segmented(ui, &items) {
                    self.filter = filters[i].0;
                }
            });
        });
        ui.add_space(10.0);
        for e in &self.errors {
            ui.label(RichText::new(format!("Couldn't read {e}")).color(theme::WARN).size(12.0));
        }

        let shown: Vec<usize> = (0..self.issues.len()).filter(|&i| self.filter.admits(self.issues[i].file.status)).collect();
        if self.issues.is_empty() {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("No issues yet").bold());
                ui.label(RichText::new("When something looks wrong, press F12 (or Report on the left) from any screen. The window is captured so you can mark the problem, then describe it and attach files. Run /issues in Claude Code to have them fixed.").color(theme::MUTED));
            });
            return action;
        }
        if self.selected.as_ref().is_none_or(|k| !shown.iter().any(|&i| self.issues[i].key() == *k)) {
            self.selected = shown.first().map(|&i| self.issues[i].key());
        }

        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(340.0, height), egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("issue-list").auto_shrink([false, false]).show(ui, |ui| {
                    if shown.is_empty() {
                        ui.label(RichText::new("Nothing here").color(theme::MUTED));
                    }
                    for &i in &shown {
                        let issue = &self.issues[i];
                        let key = issue.key();
                        if row(ui, issue, self.selected.as_deref() == Some(key.as_str())) {
                            self.select(key);
                        }
                        ui.add_space(4.0);
                    }
                });
            });
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), height), egui::Layout::top_down(egui::Align::Min), |ui| {
                let Some(i) = self.selected.as_ref().and_then(|k| self.issues.iter().position(|x| x.key() == *k)) else { return };
                let issue = self.issues[i].clone();
                egui::ScrollArea::vertical().id_salt(("issue-detail", issue.key())).auto_shrink([false, false]).show(ui, |ui| {
                    if let Some(a) = self.detail(ui, &issue) {
                        action = a;
                    }
                });
            });
        });
        action
    }

    fn detail(&mut self, ui: &mut egui::Ui, issue: &Issue) -> Option<Action> {
        let f = &issue.file;
        let mut change: Option<(Status, String, &str)> = None;
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("#{}", f.id)).monospace().color(theme::MUTED));
                status_pill(ui, f.status);
                ui.label(RichText::new(format!("reported {}", issues::ago(&f.created))).color(theme::MUTED).size(12.0)).on_hover_text(issues::pretty_time(&f.created));
                if f.updated != f.created {
                    ui.label(RichText::new(format!("· updated {}", issues::ago(&f.updated))).color(theme::MUTED).size(12.0)).on_hover_text(issues::pretty_time(&f.updated));
                }
            });
            ui.add(egui::Label::new(RichText::new(&f.title).bold().size(20.0)).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| match f.status {
                Status::Open => {
                    ui.label(RichText::new("Waiting for a fix: run /issues in Claude Code.").color(theme::MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Close without a fix")).on_hover_text("Mark it resolved as it is: not a bug, or no longer happening").clicked() {
                            change = Some((Status::Resolved, "Closed without a fix".into(), "closed"));
                        }
                    });
                }
                Status::FixApplied => {
                    if ui.add(theme::action("✔  Resolved")).on_hover_text("You checked it and it works now: close the issue").clicked() {
                        change = Some((Status::Resolved, String::new(), "resolved"));
                    }
                    if ui.add(theme::ghost("Still broken")).on_hover_text("Send it back as Open, with the note").clicked() {
                        change = Some((Status::Open, note_or(&self.note, "Still broken after the fix"), "reopened"));
                    }
                    ui.add(theme::text_field(&mut self.note).hint_text("What's still wrong? (optional)").desired_width(f32::INFINITY));
                }
                Status::Resolved => {
                    if ui.add(theme::ghost("Reopen")).on_hover_text("It's back, or wasn't really fixed: make it Open again").clicked() {
                        change = Some((Status::Open, note_or(&self.note, "Reopened"), "reopened"));
                    }
                    ui.add(theme::text_field(&mut self.note).hint_text("Why? (optional)").desired_width(f32::INFINITY));
                }
            });
            if let Some(e) = &self.error {
                ui.label(RichText::new(e).color(theme::BAD));
            }
        });
        if let Some((status, note, verb)) = change {
            return Some(match issues::set_status(&issue.dir, status, &note) {
                Ok(()) => {
                    self.note.clear();
                    self.error = None;
                    // Keep it in view where it went.
                    if !self.filter.admits(status) {
                        self.filter = Filter::All;
                    }
                    self.refresh(true);
                    Action::Say(format!("Issue #{} {verb}", f.id))
                }
                Err(e) => {
                    self.error = Some(format!("Couldn't update the issue: {e:#}"));
                    Action::None
                }
            });
        }

        if let Some(text) = &issue.fix_user {
            ui.add_space(10.0);
            egui::Frame::new().fill(theme::GOOD_BG).stroke(egui::Stroke::new(1.0, Color32::from_rgb(0x2A, 0x5C, 0x45))).corner_radius(2).inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::caption(ui, if f.status == Status::Open { "Previous fix (sent back)" } else { "What was fixed" });
                markdown(ui, text, false);
            });
        }

        ui.add_space(10.0);
        theme::caption(ui, "Description");
        if f.description.is_empty() {
            ui.label(RichText::new("No description").color(theme::FAINT));
        } else {
            ui.add(egui::Label::new(&f.description).wrap());
        }

        if let Some(shot) = &f.screenshot {
            ui.add_space(10.0);
            theme::caption(ui, "Screenshot");
            let path = rel(&issue.dir, shot);
            if let Some(t) = self.texture(ui.ctx(), &path) {
                let [w, h] = t.size();
                let width = ui.available_width().min(w as f32);
                let size = vec2(width, width * h as f32 / w as f32);
                let r = ui.add(egui::Image::new((t.id(), size)).corner_radius(2).sense(egui::Sense::click())).on_hover_text("Click to open").on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.clicked() {
                    open_path(&path);
                }
            } else {
                ui.label(RichText::new(format!("{shot} is missing or unreadable")).color(theme::FAINT));
            }
        }

        if !f.attachments.is_empty() {
            ui.add_space(10.0);
            theme::caption(ui, "Attachments");
            for a in &f.attachments {
                let path = rel(&issue.dir, a);
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let size = std::fs::metadata(&path).map(|m| size_text(m.len())).unwrap_or_else(|_| "missing".into());
                if is_image(&path) && let Some(t) = self.texture(ui.ctx(), &path) {
                    let [w, h] = t.size();
                    let height = 140.0_f32.min(h as f32);
                    let r = ui.add(egui::Image::new((t.id(), vec2(height * w as f32 / h as f32, height))).corner_radius(2).sense(egui::Sense::click()));
                    if r.on_hover_text(format!("{name} · {size} · click to open")).clicked() {
                        open_path(&path);
                    }
                    continue;
                }
                ui.horizontal(|ui| {
                    if ui.link(RichText::new(&name).bold()).on_hover_text("Open").clicked() {
                        open_path(&path);
                    }
                    ui.label(RichText::new(size).size(12.0).color(theme::MUTED));
                });
                if is_text(&path) && let Ok(text) = std::fs::read_to_string(&path) {
                    egui::CollapsingHeader::new(RichText::new("show").size(12.0).color(theme::MUTED)).id_salt(("attachment", a)).show(ui, |ui| {
                        theme::well().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let shown: String = text.lines().take(300).collect::<Vec<_>>().join("\n");
                            ui.add(egui::Label::new(RichText::new(shown).monospace().size(12.0)).wrap());
                        });
                    });
                }
            }
        }

        if let Some(text) = &issue.fix_technical {
            ui.add_space(10.0);
            egui::CollapsingHeader::new(RichText::new("TECHNICAL NOTES").size(11.0).color(theme::MUTED)).id_salt(("technical", issue.key())).show(ui, |ui| {
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    markdown(ui, text, true);
                });
            });
        }

        ui.add_space(10.0);
        theme::caption(ui, "History");
        egui::Grid::new(("history", issue.key())).num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
            for e in &f.history {
                ui.label(RichText::new(issues::pretty_time(&e.at)).size(12.0).color(theme::MUTED));
                ui.label(RichText::new(if e.by == "claude" { "Claude" } else { &e.by }).size(12.0));
                status_pill(ui, e.status);
                ui.add(egui::Label::new(RichText::new(&e.note).size(12.0)).wrap());
                ui.end_row();
            }
        });

        if !f.context.is_empty() {
            ui.add_space(10.0);
            egui::CollapsingHeader::new(RichText::new("WHEN IT WAS REPORTED").size(11.0).color(theme::MUTED)).id_salt(("context", issue.key())).show(ui, |ui| {
                egui::Grid::new(("context-grid", issue.key())).num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                    for (k, v) in &f.context {
                        ui.label(RichText::new(k).size(12.0).color(theme::MUTED));
                        ui.add(egui::Label::new(RichText::new(v).size(12.0)).wrap());
                        ui.end_row();
                    }
                });
            });
        }
        ui.add_space(8.0);
        if ui.link(RichText::new("Open the issue's folder").size(12.0)).clicked() {
            open_path(&issue.dir);
        }
        None
    }

    /// The image at `path` as a texture, read again if the file changed.
    fn texture(&mut self, ctx: &egui::Context, path: &Path) -> Option<TextureHandle> {
        let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some((at, t)) = self.textures.get(path)
            && *at == mtime
        {
            return t.clone();
        }
        let t = image::open(path).ok().map(|img| {
            let img = img.to_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            ctx.load_texture(path.display().to_string(), color, egui::TextureOptions::LINEAR)
        });
        self.textures.insert(path.to_owned(), (mtime, t.clone()));
        t
    }
}

/// One entry in the list; true if clicked.
fn row(ui: &mut egui::Ui, issue: &Issue, selected: bool) -> bool {
    let f = &issue.file;
    let frame = egui::Frame::new()
        .fill(if selected { theme::RAISED } else { theme::PANEL })
        .stroke(egui::Stroke::new(1.0, if selected { theme::BORDER2 } else { theme::BORDER }))
        .corner_radius(2)
        .inner_margin(egui::Margin::symmetric(10, 8));
    let r = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("#{}", f.id)).monospace().size(12.0).color(theme::MUTED));
            ui.label(RichText::new(issues::ago(&f.updated)).size(12.0).color(theme::FAINT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| status_pill(ui, f.status));
        });
        ui.add(egui::Label::new(RichText::new(&f.title).bold()).wrap().selectable(false));
    });
    theme::frame_top_line(ui.painter(), r.response.rect);
    let r = ui.interact(r.response.rect, egui::Id::new(("issue-row", issue.key())), egui::Sense::click());
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn status_pill(ui: &mut egui::Ui, s: Status) {
    let (fg, bg) = match s {
        Status::Open => (theme::WARN, theme::WARN_BG),
        Status::FixApplied => (theme::BLUE, Color32::from_rgb(0x16, 0x2A, 0x3D)),
        Status::Resolved => (theme::GOOD, theme::GOOD_BG),
    };
    theme::pill(ui, s.label(), fg, bg);
}

fn note_or(note: &str, default: &str) -> String {
    if note.trim().is_empty() { default.to_owned() } else { note.trim().to_owned() }
}

/// A path stored in issue.json ("attachments/log.txt") under the issue's folder.
fn rel(dir: &Path, p: &str) -> PathBuf {
    p.split(['/', '\\']).filter(|s| !s.is_empty() && *s != "..").fold(dir.to_owned(), |acc, part| acc.join(part))
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

fn is_image(p: &Path) -> bool {
    matches!(ext(p).as_str(), "png" | "jpg" | "jpeg")
}

fn is_text(p: &Path) -> bool {
    matches!(ext(p).as_str(), "txt" | "md" | "log" | "strat" | "json" | "csv" | "toml" | "ron" | "yaml" | "yml")
}

/// Open a file or folder the way Explorer would.
pub fn open_path(p: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

/// Enough Markdown for the fix notes: headings, bullets, code blocks, and bold/code markers
/// dropped from running text.
fn markdown(ui: &mut egui::Ui, text: &str, technical: bool) {
    let mut code = false;
    for line in text.lines() {
        let t = line.trim_end();
        if t.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        if code {
            ui.label(RichText::new(t).monospace().size(12.0).color(theme::TEXT2));
            continue;
        }
        let plain = |s: &str| s.replace("**", "").replace('`', "");
        if t.is_empty() {
            ui.add_space(4.0);
        } else if let Some(h) = t.strip_prefix("### ").or_else(|| t.strip_prefix("## ")).or_else(|| t.strip_prefix("# ")) {
            ui.add_space(2.0);
            ui.label(RichText::new(plain(h)).bold().size(15.0));
        } else if let Some(b) = t.trim_start().strip_prefix("- ").or_else(|| t.trim_start().strip_prefix("* ")) {
            ui.horizontal_top(|ui| {
                ui.add_space(if t.starts_with(' ') { 18.0 } else { 4.0 });
                ui.label("•");
                ui.add(egui::Label::new(if technical { RichText::new(plain(b)).size(13.0) } else { RichText::new(plain(b)) }).wrap());
            });
        } else {
            ui.add(egui::Label::new(if technical { RichText::new(plain(t)).size(13.0) } else { RichText::new(plain(t)) }).wrap());
        }
    }
}
