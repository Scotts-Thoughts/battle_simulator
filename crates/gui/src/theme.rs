//! The look: a dark ground with one amber accent, matching the design canvas.

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle, Visuals};

pub const GROUND: Color32 = Color32::from_rgb(0x14, 0x16, 0x1B);
pub const PANEL: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x26);
pub const PANEL2: Color32 = Color32::from_rgb(0x23, 0x27, 0x32);
pub const RAISED: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x3B);
pub const BORDER: Color32 = Color32::from_rgb(0x2E, 0x33, 0x40);
pub const BORDER2: Color32 = Color32::from_rgb(0x3A, 0x40, 0x50);
pub const TEXT: Color32 = Color32::from_rgb(0xEC, 0xEE, 0xF3);
pub const TEXT2: Color32 = Color32::from_rgb(0xD8, 0xDC, 0xE6);
pub const MUTED: Color32 = Color32::from_rgb(0x9A, 0xA3, 0xB5);
pub const FAINT: Color32 = Color32::from_rgb(0x5C, 0x64, 0x78);
pub const ACCENT: Color32 = Color32::from_rgb(0xF5, 0xB9, 0x42);
pub const BLUE: Color32 = Color32::from_rgb(0x7C, 0xC4, 0xFF);
pub const GOOD: Color32 = Color32::from_rgb(0x6F, 0xE3, 0xA5);
pub const GOOD_BG: Color32 = Color32::from_rgb(0x17, 0x33, 0x27);
pub const BAD: Color32 = Color32::from_rgb(0xF5, 0x8C, 0x82);
pub const BAD_BG: Color32 = Color32::from_rgb(0x2A, 0x1A, 0x19);
pub const BAD_BORDER: Color32 = Color32::from_rgb(0x5A, 0x2E, 0x2B);
pub const WARN: Color32 = Color32::from_rgb(0xF2, 0xC1, 0x4E);
pub const WARN_BG: Color32 = Color32::from_rgb(0x33, 0x2B, 0x14);

pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = GROUND;
    v.window_fill = PANEL;
    v.extreme_bg_color = GROUND;
    v.faint_bg_color = PANEL;
    v.code_bg_color = PANEL;
    v.override_text_color = Some(TEXT);
    v.weak_text_color = Some(MUTED);
    v.hyperlink_color = BLUE;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.selection.bg_fill = RAISED;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.error_fg_color = BAD;
    v.warn_fg_color = WARN;

    let w = &mut v.widgets;
    let r = CornerRadius::same(5);
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = r;
    w.inactive.bg_fill = PANEL2;
    w.inactive.weak_bg_fill = PANEL2;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = r;
    w.hovered.bg_fill = RAISED;
    w.hovered.weak_bg_fill = RAISED;
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER2);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = RAISED;
    w.active.weak_bg_fill = RAISED;
    w.active.bg_stroke = Stroke::new(1.0, ACCENT);
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.corner_radius = r;
    w.open.bg_fill = PANEL2;
    w.open.weak_bg_fill = PANEL2;
    w.open.bg_stroke = Stroke::new(1.0, BORDER2);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = r;

    let mut style = (*ctx.style()).clone();
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(40.0, 28.0);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.combo_width = 120.0;
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(18.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
    ]
    .into();
    ctx.set_style(style);
}

/// The row colour of a major battle: the router's (`pkmn_yellow_xp_router`'s default
/// `fight_category_color_*`), so a replay's battles read as they do in the route.
pub fn major_fill(m: sim::from_replay::Major) -> Color32 {
    use sim::from_replay::Major;
    match m {
        Major::Rival => Color32::from_rgb(0x12, 0x19, 0x6b),
        Major::GymLeader => Color32::from_rgb(0x0d, 0x0d, 0x0d),
        Major::EliteFour => Color32::from_rgb(0x38, 0x08, 0x4d),
        Major::Champion => Color32::from_rgb(0x05, 0x4d, 0x3f),
        Major::PostGame => Color32::from_rgb(0x0c, 0x2a, 0x0c),
        Major::Boss => Color32::from_rgb(0x80, 0x80, 0x80),
        Major::TeamLeader => Color32::from_rgb(0x70, 0x20, 0x60),
    }
}

/// `c` mixed with white by `amount` (0-1), as the router lightens a hovered row.
pub fn lighten(c: Color32, amount: f32) -> Color32 {
    let f = |v: u8| (v as f32 + (255.0 - v as f32) * amount).round() as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// A card: panel fill, hairline border, rounded corners.
pub fn card() -> egui::Frame {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(Margin::same(12))
}

/// A sunken field inside a card.
pub fn well() -> egui::Frame {
    egui::Frame::new().fill(GROUND).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(Margin::symmetric(10, 6))
}

/// A small pill (status chip).
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(255)
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        })
        .response
}

/// Section caption: small, muted, upper case.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text.to_uppercase()).size(11.0).color(MUTED));
}

/// A segmented control; returns the index clicked, if any. The values sit apart inside one
/// bordered strip, and the chosen one is filled with the accent colour.
pub fn segmented(ui: &mut egui::Ui, items: &[(String, bool)], height: f32) -> Option<usize> {
    let mut clicked = None;
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER2)).corner_radius(8).fill(GROUND).inner_margin(Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.horizontal(|ui| {
            for (i, (label, on)) in items.iter().enumerate() {
                let text = if *on { egui::RichText::new(label).color(GROUND).strong() } else { egui::RichText::new(label).color(TEXT2) };
                let b = egui::Button::new(text).fill(if *on { ACCENT } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).corner_radius(6).min_size(egui::vec2(0.0, height - 4.0));
                let r = ui.add(b);
                if r.hovered() && !*on {
                    ui.painter().rect_stroke(r.rect, 6, Stroke::new(1.0, BORDER2), egui::StrokeKind::Inside);
                }
                if r.clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
    clicked
}

/// Cards side by side made as tall as the tallest of them. Each card is measured as it is drawn
/// and stretched to the tallest height from the frame before; when that changes, another frame is
/// asked for, so the row settles at once.
pub struct SameHeight {
    id: egui::Id,
    target: f32,
    tallest: f32,
}

impl SameHeight {
    pub fn new(ui: &egui::Ui, salt: impl std::hash::Hash) -> SameHeight {
        let id = ui.id().with(("same-height", salt));
        SameHeight { id, target: ui.data(|d| d.get_temp(id)).unwrap_or(0.0), tallest: 0.0 }
    }

    /// One card of the row, in `frame`.
    pub fn card<R>(&mut self, ui: &mut egui::Ui, frame: egui::Frame, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
        let extra = frame.total_margin().sum().y;
        let target = self.target;
        let mut natural = 0.0;
        let r = frame.show(ui, |ui| {
            let r = add(ui);
            natural = ui.min_rect().height() + extra;
            stretch_to(ui, target - extra);
            r
        });
        self.tallest = self.tallest.max(natural);
        r
    }

    /// The height to stretch to (the tallest last frame), for parts laid out by hand.
    pub fn target(&self) -> f32 {
        self.target
    }

    /// The natural height of a part laid out by hand.
    pub fn measured(&mut self, height: f32) {
        self.tallest = self.tallest.max(height);
    }

    /// After the row's last card.
    pub fn finish(self, ui: &egui::Ui) {
        if (self.tallest - self.target).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(self.id, self.tallest));
            ui.ctx().request_repaint();
        }
    }
}

/// Grow the ui, after its contents, to `height` from its top (`set_min_height` counts from the
/// next widget's place instead).
pub fn stretch_to(ui: &mut egui::Ui, height: f32) {
    let top = ui.min_rect().min;
    ui.expand_to_include_rect(egui::Rect::from_min_size(top, egui::vec2(0.0, height.max(0.0))));
}

/// One tab of a tab strip, standing on the strip's bottom edge: the open one is lifted (the
/// page's colour, a border, an accent line along its top), the others are flat until hovered.
pub fn tab(ui: &mut egui::Ui, text: egui::text::LayoutJob, on: bool, height: f32) -> egui::Response {
    let galley = ui.fonts_mut(|f| f.layout_job(text));
    let size = egui::vec2(galley.size().x + 36.0, height);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let p = ui.painter();
    let top = CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 };
    if on {
        p.rect(rect, top, GROUND, Stroke::new(1.0, BORDER2), egui::StrokeKind::Inside);
        // Open at the bottom, into the page.
        p.line_segment([rect.left_bottom() + egui::vec2(1.0, -0.5), rect.right_bottom() + egui::vec2(-1.0, -0.5)], Stroke::new(1.5, GROUND));
        p.rect_filled(egui::Rect::from_min_size(rect.min + egui::vec2(1.0, 0.0), egui::vec2(rect.width() - 2.0, 2.5)), CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, ACCENT);
    } else {
        let fill = if resp.hovered() { RAISED } else { PANEL2 };
        p.rect(rect.shrink2(egui::vec2(0.0, 0.0)), top, fill, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    }
    p.galley(rect.center() - galley.size() / 2.0 + egui::vec2(0.0, 1.0), galley, TEXT);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A number between − and + buttons; the number itself can be clicked and typed into.
pub fn stepper(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> bool {
    stepper_parts(ui, value, range, prefix, suffix).0
}

/// [`stepper`], also giving where the −, the number and the + ended up.
fn stepper_parts(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> (bool, [egui::Rect; 3]) {
    const H: f32 = 24.0;
    let mut changed = false;
    let mut rects = [egui::Rect::NOTHING; 3];
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER2)).corner_radius(6).fill(GROUND).inner_margin(Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // Everything exactly as tall as the row, so the number sits in its middle (the usual
        // interaction height is taller and pushed the number down).
        ui.spacing_mut().interact_size.y = H;
        ui.horizontal(|ui| {
            let button = |ui: &mut egui::Ui, plus: bool, enabled: bool| {
                let b = egui::Button::new("").fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(egui::vec2(H, H));
                let r = ui.add_enabled(enabled, b);
                let c = r.rect.center();
                let color = if !enabled { BORDER2 } else if r.hovered() { TEXT } else { MUTED };
                let stroke = Stroke::new(1.5, color);
                ui.painter().line_segment([c - egui::vec2(4.5, 0.0), c + egui::vec2(4.5, 0.0)], stroke);
                if plus {
                    ui.painter().line_segment([c - egui::vec2(0.0, 4.5), c + egui::vec2(0.0, 4.5)], stroke);
                }
                (r.clicked(), r.rect)
            };
            let (minus, r) = button(ui, false, *value > *range.start());
            rects[0] = r;
            if minus {
                *value -= 1;
                changed = true;
            }
            let field = egui::DragValue::new(value).range(range.clone()).speed(0.05).prefix(prefix).suffix(suffix);
            let r = ui.add_sized([34.0 + 7.0 * (prefix.len() + suffix.len()) as f32, H], field).on_hover_text("click to type a number");
            changed |= r.changed();
            rects[1] = r.rect;
            let (plus, r) = button(ui, true, *value < *range.end());
            rects[2] = r;
            if plus {
                *value += 1;
                changed = true;
            }
        });
    });
    *value = (*value).clamp(*range.start(), *range.end());
    (changed, rects)
}

/// A one-click choice among stat stages; `values` are the stages offered. Returns true if the
/// stage changed.
pub fn stage_toggle(ui: &mut egui::Ui, stage: &mut i64, values: std::ops::RangeInclusive<i64>) -> bool {
    let mut values: Vec<i64> = values.collect();
    if !values.contains(stage) {
        values.push(*stage);
        values.sort();
    }
    let items: Vec<(String, bool)> = values.iter().map(|&v| (if v > 0 { format!("+{v}") } else { v.to_string() }, v == *stage)).collect();
    let picked = ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = 6.0;
        segmented(ui, &items, 24.0)
    });
    match picked.inner {
        Some(i) if values[i] != *stage => {
            *stage = values[i];
            true
        }
        _ => false,
    }
}

pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_owned()).color(GROUND).strong()).fill(ACCENT).stroke(Stroke::NONE).corner_radius(8).min_size(egui::vec2(0.0, 36.0))
}

pub fn ghost(text: &str) -> egui::Button<'static> {
    egui::Button::new(text.to_owned()).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER)).corner_radius(6)
}

pub fn dashed(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_owned()).color(MUTED)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER2)).corner_radius(6)
}

pub fn danger(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_owned()).color(BAD).strong()).fill(BAD_BG).stroke(Stroke::new(1.0, BAD_BORDER)).corner_radius(6)
}

/// A tinted chip button (watch examples).
pub fn chip(text: &str, fg: Color32, bg: Color32, border: Color32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_owned()).color(fg).size(13.0)).fill(bg).stroke(Stroke::new(1.0, border)).corner_radius(255)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lay out one frame of `add` with the app's style, without a window.
    fn layout<R>(add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let ctx = egui::Context::default();
        apply(&ctx);
        let mut add = Some(add);
        let mut out = None;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(f) = add.take() {
                    out = Some(f(ui));
                }
            });
        });
        out.unwrap()
    }

    #[test]
    fn same_height_cards_match_the_tallest() {
        let ctx = egui::Context::default();
        apply(&ctx);
        let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), ..Default::default() };
        let mut heights = vec![];
        // The first frame measures, the second draws them equal.
        for _ in 0..2 {
            heights.clear();
            let _ = ctx.run(input(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut same = SameHeight::new(ui, "row");
                    ui.columns(3, |cols| {
                        for (i, col) in cols.iter_mut().enumerate() {
                            let r = same.card(col, card(), |ui| {
                                for _ in 0..=i * 3 {
                                    ui.label("a line");
                                }
                            });
                            heights.push(r.response.rect.height());
                        }
                    });
                    same.finish(ui);
                });
            });
        }
        assert!(heights[2] > 100.0, "{heights:?}");
        assert!(heights.iter().all(|h| (h - heights[2]).abs() < 0.5), "{heights:?}");
    }

    #[test]
    fn stepper_number_is_centred_between_its_buttons() {
        // As on 4 Test: in a grid row beside a label.
        let rects = layout(|ui| {
            egui::Grid::new("g").show(ui, |ui| {
                ui.label("Threads");
                let mut v = 24;
                let (_, rects) = stepper_parts(ui, &mut v, 1..=256, "", "");
                ui.end_row();
                rects
            })
            .inner
        });
        let [minus, number, plus] = rects;
        assert_eq!(number.height(), minus.height(), "{rects:?}");
        assert!((number.center().y - minus.center().y).abs() < 0.5, "{rects:?}");
        assert!((number.center().y - plus.center().y).abs() < 0.5, "{rects:?}");
    }
}
