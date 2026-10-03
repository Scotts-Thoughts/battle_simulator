//! Small bar charts drawn with the painter.

use crate::theme;
use egui::Color32;

/// Horizontal bars: label, bar, count.
pub fn bars(ui: &mut egui::Ui, title: &str, rows: &[(String, u64)], color: Color32) {
    ui.label(egui::RichText::new(title).strong().size(13.0));
    if rows.is_empty() {
        ui.label(egui::RichText::new("none").weak());
        return;
    }
    let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
    let total: u64 = rows.iter().map(|r| r.1).sum();
    let label_w = (ui.available_width() * 0.45).clamp(80.0, 200.0);
    for (label, n) in rows {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(label_w, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(egui::RichText::new(label).size(12.5)).truncate());
            });
            let count_w = 44.0;
            let width = (ui.available_width() - count_w - 8.0).max(20.0);
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 10.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 3.0, theme::RAISED);
            let w = width * (*n as f32 / max as f32);
            ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(w.max(2.0), rect.height())), 3.0, color);
            resp.on_hover_text(format!("{label}: {n} ({:.1}%)", *n as f64 * 100.0 / total.max(1) as f64));
            ui.add_sized([count_w, 18.0], egui::Label::new(egui::RichText::new(n.to_string()).monospace().size(12.0).color(theme::MUTED)));
        });
    }
}

/// Vertical histogram with an axis caption underneath.
pub fn histogram(ui: &mut egui::Ui, title: &str, buckets: &[(String, u64)], color: Color32, axis: [&str; 3]) {
    ui.label(egui::RichText::new(title).strong().size(13.0));
    if buckets.is_empty() {
        ui.label(egui::RichText::new("none").weak());
        return;
    }
    let max = buckets.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let width = ui.available_width();
    let height = 96.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let n = buckets.len() as f32;
    let gap = 4.0;
    let bw = ((width - gap * (n - 1.0)) / n).max(2.0);
    let mut hovered = None;
    for (i, (label, v)) in buckets.iter().enumerate() {
        let h = (height * (*v as f32 / max as f32)).max(if *v > 0 { 2.0 } else { 0.0 });
        let x = rect.min.x + i as f32 * (bw + gap);
        let r = egui::Rect::from_min_max(egui::pos2(x, rect.max.y - h), egui::pos2(x + bw, rect.max.y));
        ui.painter().rect_filled(r, 2.0, color);
        if let Some(p) = resp.hover_pos()
            && p.x >= x
            && p.x <= x + bw
        {
            hovered = Some(format!("{label}: {v}"));
        }
    }
    if let Some(t) = hovered {
        resp.on_hover_text(t);
    }
    // Axis captions under the left edge, the middle and the right edge of the bars.
    let (row, _) = ui.allocate_exact_size(egui::vec2(width, 14.0), egui::Sense::hover());
    let font = egui::FontId::monospace(11.0);
    let p = ui.painter();
    p.text(row.left_center(), egui::Align2::LEFT_CENTER, axis[0], font.clone(), theme::FAINT);
    p.text(row.center(), egui::Align2::CENTER_CENTER, axis[1], font.clone(), theme::FAINT);
    p.text(row.right_center(), egui::Align2::RIGHT_CENTER, axis[2], font, theme::FAINT);
}
