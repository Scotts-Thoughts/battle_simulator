//! The look: the Scott's Thoughts (STP) broadcast graphics as an app. Dark cards with a big cut
//! on the top-left corner, a wedge and a strip of the run colour along their tops, the Play
//! font, hex plates, slanted chips. The run colour is the accent: your Pokémon's art colour
//! once a battle is loaded (see [`set_accent`]), STP gold before that.

use egui::epaint::{Mesh, PathStroke};
use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Pos2, Rect, Shape, Stroke, TextStyle, Visuals, pos2, vec2};
use std::sync::atomic::{AtomicU32, Ordering};

/// The window, behind every card.
pub const GROUND: Color32 = Color32::from_rgb(0x0A, 0x0B, 0x10);
/// Chrome (top bar, rail) and the bottom of a card's gradient: STP's `CARD`.
pub const PANEL: Color32 = Color32::from_rgb(0x10, 0x12, 0x1A);
/// The top of a card's gradient: STP's `CARD_TOP`; fields and unchosen chips.
pub const PANEL2: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x29);
pub const RAISED: Color32 = Color32::from_rgb(0x26, 0x2B, 0x3B);
pub const BORDER: Color32 = Color32::from_rgb(0x22, 0x26, 0x33);
pub const BORDER2: Color32 = Color32::from_rgb(0x3A, 0x40, 0x54);
/// Sunken fields: text boxes, wells, the backs of segmented strips.
pub const SUNKEN: Color32 = Color32::from_rgb(0x07, 0x08, 0x0B);
pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF4, 0xF7);
pub const TEXT2: Color32 = Color32::from_rgb(0xD8, 0xDC, 0xE6);
pub const MUTED: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xB2);
pub const FAINT: Color32 = Color32::from_rgb(0x5C, 0x64, 0x78);
/// Dark text on a coloured plate or tag (STP's `INK`).
pub const INK: Color32 = Color32::from_rgb(0x14, 0x16, 0x1E);
/// The accent before a battle is loaded, and STP's first medal.
pub const GOLD: Color32 = Color32::from_rgb(0xF2, 0xC1, 0x4E);
pub const SILVER: Color32 = Color32::from_rgb(0xC9, 0xD1, 0xDC);
pub const BRONZE: Color32 = Color32::from_rgb(0xD4, 0x92, 0x5F);
pub const BLUE: Color32 = Color32::from_rgb(0x7C, 0xC4, 0xFF);
/// Wins: STP's `WIN_RATE_BEST`.
pub const GOOD: Color32 = Color32::from_rgb(0x4C, 0xD0, 0x7D);
pub const GOOD_BG: Color32 = Color32::from_rgb(0x14, 0x2E, 0x22);
pub const BAD: Color32 = Color32::from_rgb(0xF5, 0x8C, 0x82);
pub const BAD_BG: Color32 = Color32::from_rgb(0x2E, 0x1A, 0x1A);
pub const BAD_BORDER: Color32 = Color32::from_rgb(0x5A, 0x2E, 0x2B);
pub const WARN: Color32 = Color32::from_rgb(0xF2, 0xB2, 0x4E);
pub const WARN_BG: Color32 = Color32::from_rgb(0x30, 0x27, 0x14);

/// Big cut on a card's top-left corner, and the small cuts on its others (STP_CUT, STP_SMALL_CUT).
const CUT: f32 = 18.0;
const SMALL_CUT: f32 = 4.0;

static ACCENT: AtomicU32 = AtomicU32::new(u32::from_be_bytes([0xF2, 0xC1, 0x4E, 0xFF]));

/// The run colour: every accent in the app.
pub fn accent() -> Color32 {
    let [r, g, b, _] = ACCENT.load(Ordering::Relaxed).to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Change the run colour (made [`legible`] on the cards). The selection colours follow it.
pub fn set_accent(ctx: &egui::Context, colour: Color32) {
    let c = legible(colour);
    let packed = u32::from_be_bytes([c.r(), c.g(), c.b(), 0xFF]);
    if ACCENT.swap(packed, Ordering::Relaxed) != packed {
        ctx.style_mut(|s| accent_visuals(&mut s.visuals));
        ctx.request_repaint();
    }
}

fn accent_visuals(v: &mut Visuals) {
    let a = accent();
    v.selection.bg_fill = mix(PANEL2, a, 0.38);
    v.selection.stroke = Stroke::new(1.0, a);
    v.widgets.active.bg_stroke = Stroke::new(1.0, a);
    v.text_cursor.stroke = Stroke::new(2.0, a);
}

/// `a` mixed toward `b` by `t` (0-1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// `c` with `alpha` (0-1) over whatever is behind it.
pub fn alpha(c: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * 255.0).round() as u8)
}

/// WCAG relative luminance.
fn luminance(c: Color32) -> f32 {
    let ch = |v: u8| {
        let c = v as f32 / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

/// A colour mixed with white until it reads on the dark card (STP's `legible`).
pub fn legible(c: Color32) -> Color32 {
    let card = luminance(PANEL);
    let mut out = c;
    for i in 0..=32 {
        out = mix(c, Color32::WHITE, 0.8 * i as f32 / 32.0);
        if (luminance(out) + 0.05) / (card + 0.05) >= 5.0 {
            break;
        }
    }
    out
}

/// Dark or light text, whichever reads on `c` (STP's `_ink`).
pub fn ink_on(c: Color32) -> Color32 {
    if luminance(c) > 0.3 { INK } else { Color32::WHITE }
}

/// `c` mixed with white by `amount` (0-1), as the router lightens a hovered row.
pub fn lighten(c: Color32, amount: f32) -> Color32 {
    mix(c, Color32::WHITE, amount)
}

/// Play Bold, the titles and numbers of the STP graphics.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

/// `.bold()` on a label: Play Bold, as bright as egui's `strong` text.
pub trait Bold {
    fn bold(self) -> egui::RichText;
}

impl Bold for egui::RichText {
    fn bold(self) -> egui::RichText {
        self.strong().family(FontFamily::Name("bold".into()))
    }
}

fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("Play".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/Play-Regular.ttf"))));
    fonts.font_data.insert("Play-Bold".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/Play-Bold.ttf"))));
    // egui's own fonts stay behind Play for the symbols it lacks (▶ ■ ± arrows, emoji).
    let fallbacks = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.insert(FontFamily::Proportional, std::iter::once("Play".to_string()).chain(fallbacks.iter().cloned()).collect());
    fonts.families.insert(FontFamily::Name("bold".into()), std::iter::once("Play-Bold".to_string()).chain(fallbacks).collect());
    fonts
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    let mut v = Visuals::dark();
    v.panel_fill = GROUND;
    v.window_fill = PANEL;
    v.extreme_bg_color = SUNKEN;
    // Striped rows: a faint white wash, as on the STP tables.
    v.faint_bg_color = Color32::from_white_alpha(7);
    v.code_bg_color = PANEL2;
    v.override_text_color = Some(TEXT);
    v.weak_text_color = Some(MUTED);
    v.hyperlink_color = BLUE;
    v.window_stroke = Stroke::new(1.0, BORDER2);
    v.window_corner_radius = CornerRadius::same(3);
    v.menu_corner_radius = CornerRadius::same(3);
    v.error_fg_color = BAD;
    v.warn_fg_color = WARN;

    let w = &mut v.widgets;
    let r = CornerRadius::same(2);
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = r;
    // egui's own clickable widgets left are fields (DragValue, ComboBox): sunken, like the text
    // fields, so every field looks one way. The buttons are the theme's ([`Btn`]).
    w.inactive.bg_fill = PANEL2;
    w.inactive.weak_bg_fill = SUNKEN;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = r;
    w.hovered.bg_fill = RAISED;
    w.hovered.weak_bg_fill = RAISED;
    w.hovered.bg_stroke = Stroke::new(1.0, MUTED);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = RAISED;
    w.active.weak_bg_fill = RAISED;
    w.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    w.active.corner_radius = r;
    w.open.bg_fill = PANEL2;
    w.open.weak_bg_fill = SUNKEN;
    w.open.bg_stroke = Stroke::new(1.0, BORDER2);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = r;
    accent_visuals(&mut v);

    let mut style = (*ctx.style()).clone();
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    // Every field, dropdown and checkbox row as tall as the theme's buttons and toggles.
    style.spacing.interact_size = egui::vec2(40.0, CONTROL_H);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.combo_width = 120.0;
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Heading, bold(20.0)),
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

// -------------------------------------------------------------------------------------------------
// Shapes

/// A convex polygon filled with a colour that is any affine function of the position (a
/// gradient across it): a fan of triangles reproduces it exactly.
fn fill_convex(points: &[Pos2], colour: impl Fn(Pos2) -> Color32) -> Shape {
    let mut mesh = Mesh::default();
    for &p in points {
        mesh.colored_vertex(p, colour(p));
    }
    for i in 1..points.len().saturating_sub(1) as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    Shape::mesh(mesh)
}

/// A rectangle with its top-left corner cut by `big` and the others by `small`.
pub fn cut_rect(r: Rect, big: f32, small: f32) -> Vec<Pos2> {
    let (l, t, rt, b) = (r.left(), r.top(), r.right(), r.bottom());
    let mut p = vec![pos2(l + big, t), pos2(rt - small, t)];
    if small > 0.0 {
        p.push(pos2(rt, t + small));
    }
    p.push(pos2(rt, b - small));
    if small > 0.0 {
        p.push(pos2(rt - small, b));
    }
    p.push(pos2(l + small, b));
    if small > 0.0 {
        p.push(pos2(l, b - small));
    }
    p.push(pos2(l, t + big));
    p
}

/// A rectangle cut on its top-left and bottom-right corners (buttons, tiles).
fn notched(r: Rect, cut: f32) -> Vec<Pos2> {
    vec![pos2(r.left() + cut, r.top()), r.right_top(), pos2(r.right(), r.bottom() - cut), pos2(r.right() - cut, r.bottom()), r.left_bottom(), pos2(r.left(), r.top() + cut)]
}

/// A hex plate: pointed at both ends, like STP's gap plates.
pub fn hex(r: Rect, point: f32) -> Vec<Pos2> {
    let cy = r.center().y;
    vec![pos2(r.left() + point, r.top()), pos2(r.right() - point, r.top()), pos2(r.right(), cy), pos2(r.right() - point, r.bottom()), pos2(r.left() + point, r.bottom()), pos2(r.left(), cy)]
}

/// A parallelogram leaning right by `slant` (STP's slanted chip).
pub fn slanted(r: Rect, slant: f32) -> Vec<Pos2> {
    vec![pos2(r.left() + slant, r.top()), r.right_top(), pos2(r.right() - slant, r.bottom()), r.left_bottom()]
}

/// A chevron pointing right, notched on its left: one step of the steps bar. It is not convex,
/// so it starts at the notch's point, from which every corner is in sight: [`fill_convex`]'s fan
/// from the first point then fills it and leaves the notch empty (a fan from any other corner,
/// as `Shape::convex_polygon` makes, fills the notch too and covers the step before's arrow).
fn chevron(r: Rect, depth: f32) -> Vec<Pos2> {
    let cy = r.center().y;
    vec![pos2(r.left() + depth, cy), r.left_top(), pos2(r.right() - depth, r.top()), pos2(r.right(), cy), pos2(r.right() - depth, r.bottom()), r.left_bottom()]
}

/// A card's one flat colour, between STP's `CARD_TOP` and `CARD`. Cards were a gradient with a
/// glow of the run colour and a bright strip of it along the top; with many cards on a screen that
/// was too much to look at (issue #47). The glow is gone; the strip came back thin and dimmed, so
/// each card's top shows where it starts (issue #54, first on 3 Strategy, then on every screen).
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x17, 0x21);

/// How strongly the run colour shows on a card: its cut's wedge and its top line.
const CARD_ACCENT: f32 = 0.7;

/// The run colour's line along the top edge of `r`, from `left` (where a cut ends) to `right`:
/// 2 px, its left end slanted to follow a 45° cut.
fn top_line(r: Rect, left: f32, right: f32) -> Shape {
    let (l, t) = (r.left() + left, r.top());
    Shape::convex_polygon(vec![pos2(l, t), pos2(right, t), pos2(right, t + 2.0), pos2(l - 2.0, t + 2.0)], alpha(accent(), CARD_ACCENT), Stroke::NONE)
}

/// The shapes of an STP card in `r`: a flat fill, a faint edge, a thin wedge of the run colour
/// along the cut and, carried on from it, a line of the run colour along the whole top edge.
pub fn card_shapes(r: Rect, big: f32) -> Vec<Shape> {
    let pts = cut_rect(r, big, SMALL_CUT);
    let fill = Shape::convex_polygon(pts.clone(), CARD, Stroke::NONE);
    let edge = Shape::closed_line(pts, PathStroke::new(1.0, Color32::from_white_alpha(8)));
    if big <= 0.0 {
        return vec![fill, edge];
    }
    // The wedge grows with the cut, so a big card keeps the proportions.
    let w = (big * 0.16).max(3.0);
    let wedge = Shape::convex_polygon(vec![pos2(r.left() + big, r.top()), pos2(r.left() + big + w, r.top()), pos2(r.left(), r.top() + big + w), pos2(r.left(), r.top() + big)], alpha(accent(), CARD_ACCENT), Stroke::NONE);
    vec![fill, edge, wedge, top_line(r, big, r.right() - SMALL_CUT)]
}

/// A quieter card for stat tiles: flat, two cut corners, and the cards' line of the run colour
/// along the top, starting at the cut.
pub fn tile_shapes(r: Rect) -> Vec<Shape> {
    const NOTCH: f32 = 10.0;
    let pts = notched(r, NOTCH);
    vec![Shape::convex_polygon(pts.clone(), CARD, Stroke::NONE), Shape::closed_line(pts, PathStroke::new(1.0, Color32::from_white_alpha(8))), top_line(r, NOTCH, r.right())]
}

/// The cards' line of the run colour across the top of `r`, the rect of a panel drawn from a plain
/// `egui::Frame` (a dialog, a window, the drop zone on 1 Load, a row in the issue list), clear of
/// its rounded corners. Paint it after the frame is shown: with the ui's painter for a panel on a
/// screen (it keeps to the scroll area), with [`dialog_top_line`] for a dialog.
pub fn frame_top_line(painter: &egui::Painter, r: Rect) {
    let corner = 3.0;
    let line = Rect::from_min_max(pos2(r.left() + corner, r.top()), pos2(r.right() - corner, r.top() + 2.0));
    painter.rect_filled(line, 0.0, alpha(accent(), CARD_ACCENT));
}

/// [`frame_top_line`] for a dialog or window: painted on its layer, over the frame egui drew.
pub fn dialog_top_line(ctx: &egui::Context, layer: egui::LayerId, r: Rect) {
    frame_top_line(&ctx.layer_painter(layer), r);
}

/// The run colour's triangle in a corner of `r`, as on the top-left of every STP card.
pub fn corner_wedge(painter: &egui::Painter, r: Rect, size: f32) {
    painter.add(Shape::convex_polygon(vec![r.left_top(), r.left_top() + vec2(size, 0.0), r.left_top() + vec2(0.0, size)], accent(), Stroke::NONE));
}

// -------------------------------------------------------------------------------------------------
// Cards

#[derive(Clone, Copy, PartialEq)]
enum CardKind {
    Card,
    Tile,
}

/// An STP card: build with [`card`] or [`tile`], then `show` like an `egui::Frame`.
#[derive(Clone, Copy)]
pub struct Card {
    margin: Margin,
    kind: CardKind,
}

impl Card {
    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Card {
        self.margin = margin.into();
        self
    }

    pub fn total_margin(&self) -> egui::epaint::MarginF32 {
        self.margin.into()
    }

    pub fn show<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
        let behind = ui.painter().add(Shape::Noop);
        let r = egui::Frame::new().inner_margin(self.margin).show(ui, add);
        let rect = r.response.rect;
        let shapes = match self.kind {
            CardKind::Card => card_shapes(rect, if rect.height() < 60.0 { 12.0 } else { CUT }),
            CardKind::Tile => tile_shapes(rect),
        };
        ui.painter().set(behind, Shape::Vec(shapes));
        r
    }
}

/// A card: the STP cut corner, flat fill and the run colour's line along the top.
pub fn card() -> Card {
    Card { margin: Margin::symmetric(16, 12), kind: CardKind::Card }
}

/// A stat tile: a quieter card.
pub fn tile() -> Card {
    Card { margin: Margin::symmetric(14, 10), kind: CardKind::Tile }
}

/// A dialog's frame (egui's modals and windows take an `egui::Frame`): the card colours. The run
/// colour's line along the top is [`dialog_top_line`], painted once the dialog is shown.
pub fn modal_frame() -> egui::Frame {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER2)).corner_radius(3).inner_margin(Margin::same(16))
}

/// A sunken field inside a card.
pub fn well() -> egui::Frame {
    egui::Frame::new().fill(SUNKEN).stroke(Stroke::new(1.0, BORDER)).corner_radius(2).inner_margin(Margin::symmetric(10, 6))
}

// -------------------------------------------------------------------------------------------------
// Labels

/// A status tag (loaded, valid, crit): `fg` text on a flat `bg` plate. Square, not slanted: the
/// slant is kept for toggles, so a tag never looks like something to click.
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(text.to_uppercase(), bold(11.0), fg));
    let size = vec2(galley.size().x + 14.0, 19.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2.0, bg);
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp
}

/// A hex plate with `text` (gap values, ranks): `fg` on `bg`.
pub fn plate(ui: &mut egui::Ui, text: &str, size: f32, fg: Color32, bg: Color32) -> egui::Response {
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), bold(size), fg));
    let h = galley.size().y + 8.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + h * 0.6 + 14.0, h), egui::Sense::hover());
    let p = ui.painter();
    p.add(Shape::convex_polygon(hex(rect, h * 0.3), bg, Stroke::NONE));
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp
}

/// Section caption: small, bold, upper case and spaced, as STP's column headers.
pub fn caption(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(caption_text(text, MUTED))
}

pub fn caption_text(text: &str, colour: Color32) -> egui::RichText {
    egui::RichText::new(text.to_uppercase()).font(bold(11.0)).extra_letter_spacing(1.4).color(colour)
}

/// A page's header: the title in Play Bold, what the page is for under it, as the STP titles.
pub fn title(ui: &mut egui::Ui, title: &str, about: &str) {
    let r = ui.label(egui::RichText::new(title).font(bold(28.0)).color(TEXT));
    let y = r.rect.bottom() + 1.0;
    ui.painter().add(Shape::convex_polygon(slanted(Rect::from_min_size(pos2(r.rect.left(), y), vec2(46.0, 4.0)), 3.0), accent(), Stroke::NONE));
    ui.add_space(6.0);
    if !about.is_empty() {
        ui.label(egui::RichText::new(about).color(MUTED).size(13.5));
    }
    ui.add_space(8.0);
}

/// A slanted bar, `frac` of it in the run colour, striped like a broadcast progress bar.
pub fn progress(ui: &mut egui::Ui, width: f32, frac: f32, colour: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 12.0), egui::Sense::hover());
    let p = ui.painter();
    p.add(Shape::convex_polygon(slanted(rect, 4.0), Color32::from_white_alpha(14), Stroke::NONE));
    let w = rect.width() * frac.clamp(0.0, 1.0);
    if w > 1.0 {
        let fill = Rect::from_min_size(rect.min, vec2(w, rect.height()));
        p.add(Shape::rect_filled(fill, 0.0, colour));
        // Diagonal ticks across the filled part.
        let clip = p.with_clip_rect(fill);
        let mut x = fill.left() - rect.height();
        while x < fill.right() {
            clip.line_segment([pos2(x, rect.bottom()), pos2(x + rect.height() * 0.6, rect.top())], Stroke::new(1.5, alpha(Color32::BLACK, 0.28)));
            x += 9.0;
        }
    }
    resp
}

// -------------------------------------------------------------------------------------------------
// Controls
//
// One shape for each kind of control, the same on every screen, so a glance tells what a control
// does:
//
// - a button, which does something when clicked: a rectangle cut on its top-left and bottom-right
//   corners ([`ghost`], [`action`], [`danger`], [`dashed`], [`tinted`]; [`menu_button`] opens a
//   menu from one);
// - a multi-way toggle, which picks one of a few values: slanted chips side by side ([`segmented`],
//   [`stage_toggle`]). Nothing else is slanted;
// - a number stepped down and up: a plate pointed at both ends, − on its left point and + on its
//   right ([`stepper`]);
// - starting a test: [`run`], the same pointed plate in the run colour, the biggest control there is;
// - a field, typed into or picked from a list: a sunken box ([`text_field`], egui's `DragValue`
//   and `ComboBox`, drawn so by [`apply`]).
//
// Every control in a row is [`CONTROL_H`] tall, so they line up; only Run and the buttons beside
// it (Queue, Stop) are [`BIG_H`].

/// The height of every control: buttons, toggles, steppers, fields and dropdowns.
pub const CONTROL_H: f32 = 28.0;
/// Run, and the buttons that stand beside it or in its place (Queue, Stop).
pub const BIG_H: f32 = 40.0;

/// The lettering of every button and toggle.
pub fn control_font() -> FontId {
    bold(13.0)
}

/// A toggle's value not chosen. With the card behind it (darkest) and the chosen value in the run
/// colour (brightest), the three steps tell at a glance where a toggle is and what it is set to.
pub const TOGGLE_OFF: Color32 = Color32::from_rgb(0x2E, 0x33, 0x46);
/// [`TOGGLE_OFF`] under the pointer.
pub const TOGGLE_HOVER: Color32 = Color32::from_rgb(0x3D, 0x44, 0x5B);

#[derive(Clone, Copy)]
enum Kind {
    Run,
    Action,
    Ghost,
    Dashed,
    Danger,
    Tinted { fg: Color32, bg: Color32, border: Color32 },
}

/// A button: build with [`run`], [`action`], [`ghost`], [`dashed`], [`danger`] or [`tinted`], then
/// `ui.add` it.
pub struct Btn {
    text: String,
    kind: Kind,
    min_width: f32,
    big: bool,
    small: bool,
}

impl Btn {
    /// At least `width` wide (a column of buttons, a button across a card).
    pub fn width(mut self, width: f32) -> Btn {
        self.min_width = width;
        self
    }

    /// As big as Run, in its lettering: for the buttons beside Run or in its place (Queue, Stop).
    pub fn big(mut self) -> Btn {
        self.big = true;
        self
    }

    /// Less room either side of the text, for a button among many; as tall as any other.
    pub fn small(mut self) -> Btn {
        self.small = true;
        self
    }
}

impl egui::Widget for Btn {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let big = self.big || matches!(self.kind, Kind::Run);
        let (font, text, spacing) = if big { (bold(15.0), self.text.to_uppercase(), 1.8) } else { (control_font(), self.text.clone(), 0.0) };
        let height = if big { BIG_H } else { CONTROL_H };
        let galley = ui.fonts_mut(|f| {
            let mut job = egui::text::LayoutJob::single_section(text, egui::TextFormat { font_id: font, extra_letter_spacing: spacing, color: TEXT, ..Default::default() });
            job.wrap.max_rows = 1;
            f.layout_job(job)
        });
        let pad = if big { 34.0 } else if self.small { 6.0 } else { 14.0 };
        let size = vec2((galley.size().x + 2.0 * pad).max(self.min_width), height);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), galley.text()));
        if ui.is_rect_visible(rect) {
            let hover = resp.hovered() && ui.is_enabled();
            let down = resp.is_pointer_button_down_on();
            let p = ui.painter();
            let a = accent();
            let lit = |c: Color32| if down { mix(c, Color32::BLACK, 0.12) } else if hover { lighten(c, 0.12) } else { c };
            let fg = match self.kind {
                Kind::Run => {
                    let c = lit(a);
                    p.add(Shape::convex_polygon(hex(rect, height * 0.32), c, Stroke::NONE));
                    ink_on(c)
                }
                _ => {
                    let cut = if big { 10.0 } else { 7.0 };
                    let pts = notched(rect, cut);
                    let (fill, line, fg) = match self.kind {
                        Kind::Action => {
                            let c = lit(a);
                            (c, c, ink_on(c))
                        }
                        Kind::Danger => (alpha(BAD, if hover { 0.28 } else { 0.16 }), alpha(BAD, 0.4), BAD),
                        Kind::Dashed => (if hover { Color32::from_white_alpha(14) } else { Color32::TRANSPARENT }, BORDER2, MUTED),
                        Kind::Tinted { fg, bg, border } => (if hover { lighten(bg, 0.08) } else { bg }, if hover { fg } else { border }, fg),
                        _ => (Color32::from_white_alpha(if down { 8 } else if hover { 26 } else { 14 }), if hover { alpha(a, 0.5) } else { Color32::from_white_alpha(12) }, TEXT),
                    };
                    p.add(Shape::convex_polygon(pts.clone(), fill, Stroke::NONE));
                    p.add(Shape::closed_line(pts, PathStroke::new(1.0, line)));
                    if hover && matches!(self.kind, Kind::Ghost) {
                        // The run colour along the bottom, like a lit edge.
                        p.line_segment([pos2(rect.left() + 1.0, rect.bottom() - 1.0), pos2(rect.right() - cut, rect.bottom() - 1.0)], Stroke::new(2.0, a));
                    }
                    fg
                }
            };
            p.galley(rect.center() - galley.size() / 2.0, galley, fg);
        }
        if resp.hovered() && ui.is_enabled() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp
    }
}

fn btn(text: &str, kind: Kind) -> Btn {
    Btn { text: text.to_owned(), kind, min_width: 0.0, big: false, small: false }
}

/// Starts a test (Run, Run the queue, Test levels, Compare variants, Test route): the run colour's
/// plate, pointed at both ends, as big as a control gets. Nothing else is drawn so.
pub fn run(text: &str) -> Btn {
    btn(text, Kind::Run)
}

/// A card's main action, other than starting a test (Set from route, Save bundle, Submit): a
/// button filled with the run colour.
pub fn action(text: &str) -> Btn {
    btn(text, Kind::Action)
}

/// The everyday button.
pub fn ghost(text: &str) -> Btn {
    btn(text, Kind::Ghost)
}

/// A button that adds something new (+ New, New from this battle): an outline only.
pub fn dashed(text: &str) -> Btn {
    btn(text, Kind::Dashed)
}

/// A button that stops or deletes.
pub fn danger(text: &str) -> Btn {
    btn(text, Kind::Danger)
}

/// A button in colours of its own: `fg` text on `bg`, edged in `border` (watch a loss or a win,
/// go to the next gym leader).
pub fn tinted(text: &str, fg: Color32, bg: Color32, border: Color32) -> Btn {
    btn(text, Kind::Tinted { fg, bg, border })
}

/// A button that opens a menu under it (run settings, the variant's other actions, presets):
/// drawn as any other [`Btn`], the menu egui's. The menu stays open while its controls are used
/// (a toggle, a stepper) and closes on a click outside it, Escape, or `ui.close()` from an item.
pub fn menu_button<R>(ui: &mut egui::Ui, button: Btn, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    let response = ui.add(button);
    menu_under(ui, &response, add);
    response
}

/// The menu of [`menu_button`] for a button drawn some other way (an icon button): opened and
/// closed by clicks on `response`.
pub fn menu_under<R>(ui: &mut egui::Ui, response: &egui::Response, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    use egui::containers::menu::MenuConfig;
    let config = MenuConfig::find(ui).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    egui::Popup::menu(response)
        .close_behavior(config.close_behavior)
        .style(config.style.clone())
        .info(egui::UiStackInfo::new(egui::UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, config))
        .show(add)
        .map(|r| r.inner)
}

/// A one-line text field, as tall as the other controls, its text in the middle.
pub fn text_field(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).min_size(vec2(0.0, CONTROL_H)).vertical_align(egui::Align::Center).margin(Margin::symmetric(8, 2))
}

/// A multi-way toggle; returns the index clicked, if any. Slanted chips side by side, the chosen
/// one in the run colour, the others in [`TOGGLE_OFF`]; [`CONTROL_H`] tall.
pub fn segmented(ui: &mut egui::Ui, items: &[(String, bool)]) -> Option<usize> {
    segmented_padded(ui, items, segment_pad(ui))
}

/// The room either side of a segment's text: the style's button padding, but never so little
/// that the values run together (a menu's style has 2 px; issue #48).
fn segment_pad(ui: &egui::Ui) -> f32 {
    ui.spacing().button_padding.x.max(8.0)
}

const SEG_SLANT: f32 = 6.0;
// The chips interlock by their slant, a hairline apart.
const SEG_GAP: f32 = 2.0;

fn segment_widths(ui: &egui::Ui, items: &[(String, bool)], pad: f32) -> Vec<f32> {
    items.iter().map(|(l, _)| ui.fonts_mut(|f| f.layout_no_wrap(l.clone(), control_font(), TEXT).size().x) + 2.0 * pad + SEG_SLANT).collect()
}

/// The width of a strip of chips `widths` wide, interlocked by their slant.
fn strip_width(widths: &[f32]) -> f32 {
    widths.iter().sum::<f32>() - widths.len().saturating_sub(1) as f32 * (SEG_SLANT - SEG_GAP)
}

/// The width [`segmented`] takes for `items`, to make room for it in a right-to-left row.
pub fn segmented_width(ui: &egui::Ui, items: &[(String, bool)]) -> f32 {
    strip_width(&segment_widths(ui, items, segment_pad(ui)))
}

/// [`segmented`] with `pad` either side of each value's text.
fn segmented_padded(ui: &mut egui::Ui, items: &[(String, bool)], pad: f32) -> Option<usize> {
    const SLANT: f32 = SEG_SLANT;
    let widths = segment_widths(ui, items, pad);
    let width = strip_width(&widths);
    // In a wrapping row, start a new line when the strip won't fit on this one: the row can't
    // wrap it by itself, as it can't know the strip's width before it is drawn.
    if ui.layout().main_wrap {
        let left = ui.available_size_before_wrap().x;
        if width > left && left < ui.max_rect().width() - 1.0 {
            ui.end_row();
        }
    }
    let mut clicked = None;
    // One rect for the strip, cut into the chips by hand (no strip behind them: it was black,
    // issue #49; they stand on the card).
    let (strip, _) = ui.allocate_exact_size(vec2(width, CONTROL_H), egui::Sense::hover());
    let id = ui.auto_id_with("segments");
    let mut x = strip.left();
    for (i, ((label, on), w)) in items.iter().zip(&widths).enumerate() {
        let rect = Rect::from_min_size(pos2(x, strip.top()), vec2(*w, CONTROL_H));
        x += w - (SLANT - SEG_GAP);
        let r = ui.interact(rect, id.with(i), egui::Sense::click());
        let hover = r.hovered() && ui.is_enabled();
        let fill = if *on { accent() } else if hover { TOGGLE_HOVER } else { TOGGLE_OFF };
        let p = ui.painter();
        p.add(Shape::convex_polygon(slanted(rect, SLANT), fill, Stroke::NONE));
        p.text(rect.center(), egui::Align2::CENTER_CENTER, label, control_font(), if *on { ink_on(accent()) } else { TEXT2 });
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, ui.is_enabled(), *on, label));
        if hover && !*on {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if r.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// One step of the steps bar: a chevron with a big number, the step's name and its status under
/// it. The open step is filled with the run colour, finished ones tinted with it.
pub fn step(ui: &mut egui::Ui, number: usize, name: &str, status: &str, done: bool, on: bool, width: f32, height: f32) -> egui::Response {
    const DEPTH: f32 = 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    let a = accent();
    let hover = resp.hovered();
    let fill = if on {
        a
    } else if done {
        mix(Color32::from_rgb(0x14, 0x17, 0x22), a, if hover { 0.24 } else { 0.14 })
    } else if hover {
        RAISED
    } else {
        Color32::from_rgb(0x14, 0x17, 0x22)
    };
    let p = ui.painter();
    let pts = chevron(rect, DEPTH);
    p.add(fill_convex(&pts, |_| fill));
    // A hairline of the same colour smooths the mesh's slanted edges.
    p.add(Shape::closed_line(pts, PathStroke::new(1.0, fill)));
    let ink = ink_on(a);
    let (num_c, name_c, status_c) = if on {
        (ink, ink, alpha(ink, 0.8))
    } else if done {
        (a, TEXT, GOOD)
    } else {
        (FAINT, MUTED, FAINT)
    };
    let x = rect.left() + DEPTH + 10.0;
    let n = p.text(pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, format!("{number:02}"), bold(22.0), num_c);
    let tx = n.right() + 10.0;
    let clip = p.with_clip_rect(Rect::from_min_max(pos2(tx, rect.top()), pos2(rect.right() - DEPTH, rect.bottom())));
    let name_job = egui::text::LayoutJob::single_section(name.to_uppercase(), egui::TextFormat { font_id: bold(13.0), extra_letter_spacing: 1.2, color: name_c, ..Default::default() });
    let name_g = ui.fonts_mut(|f| f.layout_job(name_job));
    if status.is_empty() {
        clip.galley(pos2(tx, rect.center().y - name_g.size().y / 2.0), name_g, name_c);
    } else {
        clip.galley(pos2(tx, rect.center().y - name_g.size().y + 1.0), name_g, name_c);
        clip.text(pos2(tx, rect.center().y + 1.0), egui::Align2::LEFT_TOP, status, FontId::proportional(11.5), status_c);
    }
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A number stepped down and up: a plate pointed at both ends, − on its left point and + on its
/// right, the number in a sunken field between them (click it to type, or drag it). A typed
/// number takes effect when the typing ends (Enter, Tab or a click elsewhere), so what is
/// half typed ("1" on the way to "100") never reaches `value` or anything that follows from it.
pub fn stepper(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> bool {
    stepper_parts(ui, value, range, prefix, suffix, false).0.changed
}

/// What a [`stepper_state`] did this frame.
#[derive(Clone, Copy, Default)]
pub struct Stepped {
    /// The value changed: stepped, dragged, or a typed number that took effect.
    pub changed: bool,
    /// Its number is being typed in (not taken effect yet).
    pub typing: bool,
    /// Typing its number ended with Enter (for moving on to the next field).
    pub entered: bool,
}

/// [`stepper`], also saying whether its number is being typed in: for a caller that changes
/// something else to match (it should wait until the typing ends).
pub fn stepper_state(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> Stepped {
    stepper_parts(ui, value, range, prefix, suffix, false).0
}

/// [`stepper_state`], with its number put in typing mode when `focus` is set (the field before it
/// was finished with Enter).
pub fn stepper_focus(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str, focus: bool) -> Stepped {
    stepper_parts(ui, value, range, prefix, suffix, focus).0
}

/// [`stepper`], also giving where the −, the number and the + ended up.
fn stepper_parts(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str, focus: bool) -> (Stepped, [egui::Rect; 3]) {
    const H: f32 = CONTROL_H;
    // Each end: its point and room for its sign.
    const END: f32 = H + 2.0;
    let point = H * 0.32;
    let mut changed = false;
    let mut rects = [egui::Rect::NOTHING; 3];
    let field_w = 34.0 + 7.0 * (prefix.len() + suffix.len()) as f32;
    // In a wrapping row, start a new line when the stepper won't fit on this one (it is laid
    // out by hand, so the row can't wrap it by itself).
    if ui.layout().main_wrap {
        let width = 2.0 * END + field_w;
        let left = ui.available_size_before_wrap().x;
        if width > left && left < ui.max_rect().width() - 1.0 {
            ui.end_row();
        }
    }
    let (rect, _) = ui.allocate_exact_size(vec2(2.0 * END + field_w, H), egui::Sense::hover());
    let id = ui.auto_id_with("stepper");
    let minus_rect = Rect::from_min_size(rect.min, vec2(END, H));
    let field_rect = Rect::from_min_size(rect.min + vec2(END, 0.0), vec2(field_w, H));
    let plus_rect = Rect::from_min_size(rect.min + vec2(END + field_w, 0.0), vec2(END, H));
    let (t, b, cy) = (rect.top(), rect.bottom(), rect.center().y);
    let end = |ui: &mut egui::Ui, r: Rect, plus: bool, enabled: bool| {
        let resp = ui.interact(r, id.with(plus), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
        let hover = enabled && resp.hovered() && ui.is_enabled();
        let pts = if plus {
            vec![r.left_top(), pos2(r.right() - point, t), pos2(r.right(), cy), pos2(r.right() - point, b), r.left_bottom()]
        } else {
            vec![pos2(r.left() + point, t), r.right_top(), r.right_bottom(), pos2(r.left() + point, b), pos2(r.left(), cy)]
        };
        let p = ui.painter();
        p.add(Shape::convex_polygon(pts, if hover { TOGGLE_HOVER } else { TOGGLE_OFF }, Stroke::NONE));
        // The sign sits in the middle of the end, clear of its point.
        let c = pos2(if plus { r.left() + (r.width() - point) / 2.0 + 1.0 } else { r.right() - (r.width() - point) / 2.0 - 1.0 }, cy);
        let stroke = Stroke::new(2.0, if !enabled { FAINT } else if hover { accent() } else { TEXT2 });
        p.line_segment([c - vec2(4.5, 0.0), c + vec2(4.5, 0.0)], stroke);
        if plus {
            p.line_segment([c - vec2(0.0, 4.5), c + vec2(0.0, 4.5)], stroke);
        }
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled() && enabled, if plus { "+" } else { "−" }));
        resp.clicked()
    };
    if end(ui, minus_rect, false, *value > *range.start()) {
        *value -= 1;
        changed = true;
    }
    rects[0] = minus_rect;
    if end(ui, plus_rect, true, *value < *range.end()) {
        *value += 1;
        changed = true;
    }
    rects[2] = plus_rect;
    // The number: a sunken field between the ends; the DragValue on it draws only its text.
    ui.painter().rect_filled(field_rect, 0.0, SUNKEN);
    // Typed numbers take effect when the typing ends, not at each key.
    let field = egui::DragValue::new(value).range(range.clone()).speed(0.05).prefix(prefix).suffix(suffix).update_while_editing(false);
    // A child ui on the rect already allocated: it leaves the row's cursor where it is.
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field_rect).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
    let w = &mut child.visuals_mut().widgets;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active] {
        s.weak_bg_fill = Color32::TRANSPARENT;
        s.bg_stroke = Stroke::NONE;
    }
    w.hovered.weak_bg_fill = Color32::from_white_alpha(10);
    let r = child.add_sized(field_rect.size(), field).on_hover_text("click to type a number");
    changed |= r.changed();
    if focus {
        r.request_focus();
    }
    let typing = r.has_focus();
    let entered = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    rects[1] = r.rect;
    *value = (*value).clamp(*range.start(), *range.end());
    (Stepped { changed, typing, entered }, rects)
}

/// A one-click choice among stat stages; `values` are the stages offered. Returns true if the
/// stage changed.
pub fn stage_toggle(ui: &mut egui::Ui, stage: &mut i64, values: impl IntoIterator<Item = i64>) -> bool {
    let mut values: Vec<i64> = values.into_iter().collect();
    if !values.contains(stage) {
        values.push(*stage);
        values.sort();
    }
    let items: Vec<(String, bool)> = values.iter().map(|&v| (if v > 0 { format!("+{v}") } else { v.to_string() }, v == *stage)).collect();
    match segmented_padded(ui, &items, 6.0) {
        Some(i) if values[i] != *stage => {
            *stage = values[i];
            true
        }
        _ => false,
    }
}

// -------------------------------------------------------------------------------------------------
// Layout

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

    /// One card of the row.
    pub fn card<R>(&mut self, ui: &mut egui::Ui, frame: Card, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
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

/// The rest of a horizontal row in two parts: `right`, laid out from the right edge, then `left`,
/// given only the room up to where `right` begins, so labels that truncate there stop short of
/// the buttons instead of running under them.
pub fn split_row<R>(ui: &mut egui::Ui, right: impl FnOnce(&mut egui::Ui) -> R, left: impl FnOnce(&mut egui::Ui)) -> R {
    let rest = ui.available_rect_before_wrap();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::right_to_left(egui::Align::Center)));
    let out = right(&mut child);
    let used = child.min_rect();
    let room = (used.left() - rest.left() - ui.spacing().item_spacing.x).max(0.0);
    ui.allocate_ui_with_layout(egui::vec2(room, rest.height()), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_max_width(room);
        left(ui);
    });
    // Count the buttons in the row's size too.
    ui.expand_to_include_rect(used);
    out
}

/// A card's row: `left` (as tall as it needs, from the top) and `right` (right-aligned, centred
/// on the row), with `left` held to the room `right` leaves and cut off at it, so a long name
/// never runs under the buttons. `right`'s width is the one it had last frame, kept under `id`
/// (one per card; a frame whose width changed is laid out again).
pub fn card_row<R>(ui: &mut egui::Ui, id: impl std::hash::Hash, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = ui.make_persistent_id(id).with("card-row-right");
    let right_w: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
    ui.horizontal(|ui| {
        let room = (ui.available_width() - right_w - ui.spacing().item_spacing.x).max(0.0);
        ui.vertical(|ui| {
            ui.set_max_width(room);
            let mut clip = ui.clip_rect();
            clip.max.x = clip.max.x.min(ui.max_rect().right());
            ui.set_clip_rect(clip);
            left(ui);
        });
        let r = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
        let w = r.response.rect.width();
        if (w - right_w).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(id, w));
            ui.ctx().request_discard("card row's buttons measured");
        }
        r.inner
    })
    .inner
}

/// A faint hint at the right end of a row, left out when what is before it leaves no room.
pub fn end_hint(ui: &mut egui::Ui, text: &str) {
    let text = egui::RichText::new(text).size(12.0).color(FAINT);
    let w = egui::WidgetText::from(text.clone()).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body).size().x;
    if ui.available_width() >= w + ui.spacing().item_spacing.x {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(text));
    }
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
                let (_, rects) = stepper_parts(ui, &mut v, 1..=256, "", "", false);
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

    /// Every kind of control in a row is one height, so a row of them lines up: buttons (small
    /// ones too), toggles, steppers, number and text fields, dropdowns, checkboxes and menu
    /// buttons; Run and the big buttons beside it are one taller height.
    #[test]
    fn every_control_is_one_height() {
        let heights = layout(|ui| {
            ui.horizontal(|ui| {
                let mut n = 5i64;
                let mut v = 3u32;
                let mut text = String::from("abc");
                let mut on = true;
                let mut stage = 0i64;
                let items = [("one".to_string(), true), ("two".to_string(), false)];
                vec![
                    ("ghost", ui.add(ghost("Duplicate")).rect.height()),
                    ("small", ui.add(ghost("1 short").small()).rect.height()),
                    ("action", ui.add(action("Set from route")).rect.height()),
                    ("danger", ui.add(danger("Delete")).rect.height()),
                    ("dashed", ui.add(dashed("+ New")).rect.height()),
                    ("tinted", ui.add(tinted("Gym Leader", Color32::WHITE, GOLD, BORDER2)).rect.height()),
                    ("menu", menu_button(ui, ghost("⚙  native").small(), |ui| ui.label("x")).rect.height()),
                    ("toggle", ui.scope(|ui| segmented(ui, &items)).response.rect.height()),
                    ("stages", ui.scope(|ui| stage_toggle(ui, &mut stage, -1..=1)).response.rect.height()),
                    ("stepper", ui.scope(|ui| stepper(ui, &mut n, 1..=100, "", "")).response.rect.height()),
                    ("number", ui.add(egui::DragValue::new(&mut v)).rect.height()),
                    ("text", ui.add(text_field(&mut text).desired_width(60.0)).rect.height()),
                    ("dropdown", egui::ComboBox::from_id_salt("c").selected_text("Earthquake").show_ui(ui, |_| {}).response.rect.height()),
                    ("checkbox", ui.checkbox(&mut on, "turbo").rect.height()),
                ]
            })
            .inner
        });
        for (what, h) in &heights {
            assert!((h - CONTROL_H).abs() < 0.5, "{what} is {h} tall, not {CONTROL_H}: {heights:?}");
        }
        let (run_h, queue_h) = layout(|ui| (ui.add(run("▶  Run")).rect.height(), ui.add(ghost("+ Queue").big()).rect.height()));
        assert_eq!((run_h, queue_h), (BIG_H, BIG_H));
    }

    /// A toggle's three steps are far enough apart to see at a glance: the card behind, a value
    /// not chosen, the chosen one (issue: the unchosen values were the card's colour, nearly).
    #[test]
    fn toggle_values_stand_out_from_the_card() {
        let ratio = |a: Color32, b: Color32| (luminance(a).max(luminance(b)) + 0.05) / (luminance(a).min(luminance(b)) + 0.05);
        assert!(ratio(TOGGLE_OFF, CARD) >= 1.4, "{}", ratio(TOGGLE_OFF, CARD));
        assert!(ratio(TOGGLE_OFF, PANEL) >= 1.4, "{}", ratio(TOGGLE_OFF, PANEL));
        // The chosen value, in the dimmest run colour there can be, brighter again.
        assert!(luminance(legible(Color32::from_rgb(0x30, 0x10, 0x60))) > luminance(TOGGLE_HOVER));
    }

    /// Every character the app's source writes can be drawn: a missing one shows as an empty
    /// box (issue 38: the variant menu's button).
    #[test]
    fn every_symbol_is_in_the_fonts() {
        let ctx = egui::Context::default();
        apply(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| apply(ctx));
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src];
        let mut missing = std::collections::BTreeMap::<char, String>::new();
        while let Some(p) = files.pop() {
            if p.is_dir() {
                files.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
                continue;
            }
            if p.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            for (n, line) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                // Not comments; a line marked "monospace only" is drawn only in that font.
                let code = line.split("//").next().unwrap_or("");
                let fonts = if line.contains("monospace only") { vec![egui::FontId::monospace(13.0)] } else { vec![egui::FontId::proportional(14.0), bold(14.0)] };
                for c in code.chars().filter(|c| !c.is_ascii()) {
                    for font in &fonts {
                        let ok = ctx.fonts_mut(|f| f.has_glyph(font, c));
                        if !ok {
                            missing.entry(c).or_insert_with(|| format!("{}:{}", p.display(), n + 1));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "characters the fonts can't draw: {missing:?}");
    }

    /// Issue 41: the text on the left of a row stops short of the buttons on its right, however
    /// narrow the row.
    #[test]
    fn split_row_keeps_text_clear_of_the_buttons() {
        for width in [500.0, 900.0] {
            let ctx = egui::Context::default();
            apply(&ctx);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 200.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Pikachu");
                        let mut text = egui::Rect::NOTHING;
                        let buttons = split_row(
                            ui,
                            |ui| {
                                let mut r = egui::Rect::NOTHING;
                                for b in ["Clear", "Presets", "+ best", "+ Rollout", "+ Protect", "+ Rain Dance"] {
                                    r = r.union(ui.add(ghost(b).small()).rect);
                                }
                                r
                            },
                            |ui| {
                                text = ui.add(egui::Label::new("#1 · L81 · Charm, Quick Attack, Thunderbolt, Thunder, and a lot more words besides").truncate()).rect;
                            },
                        );
                        assert!(text.right() <= buttons.left(), "width {width}: text {text:?} runs under the buttons {buttons:?}");
                    });
                });
            });
        }
    }

    /// Dark run colours are lightened until they read on the cards; text on a plate picks ink or
    /// white by the plate's brightness.
    #[test]
    fn segmented_width_is_what_the_strip_takes() {
        // The top bar reserves this width for its battles strip (issue #52) in a right-to-left row.
        let items: Vec<(String, bool)> = ["50", "100", "1 000", "5 000"].iter().enumerate().map(|(i, s)| (s.to_string(), i == 1)).collect();
        let (want, got) = layout(|ui| {
            let want = segmented_width(ui, &items);
            let r = ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| egui::Frame::new().show(ui, |ui| segmented(ui, &items)).response.rect.width()).inner;
            (want, r)
        });
        assert!((want - got).abs() < 1.0, "reserved {want}, drawn {got}");
    }

    #[test]
    fn a_step_leaves_its_notch_empty() {
        // Issue #45: the notch was filled, so each step covered the arrow of the one before it.
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 44.0));
        let Shape::Mesh(mesh) = fill_convex(&chevron(r, 14.0), |_| Color32::WHITE) else { panic!("not a mesh") };
        let covered = |q: Pos2| {
            mesh.indices.chunks(3).any(|t| {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize].pos);
                let side = |p: Pos2, q1: Pos2, q2: Pos2| (q2.x - q1.x) * (p.y - q1.y) - (q2.y - q1.y) * (p.x - q1.x);
                let (d1, d2, d3) = (side(q, a, b), side(q, b, c), side(q, c, a));
                !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
            })
        };
        assert!(!covered(pos2(5.0, 22.0)), "the notch is filled");
        assert!(covered(pos2(195.0, 22.0)), "the arrow's point is not");
        assert!(covered(pos2(3.0, 2.0)) && covered(pos2(3.0, 42.0)) && covered(pos2(100.0, 22.0)));
    }

    #[test]
    fn run_colours_stay_legible() {
        let dark_purple = Color32::from_rgb(0x50, 0x20, 0x70);
        let c = legible(dark_purple);
        assert!((luminance(c) + 0.05) / (luminance(PANEL) + 0.05) >= 5.0, "{c:?}");
        assert_eq!(legible(GOLD), GOLD);
        assert_eq!(ink_on(GOLD), INK);
        assert_eq!(ink_on(Color32::from_rgb(0x30, 0x30, 0x60)), Color32::WHITE);
    }
}
