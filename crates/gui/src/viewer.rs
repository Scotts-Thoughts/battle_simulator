//! Watch one run. The runs keep only their results, so the battle is first played again: one
//! thread simulates it (rendering off, recording the buttons pressed and a save state every couple
//! of seconds) while another plays those frames back as they come, with rewind, step, seek and
//! speed controls, so watching starts at once. The recorded buttons and the seeded start state
//! are also what a Super Shuckie replay file needs, so any watched run can be exported.

use crate::theme::Bold;
use crate::form::display_name;
use emu::{Buttons, Machine};
use sim::backend::MachineKind;
use sim::driver::{Driver, RunConfig, RunProgress, RunRecord};
use sim::game::Game;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const SPEEDS: [(u32, &str); 6] = [(1, "1x"), (2, "2x"), (4, "4x"), (8, "8x"), (16, "16x"), (0, "max")];

/// Frames between checkpoints (about two seconds of game time; 116 KB each).
const CHECKPOINT_EVERY: u64 = 120;
/// For machines whose states are large (a melonDS state is about 20 MB), fewer checkpoints: a
/// seek then re-emulates up to this many frames, about a second.
const CHECKPOINT_EVERY_LARGE: u64 = 600;

/// Frames emulated after restoring a checkpoint before a frame is shown: melonDS draws the 3D
/// layer (Generation 4 draws battle Pokémon with it) a frame late, so the first frame after a
/// restore lacks it.
const SETTLE: u64 = 2;

/// How often to keep a checkpoint for states of `state_len` bytes.
fn checkpoint_every(state_len: usize) -> u64 {
    if state_len > 4 << 20 { CHECKPOINT_EVERY_LARGE } else { CHECKPOINT_EVERY }
}
const FRAME_RATE: f64 = 59.7275;

#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum Phase {
    /// The battle is still being played again; what is ready so far can be watched.
    #[default]
    Simulating,
    /// All of it is ready.
    Playing,
}

#[derive(Default)]
pub struct Shared {
    /// RGBA, `frame_size` pixels (160x144 Game Boy, 240x160 Game Boy Advance).
    pub frame: Vec<u8>,
    pub frame_size: (usize, usize),
    /// Bumped whenever `frame` changes.
    pub frame_no: u64,
    pub phase: Phase,
    /// Frames simulated so far.
    pub sim_frame: u64,
    /// How long the battle is, from its run's record (the run being simulated again).
    pub expected: Option<u64>,
    /// Playback has caught up with the simulation, or wants a turn it has not reached: waiting.
    pub waiting: bool,
    /// Playback position: frames played, `1..=n`.
    pub pos: u64,
    pub n: u64,
    pub playing: bool,
    pub record: Option<RunRecord>,
    /// `turn_starts[t]` = the position at which turn `t` begins.
    pub turn_starts: Vec<u64>,
    pub message: Option<String>,
}

impl Shared {
    pub fn turn_at(&self, pos: u64) -> u32 {
        self.turn_starts.iter().rposition(|&s| s <= pos).unwrap_or(0) as u32
    }

    pub fn last_turn(&self) -> u32 {
        self.turn_starts.len().saturating_sub(1) as u32
    }
}

enum Cmd {
    Toggle,
    Seek(u64),
    SeekTurn(u32),
    Step(i64),
    StepTurn(i32),
    Export(PathBuf),
}

#[derive(Clone)]
pub struct ViewerJob {
    pub game: Arc<Game>,
    pub strategy: strategy::Strategy,
    pub snapshot: Arc<Vec<u8>>,
    pub machine: MachineKind,
    pub config: RunConfig,
    pub seed: u64,
    pub index: u64,
    pub rom_path: PathBuf,
    pub state_path: PathBuf,
    /// The run's length in frames, if known (for the progress shown while it is played again).
    pub expected_frames: Option<u64>,
}

pub struct Viewer {
    pub title: String,
    pub shared: Arc<Mutex<Shared>>,
    pub speed: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    tx: Sender<Cmd>,
    handle: Option<JoinHandle<()>>,
    pub texture: Option<egui::TextureHandle>,
    pub last_frame_no: u64,
    seek_turn: u32,
    slider_pos: u64,
    pub index: u64,
    pub seed: u64,
    /// Why this run cannot be exported as a Super Shuckie replay, if it cannot.
    export_problem: Option<&'static str>,
    export_dir: PathBuf,
    job: ViewerJob,
    /// "Export video…" was clicked: the battle and its turns, for the app to open the window with.
    pub video: Option<(ViewerJob, Option<u32>)>,
    /// Where that button was last drawn.
    #[cfg(test)]
    pub video_button: Option<egui::Rect>,
}

fn argb_to_rgba(src: &[u32], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(src.len() * 4);
    for &p in src {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]);
    }
}

/// A machine state to seek from, with where the host random stream stood (parity and ideal
/// modes keep it outside the save state; without it a seek plays a different battle).
struct Checkpoint {
    state: Vec<u8>,
    rng: Option<u64>,
}

impl Checkpoint {
    fn of(m: &dyn Machine) -> Checkpoint {
        Checkpoint { state: m.save_state(), rng: m.host_rng() }
    }

    fn restore(&self, m: &mut dyn Machine) {
        m.restore(&self.state);
        if let Some(r) = self.rng {
            m.set_host_rng(r);
        }
    }
}

/// What the simulating thread has produced and the player has not yet taken.
#[derive(Default)]
struct Feed {
    inputs: Vec<u32>,
    checkpoints: Vec<Checkpoint>,
    turn_starts: Vec<u64>,
    record: Option<RunRecord>,
    done: bool,
}

/// Everything playback needs, owned by the thread.
struct Player<'g> {
    emu: Box<dyn Machine>,
    machine: MachineKind,
    game: &'g Game,
    rom_path: PathBuf,
    /// The buttons of every frame simulated so far.
    inputs: Vec<u32>,
    /// `checkpoints[k]` is the state at position `k * every`; `[0]` is the start state.
    checkpoints: Vec<Checkpoint>,
    every: u64,
    turn_starts: Vec<u64>,
    /// The whole battle has been simulated.
    done: bool,
    /// A turn asked for that the simulation has not reached yet.
    pending_turn: Option<u32>,
    pos: u64,
    playing: bool,
    buf: Vec<u8>,
    shared: Arc<Mutex<Shared>>,
    ctx: egui::Context,
}

impl Player<'_> {
    fn n(&self) -> u64 {
        self.inputs.len() as u64
    }

    /// Take what the simulation has produced since last time. This never moves the position, also
    /// not when the battle becomes complete: playback just goes on from where it is.
    fn take_feed(&mut self, feed: &Mutex<Feed>) {
        let mut f = feed.lock().unwrap();
        if f.inputs.is_empty() && f.turn_starts.is_empty() && f.record.is_none() && f.done == self.done {
            return;
        }
        self.inputs.append(&mut f.inputs);
        self.checkpoints.append(&mut f.checkpoints);
        self.turn_starts.append(&mut f.turn_starts);
        self.done = f.done;
        let record = f.record.take();
        drop(f);
        let mut s = self.shared.lock().unwrap();
        s.n = self.n();
        s.turn_starts = self.turn_starts.clone();
        if record.is_some() {
            s.record = record;
        }
        if self.done {
            s.phase = Phase::Playing;
        }
        drop(s);
        self.try_pending();
        self.ctx.request_repaint();
    }

    /// Go to the turn asked for once the simulation has got there.
    fn try_pending(&mut self) {
        let Some(t) = self.pending_turn else { return };
        let reached = self.turn_starts.get(t as usize).is_some_and(|&start| self.n() > start);
        if reached || (self.done && self.n() > 0) {
            self.pending_turn = None;
            self.seek_turn(t);
        }
    }

    fn publish(&mut self) {
        argb_to_rgba(self.emu.frame_pixels(), &mut self.buf);
        let (w, h) = self.emu.frame_dimensions();
        let mut s = self.shared.lock().unwrap();
        std::mem::swap(&mut s.frame, &mut self.buf);
        s.frame_size = (w as usize, h as usize);
        s.frame_no += 1;
        s.pos = self.pos;
        s.playing = self.playing;
        drop(s);
        self.ctx.request_repaint();
    }

    /// Advance one frame (the position must be below `n`).
    fn advance(&mut self) {
        self.emu.run_frame(Buttons(self.inputs[self.pos as usize]));
        self.pos += 1;
    }

    /// Jump to position `p` (clamped to `1..=n`): restore the checkpoint at least [`SETTLE`]
    /// frames before it (or the start) and run up to it.
    fn seek(&mut self, p: u64) {
        if self.n() == 0 {
            return;
        }
        let p = p.clamp(1, self.n());
        let k = (p.saturating_sub(SETTLE) / self.every) as usize;
        self.checkpoints[k].restore(self.emu.as_mut());
        self.pos = k as u64 * self.every;
        while self.pos < p {
            self.advance();
        }
        self.publish();
    }

    fn turn_at(&self, pos: u64) -> u32 {
        self.turn_starts.iter().rposition(|&s| s <= pos).unwrap_or(0) as u32
    }

    fn seek_turn(&mut self, t: u32) {
        if !self.done && (t as usize >= self.turn_starts.len() || self.turn_starts[t as usize] >= self.n()) {
            // Not simulated yet: go there when it is.
            self.pending_turn = Some(t);
            return;
        }
        let t = (t as usize).min(self.turn_starts.len().saturating_sub(1));
        self.seek(self.turn_starts[t]);
    }

    fn apply(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Toggle => {
                if self.done && self.pos >= self.n() {
                    self.seek(1);
                }
                self.playing = !self.playing;
                self.publish();
            }
            Cmd::Seek(p) => {
                self.pending_turn = None;
                self.seek(p);
            }
            Cmd::SeekTurn(t) => {
                self.seek_turn(t);
            }
            Cmd::Step(d) => {
                self.playing = false;
                if d > 0 && self.pos < self.n() {
                    for _ in 0..d {
                        if self.pos < self.n() {
                            self.advance();
                        }
                    }
                    self.publish();
                } else if d < 0 {
                    self.seek(self.pos.saturating_sub(d.unsigned_abs()));
                }
            }
            Cmd::StepTurn(d) => {
                let cur = self.turn_at(self.pos);
                // Going back from the middle of a turn goes to its start first.
                let target = if d < 0 && self.turn_starts.get(cur as usize).is_some_and(|&s| s < self.pos) {
                    cur
                } else {
                    cur.saturating_add_signed(d)
                };
                self.seek_turn(target);
            }
            Cmd::Export(path) => {
                let result = sim::replay::write_shuckie_replay(&path, self.game, self.machine, &self.rom_path, &self.checkpoints[0].state, &self.inputs);
                let mut s = self.shared.lock().unwrap();
                s.message = Some(match result {
                    Ok(()) => format!("Wrote {}", path.display()),
                    Err(e) => format!("Could not write the replay: {e:#}"),
                });
                drop(s);
                self.ctx.request_repaint();
            }
        }
    }
}

impl Viewer {
    /// Watch a run. It always plays from the first frame, as soon as that is ready, and plays on
    /// while the rest is simulated, waiting only when it catches up; `turn_hint` (an example's key
    /// turn, often the battle's last) only fills in the Turn box, so Go jumps there.
    pub fn start(job: ViewerJob, title: String, ctx: egui::Context, turn_hint: Option<u32>) -> Viewer {
        let shared = Arc::new(Mutex::new(Shared { expected: job.expected_frames, ..Default::default() }));
        // 4x by default: a battle is minutes long at the console's own speed.
        let speed = Arc::new(AtomicU32::new(4));
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<Cmd>();
        let (s2, sp2, st2) = (shared.clone(), speed.clone(), stop.clone());
        let (index, seed) = (job.index, job.seed);
        // A native (parity) battle's random numbers come from the simulator, which a replay cannot
        // carry: its buttons alone play a different battle. (The results' replay export searches
        // for button timing that makes the real game roll the same numbers instead.)
        let export_problem = if job.config.rng == sim::RngMode::Parity {
            Some(
                "Not available for battles run on the native battle engine: it feeds the game its own random numbers, which a replay cannot carry, so the replay would play a different battle. Use the .replay… button in the results instead: it searches for button timing that reproduces the battle.",
            )
        } else {
            sim::replay::export_problem(job.config.rng, job.config.turbo)
        };
        let export_dir = sim::replay::replays_dir_for(&job.state_path)
            .filter(|d| d.is_dir())
            .or_else(|| job.state_path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        let kept = job.clone();
        let handle = std::thread::spawn(move || run_thread(job, s2, sp2, st2, rx, ctx));
        Viewer {
            title,
            shared,
            speed,
            stop,
            tx,
            handle: Some(handle),
            texture: None,
            last_frame_no: u64::MAX,
            seek_turn: turn_hint.unwrap_or(1).max(1),
            slider_pos: 1,
            index,
            seed,
            export_problem,
            export_dir,
            job: kept,
            video: None,
            #[cfg(test)]
            video_button: None,
        }
    }

    /// True while the window needs frequent repaints (simulating or playing).
    pub fn active(&self) -> bool {
        let s = self.shared.lock().unwrap();
        s.phase == Phase::Simulating || s.playing
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    /// The id of the window it is drawn in.
    #[cfg(test)]
    pub fn window_id(&self) -> egui::Id {
        egui::Id::new(self.title.clone())
    }

    /// Draw the frame, the controls and the turn log.
    pub fn ui(&mut self, ui: &mut egui::Ui, game: &Game) {
        let (phase, pos, n, playing, sim_frame, turn, last_turn, message, has_record, expected, waiting) = {
            let s = self.shared.lock().unwrap();
            let (w, h) = s.frame_size;
            if s.frame_no != self.last_frame_no && w > 0 && s.frame.len() == w * h * 4 {
                let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &s.frame);
                match &mut self.texture {
                    Some(t) => t.set(image, egui::TextureOptions::NEAREST),
                    None => self.texture = Some(ui.ctx().load_texture("viewer-frame", image, egui::TextureOptions::NEAREST)),
                }
                self.last_frame_no = s.frame_no;
                self.slider_pos = s.pos;
            }
            (s.phase, s.pos, s.n, s.playing, s.sim_frame, s.turn_at(s.pos), s.last_turn(), s.message.clone(), s.record.is_some(), s.expected, s.waiting)
        };
        // The controls work on what has been simulated so far.
        let ready = n > 0;
        let done = phase == Phase::Playing;

        // Keyboard, unless a text field has focus: Space, Left/Right, Up/Down, Home/End.
        if ready && ui.ctx().memory(|m| m.focused().is_none()) {
            use egui::Key;
            let keys = ui.ctx().input(|i| {
                [Key::Space, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End].map(|k| i.key_pressed(k))
            });
            let shift = ui.ctx().input(|i| i.modifiers.shift);
            let frames = if shift { 10 } else { 1 };
            if keys[0] {
                self.send(Cmd::Toggle);
            }
            if keys[1] {
                self.send(Cmd::Step(-frames));
            }
            if keys[2] {
                self.send(Cmd::Step(frames));
            }
            if keys[3] {
                self.send(Cmd::StepTurn(-1));
            }
            if keys[4] {
                self.send(Cmd::StepTurn(1));
            }
            if keys[5] {
                self.send(Cmd::Seek(1));
            }
            if keys[6] {
                self.send(Cmd::Seek(n));
            }
        }

        ui.horizontal(|ui| {
            ui.add_enabled_ui(ready, |ui| {
                if ui.add(crate::theme::ghost("⏮ Start")).on_hover_text("Back to the first frame").clicked() {
                    self.send(Cmd::Seek(1));
                }
                if ui.add(crate::theme::ghost("⏪ Turn")).on_hover_text("Back one turn").clicked() {
                    self.send(Cmd::StepTurn(-1));
                }
                if ui.add(crate::theme::ghost("◀ Frame")).on_hover_text("Back one frame").clicked() {
                    self.send(Cmd::Step(-1));
                }
                let play = if playing { "⏸ Pause" } else if done && pos >= n { "▶ Replay" } else { "▶ Play" };
                if ui.add(crate::theme::ghost(play)).clicked() {
                    self.send(Cmd::Toggle);
                }
                if ui.add(crate::theme::ghost("Frame ▶")).on_hover_text("Forward one frame").clicked() {
                    self.send(Cmd::Step(1));
                }
                if ui.add(crate::theme::ghost("Turn ⏩")).on_hover_text("Forward one turn").clicked() {
                    self.send(Cmd::StepTurn(1));
                }
                if ui.add(crate::theme::ghost("End ⏭")).on_hover_text(if done { "The last frame" } else { "The last frame simulated so far" }).clicked() {
                    self.send(Cmd::Seek(n));
                }
            });
            ui.separator();
            ui.label("Speed:");
            let cur = self.speed.load(Ordering::Relaxed);
            let items: Vec<(String, bool)> = SPEEDS.iter().map(|&(v, label)| (label.to_string(), cur == v)).collect();
            if let Some(i) = crate::theme::segmented(ui, &items) {
                self.speed.store(SPEEDS[i].0, Ordering::Relaxed);
            }
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(ready, |ui| {
                ui.label("Turn");
                ui.add(egui::DragValue::new(&mut self.seek_turn).range(1..=last_turn.max(1)));
                if ui.add(crate::theme::ghost("Go")).clicked() {
                    self.send(Cmd::SeekTurn(self.seek_turn));
                }
                ui.separator();
                let slider = ui.add(egui::Slider::new(&mut self.slider_pos, 1..=n.max(1)).show_value(false).text("frame"));
                if slider.changed() {
                    self.send(Cmd::Seek(self.slider_pos));
                }
            });
        });
        if let Some(t) = &self.texture {
            // Three times the console's resolution (480x432 Game Boy, 720x480 Game Boy Advance).
            let size = t.size_vec2() * 3.0;
            ui.add(egui::Image::new(t).fit_to_exact_size(size));
        } else {
            ui.add_space(432.0);
        }
        if !done {
            // The run is being played again; say so, with how far it has got.
            ui.horizontal(|ui| {
                ui.spinner();
                let of = expected.map(|e| format!(" of about {e}")).unwrap_or_default();
                let text = if waiting || n == 0 {
                    format!("Waiting… regenerating the battle: frame {sim_frame}{of}")
                } else {
                    format!("Regenerating the rest of the battle: frame {sim_frame}{of}; watch meanwhile")
                };
                ui.label(egui::RichText::new(text).color(crate::theme::WARN));
                if let Some(e) = expected.filter(|&e| e > 0) {
                    ui.add_sized([140.0, 8.0], egui::ProgressBar::new((sim_frame as f32 / e as f32).min(1.0)).desired_height(8.0).fill(crate::theme::accent()).corner_radius(2));
                }
            })
            .response
            .on_hover_text("Runs keep only their results, so a run is played again to watch it. Playback starts as soon as the first frames are ready; jumping ahead waits until the battle gets there.");
        }
        if ready {
            {
                let s = self.shared.lock().unwrap();
                let choice = s
                    .record
                    .as_ref()
                    .and_then(|r| r.log.iter().find(|t| t.turn == turn))
                    .map(|t| {
                        let mv = if t.my_move == 0 { "(forced)".to_string() } else { display_name(game.data.move_name(t.my_move)) };
                        match &t.reason {
                            Some(why) => format!("{mv} ({why})"),
                            None => mv,
                        }
                    })
                    .unwrap_or_else(|| "-".into());
                drop(s);
                let so_far = if done { "" } else { " so far" };
                ui.label(format!("Frame {pos} / {n}{so_far}   turn {turn} / {last_turn}   your choice: {choice}"));
                ui.label(
                    egui::RichText::new("Keys: Space play/pause · Left/Right a frame (Shift: 10) · Up/Down a turn · Home/End · Esc closes")
                        .size(12.0)
                        .color(crate::theme::FAINT),
                );
            }
        }
        ui.horizontal(|ui| {
            let video = ui.add_enabled(done, crate::theme::ghost("Export video…"));
            #[cfg(test)]
            {
                self.video_button = ui.is_rect_visible(video.rect).then_some(video.rect);
            }
            if video.on_hover_text("Write this battle as an MP4, all of it or some turns").on_disabled_hover_text("Once the whole battle is ready").clicked() {
                self.video = Some((ViewerJob { expected_frames: Some(n), ..self.job.clone() }, Some(last_turn)));
            }
            let can_export = done && self.export_problem.is_none();
            let button = ui.add_enabled(can_export, crate::theme::ghost("Export Super Shuckie replay…"));
            let button = match self.export_problem {
                Some(why) => button.on_disabled_hover_text(why),
                None => button.on_hover_text("Write this battle as a .replay file Super Shuckie can play (Replays > Play replay)"),
            };
            if button.clicked() {
                let dialog = rfd::FileDialog::new()
                    .add_filter("Super Shuckie replay", &["replay"])
                    .set_directory(&self.export_dir)
                    .set_file_name(format!("run-{}-seed-{}.replay", self.index, self.seed));
                if let Some(path) = dialog.save_file() {
                    self.send(Cmd::Export(path));
                }
            }
            if let Some(m) = &message {
                ui.label(m);
            }
        });
        if has_record {
            let s = self.shared.lock().unwrap();
            let rec = s.record.as_ref().unwrap();
            ui.separator();
            ui.strong(format!(
                "Result: {:?}{}{} after {} turns",
                rec.outcome,
                rec.stall_reason.as_ref().map(|r| format!(" ({r})")).unwrap_or_default(),
                rec.gave_up.as_ref().map(|r| format!(" (counted as lost: {r})")).unwrap_or_default(),
                rec.turns
            ));
            ui.label(egui::RichText::new("Click a turn to jump to it.").weak());
            let mut clicked = None;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                clicked = turn_log_ui(ui, game, rec, Some(turn));
            });
            drop(s);
            if let Some(t) = clicked {
                self.seek_turn = t;
                self.send(Cmd::SeekTurn(t));
            }
        }
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_thread(
    job: ViewerJob,
    shared: Arc<Mutex<Shared>>,
    speed: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    rx: Receiver<Cmd>,
    ctx: egui::Context,
) {
    let config = RunConfig { keep_log: true, keep_inputs: true, ..job.config.clone() };
    let driver = Driver { game: &job.game, strategy: &job.strategy, snapshot: &job.snapshot, machine: job.machine, config: config.clone(), master_seed: job.seed };
    let mut emu = driver.emulator();
    let start_state = driver.start_state(emu.as_mut(), job.index);
    let every = checkpoint_every(start_state.len());
    let start_state = Checkpoint { state: start_state, rng: emu.host_rng() };

    // Simulate on a second emulator, handing over each frame's buttons, a checkpoint every
    // `every` frames and where each turn starts, while this thread plays them back.
    let feed = Arc::new(Mutex::new(Feed::default()));
    let quit = Arc::new(AtomicBool::new(false));
    let simulation = {
        let (feed, quit, stop, shared, ctx) = (feed.clone(), quit.clone(), stop.clone(), shared.clone(), ctx.clone());
        let (game, strategy, snapshot, machine, seed, index) = (job.game.clone(), job.strategy.clone(), job.snapshot.clone(), job.machine, job.seed, job.index);
        std::thread::spawn(move || {
            let driver = Driver { game: &game, strategy: &strategy, snapshot: &snapshot, machine, config, master_seed: seed };
            let mut emu = driver.emulator();
            // `pr.turn` was in effect at the start of frame `pr.frame`, i.e. at position `pr.frame - 1`.
            let mut turns_seen = 1;
            let mut hook = |e: &dyn Machine, pr: &RunProgress| -> bool {
                if stop.load(Ordering::Relaxed) || quit.load(Ordering::Relaxed) {
                    return false;
                }
                let checkpoint = pr.frame.is_multiple_of(every).then(|| Checkpoint::of(e));
                let mut f = feed.lock().unwrap();
                f.inputs.push(pr.buttons);
                f.checkpoints.extend(checkpoint);
                while turns_seen <= pr.turn as usize {
                    f.turn_starts.push(pr.frame - 1);
                    turns_seen += 1;
                }
                drop(f);
                if pr.frame.is_multiple_of(64) {
                    shared.lock().unwrap().sim_frame = pr.frame;
                    ctx.request_repaint();
                }
                true
            };
            let record = driver.run(emu.as_mut(), index, Some(&mut hook));
            if record.stall_reason.as_deref() == Some(sim::driver::CANCELLED) {
                return;
            }
            // The record's buttons are the ones handed over frame by frame.
            let frames = record.inputs.as_ref().map_or(0, |i| i.len() as u64);
            shared.lock().unwrap().sim_frame = frames;
            let mut f = feed.lock().unwrap();
            f.record = Some(record);
            f.done = true;
            drop(f);
            ctx.request_repaint();
        })
    };

    emu.set_rendering(true);
    let mut player = Player {
        emu,
        machine: job.machine,
        game: &job.game,
        rom_path: job.rom_path.clone(),
        inputs: Vec::new(),
        checkpoints: vec![start_state],
        every,
        turn_starts: vec![0],
        done: false,
        // Open at the first frame as soon as it is there.
        pending_turn: Some(0),
        pos: 0,
        playing: true,
        buf: Vec::new(),
        shared: shared.clone(),
        ctx: ctx.clone(),
    };
    play(&mut player, &feed, &speed, &stop, &rx);
    quit.store(true, Ordering::Relaxed);
    let _ = simulation.join();
}

/// Play back what the simulation hands over, following the commands, until told to stop.
fn play(player: &mut Player, feed: &Mutex<Feed>, speed: &AtomicU32, stop: &AtomicBool, rx: &Receiver<Cmd>) {
    let mut next = Instant::now();
    let mut waiting = false;
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        player.take_feed(feed);
        loop {
            match rx.try_recv() {
                Ok(cmd) => {
                    player.apply(cmd);
                    next = Instant::now();
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        // Caught up with the simulation (or waiting for a turn it has not reached).
        let wait = player.pending_turn.is_some() || (player.playing && player.pos >= player.n() && !player.done);
        if wait != waiting {
            waiting = wait;
            player.shared.lock().unwrap().waiting = wait;
            player.ctx.request_repaint();
        }
        if player.playing && !wait && player.pos < player.n() {
            let speed = speed.load(Ordering::Relaxed);
            player.advance();
            let end = player.done && player.pos >= player.n();
            if speed != 0 || player.pos.is_multiple_of(8) || player.pos >= player.n() {
                if end {
                    player.playing = false;
                }
                player.publish();
            }
            if speed != 0 {
                next += Duration::from_secs_f64(1.0 / (FRAME_RATE * speed as f64));
                let now = Instant::now();
                if next > now {
                    std::thread::sleep(next - now);
                } else if now - next > Duration::from_millis(250) {
                    next = now;
                }
            }
        } else {
            if player.playing && player.done && player.pos >= player.n() {
                player.playing = false;
                player.publish();
            }
            // Wake for a command, or soon to look for more frames while waiting.
            let timeout = Duration::from_millis(if wait { 5 } else { 50 });
            match rx.recv_timeout(timeout) {
                Ok(cmd) => player.apply(cmd),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            }
            next = Instant::now();
        }
    }
}

/// The turn-by-turn table. Returns the turn whose row was clicked, if any; `current` is highlighted.
pub fn turn_log_ui(ui: &mut egui::Ui, game: &Game, rec: &RunRecord, current: Option<u32>) -> Option<u32> {
    let mv = |id: u16| if id == 0 { "-".to_string() } else { display_name(game.data.move_name(id)) };
    let mut clicked = None;
    egui::Grid::new(("turnlog", rec.run)).striped(true).show(ui, |ui| {
        for h in ["Turn", "Enemy", "Your HP", "Foe HP", "You", "Foe", "Why", "Hits"] {
            ui.strong(h);
        }
        ui.end_row();
        for t in &rec.log {
            // A level-up shows before the first turn after the knockout that brought it.
            for l in rec.level_ups.iter().filter(|l| l.turn + 1 == t.turn) {
                ui.label("");
                ui.label(egui::RichText::new(format!("Lv {}", l.level)).color(crate::theme::accent()).bold());
                for _ in 0..4 {
                    ui.label("");
                }
                ui.label(egui::RichText::new(display_name(&sim::stats::level_up_text(game, l))).color(crate::theme::accent()));
                ui.label("");
                ui.end_row();
            }
            if ui.selectable_label(current == Some(t.turn), t.turn.to_string()).clicked() {
                clicked = Some(t.turn);
            }
            ui.label(format!("#{} {}", t.foe_slot + 1, display_name(game.data.species_name(t.foe_species))));
            ui.label(t.my_hp.to_string());
            ui.label(t.foe_hp.to_string());
            ui.label(if t.my_move == 0 { "(forced)".into() } else { mv(t.my_move) });
            ui.label(mv(t.foe_move));
            ui.label(t.reason.clone().unwrap_or_default());
            let hits: Vec<String> = t
                .hits
                .iter()
                .map(|h| {
                    format!(
                        "{} {} {}{}",
                        if h.on_me { "you -" } else { "foe -" },
                        h.damage,
                        if h.move_id == 0 { "(other)".to_string() } else { format!("({})", mv(h.move_id)) },
                        if h.crit { " crit" } else { "" }
                    )
                })
                .collect();
            ui.label(hits.join("; "));
            ui.end_row();
        }
    });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::game::GamePaths;

    /// The viewer's player without a window, on a Generation 4 battle (both screens, 20 MB states,
    /// a checkpoint every 600 frames): pause, then seek as the controls do, including just after
    /// a checkpoint; every published frame must be the one a straight playback of the recorded
    /// buttons shows at that position. (Not position 1: the first frame after the start state
    /// shows whatever 3D layer the emulator drew last, there and in the straight playback alike.)
    /// Skips without the ROM or the battle state.
    #[test]
    fn ds_seeks_show_the_frames_of_a_straight_playback() {
        let state_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gen4/platinum-rival-burmy.save_state");
        let Ok(state) = std::fs::read(&state_path) else {
            eprintln!("skipping: {} is missing", state_path.display());
            return;
        };
        let paths = GamePaths::resolve(None, None, None, None, Some(&state)).unwrap();
        let Ok(game) = Game::load(&paths) else {
            eprintln!("skipping: no Platinum ROM");
            return;
        };
        let p = sim::prepare(&game, &state, &Default::default()).unwrap();
        let (strategy, _) = sim::load_strategy("Starly: Tackle\nChimchar: Tackle", &game, &p.info).unwrap();
        let game = Arc::new(game);
        let snapshot = Arc::new(p.snapshot);
        let job = ViewerJob {
            game: game.clone(),
            strategy: strategy.clone(),
            snapshot: snapshot.clone(),
            machine: p.machine,
            config: RunConfig::default(),
            seed: 3,
            index: 0,
            rom_path: paths.rom.clone(),
            state_path,
            expected_frames: None,
        };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = {
            let (shared, stop, speed) = (shared.clone(), Arc::new(AtomicBool::new(false)), Arc::new(AtomicU32::new(0)));
            std::thread::spawn(move || run_thread(job, shared, speed, stop, rx, egui::Context::default()))
        };
        let wait = |done: &dyn Fn(&Shared) -> bool| {
            let t = Instant::now();
            while !done(&shared.lock().unwrap()) {
                assert!(t.elapsed() < Duration::from_secs(300), "the viewer thread did not get there");
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&|s| s.phase == Phase::Playing);
        tx.send(Cmd::Toggle).unwrap();
        wait(&|s| !s.playing);
        let (n, inputs) = {
            let s = shared.lock().unwrap();
            (s.n, s.record.as_ref().unwrap().inputs.clone().unwrap())
        };
        assert!(n > 1300, "a battle of {n} frames is too short for this test");
        let positions = [2, 3, 599, 600, 601, 602, 1200, 1201, 1202, 1203, n / 2, n];

        // The straight playback: the same start state, rendering on throughout.
        let driver = Driver { game: &game, strategy: &strategy, snapshot: &snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 3 };
        let mut emu = driver.emulator();
        let start = driver.start_state(emu.as_mut(), 0);
        emu.restore(&start);
        emu.set_rendering(true);
        let mut want = std::collections::BTreeMap::new();
        let mut buf = Vec::new();
        for (pos, &b) in (1..=n).zip(&inputs) {
            emu.run_frame(Buttons(b));
            if positions.contains(&pos) {
                argb_to_rgba(emu.frame_pixels(), &mut buf);
                want.insert(pos, buf.clone());
            }
        }

        // Seek in an order that goes back and forth.
        for &pos in positions.iter().rev().chain(positions.iter()) {
            let before = shared.lock().unwrap().frame_no;
            tx.send(Cmd::Seek(pos)).unwrap();
            wait(&|s| s.frame_no > before);
            let s = shared.lock().unwrap();
            assert_eq!((s.pos, s.frame_size), (pos, (256, 384)));
            let differing = s.frame.chunks_exact(4).zip(want[&pos].chunks_exact(4)).filter(|(a, b)| a != b).count();
            assert_eq!(differing, 0, "after seeking to {pos} of {n}, {differing} pixels differ from the straight playback");
        }
        drop(tx);
        thread.join().unwrap();
    }

    /// However the viewer is opened (the results' "Watch this run" with no turn, an example chip
    /// or `--watch --turn` with a turn, which for a loss or a win is the battle's last), playback
    /// starts at the first frame while the battle is still being played again, and only ever moves
    /// forward: the battle becoming complete must not move it, neither back to the start nor to
    /// the end (Scott's reports). At 4x, and at max speed up to the end. Goes through [`Viewer::start`], as the app does.
    /// Skips without the user's Cloyster vs Red state or the Crystal ROM.
    #[test]
    fn plays_on_from_the_first_frame_while_loading() {
        let Some(appdata) = std::env::var_os("APPDATA") else { return };
        let state_path = std::path::Path::new(&appdata).join("battlesim/replays/C200-Cloyster-1-12812-8a140875/157 Pkmn Trainer Red (63-1).save_state");
        let Ok(state) = std::fs::read(&state_path) else {
            eprintln!("skipping: {} is missing", state_path.display());
            return;
        };
        let Ok(paths) = GamePaths::resolve(None, None, None, None, Some(&state)) else { return };
        let Ok(game) = Game::load(&paths) else {
            eprintln!("skipping: no Crystal ROM");
            return;
        };
        let p = sim::prepare(&game, &state, &sim::SetupOptions { fast: true, ..Default::default() }).unwrap();
        let text = "Snorlax:\n  Curse to atk +6, Rest, Return until KO\n  when my.status == par: Rest\ndefault: Return until KO\n";
        let (strategy, _) = sim::load_strategy(text, &game, &p.info).unwrap();
        let game = Arc::new(game);
        let snapshot = Arc::new(p.snapshot);
        for (start_at_turn, speed) in [(None, 4), (Some(3), 4), (Some(u32::MAX), 4), (None, 0)] {
            let case = format!("opened with {start_at_turn:?} at speed {speed}");
            let job = ViewerJob {
                game: game.clone(),
                strategy: strategy.clone(),
                snapshot: snapshot.clone(),
                machine: p.machine,
                config: RunConfig::default(),
                seed: 1,
                index: 0,
                rom_path: paths.rom.clone(),
                state_path: state_path.clone(),
                expected_frames: None,
            };
            let opened = Instant::now();
            let viewer = Viewer::start(job, "test".into(), egui::Context::default(), start_at_turn);
            viewer.speed.store(speed, Ordering::Relaxed);
            let (mut last, mut first, mut at_done) = (0, None, None);
            loop {
                assert!(opened.elapsed() < Duration::from_secs(300), "{case}: the viewer did not get there");
                std::thread::sleep(Duration::from_millis(1));
                let s = viewer.shared.lock().unwrap();
                assert!(s.pos >= last, "{case}: playback went back from frame {last} to {} of {}", s.pos, s.n);
                last = s.pos;
                if s.pos > 0 && first.is_none() {
                    first = Some((s.pos, s.phase == Phase::Simulating));
                }
                if s.phase == Phase::Playing && at_done.is_none() {
                    assert!(s.n > 1000, "a battle of {} frames is too short for this test", s.n);
                    at_done = Some((Instant::now(), s.pos, s.n));
                }
                let Some((when, pos, n)) = at_done else { continue };
                if speed == 0 {
                    // To the end, and stop there.
                    if !s.playing {
                        assert_eq!(s.pos, n, "{case}: stopped before the end");
                        break;
                    }
                } else if when.elapsed() > Duration::from_millis(500) {
                    // Still playing, at its own speed (4x is about 240 frames a second).
                    assert!(s.playing && s.pos > pos, "{case}: playback stopped at {pos} of {n} once loaded");
                    let most = (opened.elapsed().as_secs_f64() * FRAME_RATE * speed as f64) as u64 + 60;
                    assert!(s.pos <= most, "{case}: playback is at {} of {n}, further than it can have played ({most})", s.pos);
                    break;
                }
            }
            let (first, simulating) = first.unwrap();
            assert!(simulating, "{case}: nothing was shown until the whole battle was ready");
            if speed != 0 {
                assert!(first <= 60, "{case}: playback started at frame {first}");
            }
            // The turn asked for is only filled in, for Go.
            assert_eq!(viewer.seek_turn, start_at_turn.unwrap_or(1).max(1));
        }
    }

    /// Playback that catches up with the simulation waits at the last frame there is, and goes on
    /// from that frame when more come, here together with the battle's end. The frames are handed
    /// over in two parts, so it is sure to catch up. Skips without the user's Cloyster vs Red state
    /// or the Crystal ROM.
    #[test]
    fn waits_when_it_catches_up_and_plays_on() {
        let Some(appdata) = std::env::var_os("APPDATA") else { return };
        let state_path = std::path::Path::new(&appdata).join("battlesim/replays/C200-Cloyster-1-12812-8a140875/157 Pkmn Trainer Red (63-1).save_state");
        let Ok(state) = std::fs::read(&state_path) else {
            eprintln!("skipping: {} is missing", state_path.display());
            return;
        };
        let Ok(paths) = GamePaths::resolve(None, None, None, None, Some(&state)) else { return };
        let Ok(game) = Game::load(&paths) else {
            eprintln!("skipping: no Crystal ROM");
            return;
        };
        let p = sim::prepare(&game, &state, &sim::SetupOptions { fast: true, ..Default::default() }).unwrap();
        let (strategy, _) = sim::load_strategy("default: Return until KO
", &game, &p.info).unwrap();
        let driver = Driver { game: &game, strategy: &strategy, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 1 };
        let (first, all) = (200, 400);
        let feed = Mutex::new(Feed { inputs: vec![0; first], ..Default::default() });
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (speed, stop) = (AtomicU32::new(16), AtomicBool::new(false));
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let (_tx, rx) = std::sync::mpsc::channel();
                let mut emu = driver.emulator();
                let state = driver.start_state(emu.as_mut(), 0);
                let start = Checkpoint { state, rng: emu.host_rng() };
                emu.set_rendering(true);
                let mut player = Player {
                    emu,
                    machine: p.machine,
                    game: &game,
                    rom_path: paths.rom.clone(),
                    inputs: Vec::new(),
                    checkpoints: vec![start],
                    every: 1000,
                    turn_starts: vec![0],
                    done: false,
                    pending_turn: Some(0),
                    pos: 0,
                    playing: true,
                    buf: Vec::new(),
                    shared: shared.clone(),
                    ctx: egui::Context::default(),
                };
                play(&mut player, &feed, &speed, &stop, &rx);
            });
            // Every position shown until `there`; gives up after a minute.
            let follow = |there: &dyn Fn(&Shared) -> bool| {
                let (t, mut seen) = (Instant::now(), Vec::new());
                while t.elapsed() < Duration::from_secs(60) {
                    let s = shared.lock().unwrap();
                    seen.push(s.pos);
                    if there(&s) {
                        return (true, seen);
                    }
                    drop(s);
                    std::thread::sleep(Duration::from_micros(200));
                }
                (false, seen)
            };
            let (caught_up, _) = follow(&|s| s.waiting && s.pos == first as u64);
            std::thread::sleep(Duration::from_millis(100));
            let held = {
                let s = shared.lock().unwrap();
                (s.pos, s.playing, s.waiting)
            };
            {
                let mut f = feed.lock().unwrap();
                f.inputs = vec![0; all - first];
                f.done = true;
            }
            let (ended, seen) = follow(&|s| s.phase == Phase::Playing && !s.playing);
            // Before any assertion, or a failure would leave the scope waiting for the player.
            stop.store(true, Ordering::Relaxed);
            assert!(caught_up, "playback never caught up and waited");
            assert_eq!(held, (first as u64, true, true), "while waiting");
            assert!(ended, "playback did not go on to the end");
            assert!(seen.is_sorted() && seen[0] >= first as u64, "playback went back: {seen:?}");
            assert_eq!(seen.last(), Some(&(all as u64)));
        });
    }

    /// A native (parity-mode) Crystal battle: parity feeds the game a host random stream that the
    /// save states do not hold, so a seek must put the stream back with the checkpoint, or the
    /// battle from there is another one (issue: watching a native run showed moves the strategy
    /// never picks). Seeks must show the frames of a straight playback, late in the battle too.
    /// Skips without the user's Cloyster vs Red state or the Crystal ROM.
    #[test]
    fn parity_seeks_play_the_simulated_battle() {
        let Some(appdata) = std::env::var_os("APPDATA") else { return };
        let state_path = std::path::Path::new(&appdata).join("battlesim/replays/C200-Cloyster-1-12812-8a140875/157 Pkmn Trainer Red (63-1).save_state");
        let Ok(state) = std::fs::read(&state_path) else {
            eprintln!("skipping: {} is missing", state_path.display());
            return;
        };
        let Ok(paths) = GamePaths::resolve(None, None, None, None, Some(&state)) else { return };
        let Ok(game) = Game::load(&paths) else {
            eprintln!("skipping: no Crystal ROM");
            return;
        };
        let p = sim::prepare(&game, &state, &sim::SetupOptions { fast: true, ..Default::default() }).unwrap();
        let text = "Snorlax:\n  Curse to atk +6, Rest, Return until KO\n  when my.status == par: Rest\ndefault: Return until KO\n";
        let (strategy, _) = sim::load_strategy(text, &game, &p.info).unwrap();
        let game = Arc::new(game);
        let snapshot = Arc::new(p.snapshot);
        let config = RunConfig { rng: sim::RngMode::Parity, ..Default::default() };
        let job = ViewerJob {
            game: game.clone(),
            strategy: strategy.clone(),
            snapshot: snapshot.clone(),
            machine: p.machine,
            config: config.clone(),
            seed: 1,
            index: 0,
            rom_path: paths.rom.clone(),
            state_path,
            expected_frames: None,
        };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = {
            let (shared, stop, speed) = (shared.clone(), Arc::new(AtomicBool::new(false)), Arc::new(AtomicU32::new(0)));
            std::thread::spawn(move || run_thread(job, shared, speed, stop, rx, egui::Context::default()))
        };
        let wait = |done: &dyn Fn(&Shared) -> bool| {
            let t = Instant::now();
            while !done(&shared.lock().unwrap()) {
                assert!(t.elapsed() < Duration::from_secs(300), "the viewer thread did not get there");
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&|s| s.phase == Phase::Playing);
        tx.send(Cmd::Toggle).unwrap();
        wait(&|s| !s.playing && s.record.is_some());
        let (n, inputs) = {
            let s = shared.lock().unwrap();
            (s.n, s.record.as_ref().unwrap().inputs.clone().unwrap())
        };
        assert!(n > 1000, "a battle of {n} frames is too short for this test");
        let positions = [n / 4, n / 2, 3 * n / 4, n - 5, n];

        let driver = Driver { game: &game, strategy: &strategy, snapshot: &snapshot, machine: p.machine, config, master_seed: 1 };
        let mut emu = driver.emulator();
        let start = driver.start_state(emu.as_mut(), 0);
        emu.restore(&start);
        emu.set_rendering(true);
        let mut want = std::collections::BTreeMap::new();
        let mut buf = Vec::new();
        for (pos, &b) in (1..=n).zip(&inputs) {
            emu.run_frame(Buttons(b));
            if positions.contains(&pos) {
                argb_to_rgba(emu.frame_pixels(), &mut buf);
                want.insert(pos, buf.clone());
            }
        }

        for &pos in positions.iter().rev().chain(positions.iter()) {
            let before = shared.lock().unwrap().frame_no;
            tx.send(Cmd::Seek(pos)).unwrap();
            wait(&|s| s.frame_no > before);
            let s = shared.lock().unwrap();
            assert_eq!(s.pos, pos);
            let differing = s.frame.chunks_exact(4).zip(want[&pos].chunks_exact(4)).filter(|(a, b)| a != b).count();
            assert_eq!(differing, 0, "after seeking to {pos} of {n}, {differing} pixels differ from the straight playback");
        }
        drop(tx);
        thread.join().unwrap();
    }

    /// Playback from any checkpoint of a parity battle, as a seek does, must end as the simulated
    /// battle did: the checkpoint has to carry the host random stream (see [`Checkpoint`]).
    /// Crystal (the Game Boy core's `Random` override) and Emerald (the GBA shim's hooks); the DS
    /// keeps its battle RNG in the game's RAM. Skips without the user's states or ROMs.
    #[test]
    fn parity_checkpoints_play_on_as_simulated() {
        check_parity_checkpoints(
            "battlesim/replays/C200-Cloyster-1-12812-8a140875/157 Pkmn Trainer Red (63-1).save_state",
            "Snorlax:\n  Curse to atk +6, Rest, Return until KO\n  when my.status == par: Rest\ndefault: Return until KO\n",
        );
        check_parity_checkpoints("battlesim/replays/e-torchic-1-20300-51b6463c/022 Leader Roxanne (265).save_state", "default: best\n");
    }

    fn check_parity_checkpoints(state: &str, text: &str) {
        let Some(appdata) = std::env::var_os("APPDATA") else { return };
        let state_path = std::path::Path::new(&appdata).join(state);
        let Ok(state) = std::fs::read(&state_path) else {
            eprintln!("skipping: {} is missing", state_path.display());
            return;
        };
        let Ok(paths) = GamePaths::resolve(None, None, None, None, Some(&state)) else { return };
        let Ok(game) = Game::load(&paths) else {
            eprintln!("skipping: no ROM for {}", state_path.display());
            return;
        };
        let p = sim::prepare(&game, &state, &sim::SetupOptions { fast: true, ..Default::default() }).unwrap();
        let (strategy, _) = sim::load_strategy(text, &game, &p.info).unwrap();
        let config = RunConfig { rng: sim::RngMode::Parity, keep_inputs: true, ..Default::default() };
        let driver = Driver { game: &game, strategy: &strategy, snapshot: &p.snapshot, machine: p.machine, config, master_seed: 1 };
        let every = 300;
        let mut checkpoints = Vec::new();
        let mut emu = driver.emulator();
        let mut hook = |e: &dyn Machine, pr: &RunProgress| -> bool {
            if pr.frame.is_multiple_of(every) {
                checkpoints.push((pr.frame, Checkpoint::of(e)));
            }
            true
        };
        let record = driver.run(emu.as_mut(), 0, Some(&mut hook));
        let inputs = record.inputs.clone().unwrap();
        let end = |m: &dyn Machine| {
            let s = game.backend.state(m);
            (s.me.hp, s.foe.hp, s.foe_slot)
        };
        let want = end(emu.as_ref());
        assert!(checkpoints.len() > 4, "only {} checkpoints", checkpoints.len());
        for (frame, c) in &checkpoints {
            let mut m = driver.emulator();
            c.restore(m.as_mut());
            for &b in &inputs[*frame as usize..] {
                m.run_frame(Buttons(b));
            }
            assert_eq!(end(m.as_ref()), want, "played on from frame {frame} of {}, the battle ends differently", inputs.len());
        }
    }
}
