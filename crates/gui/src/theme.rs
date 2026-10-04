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

/// A card: panel fill, hairline border, rounded corners.
pub fn card() -> egui::Frame {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(Margin::same(12))
}

/// A sunken field inside a card.
pub fn well() -> egui::Frame {
    egui::Frame::new().fill(GROUND).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(Margin::symmetric(10, 6))
}

/// A small pill (status chip).
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new().fill(bg).corner_radius(255).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
        ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
    });
}

/// Section caption: small, muted, upper case.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text.to_uppercase()).size(11.0).color(MUTED));
}

/// A segmented control; returns the index clicked, if any.
pub fn segmented(ui: &mut egui::Ui, items: &[(String, bool)], height: f32) -> Option<usize> {
    let mut clicked = None;
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(8).fill(GROUND).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            for (i, (label, on)) in items.iter().enumerate() {
                let text = egui::RichText::new(label).color(if *on { TEXT } else { MUTED });
                let text = if *on { text.strong() } else { text };
                let b = egui::Button::new(text).fill(if *on { RAISED } else { GROUND }).stroke(Stroke::NONE).corner_radius(6).min_size(egui::vec2(0.0, height));
                if ui.add(b).clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
    clicked
}

/// A number between − and + buttons; the number itself can be clicked and typed into.
pub fn stepper(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> bool {
    let mut changed = false;
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER2)).corner_radius(6).fill(GROUND).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            let button = |ui: &mut egui::Ui, plus: bool, enabled: bool| {
                let b = egui::Button::new("").fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(egui::vec2(24.0, 24.0));
                let r = ui.add_enabled(enabled, b);
                let c = r.rect.center();
                let color = if !enabled { BORDER2 } else if r.hovered() { TEXT } else { MUTED };
                let stroke = Stroke::new(1.5, color);
                ui.painter().line_segment([c - egui::vec2(4.5, 0.0), c + egui::vec2(4.5, 0.0)], stroke);
                if plus {
                    ui.painter().line_segment([c - egui::vec2(0.0, 4.5), c + egui::vec2(0.0, 4.5)], stroke);
                }
                r.clicked()
            };
            if button(ui, false, *value > *range.start()) {
                *value -= 1;
                changed = true;
            }
            let field = egui::DragValue::new(value).range(range.clone()).speed(0.05).prefix(prefix).suffix(suffix);
            changed |= ui.add_sized([34.0 + 7.0 * (prefix.len() + suffix.len()) as f32, 24.0], field).on_hover_text("click to type a number").changed();
            if button(ui, true, *value < *range.end()) {
                *value += 1;
                changed = true;
            }
        });
    });
    *value = (*value).clamp(*range.start(), *range.end());
    changed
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
