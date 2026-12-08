//! The "Export video" window: a battle's speed and turns, then the export's progress. The watcher
//! and the results both open it; the export runs on its own thread (see `sim::video`), so the app
//! stays usable and the watcher can be closed meanwhile.

use crate::theme;
use crate::viewer::ViewerJob;
use sim::driver::Driver;
use sim::video::{Options, SPEEDS};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

struct Running {
    path: PathBuf,
    frame: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
    /// What came of it: `Ok(true)` written, `Ok(false)` cancelled.
    result: Arc<Mutex<Option<Result<bool, String>>>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        // Also when the app closes: the thread then removes its unfinished file.
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

enum Stage {
    Choosing,
    Running(Running),
    Done(Result<PathBuf, String>),
}

pub struct VideoWindow {
    job: ViewerJob,
    /// The battle's turns, if known.
    last_turn: Option<u32>,
    speed: u32,
    whole: bool,
    from: u32,
    to: u32,
    stage: Stage,
    /// Come up in front next frame, centred over this (`None`: over the app).
    raise: Option<Option<egui::Rect>>,
}

impl VideoWindow {
    pub fn new(job: ViewerJob, last_turn: Option<u32>) -> VideoWindow {
        VideoWindow { job, last_turn, speed: 1, whole: true, from: 1, to: last_turn.unwrap_or(1).max(1), stage: Stage::Choosing, raise: Some(None) }
    }

    /// Bring the window to the front, centred over `over` (the watcher, if it was opened there):
    /// left where it was, it could be hidden behind the watcher.
    pub fn raise(&mut self, over: Option<egui::Rect>) {
        self.raise = Some(over);
    }

    pub fn running(&self) -> bool {
        matches!(self.stage, Stage::Running(_))
    }

    fn options(&self) -> Options {
        Options { speed: self.speed, turns: (!self.whole).then_some((self.from, self.to.max(self.from))) }
    }

    /// Write the video to `path`, as chosen.
    pub fn start(&mut self, path: PathBuf, ctx: &egui::Context) {
        let (job, options) = (self.job.clone(), self.options());
        let (frame, cancel, result) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let thread = {
            let (path, frame, cancel, result, ctx) = (path.clone(), frame.clone(), cancel.clone(), result.clone(), ctx.clone());
            std::thread::spawn(move || {
                let driver = Driver { game: &job.game, strategy: &job.strategy, snapshot: &job.snapshot, machine: job.machine, config: job.config.clone(), master_seed: job.seed };
                let mut on_frame = |f: u64| {
                    frame.store(f, Ordering::Relaxed);
                    !cancel.load(Ordering::Relaxed)
                };
                let r = sim::video::export_run(&driver, job.index, &path, options, &mut on_frame);
                *result.lock().unwrap() = Some(r.map(|r| r.is_some()).map_err(|e| format!("{e:#}")));
                ctx.request_repaint();
            })
        };
        self.stage = Stage::Running(Running { path, frame, cancel, result, thread: Some(thread) });
    }

    /// Draw the window; false once it is closed. `dir` is the folder videos were last saved to.
    pub fn show(&mut self, ctx: &egui::Context, dir: &mut Option<PathBuf>) -> bool {
        if let Stage::Running(r) = &self.stage {
            let result = r.result.lock().unwrap().take();
            match result {
                Some(Ok(true)) => self.stage = Stage::Done(Ok(r.path.clone())),
                Some(Ok(false)) => self.stage = Stage::Choosing,
                Some(Err(e)) => self.stage = Stage::Done(Err(e)),
                None => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        let mut open = true;
        // Closing the window would cancel: while it runs, only Cancel does that.
        let running = self.running();
        let id = egui::Id::new("export-video");
        let mut window = egui::Window::new(format!("Export video: run {}", self.job.index)).id(id).collapsible(false).resizable(false).default_width(420.0);
        if let Some(over) = self.raise.take() {
            let screen = ctx.content_rect();
            let over = over.map_or(screen, |r| r.intersect(screen));
            let size = ctx.memory(|m| m.area_rect(id)).map_or(egui::vec2(260.0, 200.0), |r| r.size());
            window = window.current_pos(over.center() - size / 2.0);
            ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
        }
        let window = if running { window } else { window.open(&mut open) };
        let shown = window.show(ctx, |ui| self.ui(ui, dir));
        if let Some(w) = shown {
            theme::dialog_top_line(ctx, w.response.layer_id, w.response.rect);
        }
        open
    }

    fn ui(&mut self, ui: &mut egui::Ui, dir: &mut Option<PathBuf>) {
        let mut save = false;
        let mut again = false;
        match &self.stage {
            Stage::Choosing => {
                ui.label(egui::RichText::new("An MP4 of this battle, without sound.").color(theme::MUTED));
                ui.horizontal(|ui| {
                    ui.label("Speed");
                    let items: Vec<(String, bool)> = SPEEDS.iter().map(|&s| (format!("{s}x"), s == self.speed)).collect();
                    if let Some(i) = theme::segmented(ui, &items) {
                        self.speed = SPEEDS[i];
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Turns");
                    if let Some(i) = theme::segmented(ui, &[("All".into(), self.whole), ("Some".into(), !self.whole)]) {
                        self.whole = i == 0;
                    }
                    if !self.whole {
                        let last = self.last_turn.unwrap_or(999).max(1);
                        ui.add(egui::DragValue::new(&mut self.from).range(1..=last));
                        ui.label("to");
                        ui.add(egui::DragValue::new(&mut self.to).range(self.from..=last));
                    }
                });
                save = ui.add(theme::action("Save video…")).clicked();
            }
            Stage::Running(r) => {
                let frame = r.frame.load(Ordering::Relaxed);
                ui.label(format!("Writing {}", r.path.display()));
                match self.job.expected_frames.filter(|&e| e > 0) {
                    Some(e) => ui.add(egui::ProgressBar::new((frame as f32 / e as f32).min(1.0)).desired_height(8.0).fill(theme::accent()).corner_radius(2)),
                    None => ui.spinner(),
                };
                ui.horizontal(|ui| {
                    let stopping = r.cancel.load(Ordering::Relaxed);
                    if ui.add_enabled(!stopping, theme::ghost("Cancel")).clicked() {
                        r.cancel.store(true, Ordering::Relaxed);
                    }
                    ui.label(egui::RichText::new(format!("frame {frame}")).color(theme::MUTED));
                });
            }
            Stage::Done(Ok(path)) => {
                ui.label(format!("Wrote {}", path.display()));
                ui.horizontal(|ui| {
                    if ui.add(theme::ghost("Open folder")).clicked()
                        && let Some(d) = path.parent()
                    {
                        let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn();
                    }
                    again = ui.add(theme::ghost("Export again")).clicked();
                });
            }
            Stage::Done(Err(e)) => {
                ui.label(egui::RichText::new(format!("Could not write the video: {e}")).color(theme::BAD));
                again = ui.add(theme::ghost("Back")).clicked();
            }
        }
        if again {
            self.stage = Stage::Choosing;
        }
        if save {
            let start = dir.clone().or_else(videos_dir).unwrap_or_default();
            let chosen = rfd::FileDialog::new().add_filter("MP4 video", &["mp4"]).set_directory(start).set_file_name(format!("run-{}-seed-{}.mp4", self.job.index, self.job.seed)).save_file();
            if let Some(path) = chosen {
                *dir = path.parent().map(Path::to_path_buf);
                self.start(path, ui.ctx());
            }
        }
    }
}

/// The user's Videos folder.
fn videos_dir() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    Some(PathBuf::from(home).join("Videos")).filter(|d| d.is_dir())
}
