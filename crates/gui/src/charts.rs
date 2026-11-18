//! Small charts drawn with the painter, in the STP look: graded bars, bold counts, rankings
//! with medal plates.

use crate::library::group;
use crate::theme;
use egui::Color32;

/// A chart's title, as the STP charts: Play Bold, left aligned.
fn heading(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).font(theme::bold(17.0)).color(theme::TEXT));
}

/// A rectangle graded from a lighter `color` at the top to `color` at the bottom.
fn graded(ui: &egui::Ui, r: egui::Rect, color: Color32) {
    let top = theme::lighten(color, 0.25);
    let mut mesh = egui::epaint::Mesh::default();
    for (pos, c) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), color), (r.left_bottom(), color)] {
        mesh.colored_vertex(pos, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// One bar: a faint slanted track and a graded fill `frac` of the way along it.
fn bar(ui: &egui::Ui, rect: egui::Rect, frac: f32, color: Color32) {
    ui.painter().add(egui::Shape::convex_polygon(theme::slanted(rect, 3.0), Color32::from_white_alpha(12), egui::Stroke::NONE));
    let w = (rect.width() * frac).max(3.0);
    graded(ui, egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height())), color);
}

/// How wide the widest of `counts` is, written with commas in `font`: the counts' column, so
/// "177,172" fits as well as "69".
fn count_width(ui: &egui::Ui, counts: impl Iterator<Item = u64>, font: &egui::FontId) -> f32 {
    counts.map(|n| ui.fonts_mut(|f| f.layout_no_wrap(group(n), font.clone(), theme::TEXT).size().x)).fold(0.0, f32::max).ceil()
}

/// Horizontal bars: label, bar, count. Every bar starts at the same place, after a column as
/// wide as the widest label (within limits), so their lengths compare. Returns each bar's track.
pub fn bars(ui: &mut egui::Ui, title: &str, rows: &[(String, u64)], color: Color32) -> Vec<egui::Rect> {
    heading(ui, title);
    if rows.is_empty() {
        ui.label(egui::RichText::new("none").weak());
        return Vec::new();
    }
    let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
    let total: u64 = rows.iter().map(|r| r.1).sum();
    let font = egui::FontId::proportional(13.0);
    let widest = rows.iter().map(|(l, _)| ui.fonts_mut(|f| f.layout_no_wrap(l.clone(), font.clone(), theme::TEXT).size().x)).fold(0.0, f32::max);
    let label_w = (widest + 8.0).min((ui.available_width() * 0.45).clamp(80.0, 200.0));
    let count_font = theme::bold(15.0);
    let count_w = count_width(ui, rows.iter().map(|r| r.1), &count_font).max(32.0) + 8.0;
    let mut tracks = Vec::with_capacity(rows.len());
    for (label, n) in rows {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(label_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                // The whole column, however short this label.
                ui.set_min_width(label_w);
                ui.add(egui::Label::new(egui::RichText::new(label).size(13.0)).truncate());
            });
            let width = (ui.available_width() - count_w - 8.0).max(20.0);
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 12.0), egui::Sense::hover());
            tracks.push(rect);
            bar(ui, rect, *n as f32 / max as f32, color);
            resp.on_hover_text(format!("{label}: {} ({:.1}%)", group(*n), *n as f64 * 100.0 / total.max(1) as f64));
            ui.add_sized([count_w, 20.0], egui::Label::new(egui::RichText::new(group(*n)).font(count_font.clone())));
        });
    }
    tracks
}

/// A ranking row's height: the Pokémon's picture's. The place's plate, the name, the bar and the
/// count are all centred in it.
const RANK_ROW: f32 = 34.0;

/// A ranking, as STP's split ranking: a plate with the place (gold, silver and bronze for the
/// top three), the Pokémon's picture, its name, a bar and the count. `rows` are labelled
/// "#slot Species" or "Species". Returns each row's rect and its plate's.
pub fn ranking(ui: &mut egui::Ui, title: &str, note: &str, rows: &[(String, u64)], color: Color32) -> Vec<(egui::Rect, egui::Rect)> {
    ui.horizontal(|ui| {
        heading(ui, title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            theme::caption(ui, note);
        });
    });
    if rows.is_empty() {
        ui.label(egui::RichText::new("no losses").weak());
        return Vec::new();
    }
    let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
    let total: u64 = rows.iter().map(|r| r.1).sum();
    let count_font = theme::bold(18.0);
    let count_w = count_width(ui, rows.iter().map(|r| r.1), &count_font).max(32.0);
    let mut out = Vec::with_capacity(rows.len());
    for (i, (label, n)) in rows.iter().enumerate() {
        // "#3 Snorlax": the slot apart, the species for its picture.
        let (slot, species) = match label.split_once(' ') {
            Some((s, rest)) if s.starts_with('#') => (Some(s), rest),
            _ => (None, label.as_str()),
        };
        // Striped rows, as the STP tables: the stripe goes in first, behind the row.
        let stripe = ui.painter().add(egui::Shape::Noop);
        // The row is its full height from the start, so everything in it centres on the same
        // line (in a plain horizontal row the plate, laid out first, centred on a shorter one).
        let size = egui::vec2(ui.available_width(), RANK_ROW);
        let row = ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_size(size);
            ui.spacing_mut().item_spacing.x = 8.0;
            let (fg, bg) = match i {
                0 => (theme::INK, theme::GOLD),
                1 => (theme::INK, theme::SILVER),
                2 => (theme::INK, theme::BRONZE),
                _ => (theme::TEXT, theme::RAISED),
            };
            let (r, _) = ui.allocate_exact_size(egui::vec2(34.0, 22.0), egui::Sense::hover());
            ui.painter().add(egui::Shape::convex_polygon(theme::hex(r, 7.0), bg, egui::Stroke::NONE));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, (i + 1).to_string(), theme::bold(14.0), fg);
            crate::sprites::show(ui, species, RANK_ROW);
            let name_w = (ui.available_width() * 0.36).clamp(70.0, 150.0);
            ui.allocate_ui_with_layout(egui::vec2(name_w, RANK_ROW), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(name_w);
                ui.spacing_mut().item_spacing.x = 4.0;
                if let Some(s) = slot {
                    ui.label(egui::RichText::new(s).size(11.0).color(theme::FAINT));
                }
                ui.add(egui::Label::new(egui::RichText::new(species).size(15.0)).truncate());
            });
            let width = (ui.available_width() - count_w - 8.0).max(20.0);
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 12.0), egui::Sense::hover());
            bar(ui, rect, *n as f32 / max as f32, color);
            resp.on_hover_text(format!("{label}: {} ({:.1}%)", group(*n), *n as f64 * 100.0 / total.max(1) as f64));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(group(*n)).font(count_font.clone()));
            });
            r
        });
        if i % 2 == 0 {
            let r = row.response.rect.expand2(egui::vec2(6.0, 1.0));
            ui.painter().set(stripe, egui::Shape::rect_filled(r, 0.0, Color32::from_white_alpha(6)));
        }
        out.push((row.response.rect, row.inner));
    }
    out
}

/// Vertical histogram with an axis caption underneath.
pub fn histogram(ui: &mut egui::Ui, title: &str, buckets: &[(String, u64)], color: Color32, axis: [&str; 3]) {
    heading(ui, title);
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
    // Faint grid lines at the quarters, as the STP charts.
    for q in 1..4 {
        let y = rect.bottom() - rect.height() * q as f32 / 4.0;
        ui.painter().line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], egui::Stroke::new(1.0, Color32::from_white_alpha(10)));
    }
    for (i, (label, v)) in buckets.iter().enumerate() {
        let h = (height * (*v as f32 / max as f32)).max(if *v > 0 { 2.0 } else { 0.0 });
        let x = rect.min.x + i as f32 * (bw + gap);
        graded(ui, egui::Rect::from_min_max(egui::pos2(x, rect.max.y - h), egui::pos2(x + bw, rect.max.y)), color);
        if let Some(p) = resp.hover_pos()
            && p.x >= x
            && p.x <= x + bw
        {
            hovered = Some(format!("{label}: {}", group(*v)));
        }
    }
    if let Some(t) = hovered {
        resp.on_hover_text(t);
    }
    // Axis captions under the left edge, the middle and the right edge of the bars.
    let (row, _) = ui.allocate_exact_size(egui::vec2(width, 16.0), egui::Sense::hover());
    let font = egui::FontId::proportional(11.5);
    let p = ui.painter();
    p.text(row.left_center(), egui::Align2::LEFT_CENTER, axis[0], font.clone(), theme::FAINT);
    p.text(row.center(), egui::Align2::CENTER_CENTER, axis[1], font.clone(), theme::FAINT);
    p.text(row.right_center(), egui::Align2::RIGHT_CENTER, axis[2], font, theme::FAINT);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue 39: bars start at the same place whatever their labels' lengths, and are as long
    /// as their counts say.
    #[test]
    fn bars_start_together() {
        let rows = vec![("#3 Snorlax".to_string(), 19), ("#4 Venusaur".to_string(), 14), ("Snorlax's Body Slam (critical Hit)".to_string(), 2)];
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 300.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let tracks = bars(ui, "Losses", &rows, theme::BAD);
                assert_eq!(tracks.len(), 3);
                for t in &tracks {
                    assert!((t.left() - tracks[0].left()).abs() < 0.5, "{tracks:?}");
                    assert!((t.width() - tracks[0].width()).abs() < 0.5, "{tracks:?}");
                }
            });
        });
    }

    /// Issue 60: each place's plate (the gold, silver and bronze medals) is centred in its row's
    /// height, not on a shorter line at the row's top.
    #[test]
    fn medals_centred_in_their_rows() {
        let rows = vec![("#5 Charizard".to_string(), 2489), ("#2 Espeon".to_string(), 609), ("#3 Snorlax".to_string(), 207), ("Pikachu".to_string(), 12)];
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 400.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let placed = ranking(ui, "Who beats you", "3,317 losses", &rows, theme::BAD);
                assert_eq!(placed.len(), 4);
                for (row, plate) in &placed {
                    assert!(row.height() >= RANK_ROW - 0.5, "{row:?}");
                    assert!((plate.center().y - row.center().y).abs() < 0.5, "plate {plate:?} in row {row:?}");
                }
            });
        });
    }
}
