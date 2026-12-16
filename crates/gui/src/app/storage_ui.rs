//! Disk space: the card in Settings (how much past runs take, the limit, how many turn logs each
//! run keeps, clearing old runs), the strip that warns when they go over the limit, and clearing
//! the oldest by itself when that is chosen.

use super::*;
use crate::storage::{self, Cleared, Run, Usage};

/// Measured again this often, besides after each save and clearing.
const EVERY: Duration = Duration::from_secs(60);

pub(super) struct StorageState {
    usage: Option<Usage>,
    measuring: Option<JoinHandle<Usage>>,
    measured: Option<Instant>,
    /// `library::saves()` when last measured.
    saves: u64,
    clearing: Option<JoinHandle<Cleared>>,
    /// The question being asked, before anything is deleted.
    confirm: Option<Confirm>,
    /// "Not now" on the warning: not shown again until the past runs outgrow this (bytes).
    quiet_until: u64,
    /// Clear runs out of History too, numbers and all.
    whole: bool,
    /// A window that only watches a run measures and clears nothing.
    pub(super) off: bool,
}

struct Confirm {
    runs: Vec<Run>,
    whole: bool,
    /// The limit (GB) and whether to clear by itself, set once confirmed.
    then: Option<(u32, bool)>,
}

impl StorageState {
    pub(super) fn new() -> StorageState {
        StorageState { usage: None, measuring: None, measured: None, saves: 0, clearing: None, confirm: None, quiet_until: 0, whole: false, off: false }
    }
}

fn runs_text(n: usize) -> String {
    format!("{} run{}", library::group(n as u64), if n == 1 { "" } else { "s" })
}

fn limit_text(gb: u32) -> String {
    if gb == 0 { "No limit".into() } else { format!("{gb} GB") }
}

impl App {
    fn storage_limit(&self) -> Option<u64> {
        (self.prefs.storage_limit > 0).then(|| self.prefs.storage_limit as u64 * storage::GB)
    }

    pub(super) fn poll_storage(&mut self, ctx: &egui::Context) {
        if self.storage.off {
            return;
        }
        if self.storage.clearing.as_ref().is_some_and(|h| h.is_finished()) {
            let done = self.storage.clearing.take().unwrap().join().unwrap_or_default();
            let mut text = format!("Cleared {}: {} freed", runs_text(done.runs), storage::size(done.bytes));
            if done.failed > 0 {
                text += &format!(". {} could not be cleared ({})", runs_text(done.failed), done.error);
            }
            self.say(text);
            // Anything measured before the clearing ended is out of date.
            self.storage.measuring = None;
            self.storage.measured = None;
            self.last_scan = None;
        }
        if self.storage.measuring.as_ref().is_some_and(|h| h.is_finished()) {
            if let Ok(u) = self.storage.measuring.take().unwrap().join() {
                self.storage.usage = Some(u);
            }
            self.clear_by_itself();
        }
        let busy = self.storage.measuring.is_some() || self.storage.clearing.is_some();
        if !busy && (self.storage.saves != library::saves() || self.storage.measured.is_none_or(|t| t.elapsed() > EVERY)) {
            self.storage.saves = library::saves();
            self.storage.measured = Some(Instant::now());
            self.storage.measuring = Some(std::thread::spawn(storage::measure));
        }
        let working = self.storage.measuring.is_some() || self.storage.clearing.is_some();
        ctx.request_repaint_after(if working { Duration::from_millis(150) } else { EVERY });
    }

    /// Over the limit with "Clear the oldest" chosen: clear down to it.
    fn clear_by_itself(&mut self) {
        let (true, Some(limit), Some(u)) = (self.prefs.storage_auto, self.storage_limit(), &self.storage.usage) else { return };
        let runs = u.to_fit(limit);
        if !runs.is_empty() {
            self.start_clearing(runs, false);
        }
    }

    fn start_clearing(&mut self, runs: Vec<Run>, whole: bool) {
        if self.storage.clearing.is_none() {
            self.storage.clearing = Some(std::thread::spawn(move || storage::clear(&runs, whole)));
        }
    }

    /// Set the limit and what happens over it; asks first when that would delete something now.
    fn set_storage(&mut self, limit: u32, auto: bool) {
        let runs = match &self.storage.usage {
            Some(u) if auto && limit > 0 => u.to_fit(limit as u64 * storage::GB),
            _ => vec![],
        };
        if runs.is_empty() {
            (self.prefs.storage_limit, self.prefs.storage_auto) = (limit, auto);
            self.storage.quiet_until = 0;
            self.save_prefs();
        } else {
            self.storage.confirm = Some(Confirm { runs, whole: false, then: Some((limit, auto)) });
        }
    }

    /// "Past runs take 12 GB (limit 10 GB)", and whether that is over it.
    pub(super) fn storage_line(&self) -> Option<(String, bool)> {
        let u = self.storage.usage.as_ref()?;
        let used = storage::size(u.results);
        Some(match self.storage_limit() {
            Some(l) => (format!("Past runs take {used} (limit {})", limit_text(self.prefs.storage_limit)), u.results > l),
            None => (format!("Past runs take {used}"), false),
        })
    }

    /// Along the bottom of every screen while past runs are over the limit.
    pub(super) fn storage_warning(&mut self, ctx: &egui::Context) {
        let (Some(limit), Some(u)) = (self.storage_limit(), &self.storage.usage) else { return };
        if u.results <= limit || u.results < self.storage.quiet_until || self.prefs.storage_auto || self.storage.clearing.is_some() {
            return;
        }
        let used = u.results;
        let fit = u.to_fit(limit);
        let (mut clear, mut settings, mut later) = (false, false, false);
        egui::TopBottomPanel::bottom("storage-warning")
            .exact_height(44.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(r.left() - 16.0, r.top()), egui::pos2(r.right() + 16.0, r.top() + 2.0)), 0.0, theme::WARN);
                ui.horizontal_centered(|ui| {
                    theme::pill(ui, "Disk space", theme::INK, theme::WARN);
                    ui.label(egui::RichText::new(format!("Past runs take {}, over your {} limit", storage::size(used), limit_text(self.prefs.storage_limit))).bold());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        later = ui.add(theme::ghost("Not now")).on_hover_text("Hide this until the app is opened again, or past runs grow by another quarter of the limit").clicked();
                        settings = ui.add(theme::ghost("Disk space settings")).clicked();
                        if !fit.is_empty() {
                            clear = ui
                                .add(theme::ghost(&format!("Clear the oldest (frees {})", storage::size(storage::bytes_of(&fit)))))
                                .on_hover_text("Deletes the battles of the oldest runs until the rest fit; their win rates stay under History. Asks first.")
                                .clicked();
                        }
                    });
                });
            });
        if clear {
            self.storage.confirm = Some(Confirm { runs: fit, whole: false, then: None });
        }
        if settings {
            self.screen = Screen::Settings;
        }
        if later {
            self.storage.quiet_until = used + limit / 4;
        }
    }

    /// The Settings card.
    pub(super) fn storage_card(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Disk space").bold().size(14.0));
        let muted = |t: String| egui::RichText::new(t).color(theme::MUTED).size(12.5);
        let line = self.storage_line();
        if let (Some(u), Some((line, over))) = (&self.storage.usage, line) {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(line).bold().color(if over { theme::WARN } else { theme::TEXT }));
                if let Some(l) = self.storage_limit() {
                    theme::progress(ui, 160.0, u.results as f32 / l as f32, if over { theme::WARN } else { theme::accent() });
                }
            });
            let kept = u.runs.iter().filter(|r| r.battles > 0).count();
            ui.label(muted(format!(
                "{}, {} of them with their battles. Save states made from replays take {}; everything the app keeps, {}.",
                runs_text(u.runs.len()),
                library::group(kept as u64),
                storage::size(u.replays),
                storage::size(u.total)
            )));
        } else {
            ui.label(muted("Measuring…".into()));
        }
        ui.add_space(4.0);
        let (mut limit, mut auto) = (self.prefs.storage_limit, self.prefs.storage_auto);
        let mut logs = None;
        let mut ask: Option<Vec<Run>> = None;
        let mut whole = self.storage.whole;
        // Until it is measured, what a change would delete isn't known.
        ui.add_enabled_ui(self.storage.usage.is_some() && self.storage.clearing.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Keep past runs under").color(theme::MUTED));
                let items: Vec<(String, bool)> = storage::LIMITS.iter().map(|&l| (limit_text(l), l == limit)).collect();
                if let Some(i) = theme::segmented(ui, &items) {
                    limit = storage::LIMITS[i];
                }
                if limit > 0 {
                    let mut gb = limit as i64;
                    if theme::stepper(ui, &mut gb, 1..=9999, "", " GB") {
                        limit = gb as u32;
                    }
                }
            });
            if limit > 0 {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("When they go over it").color(theme::MUTED));
                    if let Some(i) = theme::segmented(ui, &[("Warn me".into(), !auto), ("Clear the oldest".into(), auto)]) {
                        auto = i == 1;
                    }
                    ui.label(muted(if self.prefs.storage_auto { "The oldest runs' battles are deleted without asking; win rates stay under History.".into() } else { "Nothing is deleted until you say so.".into() }));
                });
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Turn logs saved with each run").color(theme::MUTED)).on_hover_text(
                    "What happened on every turn: most of what a run takes. Every battle's outcome is kept either way, and any battle can still be watched. Applies to runs from now on.",
                );
                let items: Vec<(String, bool)> = storage::LOGS
                    .iter()
                    .map(|&n| {
                        let name = match n {
                            0 => "None".into(),
                            storage::ALL_LOGS => "Every battle".into(),
                            n => format!("First {}", library::group(n)),
                        };
                        (name, n == self.prefs.logs_kept)
                    })
                    .collect();
                logs = theme::segmented(ui, &items).map(|i| storage::LOGS[i]);
                ui.label(muted("Every battle of a 100,000-battle run can take 1.5 GB.".into()));
            });
            ui.add_space(6.0);
            if let Some(u) = &self.storage.usage {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Clear runs").color(theme::MUTED));
                    for (name, days) in [("Older than a month", Some(30)), ("Older than a week", Some(7)), ("All", None)] {
                        let runs = u.older(days.map(|d| Duration::from_secs(d * 86_400)), whole);
                        let b = ui.add_enabled(!runs.is_empty(), theme::danger(&format!("{name} ({})", storage::size(storage::bytes_of(&runs)))));
                        if b.on_hover_text(format!("{}; asks first", runs_text(runs.len()))).on_disabled_hover_text("Nothing to clear").clicked() {
                            ask = Some(runs);
                        }
                    }
                });
                ui.checkbox(&mut whole, "Remove them from History too").on_hover_text("Off: only their battles are deleted, and their win rates, strategies and settings stay under History");
            }
        });
        if self.storage.clearing.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(muted("Clearing…".into()));
            });
        }
        self.storage.whole = whole;
        if (limit, auto) != (self.prefs.storage_limit, self.prefs.storage_auto) {
            self.set_storage(limit, auto);
        }
        if let Some(n) = logs {
            self.prefs.logs_kept = n;
            library::keep_logs(n);
            self.save_prefs();
        }
        if let Some(runs) = ask {
            self.storage.confirm = Some(Confirm { runs, whole, then: None });
        }
    }

    /// The question before anything is deleted.
    pub(super) fn storage_dialog(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.storage.confirm else { return };
        let (n, frees) = (runs_text(c.runs.len()), storage::size(storage::bytes_of(&c.runs)));
        let m = egui::Modal::new(egui::Id::new("storage-confirm")).frame(theme::modal_frame().inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.label(egui::RichText::new(if c.whole { format!("Remove {n}?") } else { format!("Clear the battles of {n}?") }).font(theme::bold(18.0)));
            ui.add_space(6.0);
            ui.label(format!("This frees {frees}. It can't be undone."));
            ui.label(
                egui::RichText::new(if c.whole {
                    "They go from History altogether: battles, win rates, and the strategy and settings they ran with."
                } else {
                    "Their win rates, strategies and settings stay under History. Their battle lists and turn logs go; running one again with the same seed plays its battles again."
                })
                .color(theme::MUTED),
            );
            if let Some((limit, true)) = c.then {
                ui.label(egui::RichText::new(format!("From now on the oldest runs are cleared without asking, to stay under {}.", limit_text(limit))).color(theme::MUTED));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let yes = ui.add(theme::danger(&format!("{} {n}", if c.whole { "Remove" } else { "Clear" }))).clicked();
                let no = ui.add(theme::ghost("Cancel")).clicked();
                if yes {
                    Some(true)
                } else if no {
                    Some(false)
                } else {
                    None
                }
            })
            .inner
        });
        theme::dialog_top_line(ctx, m.response.layer_id, m.response.rect);
        match m.inner.or(m.should_close().then_some(false)) {
            Some(true) => {
                let c = self.storage.confirm.take().unwrap();
                if let Some((limit, auto)) = c.then {
                    (self.prefs.storage_limit, self.prefs.storage_auto) = (limit, auto);
                    self.save_prefs();
                }
                self.start_clearing(c.runs, c.whole);
            }
            Some(false) => self.storage.confirm = None,
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(gb: &[u64]) -> Usage {
        let runs: Vec<Run> = gb.iter().enumerate().map(|(i, g)| Run { dir: PathBuf::from(format!("none-{i}")), saved: SystemTime::now(), battles: g * storage::GB }).collect();
        let results = storage::bytes_of(&runs);
        Usage { runs, results, replays: 20 * storage::GB, total: results + 20 * storage::GB }
    }

    /// Choosing to clear by itself, or a lower limit with it on, asks first when it would delete
    /// something now; nothing changes until it is confirmed.
    #[test]
    fn asks_before_a_setting_deletes() {
        prefs::use_temp_dir();
        let mut app = App::new(PathOverrides::default());
        (app.prefs.storage_limit, app.prefs.storage_auto) = (10, false);
        app.storage.usage = Some(usage(&[4, 4, 4]));
        app.clear_by_itself();
        assert!(app.storage.clearing.is_none(), "warning only");
        app.set_storage(10, true);
        assert!(!app.prefs.storage_auto && app.storage.clearing.is_none());
        assert_eq!(app.storage.confirm.take().unwrap().runs.len(), 1);
        app.set_storage(25, true);
        assert!(app.storage.confirm.is_none());
        assert_eq!((app.prefs.storage_limit, app.prefs.storage_auto), (25, true));
        app.set_storage(5, true);
        assert!(app.storage.confirm.is_some() && app.prefs.storage_limit == 25);
        // Back to warning, for the tests that share these prefs.
        app.storage.confirm = None;
        app.set_storage(10, false);
    }

    /// The card, the warning and the question draw; pictures with `SNAPSHOT_DIR` set.
    #[test]
    fn storage_draws() {
        prefs::use_temp_dir();
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut app = App::new(PathOverrides::default());
        app.storage.off = true;
        (app.prefs.storage_limit, app.prefs.storage_auto) = (10, false);
        app.storage.usage = Some(usage(&[2; 121]));
        let out = std::env::var("SNAPSHOT_DIR").ok().map(PathBuf::from);
        let mut renderer = out.as_ref().and_then(|_| crate::export::Renderer::new());
        for (name, w, confirm, screen) in [("settings", 1400.0, false, Screen::Settings), ("narrow", 1100.0, false, Screen::Settings), ("confirm", 1100.0, true, Screen::History)] {
            app.screen = screen;
            if confirm {
                let runs = app.storage.usage.as_ref().unwrap().to_fit(10 * storage::GB);
                app.storage.confirm = Some(Confirm { runs, whole: false, then: Some((10, true)) });
            }
            if let (Some(out), Some(r)) = (&out, &mut renderer) {
                r.render(&ctx, egui::vec2(w, 900.0), 1.0, 3, false, |ctx| app.frame(ctx)).save(out.join(format!("storage-{name}.png"))).unwrap();
            } else {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, 900.0))), ..Default::default() };
                let _ = ctx.run(input, |ctx| app.frame(ctx));
            }
        }
        assert!(app.storage.confirm.is_some() && app.storage.clearing.is_none());
    }
}
