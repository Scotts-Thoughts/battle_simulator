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
    w.inactive.bg_fill = PANEL2;
    w.inactive.weak_bg_fill = PANEL2;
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
    w.open.weak_bg_fill = PANEL2;
    w.open.bg_stroke = Stroke::new(1.0, BORDER2);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = r;
    accent_visuals(&mut v);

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
/// glow of the run colour and a strip of it along the top; with many cards on a screen that was
/// too much to look at (issue #47), so the run colour is only a small mark on the cut now.
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x17, 0x21);

/// The shapes of an STP card in `r`: a flat fill, a faint edge, and a thin wedge of the run colour
/// along the cut, dimmed.
pub fn card_shapes(r: Rect, big: f32) -> Vec<Shape> {
    let pts = cut_rect(r, big, SMALL_CUT);
    let fill = Shape::convex_polygon(pts.clone(), CARD, Stroke::NONE);
    let edge = Shape::closed_line(pts, PathStroke::new(1.0, Color32::from_white_alpha(8)));
    if big <= 0.0 {
        return vec![fill, edge];
    }
    // The wedge grows with the cut, so a big card keeps the proportions.
    let w = (big * 0.16).max(3.0);
    let wedge = Shape::convex_polygon(vec![pos2(r.left() + big, r.top()), pos2(r.left() + big + w, r.top()), pos2(r.left(), r.top() + big + w), pos2(r.left(), r.top() + big)], alpha(accent(), 0.7), Stroke::NONE);
    vec![fill, edge, wedge]
}

/// A quieter card for stat tiles: flat, two cut corners, no run colour.
pub fn tile_shapes(r: Rect) -> Vec<Shape> {
    let pts = notched(r, 10.0);
    vec![Shape::convex_polygon(pts.clone(), CARD, Stroke::NONE), Shape::closed_line(pts, PathStroke::new(1.0, Color32::from_white_alpha(8)))]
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
    top_line: bool,
}

impl Card {
    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Card {
        self.margin = margin.into();
        self
    }

    /// The run colour carried on from the cut's mark along the whole top edge: for cards stacked
    /// in a list, where it shows where each one starts (issue #54).
    pub fn top_line(mut self) -> Card {
        self.top_line = true;
        self
    }

    pub fn total_margin(&self) -> egui::epaint::MarginF32 {
        self.margin.into()
    }

    pub fn show<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
        let behind = ui.painter().add(Shape::Noop);
        let r = egui::Frame::new().inner_margin(self.margin).show(ui, add);
        let rect = r.response.rect;
        let big = if rect.height() < 60.0 { 12.0 } else { CUT };
        let mut shapes = match self.kind {
            CardKind::Card => card_shapes(rect, big),
            CardKind::Tile => tile_shapes(rect),
        };
        if self.top_line && self.kind == CardKind::Card {
            let (l, r, t) = (rect.left() + big, rect.right() - SMALL_CUT, rect.top());
            shapes.push(Shape::convex_polygon(vec![pos2(l, t), pos2(r, t), pos2(r, t + 2.0), pos2(l - 2.0, t + 2.0)], alpha(accent(), 0.7), Stroke::NONE));
        }
        ui.painter().set(behind, Shape::Vec(shapes));
        r
    }
}

/// A card: the STP cut corner, gradient and run-colour strip.
pub fn card() -> Card {
    Card { margin: Margin::symmetric(16, 12), kind: CardKind::Card, top_line: false }
}

/// A stat tile: a quieter card.
pub fn tile() -> Card {
    Card { margin: Margin::symmetric(14, 10), kind: CardKind::Tile, top_line: false }
}

/// A dialog's frame (egui's modals and windows take an `egui::Frame`): the card colours, the
/// run colour along the top.
pub fn modal_frame() -> egui::Frame {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER2)).corner_radius(3).inner_margin(Margin::same(16))
}

/// A sunken field inside a card.
pub fn well() -> egui::Frame {
    egui::Frame::new().fill(SUNKEN).stroke(Stroke::new(1.0, BORDER)).corner_radius(2).inner_margin(Margin::symmetric(10, 6))
}

// -------------------------------------------------------------------------------------------------
// Labels

/// A slanted chip (status, flag): `fg` text on `bg`.
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(text.to_uppercase(), bold(11.0), fg));
    let size = vec2(galley.size().x + 20.0, 19.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    p.add(Shape::convex_polygon(slanted(rect, 5.0), bg, Stroke::NONE));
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
// Buttons

#[derive(Clone, Copy)]
enum Kind {
    Primary,
    Ghost,
    Dashed,
    Danger,
    Chip { fg: Color32, bg: Color32, border: Color32 },
}

/// The app's buttons: [`primary`] is a hex plate in the run colour, [`ghost`] and [`danger`] are
/// cut like the cards, [`chip`] leans like STP's chips.
pub struct Btn {
    text: String,
    kind: Kind,
    min: egui::Vec2,
    small: bool,
}

impl Btn {
    pub fn min_size(mut self, min: egui::Vec2) -> Btn {
        self.min = min;
        self
    }

    /// Kept for the call sites written for `egui::Button`; the shape is the theme's.
    pub fn corner_radius(self, _: impl Into<CornerRadius>) -> Btn {
        self
    }

    pub fn small(mut self) -> Btn {
        self.small = true;
        self
    }
}

impl egui::Widget for Btn {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let primary = matches!(self.kind, Kind::Primary);
        let (font, text) = match self.kind {
            Kind::Primary => (bold(15.0), self.text.to_uppercase()),
            Kind::Chip { .. } => (bold(12.5), self.text.clone()),
            _ if self.small => (bold(11.5), self.text.clone()),
            _ => (bold(13.0), self.text.clone()),
        };
        let height = (if primary { 40.0f32 } else if self.small { 20.0 } else { 30.0 }).max(self.min.y);
        let galley = ui.fonts_mut(|f| {
            let mut job = egui::text::LayoutJob::single_section(text, egui::TextFormat { font_id: font, extra_letter_spacing: if primary { 1.8 } else { 0.0 }, color: TEXT, ..Default::default() });
            job.wrap.max_rows = 1;
            f.layout_job(job)
        });
        let pad = if primary { 34.0 } else if self.small { 7.0 } else { 14.0 };
        let size = vec2((galley.size().x + 2.0 * pad).max(self.min.x), height);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), galley.text()));
        if ui.is_rect_visible(rect) {
            let hover = resp.hovered() && ui.is_enabled();
            let down = resp.is_pointer_button_down_on();
            let p = ui.painter();
            let a = accent();
            let fg = match self.kind {
                Kind::Primary => {
                    let c = if down { mix(a, Color32::BLACK, 0.12) } else if hover { lighten(a, 0.12) } else { a };
                    p.add(Shape::convex_polygon(hex(rect, height * 0.32), c, Stroke::NONE));
                    ink_on(c)
                }
                Kind::Ghost | Kind::Dashed | Kind::Danger => {
                    let cut = if self.small { 5.0 } else { 7.0 };
                    let pts = notched(rect, cut);
                    let (fill, line, fg) = match self.kind {
                        Kind::Danger => (alpha(BAD, if hover { 0.28 } else { 0.16 }), alpha(BAD, 0.4), BAD),
                        Kind::Dashed => (if hover { Color32::from_white_alpha(14) } else { Color32::TRANSPARENT }, BORDER2, MUTED),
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
                Kind::Chip { fg, bg, border } => {
                    let pts = slanted(rect, 6.0);
                    p.add(Shape::convex_polygon(pts.clone(), if hover { lighten(bg, 0.08) } else { bg }, Stroke::NONE));
                    p.add(Shape::closed_line(pts, PathStroke::new(1.0, if hover { fg } else { border })));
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
    Btn { text: text.to_owned(), kind, min: egui::Vec2::ZERO, small: false }
}

/// The one main action on a screen: a hex plate in the run colour.
pub fn primary(text: &str) -> Btn {
    btn(text, Kind::Primary)
}

pub fn ghost(text: &str) -> Btn {
    btn(text, Kind::Ghost)
}

pub fn dashed(text: &str) -> Btn {
    btn(text, Kind::Dashed)
}

pub fn danger(text: &str) -> Btn {
    btn(text, Kind::Danger)
}

/// A tinted chip button (watch examples).
pub fn chip(text: &str, fg: Color32, bg: Color32, border: Color32) -> Btn {
    btn(text, Kind::Chip { fg, bg, border })
}

/// A segmented control; returns the index clicked, if any. Slanted chips side by side, the
/// chosen one in the run colour.
pub fn segmented(ui: &mut egui::Ui, items: &[(String, bool)], height: f32) -> Option<usize> {
    segmented_padded(ui, items, height, segment_pad(ui))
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
    let font = egui::TextStyle::Button.resolve(ui.style());
    items.iter().map(|(l, on)| ui.fonts_mut(|f| f.layout_no_wrap(l.clone(), if *on { bold(font.size) } else { font.clone() }, TEXT).size().x) + 2.0 * pad + SEG_SLANT).collect()
}

/// The width [`segmented`] takes for `items`, to make room for it in a right-to-left row.
pub fn segmented_width(ui: &egui::Ui, items: &[(String, bool)]) -> f32 {
    let widths = segment_widths(ui, items, segment_pad(ui));
    widths.iter().sum::<f32>() - items.len().saturating_sub(1) as f32 * (SEG_SLANT - SEG_GAP) + 4.0
}

/// [`segmented`] with `pad` either side of each value's text.
fn segmented_padded(ui: &mut egui::Ui, items: &[(String, bool)], height: f32, pad: f32) -> Option<usize> {
    const SLANT: f32 = SEG_SLANT;
    const GAP: f32 = SEG_GAP;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let widths = segment_widths(ui, items, pad);
    // In a wrapping row, start a new line when the strip won't fit on this one: the row can't
    // wrap it by itself, as it can't know the strip's width before it is drawn.
    if ui.layout().main_wrap {
        let width = widths.iter().sum::<f32>() - items.len() as f32 * (SLANT - GAP) + 6.0;
        let left = ui.available_size_before_wrap().x;
        if width > left && left < ui.max_rect().width() - 1.0 {
            ui.end_row();
        }
    }
    let mut clicked = None;
    // No strip behind the chips (it was black, issue #49): they stand on the card.
    egui::Frame::new().inner_margin(Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = GAP - SLANT;
        ui.horizontal(|ui| {
            for (i, ((label, on), w)) in items.iter().zip(&widths).enumerate() {
                let (rect, r) = ui.allocate_exact_size(vec2(*w, height - 4.0), egui::Sense::click());
                let hover = r.hovered();
                let fill = if *on { accent() } else if hover { RAISED } else { PANEL2 };
                let p = ui.painter();
                p.add(Shape::convex_polygon(slanted(rect, SLANT), fill, Stroke::NONE));
                let (text, colour) = if *on { (bold(font.size), ink_on(accent())) } else { (font.clone(), TEXT2) };
                p.text(rect.center(), egui::Align2::CENTER_CENTER, label, text, colour);
                if hover && !*on {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if r.clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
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

/// A number between − and + buttons; the number itself can be clicked and typed into.
pub fn stepper(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> bool {
    stepper_parts(ui, value, range, prefix, suffix).0
}

/// [`stepper`], also giving where the −, the number and the + ended up.
fn stepper_parts(ui: &mut egui::Ui, value: &mut i64, range: std::ops::RangeInclusive<i64>, prefix: &str, suffix: &str) -> (bool, [egui::Rect; 3]) {
    const H: f32 = 24.0;
    let mut changed = false;
    let mut rects = [egui::Rect::NOTHING; 3];
    let field_w = 34.0 + 7.0 * (prefix.len() + suffix.len()) as f32;
    // In a wrapping row, start a new line when the stepper won't fit on this one (a frame can't
    // be measured before it is drawn, so the row can't wrap it by itself).
    if ui.layout().main_wrap {
        let width = 2.0 * H + field_w + 6.0;
        let left = ui.available_size_before_wrap().x;
        if width > left && left < ui.max_rect().width() - 1.0 {
            ui.end_row();
        }
    }
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER2)).corner_radius(2).fill(SUNKEN).inner_margin(Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // Everything exactly as tall as the row, so the number sits in its middle (the usual
        // interaction height is taller and pushed the number down).
        ui.spacing_mut().interact_size.y = H;
        ui.horizontal(|ui| {
            let button = |ui: &mut egui::Ui, plus: bool, enabled: bool| {
                let b = egui::Button::new("").fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(egui::vec2(H, H));
                let r = ui.add_enabled(enabled, b);
                let c = r.rect.center();
                let color = if !enabled { BORDER2 } else if r.hovered() { accent() } else { MUTED };
                let stroke = Stroke::new(2.0, color);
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
            let r = ui.add_sized([field_w, H], field).on_hover_text("click to type a number");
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
    match segmented_padded(ui, &items, 24.0, 6.0) {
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
            let r = ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| egui::Frame::new().show(ui, |ui| segmented(ui, &items, 30.0)).response.rect.width()).inner;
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
