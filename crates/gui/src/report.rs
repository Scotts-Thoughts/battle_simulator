//! Reporting an issue, from anywhere in the app (F12 or the Report button): the window is
//! captured as it is, the reporter marks the problem on it with the mouse, presses Enter, then
//! gives it a title and description, drops in any photos or text files, and submits. The report
//! is filed under `issues/` (see `issues.rs`).

use crate::theme::Bold;
use crate::issues::{self, Draft, Issue};
use crate::theme;
use egui::{Color32, ColorImage, Key, Modifiers, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, TextureOptions, vec2};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const INK: [(Color32, &str); 3] = [(Color32::from_rgb(0xFF, 0x45, 0x3A), "Red"), (theme::GOLD, "Amber"), (theme::BLUE, "Blue")];
/// Pen widths in points (as the window was when captured).
const THIN: f32 = 3.0;
const THICK: f32 = 8.0;
/// Give up waiting for the window capture after this, and report without a screenshot.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Copy, Clone, PartialEq, Eq)]
enum Phase {
    /// The capture was asked for; the app draws itself as normal until it arrives.
    Capturing,
    Annotate,
    Compose,
}

/// One pen stroke, in screenshot pixels.
#[derive(Clone)]
struct Mark {
    color: Color32,
    width: f32,
    points: Vec<Pos2>,
}

/// A file made from the app's state that can go with the report (the strategy in the editor,
/// the last run's summary).
pub struct Generated {
    pub name: String,
    pub text: String,
    pub label: String,
    pub include: bool,
}

pub enum Outcome {
    Continue,
    Cancelled,
    Saved(Box<Issue>),
}

type Saving = Arc<Mutex<Option<Result<Issue, String>>>>;

pub struct Reporter {
    phase: Phase,
    asked: Instant,
    /// Points per pixel when captured, to size the pen.
    pixels_per_point: f32,
    shot: Option<Arc<ColorImage>>,
    shot_texture: Option<TextureHandle>,
    marks: Vec<Mark>,
    drawing: Option<Mark>,
    ink: usize,
    thick: bool,
    annotated: Option<ColorImage>,
    annotated_texture: Option<TextureHandle>,
    title: String,
    description: String,
    attachments: Vec<PathBuf>,
    generated: Vec<Generated>,
    context: BTreeMap<String, String>,
    focus_title: bool,
    saving: Option<Saving>,
    error: Option<String>,
}

impl Reporter {
    /// Ask for the window as it is this frame; the reporter takes over once it arrives.
    pub fn start(ctx: &egui::Context, context: BTreeMap<String, String>, generated: Vec<Generated>) -> Reporter {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        ctx.request_repaint();
        Reporter {
            phase: Phase::Capturing,
            asked: Instant::now(),
            pixels_per_point: ctx.pixels_per_point(),
            shot: None,
            shot_texture: None,
            marks: vec![],
            drawing: None,
            ink: 0,
            thick: false,
            annotated: None,
            annotated_texture: None,
            title: String::new(),
            description: String::new(),
            attachments: vec![],
            generated,
            context,
            focus_title: true,
            saving: None,
            error: None,
        }
    }

    /// Still waiting for the capture: the app should draw itself normally this frame.
    pub fn capturing(&self) -> bool {
        self.phase == Phase::Capturing
    }

    /// Pick up the capture when it arrives.
    pub fn poll_capture(&mut self, ctx: &egui::Context) {
        if self.phase != Phase::Capturing {
            return;
        }
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { viewport_id, image, .. } if *viewport_id == egui::ViewportId::ROOT => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = shot {
            self.shot_texture = Some(ctx.load_texture("issue-screenshot", (*image).clone(), TextureOptions::LINEAR));
            self.shot = Some(image);
            self.phase = Phase::Annotate;
        } else if self.asked.elapsed() > CAPTURE_TIMEOUT {
            self.phase = Phase::Compose;
        } else {
            ctx.request_repaint();
        }
    }

    /// Draw the reporter over the whole window (once captured).
    pub fn ui(&mut self, ctx: &egui::Context, root: &Path) -> Outcome {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for p in dropped {
            if p.is_file() && !self.attachments.contains(&p) {
                self.attachments.push(p);
            }
        }
        let outcome = match self.phase {
            Phase::Capturing => Outcome::Continue,
            Phase::Annotate => self.annotate(ctx),
            Phase::Compose => self.compose(ctx, root),
        };
        if self.phase != Phase::Capturing && ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("issue-drop")));
            let rect = ctx.content_rect();
            painter.rect_filled(rect, 0.0, Color32::from_black_alpha(170));
            painter.rect_stroke(rect.shrink(12.0), 12.0, Stroke::new(2.0, theme::accent()), egui::StrokeKind::Inside);
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Drop to attach to the issue", egui::FontId::proportional(28.0), theme::TEXT);
        }
        outcome
    }

    // ---------------------------------------------------------------------------------------------
    // Step 1: mark the problem

    fn annotate(&mut self, ctx: &egui::Context) -> Outcome {
        let (enter, esc, undo) = ctx.input_mut(|i| {
            (i.consume_key(Modifiers::NONE, Key::Enter), i.consume_key(Modifiers::NONE, Key::Escape), i.consume_key(Modifiers::COMMAND, Key::Z))
        });
        if esc {
            return Outcome::Cancelled;
        }
        if undo {
            self.marks.pop();
        }
        let mut next = enter;
        let mut cancel = false;
        egui::TopBottomPanel::top("issue-annotate-bar")
            .exact_height(60.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("Report an issue").bold().size(15.0));
                    ui.label(RichText::new("Draw on the screenshot to show where the problem is, then press Enter").color(theme::MUTED));
                    ui.add_space(12.0);
                    for (i, (color, name)) in INK.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        if i == self.ink {
                            ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, theme::TEXT));
                        }
                        ui.painter().circle_filled(r.center(), 8.0, *color);
                        if resp.on_hover_text(*name).clicked() {
                            self.ink = i;
                        }
                    }
                    ui.add_space(4.0);
                    if let Some(i) = theme::segmented(ui, &[("thin".into(), !self.thick), ("thick".into(), self.thick)], 28.0) {
                        self.thick = i == 1;
                    }
                    if ui.add_enabled(!self.marks.is_empty(), theme::ghost("Undo")).on_hover_text("Ctrl+Z").clicked() {
                        self.marks.pop();
                    }
                    if ui.add_enabled(!self.marks.is_empty(), theme::ghost("Clear")).clicked() {
                        self.marks.clear();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::primary("Continue")).on_hover_text("Enter").clicked() {
                            next = true;
                        }
                        if ui.add(theme::ghost("Cancel")).on_hover_text("Esc").clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(16))).show(ctx, |ui| self.canvas(ui));
        if cancel {
            return Outcome::Cancelled;
        }
        if next {
            if let Some(m) = self.drawing.take() {
                self.marks.push(m);
            }
            self.bake(ctx);
            self.phase = Phase::Compose;
        }
        Outcome::Continue
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (Some(shot), Some(texture)) = (&self.shot, &self.shot_texture) else { return };
        let image_size = vec2(shot.size[0] as f32, shot.size[1] as f32);
        let avail = ui.available_rect_before_wrap();
        let scale = (avail.width() / image_size.x).min(avail.height() / image_size.y);
        let rect = Rect::from_center_size(avail.center(), image_size * scale);
        let resp = ui.allocate_rect(rect, Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Crosshair);
        let to_image = |p: Pos2| ((rect.clamp(p) - rect.min) / scale).to_pos2();
        let to_screen = |p: Pos2| rect.min + p.to_vec2() * scale;

        let pen = Mark { color: INK[self.ink].0, width: if self.thick { THICK } else { THIN } * self.pixels_per_point, points: vec![] };
        if resp.drag_started() {
            let start = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos());
            self.drawing = Some(Mark { points: start.map(to_image).into_iter().collect(), ..pen.clone() });
        }
        if resp.dragged()
            && let (Some(m), Some(p)) = (&mut self.drawing, resp.interact_pointer_pos())
        {
            let p = to_image(p);
            if m.points.last().is_none_or(|last| last.distance(p) > 0.75) {
                m.points.push(p);
            }
        }
        if resp.drag_stopped()
            && let Some(m) = self.drawing.take()
        {
            self.marks.push(m);
        }
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
        {
            self.marks.push(Mark { points: vec![to_image(p)], ..pen });
        }

        let painter = ui.painter_at(rect.expand(2.0));
        painter.image(texture.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        painter.rect_stroke(rect, 2.0, Stroke::new(1.0, theme::BORDER2), egui::StrokeKind::Outside);
        for m in self.marks.iter().chain(&self.drawing) {
            let width = m.width * scale;
            let points: Vec<Pos2> = m.points.iter().map(|p| to_screen(*p)).collect();
            for p in &points {
                painter.circle_filled(*p, width / 2.0, m.color);
            }
            if points.len() > 1 {
                painter.add(egui::Shape::line(points, Stroke::new(width, m.color)));
            }
        }
    }

    /// Burn the marks into a copy of the screenshot.
    fn bake(&mut self, ctx: &egui::Context) {
        let Some(shot) = &self.shot else { return };
        let mut image = (**shot).clone();
        for m in &self.marks {
            let r = m.width / 2.0;
            match m.points.as_slice() {
                [p] => stamp_segment(&mut image, *p, *p, r, m.color),
                points => {
                    for w in points.windows(2) {
                        stamp_segment(&mut image, w[0], w[1], r, m.color);
                    }
                }
            }
        }
        self.annotated_texture = Some(ctx.load_texture("issue-annotated", image.clone(), TextureOptions::LINEAR));
        self.annotated = Some(image);
    }

    // ---------------------------------------------------------------------------------------------
    // Step 2: describe it

    fn compose(&mut self, ctx: &egui::Context, root: &Path) -> Outcome {
        if let Some(slot) = &self.saving {
            let done = slot.lock().unwrap().take();
            match done {
                Some(Ok(issue)) => return Outcome::Saved(Box::new(issue)),
                Some(Err(e)) => {
                    self.error = Some(e);
                    self.saving = None;
                }
                None => ctx.request_repaint_after(Duration::from_millis(100)),
            }
        }
        let busy = self.saving.is_some();
        let (submit_key, esc) = ctx.input_mut(|i| (i.consume_key(Modifiers::COMMAND, Key::Enter), i.consume_key(Modifiers::NONE, Key::Escape)));
        if esc && !busy {
            if self.shot.is_none() {
                return Outcome::Cancelled;
            }
            self.phase = Phase::Annotate;
            return Outcome::Continue;
        }
        let mut submit = submit_key;
        let mut back = false;
        let mut cancel = false;
        let mut browse = false;
        let mut remove = None;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::GROUND).inner_margin(egui::Margin::same(24))).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let width = ui.available_width().min(1040.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - width).max(0.0) / 2.0);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.horizontal(|ui| {
                            ui.heading(RichText::new("Report an issue").bold());
                            ui.label(RichText::new("Describe what went wrong").color(theme::MUTED));
                        });
                        ui.add_space(12.0);
                        ui.horizontal_top(|ui| {
                            // The marked-up screenshot.
                            let side = 340.0_f32.min(width * 0.4);
                            ui.allocate_ui_with_layout(vec2(side, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                theme::caption(ui, "Screenshot");
                                match (&self.annotated_texture, &self.annotated) {
                                    (Some(t), Some(img)) => {
                                        let size = vec2(side, side * img.size[1] as f32 / img.size[0] as f32);
                                        ui.add(egui::Image::new((t.id(), size)).corner_radius(2));
                                        if !busy && ui.link("Edit the markings").on_hover_text("Esc").clicked() {
                                            back = true;
                                        }
                                    }
                                    _ => {
                                        ui.label(RichText::new("The window could not be captured; the report will go without a screenshot.").color(theme::MUTED));
                                    }
                                }
                            });
                            ui.add_space(20.0);
                            ui.vertical(|ui| {
                                ui.add_enabled_ui(!busy, |ui| self.form(ui, &mut browse, &mut remove));
                                if let Some(e) = &self.error {
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("Couldn't save the issue: {e}")).color(theme::BAD));
                                }
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    let ok = !self.title.trim().is_empty() && !busy;
                                    let b = ui.add_enabled(ok, theme::primary("Submit issue"));
                                    let b = if self.title.trim().is_empty() { b.on_disabled_hover_text("Give it a title first") } else { b.on_hover_text("Ctrl+Enter") };
                                    if b.clicked() {
                                        submit = true;
                                    }
                                    if ui.add_enabled(!busy, theme::ghost("Cancel")).clicked() {
                                        cancel = true;
                                    }
                                    if busy {
                                        ui.spinner();
                                        ui.label(RichText::new("Saving…").color(theme::MUTED));
                                    }
                                });
                                ui.add_space(6.0);
                                ui.label(RichText::new(format!("Saved to {}", root.display())).size(12.0).color(theme::FAINT));
                            });
                        });
                    });
                });
            });
        });
        if let Some(i) = remove {
            self.attachments.remove(i);
        }
        if browse && let Some(files) = rfd::FileDialog::new().set_title("Attach files").pick_files() {
            for f in files {
                if !self.attachments.contains(&f) {
                    self.attachments.push(f);
                }
            }
        }
        if cancel {
            return Outcome::Cancelled;
        }
        if back {
            self.phase = Phase::Annotate;
        } else if submit && !busy && !self.title.trim().is_empty() {
            self.save(ctx, root);
        }
        Outcome::Continue
    }

    fn form(&mut self, ui: &mut egui::Ui, browse: &mut bool, remove: &mut Option<usize>) {
        theme::caption(ui, "Title");
        let title = ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("What went wrong, in a few words").desired_width(f32::INFINITY));
        if self.focus_title {
            title.request_focus();
            self.focus_title = false;
        }
        ui.add_space(8.0);
        theme::caption(ui, "Description");
        ui.add(
            egui::TextEdit::multiline(&mut self.description)
                .hint_text("What were you doing? What did you expect, and what happened instead?")
                .desired_rows(8)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(8.0);
        theme::caption(ui, "Attachments");
        egui::Frame::new().stroke(Stroke::new(1.0, theme::BORDER2)).corner_radius(2).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Drop photos or text files anywhere on the window, or").color(theme::MUTED));
                if ui.link("browse…").clicked() {
                    *browse = true;
                }
            });
            for (i, p) in self.attachments.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.small_button("×").on_hover_text("Remove").clicked() {
                        *remove = Some(i);
                    }
                    ui.label(RichText::new(p.file_name().unwrap_or_default().to_string_lossy()).bold());
                    let size = std::fs::metadata(p).map(|m| size_text(m.len())).unwrap_or_default();
                    ui.label(RichText::new(size).size(12.0).color(theme::MUTED));
                })
                .response
                .on_hover_text(p.display().to_string());
            }
        });
        for g in &mut self.generated {
            ui.checkbox(&mut g.include, &g.label);
        }
        if !self.context.is_empty() {
            egui::CollapsingHeader::new(RichText::new("Also saved with the report").color(theme::MUTED)).id_salt("issue-context").show(ui, |ui| {
                egui::Grid::new("issue-context-grid").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                    for (k, v) in &self.context {
                        ui.label(RichText::new(k).color(theme::MUTED).size(12.0));
                        ui.label(RichText::new(v).size(12.0));
                        ui.end_row();
                    }
                });
            });
        }
    }

    fn save(&mut self, ctx: &egui::Context, root: &Path) {
        self.error = None;
        let draft = Draft {
            title: self.title.clone(),
            description: self.description.clone(),
            screenshot: self.annotated.clone(),
            attachments: self.attachments.clone(),
            generated: self.generated.iter().filter(|g| g.include).map(|g| (g.name.clone(), g.text.clone())).collect(),
            context: self.context.clone(),
        };
        let slot: Saving = Arc::default();
        let (out, root, ctx) = (slot.clone(), root.to_owned(), ctx.clone());
        std::thread::spawn(move || {
            let result = issues::create(&root, draft).map_err(|e| format!("{e:#}"));
            *out.lock().unwrap() = Some(result);
            ctx.request_repaint();
        });
        self.saving = Some(slot);
    }
}

/// Paint a round-capped line from `a` to `b` of radius `r` into `image`, anti-aliased.
fn stamp_segment(image: &mut ColorImage, a: Pos2, b: Pos2, r: f32, color: Color32) {
    let [w, h] = image.size;
    let (lo, hi) = (a.min(b) - vec2(r + 1.0, r + 1.0), a.max(b) + vec2(r + 1.0, r + 1.0));
    let (x0, x1) = (lo.x.floor().max(0.0) as usize, (hi.x.ceil().max(0.0) as usize).min(w));
    let (y0, y1) = (lo.y.floor().max(0.0) as usize, (hi.y.ceil().max(0.0) as usize).min(h));
    let ab = b - a;
    let len2 = ab.length_sq();
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
            let t = if len2 > 0.0 { ((p - a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let coverage = (r + 0.5 - (p - (a + ab * t)).length()).clamp(0.0, 1.0);
            if coverage > 0.0 {
                let px = &mut image.pixels[y * w + x];
                let mix = |from: u8, to: u8| (from as f32 + (to as f32 - from as f32) * coverage).round() as u8;
                *px = Color32::from_rgb(mix(px.r(), color.r()), mix(px.g(), color.g()), mix(px.b(), color.b()));
            }
        }
    }
}

pub fn size_text(bytes: u64) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{:.0} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}
