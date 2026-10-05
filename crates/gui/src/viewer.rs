//! Watch one run. A background thread first simulates it once (rendering off, recording the
//! buttons pressed and a save state every couple of seconds), then plays it back from those
//! checkpoints with rewind, step, seek and speed controls. The recorded buttons and the seeded
//! start state are also what a Super Shuckie replay file needs, so any watched run can be exported.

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
    #[default]
    Simulating,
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
    /// Frames simulated so far (phase 1).
    pub sim_frame: u64,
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
}

fn argb_to_rgba(src: &[u32], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(src.len() * 4);
    for &p in src {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]);
    }
}

/// Everything the playback phase needs, owned by the thread.
struct Player<'g> {
    emu: Box<dyn Machine>,
    machine: MachineKind,
    game: &'g Game,
    rom_path: PathBuf,
    inputs: Vec<u32>,
    /// `checkpoints[k]` is the state at position `k * every`; `[0]` is the start state.
    checkpoints: Vec<Vec<u8>>,
    every: u64,
    turn_starts: Vec<u64>,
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
        let p = p.clamp(1, self.n().max(1));
        let k = (p.saturating_sub(SETTLE) / self.every) as usize;
        self.emu.restore(&self.checkpoints[k]);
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
        let t = (t as usize).min(self.turn_starts.len().saturating_sub(1));
        self.seek(self.turn_starts[t]);
    }

    fn apply(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Toggle => {
                if self.pos >= self.n() {
                    self.seek(1);
                }
                self.playing = !self.playing;
                self.publish();
            }
            Cmd::Seek(p) => {
                self.seek(p);
            }
            Cmd::SeekTurn(t) => self.seek_turn(t),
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
                let result = sim::replay::write_shuckie_replay(&path, self.game, self.machine, &self.rom_path, &self.checkpoints[0], &self.inputs);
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
    pub fn start(job: ViewerJob, title: String, ctx: egui::Context, start_at_turn: Option<u32>) -> Viewer {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let speed = Arc::new(AtomicU32::new(1));
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<Cmd>();
        let (s2, sp2, st2) = (shared.clone(), speed.clone(), stop.clone());
        let (index, seed) = (job.index, job.seed);
        let export_problem = sim::replay::export_problem(job.config.rng, job.config.turbo);
        let export_dir = sim::replay::replays_dir_for(&job.state_path)
            .filter(|d| d.is_dir())
            .or_else(|| job.state_path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        let handle = std::thread::spawn(move || run_thread(job, s2, sp2, st2, rx, ctx, start_at_turn));
        Viewer {
            title,
            shared,
            speed,
            stop,
            tx,
            handle: Some(handle),
            texture: None,
            last_frame_no: u64::MAX,
            seek_turn: start_at_turn.unwrap_or(1),
            slider_pos: 1,
            index,
            seed,
            export_problem,
            export_dir,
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

    /// Draw the frame, the controls and the turn log.
    pub fn ui(&mut self, ui: &mut egui::Ui, game: &Game) {
        let (phase, pos, n, playing, sim_frame, turn, last_turn, message, has_record) = {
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
            (s.phase, s.pos, s.n, s.playing, s.sim_frame, s.turn_at(s.pos), s.last_turn(), s.message.clone(), s.record.is_some())
        };
        let ready = phase == Phase::Playing;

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
                if ui.button("⏮ Start").on_hover_text("Back to the first frame").clicked() {
                    self.send(Cmd::Seek(1));
                }
                if ui.button("⏪ Turn").on_hover_text("Back one turn").clicked() {
                    self.send(Cmd::StepTurn(-1));
                }
                if ui.button("◀ Frame").on_hover_text("Back one frame").clicked() {
                    self.send(Cmd::Step(-1));
                }
                let play = if playing { "⏸ Pause" } else if pos >= n { "▶ Replay" } else { "▶ Play" };
                if ui.button(play).clicked() {
                    self.send(Cmd::Toggle);
                }
                if ui.button("Frame ▶").on_hover_text("Forward one frame").clicked() {
                    self.send(Cmd::Step(1));
                }
                if ui.button("Turn ⏩").on_hover_text("Forward one turn").clicked() {
                    self.send(Cmd::StepTurn(1));
                }
                if ui.button("End ⏭").on_hover_text("The last frame").clicked() {
                    self.send(Cmd::Seek(n));
                }
            });
            ui.separator();
            ui.label("Speed:");
            let cur = self.speed.load(Ordering::Relaxed);
            for (v, label) in SPEEDS {
                if ui.selectable_label(cur == v, label).clicked() {
                    self.speed.store(v, Ordering::Relaxed);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(ready, |ui| {
                ui.label("Turn");
                ui.add(egui::DragValue::new(&mut self.seek_turn).range(1..=last_turn.max(1)));
                if ui.button("Go").clicked() {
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
        match phase {
            Phase::Simulating => {
                ui.label(format!("Simulating the battle… frame {sim_frame}"));
            }
            Phase::Playing => {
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
                ui.label(format!("Frame {pos} / {n}   turn {turn} / {last_turn}   your choice: {choice}"));
                ui.label(
                    egui::RichText::new("Keys: Space play/pause · Left/Right a frame (Shift: 10) · Up/Down a turn · Home/End · Esc closes")
                        .size(12.0)
                        .color(crate::theme::FAINT),
                );
            }
        }
        ui.horizontal(|ui| {
            let can_export = ready && self.export_problem.is_none();
            let button = ui.add_enabled(can_export, egui::Button::new("Export Super Shuckie replay…"));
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
                "Result: {:?}{} after {} turns",
                rec.outcome,
                rec.stall_reason.as_ref().map(|r| format!(" ({r})")).unwrap_or_default(),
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

#[allow(clippy::too_many_arguments)]
fn run_thread(
    job: ViewerJob,
    shared: Arc<Mutex<Shared>>,
    speed: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    rx: Receiver<Cmd>,
    ctx: egui::Context,
    start_at_turn: Option<u32>,
) {
    let driver = Driver {
        game: &job.game,
        strategy: &job.strategy,
        snapshot: &job.snapshot,
        machine: job.machine,
        config: RunConfig { keep_log: true, keep_inputs: true, ..job.config.clone() },
        master_seed: job.seed,
    };
    let mut emu = driver.emulator();

    // Phase 1: simulate, collecting checkpoints and where each turn starts.
    let start_state = driver.start_state(emu.as_mut(), job.index);
    let every = checkpoint_every(start_state.len());
    let mut checkpoints = vec![start_state];
    let mut turn_starts: Vec<u64> = vec![0];
    let mut hook = |e: &dyn Machine, pr: &RunProgress| -> bool {
        if stop.load(Ordering::Relaxed) {
            return false;
        }
        // `pr.turn` was in effect at the start of frame `pr.frame`, i.e. at position `pr.frame - 1`.
        while turn_starts.len() <= pr.turn as usize {
            turn_starts.push(pr.frame - 1);
        }
        if pr.frame.is_multiple_of(every) {
            checkpoints.push(e.save_state());
        }
        if pr.frame.is_multiple_of(64) {
            shared.lock().unwrap().sim_frame = pr.frame;
            ctx.request_repaint();
        }
        true
    };
    let record = driver.run(emu.as_mut(), job.index, Some(&mut hook));
    if stop.load(Ordering::Relaxed) {
        return;
    }
    let inputs = record.inputs.clone().unwrap_or_default();
    {
        let mut s = shared.lock().unwrap();
        s.n = inputs.len() as u64;
        s.turn_starts = turn_starts.clone();
        s.record = Some(record);
        s.phase = Phase::Playing;
    }

    // Phase 2: play back.
    emu.set_rendering(true);
    let mut player = Player {
        emu,
        machine: job.machine,
        game: &job.game,
        rom_path: job.rom_path.clone(),
        inputs,
        checkpoints,
        every,
        turn_starts,
        pos: 0,
        playing: true,
        buf: Vec::new(),
        shared: shared.clone(),
        ctx: ctx.clone(),
    };
    match start_at_turn {
        Some(t) => player.seek_turn(t),
        None => player.seek(1),
    }
    let mut next = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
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
        if player.playing && player.pos < player.n() {
            let speed = speed.load(Ordering::Relaxed);
            player.advance();
            let done = player.pos >= player.n();
            if speed != 0 || player.pos.is_multiple_of(8) || done {
                if done {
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
            match rx.recv_timeout(Duration::from_millis(50)) {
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
        };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = {
            let (shared, stop, speed) = (shared.clone(), Arc::new(AtomicBool::new(false)), Arc::new(AtomicU32::new(0)));
            std::thread::spawn(move || run_thread(job, shared, speed, stop, rx, egui::Context::default(), None))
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
}
