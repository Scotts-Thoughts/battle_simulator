//! Graphics to export, in the Scott's Thoughts (STP) broadcast look: each one an STP card on a
//! transparent 1920 x 1080 frame, so it drops into a 1080p video unscaled, as
//! ScottsThoughtsData's STP graphics do. The card is laid out as STP's full-frame card (a
//! 1280 x 720 canvas at 1.5x less a 40 px frame) and drawn at 90% of that, centred.
//!
//! The card, the header (kicker, title, the headline number and its picture, the rule under
//! them), the footer (a rule and a note on what is measured) and the chart marks are ports of
//! ScottsThoughtsData's `Scripts/modern_graphics.py` in its STP style, at its sizes: its charts
//! are drawn at 300 dpi and halved onto the canvas, so one of its points is [`PT`] points here.
//!
//! - [`setup`]: the battle before it starts, your Pokémon against the trainer's team in the order
//!   they come out.
//! - [`stat_sheet`]: every Pokémon's stats side by side, the enemy's better than yours lit up.
//! - [`plan`]: the strategy as what will happen: against each enemy, the moves in order, what
//!   breaks into them and when the battle counts as lost.
//! - [`results`]: a run's win rate, who beats you and how.
//! - [`ranking`]: a comparison of the battle's variants.
//! - [`levels`]: one strategy tested across levels (`win_rate_chart` in modern_graphics.py).
//! - [`levels_versus`]: two setups tested across the same levels, side by side at each level.
//! - [`route`]: every battle of a route tested.
//!
//! Each draws from plain data (built from the app in `app/graphics_ui.rs`), so a test can draw
//! them all without a game.

use crate::theme;
use egui::{Align, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Ui, pos2, vec2};
use std::path::Path;
use std::sync::Arc;

/// The scale everything is laid out at: one point is 1.5 px on a full-size card.
pub const PPP: f32 = 1.5;
/// How big the card is drawn, against filling the 1080p frame but for STP's 40 px
/// `FRAME_MARGIN`: smaller, so it leaves room round it in a video (132 px each side, 90 px top
/// and bottom at 0.9).
const SCALE: f32 = 0.9;
/// Pixels per point the graphics are drawn at.
const DRAW_PPP: f32 = PPP * SCALE;
/// The card, in points (laid out as if 1920 x 1080 less a 40 px frame, drawn [`SCALE`] times that).
const CARD: egui::Vec2 = egui::vec2(1280.0 - 2.0 * 40.0 / PPP, 720.0 - 2.0 * 40.0 / PPP);
/// The canvas, in points; drawn at [`DRAW_PPP`] it is 1920 x 1080.
pub const SIZE: egui::Vec2 = egui::vec2(1920.0 / DRAW_PPP, 1080.0 / DRAW_PPP);
/// Transparent space round the card, each side.
const MARGIN: egui::Vec2 = egui::vec2((SIZE.x - CARD.x) / 2.0, (SIZE.y - CARD.y) / 2.0);
/// From the card's edge to its contents (STP's card pad, 45 px, and matplotlib's 0.03 inch).
const PAD: f32 = 50.0 / PPP;

/// One point of modern_graphics.py's STP charts, in points here: they are drawn at 300 dpi and
/// halved onto the 1080p canvas.
const PT: f32 = 300.0 / 72.0 * 0.5 / PPP;

fn pt(v: f32) -> f32 {
    v * PT
}

/// Save `draw` as an STP graphic at `path`.
pub fn save(path: &Path, draw: impl FnMut(&mut Ui)) -> anyhow::Result<()> {
    save_sized(path, SIZE, draw)
}

/// Save `draw` as an STP graphic `size` points big (for graphics whose height follows their
/// contents).
pub fn save_sized(path: &Path, size: egui::Vec2, draw: impl FnMut(&mut Ui)) -> anyhow::Result<()> {
    crate::export::save_png(path, size, DRAW_PPP, draw)
}

// Where the header and footer sit, from the card's top and bottom edges, as STP's `_stp_header`
// and `_stp_footer` place them: the kicker row (it also holds the headline's label), the title
// 27 pt under it, the rule 30 pt under that, the body 22 pt under the rule; at the bottom the
// note, the rule 24 pt over it and the body 16 pt over that.
const KICKER_BASE: f32 = 45.3;
const TITLE_BASE: f32 = KICKER_BASE + 27.0 * PT;
const RULE_Y: f32 = TITLE_BASE + 29.5 * PT;
const BODY_TOP: f32 = RULE_Y + 22.0 * PT;
const NOTE_BASE: f32 = 36.7;
const FOOTER_RULE: f32 = NOTE_BASE + 24.0 * PT;
const BODY_BOTTOM: f32 = FOOTER_RULE + 16.0 * PT;

// -------------------------------------------------------------------------------------------------
// Data

/// A move, as a chip: its name and type, power, accuracy and PP.
#[derive(Clone, Debug, Default)]
pub struct Move {
    pub name: String,
    /// The type's name ("FIRE", "Psychic"); empty when unknown.
    pub kind: String,
    pub power: u8,
    pub accuracy: u8,
    pub pp: u8,
    /// `best`: the move picked each turn, not one move.
    pub best: bool,
}

impl Move {
    pub fn named(name: &str) -> Move {
        Move { name: name.to_owned(), best: strategy::ast::is_best(name), ..Default::default() }
    }

    fn colour(&self) -> Color32 {
        if self.best { theme::accent() } else { type_colour(&self.kind) }
    }

    /// "Fire · 90 · 100% · 15 PP"
    fn detail(&self) -> String {
        let mut parts = vec![];
        if !self.kind.is_empty() {
            parts.push(crate::form::display_name(&self.kind));
        }
        if self.power > 1 {
            parts.push(self.power.to_string());
        }
        if self.accuracy > 0 && self.accuracy < 100 {
            parts.push(format!("{}%", self.accuracy));
        }
        if self.pp > 0 {
            parts.push(format!("{} PP", self.pp));
        }
        parts.join(" - ")
    }
}

/// A Pokémon in a battle.
#[derive(Clone, Debug, Default)]
pub struct Mon {
    pub species: String,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp. Atk, Sp. Def (Generation 1: Special twice).
    pub stats: [u16; 5],
    pub item: String,
    pub moves: Vec<Move>,
    /// Its party slot, 1-based.
    pub slot: usize,
    /// Its place in the send-out order is certain (else the battle decides it).
    pub order_known: bool,
}

/// The battle before it starts.
#[derive(Clone, Debug, Default)]
pub struct Setup {
    pub game: String,
    pub badges: String,
    pub me: Mon,
    /// "Champion Blue"
    pub trainer: String,
    /// In the order they are sent out.
    pub foes: Vec<Mon>,
    /// Generation 1: one Special stat.
    pub one_special: bool,
    /// How your Pokémon is built: nature, EVs, item, moves.
    pub build: Option<Build>,
}

impl Setup {
    /// "Nidoking L65 vs Champion Blue"
    pub fn battle(&self) -> String {
        format!("{} L{} vs {}", name(&self.me.species), self.me.level, self.trainer)
    }
}

/// One step of a plan: its moves (more than one used in turn) and how long it lasts.
#[derive(Clone, Debug, Default)]
pub struct Step {
    pub moves: Vec<Move>,
    /// "× 3", "until KO", "to +2 Attack", "until foe HP below 50%"
    pub lasts: String,
}

/// "when <condition>: Move", in words.
#[derive(Clone, Debug, Default)]
pub struct Rule {
    pub when: String,
    pub then: Move,
}

/// The plan against one enemy.
#[derive(Clone, Debug, Default)]
pub struct Lane {
    pub foe: Mon,
    pub steps: Vec<Step>,
    pub rules: Vec<Rule>,
    /// "lose when …": the battle counts as lost (reset) when one holds.
    pub lose: Vec<String>,
    /// Used when the planned move has no PP or is disabled.
    pub fallback: Option<Move>,
    /// Played by the strategy's default section, having none of its own.
    pub from_default: bool,
}

/// A strategy as what will happen in the battle.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub setup: Setup,
    /// Checked every turn, whichever enemy is out.
    pub every: Vec<Rule>,
    pub lose: Vec<String>,
    /// Level-up answers: "learn Earthquake over Thrash".
    pub learn: Vec<String>,
    pub lanes: Vec<Lane>,
}

/// A run's numbers.
#[derive(Clone, Debug, Default)]
pub struct Results {
    pub species: String,
    pub battle: String,
    /// "1,000 battles · native · seed 1"
    pub settings: String,
    pub win_rate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub wins: u64,
    pub losses: u64,
    pub stalled: u64,
    pub decided: u64,
    /// The run before: its win rate, and whether the difference is beyond chance.
    pub before: Option<(f64, bool)>,
    /// Losses by enemy, labelled "#2 Alakazam"; by cause; wins by HP left (10% buckets).
    pub by_foe: Vec<(String, u64)>,
    pub by_cause: Vec<(String, u64)>,
    pub hp_left: Vec<(String, u64)>,
    /// "win 0:14 · loss 0:12 at 4x"
    pub length: Option<String>,
    /// How your Pokémon is built, along the top.
    pub build: Option<Build>,
}

/// One row of a comparison.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub name: String,
    pub win_rate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub battles: u64,
    /// Against the best: "best", "−6.2 pt, clearly worse".
    pub note: String,
    /// "Espeon (70% of losses)"
    pub detail: String,
    /// A picture for the row (a route battle's last Pokémon), if any.
    pub species: Option<String>,
    /// Why it could not run.
    pub error: Option<String>,
    /// How your Pokémon is built for this row, when the rows differ in it (variants with their
    /// own changes to it); shown under the row's name.
    pub build: Option<Build>,
}

/// A comparison: the battle's variants, levels, or a route's battles.
#[derive(Clone, Debug, Default)]
pub struct Comparison {
    pub battle: String,
    /// Your Pokémon, for the picture by the headline.
    pub species: Option<String>,
    pub settings: String,
    pub verdict: String,
    pub rows: Vec<Row>,
    /// The row that is better than every other beyond chance, if one is.
    pub winner: Option<usize>,
    /// Across levels: the win rate aimed for (0-1); the first level to reach it is picked out.
    pub target: Option<f64>,
    /// The win rate axis always 0-100% (to line graphics up side by side), else zoomed to the data.
    pub full_axis: bool,
    /// Across levels or EVs: how your Pokémon is built, in a strip over the chart.
    pub build: Option<Build>,
}

/// Your Pokémon as it was tested across levels or EVs: its nature, EVs, held item and moves.
#[derive(Clone, Debug, Default)]
pub struct Build {
    /// "Brave"; empty when the game has none (Generations 1 and 2).
    pub nature: String,
    /// The stats the nature raises and lowers ("Atk", "Spe"); `None` when it is neutral.
    pub nature_effect: Option<(String, String)>,
    /// What the EVs are: "EVs", or "Stat Exp" (Generations 1 and 2).
    pub ev_unit: String,
    /// Every stat, in the table's order, two a row: HP, Spe, Atk, SpA, Def, SpD (Generations 1
    /// and 2: HP, Spe, Atk, Spc, Def).
    pub evs: Vec<EvStat>,
    /// The held item; empty for none.
    pub item: String,
    pub moves: Vec<Move>,
}

/// One stat's EVs in a [`Build`].
#[derive(Clone, Debug, Default)]
pub struct EvStat {
    /// "Atk"
    pub stat: String,
    /// "252", or the range tested ("0–252").
    pub value: String,
    /// At the most it can be.
    pub maxed: bool,
    /// The stat the chart tests across.
    pub tested: bool,
}

// -------------------------------------------------------------------------------------------------
// Pieces

fn name(s: &str) -> String {
    crate::form::display_name(s)
}

/// The modern type colours, by any game's type name.
pub fn type_colour(kind: &str) -> Color32 {
    let k: String = kind.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_uppercase();
    let hex = match k.as_str() {
        "NORMAL" => 0xA8A77A,
        "FIRE" => 0xEE8130,
        "WATER" => 0x6390F0,
        "ELECTRIC" | "ELECTR" => 0xF7D02C,
        "GRASS" => 0x7AC74C,
        "ICE" => 0x96D9D6,
        "FIGHTING" | "FIGHT" => 0xC22E28,
        "POISON" => 0xA33EA1,
        "GROUND" => 0xE2BF65,
        "FLYING" | "BIRD" => 0xA98FF3,
        "PSYCHIC" | "PSYCHICTYPE" | "PSYCHC" => 0xF95587,
        "BUG" => 0xA6B91A,
        "ROCK" => 0xB6A136,
        "GHOST" => 0x735797,
        "DRAGON" => 0x6F35FC,
        "DARK" => 0x705746,
        "STEEL" => 0xB7B7CE,
        "FAIRY" => 0xD685AD,
        _ => 0x68A090,
    };
    theme::legible(Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8))
}

/// STP's kicker colour: always this light grey, the colour kept for the headline number.
const KICKER: Color32 = Color32::from_rgb(0xC3, 0xC8, 0xD3);
/// STP's letter spacing of its small upper case labels, as a fraction of the font size.
const TRACK: f32 = 0.14;
/// STP's grid lines (`GRID_ALPHA` 0.09, x1.3 on the win rate chart) and rules.
const GRID: f32 = 0.09 * 1.3;
const RULE: f32 = 0.16;

fn reg(size: f32) -> FontId {
    FontId::proportional(size)
}

/// `c` mixed toward white (`amount` > 0) or black (< 0): STP's `_tint`.
fn tint(c: Color32, amount: f32) -> Color32 {
    if amount > 0.0 { theme::mix(c, Color32::WHITE, amount) } else { theme::mix(c, Color32::BLACK, -amount) }
}

/// Upper case, spaced: STP's small labels.
fn tracked(text: &str, size: f32, colour: Color32) -> egui::text::LayoutJob {
    egui::text::LayoutJob::single_section(text.to_uppercase(), egui::TextFormat { font_id: theme::bold(size), extra_letter_spacing: size * TRACK, color: colour, ..Default::default() })
}

/// A laid out text's baseline, from its top.
fn ascent(g: &egui::Galley) -> f32 {
    g.rows.first().and_then(|r| r.row.glyphs.first().map(|gl| r.pos.y + gl.pos.y)).unwrap_or(g.size().y * 0.8)
}

/// Paint `g` with its baseline at `y` and its left, centre or right (`align`) at `x`; `trail` is
/// space laid out after the last letter that isn't part of it (letter spacing).
fn put(ui: &Ui, x: f32, y: f32, align: Align, g: Arc<egui::Galley>, trail: f32) -> Rect {
    let w = g.size().x - trail;
    let left = match align {
        Align::Min => x,
        Align::Center => x - w / 2.0,
        Align::Max => x - w,
    };
    let at = pos2(left, y - ascent(&g));
    let rect = Rect::from_min_size(at, vec2(w, g.size().y));
    ui.painter().galley(at, g, theme::TEXT);
    rect
}

/// Text on a baseline at `y`.
fn text(ui: &Ui, x: f32, y: f32, align: Align, s: impl Into<String>, font: FontId, colour: Color32) -> Rect {
    let g = ui.fonts_mut(|f| f.layout_no_wrap(s.into(), font, colour));
    put(ui, x, y, align, g, 0.0)
}

/// STP's letter spaced upper case text on a baseline at `y`, cut short with "…" before `width`.
fn tracked_at(ui: &Ui, x: f32, y: f32, align: Align, s: &str, size: f32, colour: Color32, width: f32) -> Rect {
    let mut job = tracked(s, size, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    let g = ui.fonts_mut(|f| f.layout_job(job));
    put(ui, x, y, align, g, size * TRACK)
}

/// Text that stops with "…" before `width`.
fn fit(ui: &Ui, text: &str, font: FontId, colour: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat::simple(font, colour));
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A species' picture trimmed to its visible pixels and scaled to fill `square` (up as well as
/// down, so every Pokémon looks the same size, as STP's tables draw them). The rect it took.
fn picture(ui: &Ui, species: &str, square: Rect) -> Option<Rect> {
    let (tex, uv, aspect) = crate::sprites::trimmed(ui.ctx(), species)?;
    let size = if aspect >= 1.0 { vec2(square.width(), square.width() / aspect) } else { vec2(square.height() * aspect, square.height()) };
    let r = Rect::from_center_size(square.center(), size);
    ui.painter().image(tex, r, uv, Color32::WHITE);
    Some(r)
}

/// Snapped to the pixel grid, so the edges of a gradient fill (which egui can't smooth) are crisp.
fn snap(v: f32) -> f32 {
    (v * DRAW_PPP).round() / DRAW_PPP
}

/// A convex outline filled with a colour that changes across it (`colour` at each corner).
/// Under it, the outline in `edge` with egui's smoothing, so its edges blend like the rest.
fn gradient(ui: &Ui, pts: Vec<Pos2>, edge: Color32, colour: impl Fn(Pos2) -> Color32) {
    let mut mesh = egui::epaint::Mesh::default();
    for &p in &pts {
        mesh.colored_vertex(p, colour(p));
    }
    for i in 1..pts.len().saturating_sub(1) as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    ui.painter().add(Shape::convex_polygon(pts, edge, Stroke::NONE));
    ui.painter().add(Shape::mesh(mesh));
}

/// Points round a quarter circle about `c` from `from` to `to` (radians).
fn arc(c: Pos2, r: f32, from: f32, to: f32) -> impl Iterator<Item = Pos2> {
    (0..=6).map(move |k| {
        let a = from + (to - from) * k as f32 / 6.0;
        c + r * vec2(a.cos(), a.sin())
    })
}

/// STP's column: rounded top corners, deeper at the base (`_tint` -0.35) and the colour at the top.
fn column(ui: &Ui, x0: f32, x1: f32, top: f32, base: f32, colour: Color32) {
    let (x0, x1) = (snap(x0), snap(x1));
    if base - top < 0.5 {
        return;
    }
    let r = pt(2.0).min((x1 - x0) / 2.0).min(base - top);
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut pts = vec![pos2(x0, base), pos2(x1, base)];
    pts.extend(arc(pos2(x1 - r, top + r), r, 0.0, -FRAC_PI_2));
    pts.extend(arc(pos2(x0 + r, top + r), r, -FRAC_PI_2, -PI));
    let (hi, lo) = (tint(colour, 0.02), tint(colour, -0.35));
    gradient(ui, pts, theme::mix(hi, lo, 0.5), move |p| theme::mix(hi, lo, ((p.y - top) / (base - top)).clamp(0.0, 1.0)));
}

/// [`column`] lying down: from `x0` to `x1`, the colour at its rounded right end.
fn bar(ui: &Ui, x0: f32, x1: f32, top: f32, bottom: f32, colour: Color32) {
    let (top, bottom) = (snap(top), snap(bottom));
    if x1 - x0 < 0.5 {
        return;
    }
    let r = pt(2.0).min((bottom - top) / 2.0).min(x1 - x0);
    use std::f32::consts::FRAC_PI_2;
    let mut pts = vec![pos2(x0, bottom), pos2(x0, top)];
    pts.extend(arc(pos2(x1 - r, top + r), r, -FRAC_PI_2, 0.0));
    pts.extend(arc(pos2(x1 - r, bottom - r), r, 0.0, FRAC_PI_2));
    let (hi, lo) = (tint(colour, 0.02), tint(colour, -0.35));
    gradient(ui, pts, theme::mix(hi, lo, 0.5), move |p| theme::mix(lo, hi, ((p.x - x0) / (x1 - x0)).clamp(0.0, 1.0)));
}

/// A faint track behind a [`bar`], as long as 100%.
fn track(ui: &Ui, r: Rect) {
    ui.painter().rect_filled(Rect::from_min_max(pos2(r.left(), snap(r.top())), pos2(r.right(), snap(r.bottom()))), pt(2.0), Color32::from_white_alpha(10));
}

/// STP's 95% interval whisker: a thin line with caps, `cap` long, from `a` to `b`.
fn whisker(ui: &Ui, a: Pos2, b: Pos2, cap: f32) {
    let s = Stroke::new(pt(1.6), theme::alpha(theme::TEXT, 0.75));
    let p = ui.painter();
    p.line_segment([a, b], s);
    let across = if (a.x - b.x).abs() < 0.01 { vec2(cap / 2.0, 0.0) } else { vec2(0.0, cap / 2.0) };
    for e in [a, b] {
        p.line_segment([e - across, e + across], s);
    }
}

/// STP's even-odds line: dashed, from `a` to `b`.
fn dashed(ui: &Ui, a: Pos2, b: Pos2) {
    let len = (b - a).length();
    let dir = (b - a) / len.max(0.01);
    let (on, off) = (pt(4.0), pt(4.0));
    let s = Stroke::new(pt(1.0), Color32::from_white_alpha((0.28 * 255.0) as u8));
    let mut t = 0.0;
    while t < len {
        ui.painter().line_segment([a + dir * t, a + dir * (t + on).min(len)], s);
        t += on + off;
    }
}

/// A rule across `x0`..`x1` at `y`, as STP's header and footer rules.
fn rule(ui: &Ui, x0: f32, x1: f32, y: f32) {
    ui.painter().line_segment([pos2(x0, y), pos2(x1, y)], Stroke::new(pt(0.9), Color32::from_white_alpha((RULE * 255.0) as u8)));
}

/// "93%" when whole, else "92.8%", as STP labels its bars.
fn pct(v: f64) -> String {
    let v = v * 100.0;
    if (v - v.round()).abs() < 0.05 { format!("{v:.0}%") } else { format!("{v:.1}%") }
}

/// A fill whose opacity fades across `r` from `from` (left) to `to` (right) of `alpha`: STP's
/// `fade=('horizontal', from, to)`.
fn faded(ui: &Ui, pts: Vec<Pos2>, r: Rect, colour: Color32, alpha: f32, from: f32, to: f32) {
    let mut mesh = egui::epaint::Mesh::default();
    for &p in &pts {
        let t = ((p.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0);
        mesh.colored_vertex(p, theme::alpha(colour, (alpha * (from + (to - from) * t)).clamp(0.0, 1.0)));
    }
    for i in 1..pts.len().saturating_sub(1) as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    ui.painter().add(Shape::mesh(mesh));
}

fn corners(r: Rect) -> Vec<Pos2> {
    vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
}

/// STP's table header: a soft band with the panel's cut corner (stronger at its foot) and a rule under it.
fn table_head(ui: &Ui, r: Rect) {
    let pts = theme::cut_rect(r, pt(10.0), pt(3.0));
    let mut mesh = egui::epaint::Mesh::default();
    for &p in &pts {
        let t = ((p.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
        mesh.colored_vertex(p, Color32::from_white_alpha((0.07 * (0.45 + 0.55 * t) * 255.0) as u8));
    }
    for i in 1..pts.len().saturating_sub(1) as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    ui.painter().add(Shape::mesh(mesh));
    ui.painter().rect_filled(Rect::from_min_max(pos2(r.left(), snap(r.bottom())), pos2(r.right(), snap(r.bottom()) + 1.0)), 0.0, Color32::from_white_alpha((0.3 * 255.0) as u8));
}

/// STP's table row stripe: a faint white wash fading to the right.
fn stripe(ui: &Ui, r: Rect) {
    faded(ui, corners(r), r, Color32::WHITE, 0.045, 1.2, 0.5);
}

/// STP's highlighted row: tinted with `c`, fading to the right, with a bar of `c` in its left margin.
fn highlight(ui: &Ui, r: Rect, c: Color32) {
    faded(ui, corners(r), r, c, 0.1, 1.0, 0.35);
    ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(snap(pt(2.4)), r.height())), 0.0, c);
}

/// STP's plate (pointed ends, like the frontend's Ability plate) with `text` centred at `c`:
/// `colour` faded to the right, the text in `fg`. `alpha` 1 is a solid plate.
fn plate_at(ui: &Ui, c: Pos2, text: &str, size: f32, fg: Color32, colour: Color32, alpha: f32) -> Rect {
    let g = ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), theme::bold(size), fg));
    let h = g.size().y + 6.0;
    let rect = Rect::from_center_size(c, vec2((g.size().x + h * 0.9 + 6.0).max(h * 1.4), h));
    if alpha >= 1.0 {
        ui.painter().add(Shape::convex_polygon(theme::hex(rect, h * 0.3), colour, Stroke::NONE));
    } else {
        faded(ui, theme::hex(rect, h * 0.3), rect, colour, alpha, 1.0, 0.45);
    }
    ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    rect
}

/// The place plates of STP's rankings: gold, silver and bronze, then plain.
fn medal(k: usize) -> (Color32, Color32) {
    match k {
        0 => (theme::INK, theme::GOLD),
        1 => (theme::INK, theme::SILVER),
        2 => (theme::INK, theme::BRONZE),
        _ => (theme::TEXT, theme::RAISED),
    }
}

/// A solid tag with `text` whose left edge is at `at`'s x, centred on its y.
fn tag_at(ui: &Ui, at: Pos2, text: &str, size: f32, colour: Color32) -> Rect {
    let ink = theme::ink_on(colour);
    let g = ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), theme::bold(size), ink));
    let rect = Rect::from_min_size(pos2(at.x, at.y - (g.size().y + 4.0) / 2.0), g.size() + vec2(16.0, 4.0));
    ui.painter().add(Shape::convex_polygon(theme::slanted(rect, 4.0), colour, Stroke::NONE));
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
    rect
}

/// A small heading inside a graphic: the title, a note on the right, a rule under them.
/// The y under the rule.
fn section(ui: &Ui, x0: f32, x1: f32, top: f32, title: &str, note: &str) -> f32 {
    let base = top + 17.0;
    let t = text(ui, x0, base, Align::Min, title, theme::bold(19.0), theme::TEXT);
    if !note.is_empty() {
        tracked_at(ui, x1, base, Align::Max, note, 12.0, theme::MUTED, x1 - t.right() - 20.0);
    }
    rule(ui, x0, x1, base + 9.0);
    base + 9.0
}

// -------------------------------------------------------------------------------------------------
// The card

/// STP's card (`_save_card`) as a picture `w` x `h` pixels, at `k` times the 1080p canvas: the
/// frontend panel outline (a big cut on the top-left corner, small cuts on the others), lighter
/// at the top, 97% opaque (STP's 88% let too much of the video behind show through), faint glows of the run colour in two corners, a solid strip of it
/// along the top that wraps round the cut, light bleeding down from that strip, and a double
/// frame: a hairline edge and a fainter line inside it, both brighter at the top.
fn card_image(w: usize, h: usize, k: f32, colour: Color32) -> egui::ColorImage {
    // modern_graphics.py's sizes, halved onto the canvas: the cut (0.3 inch x STP_CUT 1.4), the
    // small cuts (x STP_SMALL_CUT 0.22), the strip (pad / 11), the hairline (pad / 40), the frame
    // (pad x STP_FRAME 0.16), the pad (0.3 inch at 300 dpi).
    let (cut, small, strip, hair, frame, pad) = (63.0 * k, 10.0 * k, 4.0 * k, 1.0 * k, 7.0 * k, 45.0 * k);
    const ALPHA: f32 = 0.97;
    const GLOW: f32 = 0.13;
    let s2 = std::f32::consts::SQRT_2;
    let rgb = |c: Color32| [c.r() as f32, c.g() as f32, c.b() as f32];
    let (top, bottom, acc) = (rgb(theme::PANEL2), rgb(theme::PANEL), rgb(colour));
    let (wf, hf) = (w as f32, h as f32);
    let reach = 0.9 * wf.min(hf);
    let mut out = vec![0u8; w * h * 4];
    for j in 0..h {
        let y = j as f32 + 0.5;
        let ty = y / hf;
        for i in 0..w {
            let x = i as f32 + 0.5;
            // How far inside the outline, smoothing its edges over a pixel.
            let d = [x, y, wf - x, hf - y, (x + y - cut) / s2, (wf - x + y - small) / s2, (wf - x + hf - y - small) / s2, (x + hf - y - small) / s2].into_iter().fold(f32::MAX, f32::min);
            let cover = |inset: f32| (d - inset + 0.5).clamp(0.0, 1.0);
            let shape = cover(0.0);
            if shape <= 0.0 {
                continue;
            }
            let mut c = [0.0f32; 3];
            for n in 0..3 {
                c[n] = top[n] + (bottom[n] - top[n]) * ty;
            }
            let towards = |c: &mut [f32; 3], a: f32| {
                for n in 0..3 {
                    c[n] += (acc[n] - c[n]) * a;
                }
            };
            for (dist, strength) in [((x * x + y * y).sqrt(), GLOW), (((wf - x).powi(2) + (hf - y).powi(2)).sqrt(), GLOW * 0.7)] {
                towards(&mut c, strength * (1.0 - dist / reach).max(0.0).powi(2));
            }
            towards(&mut c, 0.16 * (-(y - strip).max(0.0) / (pad * 0.55)).exp());
            let band = (strip - y + 0.5).clamp(0.0, 1.0).max(((cut + 2.4 * strip * s2 - x - y) / s2 + 0.5).clamp(0.0, 1.0));
            towards(&mut c, band);
            let a = shape * (ALPHA + (1.0 - ALPHA) * band);
            // (The reference's lines are drawn at twice the size and shrunk, which softens the
            // outer one a little and spreads the inner one: 0.75 and 0.55 match them.)
            let ring = (0.75 * (shape - cover(hair)) + 0.55 * (cover(frame) - cover(frame + hair))).max(0.0) * (1.0 - band) * (0.17 - 0.12 * ty);
            let over = ring + a * (1.0 - ring);
            let px = &mut out[(j * w + i) * 4..][..4];
            for n in 0..3 {
                px[n] = ((255.0 * ring + c[n] * a * (1.0 - ring)) / over.max(1e-6)).round().clamp(0.0, 255.0) as u8;
            }
            px[3] = (over * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([w, h], &out)
}

/// Paint the STP card into `r`, in the run colour.
fn card(ui: &Ui, r: Rect) {
    let ctx = ui.ctx().clone();
    let ppp = ctx.pixels_per_point();
    let (w, h) = ((r.width() * ppp).round() as usize, (r.height() * ppp).round() as usize);
    let colour = theme::accent();
    let id = egui::Id::new(("stp-card", w, h, colour));
    let tex = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let t = ctx.load_texture("stp-card", card_image(w, h, ppp / PPP, colour), egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
}

/// What goes round a graphic's body.
struct Header<'a> {
    title: &'a str,
    /// Above the title, letter spaced: what the graphic is of ("Nidoking L65 vs Champion Blue").
    kicker: String,
    /// Top right: a small label over a big number, in a colour.
    headline: Option<(String, String, Color32)>,
    /// A picture left of the headline.
    hero: Option<String>,
    /// Under the rule at the bottom: what is measured and how to read it.
    note: String,
}

/// The card, the header over a rule (STP's `_stp_header`), the footer (`_stp_footer`), and the
/// room between them for `body`.
fn page(ui: &mut Ui, mut h: Header, body: impl FnOnce(&mut Ui)) {
    // Parts of a line are set apart with a dash on the graphics, not a middle dot (the app's own
    // text, such as the run settings, uses dots).
    let dashes = |s: &str| s.replace(" · ", " - ").replace('·', "-").replace(". - ", " - ");
    h.kicker = dashes(&h.kicker);
    h.note = dashes(&h.note);
    if let Some((label, _, _)) = &mut h.headline {
        *label = dashes(label);
    }
    let c = ui.max_rect().shrink2(MARGIN);
    card(ui, c);
    let (left, right) = (c.left() + PAD, c.right() - PAD);
    let (kicker_y, title_y) = (c.top() + KICKER_BASE, c.top() + TITLE_BASE);
    let mut hero_left = right;
    if let Some((label, value, colour)) = &h.headline {
        let v = text(ui, right, title_y, Align::Max, value.as_str(), theme::bold(pt(30.0)), *colour);
        let l = tracked_at(ui, right, kicker_y, Align::Max, label, pt(12.0), theme::MUTED, right - left - 400.0);
        hero_left = v.left().min(l.left());
        if let Some(s) = &h.hero {
            // Left of the label and number, centred on the two of them.
            let side = pt(46.0);
            let cy = (title_y + kicker_y - pt(9.0)) / 2.0;
            if let Some(r) = picture(ui, s, Rect::from_center_size(pos2(hero_left - pt(14.0) - side / 2.0, cy), vec2(side, side))) {
                hero_left = r.left();
            }
        }
    }
    let t = fit(ui, h.title, theme::bold(pt(25.0)), theme::TEXT, hero_left - left - 30.0);
    put(ui, left, title_y, Align::Min, t, 0.0);
    if !h.kicker.is_empty() {
        tracked_at(ui, left + 1.0, kicker_y, Align::Min, &h.kicker, pt(12.0), KICKER, hero_left - left - 30.0);
    }
    rule(ui, left, right, c.top() + RULE_Y);
    if !h.note.is_empty() {
        rule(ui, left, right, c.bottom() - FOOTER_RULE);
        // A size or two smaller before it is cut short.
        let size = [13.5, 12.5, 11.5].into_iter().find(|&s| ui.fonts_mut(|f| f.layout_no_wrap(h.note.clone(), reg(pt(s)), theme::MUTED).size().x) <= right - left).unwrap_or(11.5);
        let g = fit(ui, &h.note, reg(pt(size)), theme::MUTED, right - left);
        put(ui, left, c.bottom() - NOTE_BASE, Align::Min, g, 0.0);
    }
    let room = Rect::from_min_max(pos2(left, c.top() + BODY_TOP), pos2(right, c.bottom() - BODY_BOTTOM));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(c);
    body(&mut child);
}

/// 50.0 -> "50", 62.5 -> "62.5".
fn trim_pct(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 { format!("{:.0}", v) } else { format!("{:.1}", v) }
}

/// " · " between the parts that aren't empty.
fn joined<const N: usize>(parts: [&str; N]) -> String {
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" - ")
}

/// A move chip: a slanted plate tinted with the move's type, a bar of the type's colour on its
/// left, the name, and under it `sub` (or the move's type, power, accuracy and PP).
fn move_chip(ui: &Ui, at: Pos2, m: &Move, height: f32, size: f32, sub: Option<&str>) -> Rect {
    let c = m.colour();
    let label = if m.best { "Best move".to_string() } else { name(&m.name) };
    let g = ui.fonts_mut(|f| f.layout_no_wrap(label, theme::bold(size), theme::TEXT));
    let sub_text = sub.map(str::to_owned).unwrap_or_else(|| if m.best { "picked each turn".into() } else { m.detail() });
    let sg = ui.fonts_mut(|f| f.layout_no_wrap(sub_text.clone(), reg(size * 0.68), theme::MUTED));
    let two = !sub_text.is_empty() && height >= size * 2.2;
    let w = g.size().x.max(if two { sg.size().x } else { 0.0 }) + 30.0;
    let rect = Rect::from_min_size(at, vec2(w, height));
    let p = ui.painter();
    faded(ui, theme::slanted(rect, 7.0), rect, c, 0.3, 1.0, 0.45);
    p.add(Shape::closed_line(theme::slanted(rect, 7.0), Stroke::new(1.0, theme::alpha(c, 0.4))));
    p.add(Shape::convex_polygon(theme::slanted(Rect::from_min_size(rect.min, vec2(12.0, height)), 7.0), c, Stroke::NONE));
    let x = rect.left() + 18.0;
    if two {
        let top = rect.center().y - (g.size().y + sg.size().y) / 2.0;
        p.galley(pos2(x, top), g.clone(), theme::TEXT);
        p.galley(pos2(x, top + g.size().y), sg, theme::MUTED);
    } else {
        p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, theme::TEXT);
    }
    rect
}

/// A small arrow pointing right, its tip at `tip`.
fn arrow(ui: &Ui, tip: Pos2, colour: Color32) {
    let p = ui.painter();
    p.line_segment([tip - vec2(11.0, 0.0), tip - vec2(2.0, 0.0)], Stroke::new(2.0, colour));
    p.add(Shape::convex_polygon(vec![tip, tip + vec2(-6.0, -5.0), tip + vec2(-6.0, 5.0)], colour, Stroke::NONE));
}

fn stat_labels(one_special: bool) -> Vec<(&'static str, usize)> {
    // (label, index into [HP, Atk, Def, Spe, SpA, SpD]); index 0 is HP.
    if one_special { vec![("HP", 0), ("Atk", 1), ("Def", 2), ("Spe", 3), ("Spc", 4)] } else { vec![("HP", 0), ("Atk", 1), ("Def", 2), ("Spe", 3), ("SpA", 4), ("SpD", 5)] }
}

fn stat(m: &Mon, i: usize) -> u16 {
    if i == 0 { m.max_hp } else { m.stats[i - 1] }
}

/// Red when the enemy outspeeds you, green when you outspeed it, amber on a tie.
fn speed_colour(me: u16, foe: u16) -> Color32 {
    match foe.cmp(&me) {
        std::cmp::Ordering::Greater => theme::BAD,
        std::cmp::Ordering::Less => theme::GOOD,
        std::cmp::Ordering::Equal => theme::WARN,
    }
}

/// A quiet panel inside the card: STP's tile, the frontend panel outline with a faint frame.
fn tile(ui: &Ui, r: Rect) {
    let pts = theme::cut_rect(r, 12.0, 3.0);
    gradient(ui, pts.clone(), theme::alpha(theme::PANEL2, 0.0), move |p| {
        let t = ((p.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
        theme::alpha(theme::mix(theme::PANEL2, theme::PANEL, t), 0.75)
    });
    ui.painter().add(Shape::closed_line(pts, Stroke::new(1.0, Color32::from_white_alpha(16))));
}

/// A stat's colour, as the games' summary screens and the community's charts colour them.
fn stat_colour(stat: &str) -> Color32 {
    match stat {
        "HP" => Color32::from_rgb(0xFF, 0x59, 0x59),
        "Atk" => Color32::from_rgb(0xF5, 0xAC, 0x78),
        "Def" => Color32::from_rgb(0xFA, 0xE0, 0x78),
        "SpA" | "Spc" => Color32::from_rgb(0x9D, 0xB7, 0xF5),
        "SpD" => Color32::from_rgb(0xA7, 0xDB, 0x8D),
        "Spe" => Color32::from_rgb(0xFA, 0x92, 0xB2),
        _ => theme::MUTED,
    }
}

const NATURE_UP: Color32 = Color32::from_rgb(0xB0, 0x14, 0x14);
const NATURE_DOWN: Color32 = Color32::from_rgb(0x12, 0x4C, 0xB8);
const BUILD_SLANT: f32 = 7.0;

fn width_of(ui: &Ui, s: &str, font: &FontId) -> f32 {
    ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), font.clone(), theme::TEXT).size().x)
}

/// How wide [`nature_plate`] draws.
fn nature_plate_w(ui: &Ui, size: f32, nature: &str, effect: &Option<(String, String)>) -> f32 {
    let effect_font = theme::bold(size);
    let effect_w = match effect {
        Some((up, down)) => width_of(ui, &format!("+{up}"), &effect_font) + 12.0 + width_of(ui, &format!("−{down}"), &effect_font),
        None => width_of(ui, "neutral", &reg(size - 1.0)),
    };
    width_of(ui, nature, &theme::bold(size + 1.0)) + 30.0 + effect_w + 26.0
}

/// The nature plate: the nature on a slanted plate in the run colour and, sticking out of it in a
/// lighter shade, the stat it raises in red and the one it lowers in blue. Its left edge at `x`,
/// its top at `top`, `h` high; the rect it takes.
fn nature_plate(ui: &Ui, x: f32, top: f32, h: f32, size: f32, nature: &str, effect: &Option<(String, String)>) -> Rect {
    let p = ui.painter();
    let slant = BUILD_SLANT;
    let name_font = theme::bold(size + 1.0);
    let effect_font = theme::bold(size);
    let main = Rect::from_min_size(pos2(x, top), vec2(width_of(ui, nature, &name_font) + 30.0, h));
    let effect_w = match effect {
        Some((up, down)) => width_of(ui, &format!("+{up}"), &effect_font) + 12.0 + width_of(ui, &format!("−{down}"), &effect_font),
        None => width_of(ui, "neutral", &reg(size - 1.0)),
    };
    // The lighter part carries on from the plate's slanted end: its own slanted start runs along
    // that end, tucked a pixel under it so no gap shows at the seam. (Tucked further, the soft top
    // and bottom edges of the two overlap and show a band of a third shade.)
    let ext = Rect::from_min_max(pos2(main.right() - slant - 1.0, main.top()), pos2(main.right() + effect_w + 26.0, main.bottom()));
    let accent = theme::accent();
    p.add(Shape::convex_polygon(theme::slanted(ext, slant), theme::lighten(accent, 0.6), Stroke::NONE));
    p.add(Shape::convex_polygon(theme::slanted(main, slant), accent, Stroke::NONE));
    let cy = main.center().y;
    p.text(pos2(main.center().x, cy), Align2::CENTER_CENTER, nature, name_font, theme::ink_on(accent));
    let tx = main.right() + 10.0;
    match effect {
        Some((up, down)) => {
            let u = p.text(pos2(tx, cy), Align2::LEFT_CENTER, format!("+{up}"), effect_font.clone(), NATURE_UP);
            p.text(pos2(u.right() + 12.0, cy), Align2::LEFT_CENTER, format!("−{down}"), effect_font, NATURE_DOWN);
        }
        None => {
            p.text(pos2(tx, cy), Align2::LEFT_CENTER, "neutral", reg(size - 1.0), theme::INK);
        }
    }
    Rect::from_min_max(main.min, ext.max)
}

/// One stat's EVs in a cell: the stat on a plate in its colour, the value beside it (dim at 0,
/// amber with an amber outline when it is the stat tested across), the cell filled brighter when
/// maxed.
fn ev_cell(ui: &Ui, rect: Rect, e: &EvStat, label_w: f32, size: f32) {
    let p = ui.painter();
    let slant = BUILD_SLANT;
    let c = stat_colour(&e.stat);
    let fill = if e.maxed { 0.38 } else { 0.14 };
    p.add(Shape::convex_polygon(theme::slanted(rect, slant), theme::alpha(c, fill), Stroke::NONE));
    if e.tested {
        p.add(Shape::closed_line(theme::slanted(rect, slant), Stroke::new(1.5, theme::WARN)));
    }
    let plate = Rect::from_min_size(rect.min, vec2(label_w, rect.height()));
    p.add(Shape::convex_polygon(theme::slanted(plate, slant), c, Stroke::NONE));
    p.text(plate.center(), Align2::CENTER_CENTER, &e.stat, theme::bold(size - 2.0), theme::INK);
    let colour = if e.tested { theme::WARN } else if e.value == "0" { theme::FAINT } else { theme::TEXT };
    p.text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, &e.value, theme::bold(size), colour);
}

/// A move as a slanted chip filling `rect`: tinted with its type, a bar of the type's colour on its left.
fn move_tag(ui: &Ui, rect: Rect, m: &Move, size: f32) {
    let p = ui.painter();
    let slant = BUILD_SLANT;
    let c = m.colour();
    faded(ui, theme::slanted(rect, slant), rect, c, 0.3, 1.0, 0.45);
    p.add(Shape::closed_line(theme::slanted(rect, slant), Stroke::new(1.0, theme::alpha(c, 0.4))));
    p.add(Shape::convex_polygon(theme::slanted(Rect::from_min_size(rect.min, vec2(12.0, rect.height())), slant), c, Stroke::NONE));
    p.text(pos2(rect.left() + 18.0, rect.center().y), Align2::LEFT_CENTER, name(&m.name), theme::bold(size), theme::TEXT);
}

/// A move chip's width at `size`.
fn move_tag_w(ui: &Ui, m: &Move, size: f32) -> f32 {
    width_of(ui, &name(&m.name), &theme::bold(size)) + 30.0
}

/// The panel over a levels or EVs chart that says how your Pokémon is built. On the left: its
/// nature (see [`nature_plate`]), its held item, and its moves two by two. On the right: its EVs
/// in a table, two stats a row (HP and Speed, Attack and Sp. Atk, Defense and Sp. Def), each in
/// its stat's colour (see [`ev_cell`]). The y under it.
fn build_strip(ui: &Ui, r: Rect, b: &Build) -> f32 {
    let p = ui.painter().clone();
    let row_h = 26.0;
    let gap = 7.0;
    let row_y = |k: usize| r.top() + k as f32 * (row_h + gap);
    let caption_font = theme::bold(11.0);
    let caption_w = ["NATURE", "ITEM", "MOVES"].iter().map(|s| width_of(ui, s, &caption_font)).fold(0.0, f32::max);
    let caption = |k: usize, s: &str| {
        p.text(pos2(r.left() + 2.0, row_y(k) + row_h / 2.0), Align2::LEFT_CENTER, s, caption_font.clone(), theme::FAINT);
    };
    let x0 = r.left() + 2.0 + caption_w + 12.0;
    let mut rows = 0;
    let mut left_right = x0;
    if !b.nature.is_empty() {
        caption(rows, "NATURE");
        left_right = left_right.max(nature_plate(ui, x0, row_y(rows), row_h, 14.0, &b.nature, &b.nature_effect).right());
        rows += 1;
    }
    caption(rows, "ITEM");
    let cy = row_y(rows) + row_h / 2.0;
    let item = if b.item.is_empty() { p.text(pos2(x0, cy), Align2::LEFT_CENTER, "none", reg(14.0), theme::MUTED) } else { p.text(pos2(x0, cy), Align2::LEFT_CENTER, name(&b.item), theme::bold(15.0), theme::TEXT) };
    left_right = left_right.max(item.right());
    rows += 1;
    // Moves, two by two, every chip as wide as the widest.
    if !b.moves.is_empty() {
        caption(rows, "MOVES");
        let chip_w = b.moves.iter().map(|m| move_tag_w(ui, m, 14.0)).fold(0.0, f32::max);
        for (k, m) in b.moves.iter().enumerate() {
            let rect = Rect::from_min_size(pos2(x0 + (k % 2) as f32 * (chip_w + 8.0), row_y(rows + k / 2)), vec2(chip_w, row_h));
            move_tag(ui, rect, m, 14.0);
            left_right = left_right.max(rect.right());
        }
        rows += b.moves.len().div_ceil(2);
    }
    // EVs: a caption row, then the table.
    let ex = left_right + 56.0;
    let total: u32 = b.evs.iter().filter(|e| !e.tested).filter_map(|e| e.value.parse::<u32>().ok()).sum();
    let head = p.text(pos2(ex, row_y(0) + row_h / 2.0), Align2::LEFT_CENTER, b.ev_unit.to_uppercase(), caption_font.clone(), theme::FAINT);
    if b.ev_unit == "EVs" && b.evs.iter().all(|e| !e.tested) {
        p.text(pos2(head.right() + 10.0, row_y(0) + row_h / 2.0), Align2::LEFT_CENTER, format!("{total} total"), reg(12.0), theme::MUTED);
    }
    let value_font = theme::bold(15.0);
    let label_w = ev_label_w(ui, 13.0);
    let value_w = b.evs.iter().map(|e| width_of(ui, &e.value, &value_font)).fold(width_of(ui, "0–252", &value_font), f32::max);
    let cell_w = label_w + value_w + 26.0;
    for (k, e) in b.evs.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(ex + (k % 2) as f32 * (cell_w + 10.0), row_y(1 + k / 2)), vec2(cell_w, row_h));
        ev_cell(ui, rect, e, label_w, 15.0);
    }
    let ev_rows = 1 + b.evs.len().div_ceil(2);
    row_y(rows.max(ev_rows)) - gap
}

/// The width of an EV cell's stat plate, at a label size.
fn ev_label_w(ui: &Ui, size: f32) -> f32 {
    ["HP", "Atk", "Def", "SpA", "SpD", "Spe", "Spc"].iter().map(|s| width_of(ui, s, &theme::bold(size))).fold(0.0, f32::max) + 26.0
}

/// The font size of a [`build_line`] `h` high.
fn build_line_size(h: f32) -> f32 {
    (h * 0.55).round().clamp(11.0, 14.0)
}

/// How far into a [`build_line`] its EVs start: past the nature plate and the held item.
fn build_line_evs_x(ui: &Ui, h: f32, b: &Build) -> f32 {
    let size = build_line_size(h);
    let nature = if b.nature.is_empty() { 0.0 } else { nature_plate_w(ui, size, &b.nature, &b.nature_effect) + 22.0 };
    let item = if b.item.is_empty() { width_of(ui, "none", &reg(size)) } else { width_of(ui, &name(&b.item), &theme::bold(size + 1.0)) };
    nature + width_of(ui, "ITEM", &theme::bold(size - 3.0)) + 8.0 + item + 22.0
}

/// How your Pokémon is built, on one line `h` high from `x`: the nature plate, the held item, the
/// EVs of each stat that has any (and the stat tested across) in their colours, in stat order,
/// starting at `evs_at` if it is further along (to line them up over several lines), then the
/// moves if `moves` and they fit before `right`. The x where it ends, and whether the moves were
/// drawn.
fn build_line(ui: &Ui, x: f32, top: f32, right: f32, h: f32, b: &Build, moves: bool, evs_at: Option<f32>) -> (f32, bool) {
    let p = ui.painter().clone();
    let size = build_line_size(h);
    let cy = top + h / 2.0;
    let caption_font = theme::bold(size - 3.0);
    let caption = |x: f32, s: &str| p.text(pos2(x, cy), Align2::LEFT_CENTER, s.to_uppercase(), caption_font.clone(), theme::MUTED).right() + 8.0;
    let mut x = x;
    if !b.nature.is_empty() {
        x = nature_plate(ui, x, top, h, size, &b.nature, &b.nature_effect).right() + 22.0;
    }
    x = caption(x, "Item");
    x = if b.item.is_empty() { p.text(pos2(x, cy), Align2::LEFT_CENTER, "none", reg(size), theme::MUTED).right() } else { p.text(pos2(x, cy), Align2::LEFT_CENTER, name(&b.item), theme::bold(size + 1.0), theme::TEXT).right() } + 22.0;
    x = x.max(evs_at.unwrap_or(0.0));
    x = caption(x, &b.ev_unit);
    const ORDER: [&str; 7] = ["HP", "Atk", "Def", "SpA", "Spc", "SpD", "Spe"];
    let mut shown: Vec<&EvStat> = b.evs.iter().filter(|e| e.tested || e.value != "0").collect();
    shown.sort_by_key(|e| ORDER.iter().position(|o| *o == e.stat).unwrap_or(9));
    if shown.is_empty() {
        x = p.text(pos2(x, cy), Align2::LEFT_CENTER, "none", reg(size), theme::MUTED).right() + 6.0;
    }
    let label_w = ev_label_w(ui, size - 2.0) - 8.0;
    for e in shown {
        let w = label_w + width_of(ui, &e.value, &theme::bold(size)) + 22.0;
        ev_cell(ui, Rect::from_min_size(pos2(x, top), vec2(w, h)), e, label_w, size);
        x += w + 6.0;
    }
    let mut drew = false;
    if moves && !b.moves.is_empty() {
        let mx = x + 16.0;
        let cap_w = width_of(ui, "MOVES", &caption_font) + 8.0;
        let need = cap_w + b.moves.iter().map(|m| move_tag_w(ui, m, size) + 6.0).sum::<f32>();
        if mx + need <= right {
            let mut at = caption(mx, "Moves");
            for m in &b.moves {
                let w = move_tag_w(ui, m, size);
                move_tag(ui, Rect::from_min_size(pos2(at, top), vec2(w, h)), m, size);
                at += w + 6.0;
            }
            x = at;
            drew = true;
        }
    }
    (x, drew)
}

/// A [`build_line`]'s height over a graphic, and the room under it.
const BUILD_LINE_H: f32 = 24.0;
const BUILD_LINE_GAP: f32 = 16.0;

/// How your Pokémon is built, along the top of a graphic's body (see [`build_line`]); with
/// `moves_line`, the moves go on a second line when they do not fit on the first. The body left
/// under it.
fn build_header(ui: &Ui, room: Rect, b: Option<&Build>, moves_line: bool) -> Rect {
    build_header_gap(ui, room, b, moves_line, BUILD_LINE_GAP)
}

/// [`build_header`] with `gap` under it.
fn build_header_gap(ui: &Ui, room: Rect, b: Option<&Build>, moves_line: bool, gap: f32) -> Rect {
    let Some(b) = b else { return room };
    let (_, drew) = build_line(ui, room.left() + 2.0, room.top(), room.right(), BUILD_LINE_H, b, true, None);
    let mut bottom = room.top() + BUILD_LINE_H;
    if !drew && moves_line && !b.moves.is_empty() {
        let top = bottom + 8.0;
        let size = 13.0;
        let p = ui.painter();
        let mut at = p.text(pos2(room.left() + 2.0, top + BUILD_LINE_H / 2.0), Align2::LEFT_CENTER, "MOVES", theme::bold(size - 3.0), theme::MUTED).right() + 8.0;
        for m in &b.moves {
            let w = move_tag_w(ui, m, size);
            move_tag(ui, Rect::from_min_size(pos2(at, top), vec2(w, BUILD_LINE_H)), m, size);
            at += w + 6.0;
        }
        bottom = top + BUILD_LINE_H;
    }
    Rect::from_min_max(pos2(room.left(), bottom + gap), room.max)
}

// -------------------------------------------------------------------------------------------------
// The graphics

/// The battle before it starts: your Pokémon (stats as bars against the strongest in the battle,
/// its moves) against the trainer's team in send-out order, each enemy's speed against yours.
pub fn setup(ui: &mut Ui, s: &Setup) {
    let faster = s.foes.iter().filter(|f| f.stats[2] > s.me.stats[2]).count();
    let header = Header {
        title: "Battle Setup",
        kicker: joined([&s.battle(), &s.game, &s.badges]),
        headline: Some(("Faster than you".into(), format!("{faster} of {}", s.foes.len()), if faster == 0 { theme::GOOD } else { theme::BAD })),
        hero: None,
        note: "The enemy team in the order it comes out - speed tags: red moves before you, green after".into(),
    };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let a = theme::accent();
        let p = ui.painter().clone();
        // Your Pokémon on the left.
        let left = Rect::from_min_size(room.min, vec2(400.0, room.height()));
        tile(ui, left);
        let pic = Rect::from_min_size(left.min + vec2(14.0, 14.0), vec2(108.0, 108.0));
        p.circle_filled(pic.center(), 50.0, theme::alpha(a, 0.14));
        picture(ui, &s.me.species, pic.shrink(4.0));
        let x = pic.right() + 14.0;
        tracked_at(ui, x, left.top() + 32.0, Align::Min, "Your Pokémon", 11.0, theme::MUTED, 300.0);
        let n = text(ui, x, left.top() + 66.0, Align::Min, name(&s.me.species), theme::bold(30.0), a);
        let mut line = format!("L{}", s.me.level);
        if !s.me.item.is_empty() && s.me.item != "no item" {
            line += &format!(" - {}", name(&s.me.item));
        }
        let l = text(ui, x, n.bottom() + 16.0, Align::Min, line, reg(16.0), theme::TEXT2);
        // Its nature where the game has one, else its HP.
        match s.build.as_ref().filter(|b| !b.nature.is_empty()) {
            Some(b) => {
                nature_plate(ui, x, l.bottom() + 7.0, 22.0, 13.0, &b.nature, &b.nature_effect);
            }
            None => {
                text(ui, x, l.bottom() + 16.0, Align::Min, format!("{}/{} HP", s.me.hp, s.me.max_hp), reg(14.0), theme::MUTED);
            }
        }
        // Stats: each bar against the highest of that stat in the battle; the stat the nature
        // raises labelled in red, the one it lowers in blue; and each stat's EVs in its colour.
        let mut y = pic.bottom() + 14.0;
        let effect = s.build.as_ref().and_then(|b| b.nature_effect.clone());
        let ev_of = |label: &str| {
            let b = s.build.as_ref()?;
            b.evs.iter().find(|e| e.stat == label).or_else(|| match label {
                "SpA" | "SpD" => b.evs.iter().find(|e| e.stat == "Spc"),
                "Spc" => b.evs.iter().find(|e| e.stat == "SpA"),
                _ => None,
            })
        };
        let bar_w = if s.build.is_some() { 196.0 } else { 250.0 };
        if let Some(b) = &s.build {
            text(ui, left.left() + 64.0 + bar_w + 34.0, y - 1.0, Align::Center, b.ev_unit.to_uppercase(), theme::bold(9.0), theme::MUTED);
        }
        for (label, i) in stat_labels(s.one_special) {
            let top = std::iter::once(&s.me).chain(&s.foes).map(|m| stat(m, i)).max().unwrap_or(1).max(1);
            let mine = stat(&s.me, i);
            let cy = y + 9.0;
            let label_colour = match &effect {
                Some((up, _)) if up == label => Color32::from_rgb(0xFF, 0x6B, 0x6B),
                Some((_, down)) if down == label => Color32::from_rgb(0x6B, 0xA8, 0xFF),
                _ => theme::MUTED,
            };
            text(ui, left.left() + 18.0, cy + 4.5, Align::Min, label.to_uppercase(), theme::bold(12.0), label_colour);
            let t = Rect::from_min_size(pos2(left.left() + 64.0, cy - 6.0), vec2(bar_w, 12.0));
            track(ui, t);
            bar(ui, t.left(), t.left() + t.width() * mine as f32 / top as f32, t.top(), t.bottom(), a);
            if let Some(e) = ev_of(label) {
                let colour = if e.value == "0" { theme::FAINT } else { stat_colour(label) };
                text(ui, t.right() + 34.0, cy + 5.0, Align::Center, e.value.as_str(), theme::bold(13.0), colour);
            }
            text(ui, left.right() - 18.0, cy + 6.0, Align::Max, mine.to_string(), theme::bold(18.0), theme::TEXT);
            y += 24.0;
        }
        // Moves, two by two.
        y += 8.0;
        let chip_h = ((left.bottom() - 12.0 - y - 8.0) / 2.0).min(46.0);
        for (k, m) in s.me.moves.iter().enumerate() {
            let at = pos2(left.left() + 16.0 + (k % 2) as f32 * 188.0, y + (k / 2) as f32 * (chip_h + 8.0));
            move_chip(ui, at, m, chip_h, 15.0, None);
        }

        // The enemy team on the right, in send-out order.
        let right = Rect::from_min_max(pos2(left.right() + 20.0, room.top()), room.max);
        let vs = plate_at(ui, pos2(right.left() + 24.0, right.top() + 14.0), "VS", 15.0, theme::TEXT, theme::RAISED, 1.0);
        let t = text(ui, vs.right() + 12.0, vs.center().y + 9.0, Align::Min, s.trainer.as_str(), theme::bold(25.0), theme::TEXT);
        tracked_at(ui, t.right() + 14.0, vs.center().y + 5.0, Align::Min, "in the order they come out", 11.0, theme::MUTED, right.right() - t.right() - 14.0);
        let grid = Rect::from_min_max(pos2(right.left(), right.top() + 36.0), right.max);
        let cols = 2;
        let rows = s.foes.len().div_ceil(cols).max(1);
        let gap = 10.0;
        let cw = (grid.width() - gap) / 2.0;
        let ch = ((grid.height() - gap * (rows as f32 - 1.0)) / rows as f32).min(150.0);
        for (k, f) in s.foes.iter().enumerate() {
            let cell = Rect::from_min_size(grid.min + vec2((k % cols) as f32 * (cw + gap), (k / cols) as f32 * (ch + gap)), vec2(cw, ch));
            tile(ui, cell);
            let num = if f.order_known { (k + 1).to_string() } else { "?".into() };
            plate_at(ui, cell.left_top() + vec2(24.0, 18.0), &num, 14.0, theme::INK, if f.order_known { a } else { theme::MUTED }, 1.0);
            let side = (ch - 40.0).min(80.0);
            picture(ui, &f.species, Rect::from_min_size(cell.left_top() + vec2(12.0, 34.0), vec2(side, side)));
            let x = cell.left() + side + 24.0;
            let n = text(ui, x, cell.top() + 28.0, Align::Min, name(&f.species), theme::bold(20.0), theme::TEXT);
            text(ui, n.right() + 8.0, cell.top() + 28.0, Align::Min, format!("#{}", f.slot), reg(12.0), theme::FAINT);
            let info = text(ui, x, n.bottom() + 15.0, Align::Min, format!("L{} - {} HP", f.level, f.max_hp), reg(14.0), theme::TEXT2);
            let sp = f.stats[2];
            tag_at(ui, pos2(info.right() + 10.0, info.center().y), &format!("Spe {sp}"), 12.5, speed_colour(s.me.stats[2], sp));
            // Its moves, small, two by two.
            let my = info.bottom() + 8.0;
            let mw = (cell.right() - x - 10.0) / 2.0;
            let mh = ((cell.bottom() - 8.0 - my - 4.0) / 2.0).clamp(14.0, 20.0);
            for (j, m) in f.moves.iter().enumerate() {
                let r = Rect::from_min_size(pos2(x + (j % 2) as f32 * mw, my + (j / 2) as f32 * (mh + 4.0)), vec2(mw - 6.0, mh));
                let c = type_colour(&m.kind);
                faded(ui, theme::slanted(r, 4.0), r, c, 0.3, 1.0, 0.45);
                p.add(Shape::convex_polygon(theme::slanted(Rect::from_min_size(r.min, vec2(7.0, r.height())), 4.0), c, Stroke::NONE));
                let g = fit(ui, &name(&m.name), reg(13.0), theme::TEXT, r.width() - 16.0);
                p.galley(pos2(r.left() + 12.0, r.center().y - g.size().y / 2.0), g, theme::TEXT);
            }
        }
    });
}

/// Every Pokémon's stats side by side, as an STP table: yours on top in the run colour, then the
/// enemy team in send-out order, each value bright where it beats yours, dim where it doesn't,
/// and the speed gap as a plate (red: it moves first).
pub fn stat_sheet(ui: &mut Ui, s: &Setup) {
    let header = Header {
        title: "Stat Sheet",
        kicker: joined([&s.battle(), &s.game]),
        headline: Some(("Your speed".into(), s.me.stats[2].to_string(), theme::accent())),
        hero: Some(s.me.species.clone()),
        note: "Enemy stats bright where they beat yours - speed gap: red moves before you, green after".into(),
    };
    page(ui, header, |ui| {
        let room = build_header(ui, ui.max_rect(), s.build.as_ref(), true);
        let stats = stat_labels(s.one_special);
        // Columns: picture, name, level, the stats, the speed gap.
        let name_w = 250.0;
        let col0 = room.left() + 70.0 + name_w;
        let gap_w = 130.0;
        let sw = (room.right() - col0 - 70.0 - gap_w) / stats.len() as f32;
        let x_level = col0 + 35.0;
        let x_stat = |k: usize| col0 + 70.0 + sw * (k as f32 + 0.5);
        let x_gap = room.right() - gap_w / 2.0;
        let head = Rect::from_min_size(room.min, vec2(room.width(), 30.0));
        table_head(ui, head);
        let cap = |x: f32, t: &str, c: Color32| {
            tracked_at(ui, x, head.center().y + 4.5, Align::Center, t, 12.0, c, 200.0);
        };
        cap(room.left() + 70.0 + 46.0, "Pokémon", theme::MUTED);
        cap(x_level, "Lv", theme::MUTED);
        for (k, (label, _)) in stats.iter().enumerate() {
            cap(x_stat(k), label, if *label == "Spe" { theme::accent() } else { theme::MUTED });
        }
        cap(x_gap, "Speed gap", theme::MUTED);
        let n = s.foes.len() + 1;
        let top = head.bottom() + 6.0;
        let rh = ((room.bottom() - top) / n as f32).min(72.0);
        for (r, m) in std::iter::once(&s.me).chain(&s.foes).enumerate() {
            let row = Rect::from_min_size(pos2(room.left(), top + r as f32 * rh), vec2(room.width(), rh - 4.0));
            let me = r == 0;
            if me {
                highlight(ui, row, theme::accent());
            } else if r % 2 == 0 {
                stripe(ui, row);
            }
            let cy = row.center().y;
            let side = (rh - 10.0).min(58.0);
            picture(ui, &m.species, Rect::from_center_size(pos2(row.left() + 42.0, cy), vec2(side, side)));
            let nm = text(ui, row.left() + 82.0, cy + 7.5, Align::Min, name(&m.species), theme::bold(21.0), if me { theme::accent() } else { theme::TEXT });
            let tagline = if me { "you".to_string() } else if m.order_known { format!("{} out", ordinal(r)) } else { "order varies".into() };
            text(ui, nm.right() + 10.0, cy + 7.5, Align::Min, tagline, reg(13.0), theme::FAINT);
            text(ui, x_level, cy + 7.0, Align::Center, m.level.to_string(), theme::bold(20.0), theme::TEXT2);
            for (k, (label, i)) in stats.iter().enumerate() {
                let v = stat(m, *i);
                let mine = stat(&s.me, *i);
                let colour = if me {
                    theme::TEXT
                } else if *label == "Spe" {
                    speed_colour(stat(&s.me, 3), v)
                } else if v > mine {
                    theme::TEXT
                } else {
                    theme::FAINT
                };
                text(ui, x_stat(k), cy + 7.5, Align::Center, v.to_string(), theme::bold(21.0), colour);
            }
            if !me {
                let d = m.stats[2] as i32 - s.me.stats[2] as i32;
                let c = speed_colour(s.me.stats[2], m.stats[2]);
                let label = if d == 0 { "tie".to_string() } else { format!("{d:+}") };
                plate_at(ui, pos2(x_gap, cy), &label, 17.0, c, c, 0.3);
            }
        }
    });
}

fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// The plan's "Every turn" strip, when it has one.
const PLAN_STRIP_H: f32 = 46.0;
/// The tallest a plan's lane gets, and the gap between lanes.
const LANE_H: f32 = 108.0;
const LANE_GAP: f32 = 8.0;

/// The plan graphic's size: as tall as its lanes need (one per enemy), up to the full 1080.
pub fn plan_size(plan: &Plan) -> egui::Vec2 {
    let n = plan.lanes.len().max(1) as f32;
    let strip = if plan.every.is_empty() && plan.lose.is_empty() && plan.learn.is_empty() { 0.0 } else { PLAN_STRIP_H };
    let build = if plan.setup.build.is_some() { BUILD_LINE_H + 8.0 } else { 0.0 };
    let h = 2.0 * MARGIN.y + BODY_TOP + BODY_BOTTOM + strip + build + n * LANE_H + (n - 1.0) * LANE_GAP;
    vec2(SIZE.x, snap(h.min(SIZE.y)))
}

/// The strategy as what will happen: a lane for each enemy in send-out order, its moves as a
/// flow of chips from left to right, and what can break into them on the right; rules that hold
/// whichever enemy is out along the top.
pub fn plan(ui: &mut Ui, plan: &Plan) {
    let s = &plan.setup;
    let header = Header {
        title: "Battle Plan",
        kicker: s.battle(),
        headline: Some(("Your Pokémon".into(), name(&s.me.species), theme::accent())),
        hero: Some(s.me.species.clone()),
        note: "What happens against each enemy, in the order they come out - on the right, what breaks in".into(),
    };
    page(ui, header, |ui| {
        // With a build line too, a long plan keeps its lanes tall: less room under the line and
        // between lanes.
        let built = plan.setup.build.is_some();
        let room = build_header_gap(ui, ui.max_rect(), plan.setup.build.as_ref(), false, if built { 8.0 } else { BUILD_LINE_GAP });
        let p = ui.painter().clone();
        let a = theme::accent();
        let mut top = room.top();
        // Every turn: the whole battle's rules, the reset conditions, the level-up answers.
        let globals: Vec<(String, Option<&Move>, Color32)> = plan
            .every
            .iter()
            .map(|r| (format!("If {}", r.when), Some(&r.then), a))
            .chain(plan.lose.iter().map(|l| (format!("Reset if {l}"), None, theme::BAD)))
            .chain(plan.learn.iter().map(|l| (format!("Level-up: {l}"), None, theme::WARN)))
            .collect();
        if !globals.is_empty() {
            let label = tracked_at(ui, room.left(), top + 22.0, Align::Min, "Every turn", 12.0, theme::MUTED, 200.0);
            let mut x = label.right() + 16.0;
            for (txt, mv, colour) in globals {
                let t = fit(ui, &txt, theme::bold(15.0), colour, 420.0);
                let mut w = t.size().x + 24.0;
                let chip_w = mv.map(|m| ui.fonts_mut(|f| f.layout_no_wrap(name(&m.name), theme::bold(14.0), theme::TEXT).size().x) + 44.0).unwrap_or(0.0);
                w += chip_w;
                if x + w > room.right() {
                    break;
                }
                let r = Rect::from_min_size(pos2(x, top), vec2(w, 34.0));
                faded(ui, theme::slanted(r, 7.0), r, colour, 0.22, 1.0, 0.45);
                p.add(Shape::closed_line(theme::slanted(r, 7.0), Stroke::new(1.0, theme::alpha(colour, 0.45))));
                p.galley(pos2(r.left() + 12.0, r.center().y - t.size().y / 2.0), t.clone(), colour);
                if let Some(m) = mv {
                    let at = pos2(r.left() + 12.0 + t.size().x + 8.0, r.top() + 4.0);
                    arrow(ui, at + vec2(14.0, 13.0), colour);
                    move_chip(ui, at + vec2(20.0, 0.0), m, 26.0, 14.0, Some(""));
                }
                x = r.right() + 10.0;
            }
            top += if built { PLAN_STRIP_H - 6.0 } else { PLAN_STRIP_H };
        }
        // One lane per enemy.
        let n = plan.lanes.len().max(1);
        let gap = if built && n >= 5 { 4.0 } else { LANE_GAP };
        let lh = ((room.bottom() - top - gap * (n as f32 - 1.0)) / n as f32).min(LANE_H);
        let flow_right = room.left() + room.width() * 0.64;
        for (k, lane) in plan.lanes.iter().enumerate() {
            let r = Rect::from_min_size(pos2(room.left(), top + k as f32 * (lh + gap)), vec2(room.width(), lh));
            tile(ui, r);
            // The enemy.
            let num = if lane.foe.order_known { (k + 1).to_string() } else { "?".into() };
            plate_at(ui, pos2(r.left() + 24.0, r.center().y), &num, 15.0, theme::INK, if lane.foe.order_known { a } else { theme::MUTED }, 1.0);
            let side = (lh - 16.0).min(68.0);
            picture(ui, &lane.foe.species, Rect::from_center_size(pos2(r.left() + 56.0 + side / 2.0, r.center().y), vec2(side, side)));
            let nx = r.left() + 68.0 + side;
            let nm = text(ui, nx, r.center().y - 4.0, Align::Min, name(&lane.foe.species), theme::bold(19.0), theme::TEXT);
            let mut sub = format!("L{}", lane.foe.level);
            if lane.from_default {
                sub += " - default plan";
            }
            text(ui, nx, nm.bottom() + 14.0, Align::Min, sub, reg(13.0), theme::MUTED);
            // The moves, left to right, joined by arrows; each step's length under it.
            let mut x = r.left() + 250.0;
            let chip_h = 34.0;
            let cy = r.center().y - 8.0;
            let steps: Vec<Step> = if lane.steps.is_empty() { vec![Step { moves: vec![Move::named("best")], lasts: "until KO".into() }] } else { lane.steps.clone() };
            for (si, step) in steps.iter().enumerate() {
                let start = x;
                let mut room_left = true;
                for (mi, m) in step.moves.iter().enumerate() {
                    let est = ui.fonts_mut(|f| f.layout_no_wrap(name(&m.name), theme::bold(15.0), theme::TEXT).size().x) + 40.0;
                    if x + est > flow_right - 30.0 {
                        room_left = false;
                        break;
                    }
                    if mi > 0 {
                        p.text(pos2(x + 2.0, cy), Align2::LEFT_CENTER, "/", theme::bold(18.0), theme::MUTED);
                        x += 14.0;
                    }
                    let c = move_chip(ui, pos2(x, cy - chip_h / 2.0), m, chip_h, 15.0, Some(""));
                    x = c.right() + 4.0;
                }
                if !room_left {
                    p.text(pos2(x + 4.0, cy), Align2::LEFT_CENTER, format!("+{} more", steps.len() - si), theme::bold(14.0), theme::MUTED);
                    break;
                }
                let lasts = if step.lasts.is_empty() && si + 1 == steps.len() { "until KO".to_string() } else { step.lasts.clone() };
                let lasts = if step.moves.len() > 1 && !lasts.is_empty() { format!("in turn - {lasts}") } else if step.moves.len() > 1 { "in turn".into() } else { lasts };
                if !lasts.is_empty() {
                    // The step is as wide as its label, so the next one starts after it.
                    let mut job = tracked(&lasts, 10.5, a);
                    job.wrap = egui::text::TextWrapping::truncate_at_width((flow_right - start - 10.0).max(10.0));
                    let g = ui.fonts_mut(|f| f.layout_job(job));
                    x = x.max(start + 4.0 + g.size().x + 6.0);
                    p.galley(pos2(start + 4.0, cy + chip_h / 2.0 + 5.0), g, a);
                }
                if si + 1 < steps.len() {
                    // A chevron to the next step.
                    let c = pos2(x + 9.0, cy);
                    p.add(Shape::convex_polygon(vec![c + vec2(-5.0, -8.0), c + vec2(1.0, -8.0), c + vec2(7.0, 0.0), c + vec2(1.0, 8.0), c + vec2(-5.0, 8.0), c + vec2(1.0, 0.0)], theme::alpha(a, 0.8), Stroke::NONE));
                    x += 22.0;
                }
            }
            // What breaks in: the rules, the reset conditions, the fallback.
            let rx = flow_right + 10.0;
            p.line_segment([pos2(flow_right, r.top() + 10.0), pos2(flow_right, r.bottom() - 10.0)], Stroke::new(1.0, Color32::from_white_alpha(20)));
            let mut lines: Vec<(String, Option<&Move>, Color32)> = lane.rules.iter().map(|ru| (format!("If {}", ru.when), Some(&ru.then), theme::TEXT2)).collect();
            lines.extend(lane.lose.iter().map(|l| (format!("Reset if {l}"), None, theme::BAD)));
            if let Some(f) = &lane.fallback {
                lines.push(("Out of PP".into(), Some(f), theme::MUTED));
            }
            if lines.is_empty() {
                p.text(pos2(rx + 4.0, r.center().y), Align2::LEFT_CENTER, "no interruptions", reg(13.0), theme::FAINT);
            }
            let line_h = if lh < 70.0 { 21.0 } else { 24.0 };
            let fits = ((lh - 6.0) / line_h).floor().max(1.0) as usize;
            let shown = if lines.len() > fits { fits - 1 } else { lines.len() };
            let y0 = r.center().y - (shown.min(lines.len()) + usize::from(lines.len() > shown)) as f32 * line_h / 2.0;
            for (li, (txt, mv, colour)) in lines.iter().take(shown).enumerate() {
                let y = y0 + li as f32 * line_h + line_h / 2.0;
                let chip_w = mv.map(|m| ui.fonts_mut(|f| f.layout_no_wrap(name(&m.name), theme::bold(13.0), theme::TEXT).size().x) + 34.0).unwrap_or(0.0);
                let t = fit(ui, txt, reg(14.0), *colour, r.right() - rx - chip_w - 30.0);
                p.galley(pos2(rx + 4.0, y - t.size().y / 2.0), t.clone(), *colour);
                if let Some(m) = mv {
                    let ax = rx + 4.0 + t.size().x + 6.0;
                    arrow(ui, pos2(ax + 12.0, y), theme::MUTED);
                    move_chip(ui, pos2(ax + 18.0, y - (line_h - 4.0) / 2.0), m, line_h - 4.0, 13.0, Some(""));
                }
            }
            if lines.len() > shown {
                let y = y0 + shown as f32 * line_h + line_h / 2.0;
                p.text(pos2(rx + 4.0, y), Align2::LEFT_CENTER, format!("+{} more", lines.len() - shown), theme::bold(13.0), theme::MUTED);
            }
        }
    });
}

/// Rows of a count each, as STP's split ranking: a place plate (gold, silver, bronze for the top
/// three, when `medals`), the Pokémon's picture when the label names one ("#2 Alakazam"), the
/// label, a bar against the biggest, the count.
fn count_rows(ui: &Ui, r: Rect, rows: &[(String, u64)], colour: Color32, medals: bool, row_h: f32) {
    let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
    let font = reg(15.0);
    let widest = rows.iter().map(|(l, _)| ui.fonts_mut(|f| f.layout_no_wrap(l.clone(), font.clone(), theme::TEXT).size().x)).fold(0.0, f32::max);
    for (i, (label, n)) in rows.iter().enumerate() {
        let row = Rect::from_min_size(pos2(r.left(), r.top() + i as f32 * row_h), vec2(r.width(), row_h - 3.0));
        if row.bottom() > r.bottom() + 1.0 {
            break;
        }
        if i % 2 == 1 {
            stripe(ui, row);
        }
        let cy = row.center().y;
        let mut x = row.left() + 6.0;
        if medals {
            let (fg, bg) = medal(i);
            plate_at(ui, pos2(x + 15.0, cy), &(i + 1).to_string(), 13.0, fg, bg, 1.0);
            x += 38.0;
            // "#3 Snorlax": the slot apart, the species for its picture.
            let (slot, species) = match label.split_once(' ') {
                Some((s, rest)) if s.starts_with('#') => (Some(s), rest),
                _ => (None, label.as_str()),
            };
            let side = (row_h - 6.0).min(34.0);
            picture(ui, species, Rect::from_center_size(pos2(x + side / 2.0, cy), vec2(side, side)));
            x += side + 8.0;
            if let Some(s) = slot {
                let g = text(ui, x, cy + 5.0, Align::Min, s, reg(11.0), theme::FAINT);
                x = g.right() + 5.0;
            }
            let g = fit(ui, species, theme::bold(16.0), theme::TEXT, r.width() * 0.32);
            put(ui, x, cy + 6.0, Align::Min, g, 0.0);
            x = row.left() + 38.0 + side + 8.0 + r.width() * 0.32 + 30.0;
        } else {
            let label_w = (widest + 14.0).min(r.width() * 0.45);
            let g = fit(ui, label, font.clone(), theme::TEXT2, label_w - 10.0);
            put(ui, x, cy + 5.0, Align::Min, g, 0.0);
            x += label_w;
        }
        let t = Rect::from_min_max(pos2(x, cy - 6.0), pos2(row.right() - 52.0, cy + 6.0));
        track(ui, t);
        bar(ui, t.left(), t.left() + t.width() * *n as f32 / max as f32, t.top(), t.bottom(), colour);
        text(ui, row.right() - 6.0, cy + 6.5, Align::Max, crate::library::group(*n), theme::bold(18.0), theme::TEXT);
    }
}

/// A run: the win rate as the headline; wins, losses and the interval; who beats you; how; and
/// the HP left after wins.
pub fn results(ui: &mut Ui, r: &Results) {
    let header = Header {
        title: "Results",
        kicker: r.battle.clone(),
        headline: Some(("Win rate".into(), pct(r.win_rate), theme::accent())),
        hero: Some(r.species.clone()).filter(|s| !s.is_empty()),
        note: joined([&r.settings, "the interval is 95%"]),
    };
    page(ui, header, |ui| {
        let room = build_header(ui, ui.max_rect(), r.build.as_ref(), false);
        let half = (room.width() - 40.0) / 2.0;
        let left = Rect::from_min_size(room.min, vec2(half, 200.0));
        // Wins, losses, stalled as tiles.
        let tw = (left.width() - 20.0) / 3.0;
        for (k, (label, value, colour)) in [("Wins", r.wins, theme::GOOD), ("Losses", r.losses, theme::BAD), ("Stalled", r.stalled, if r.stalled > 0 { theme::WARN } else { theme::TEXT })].into_iter().enumerate() {
            let t = Rect::from_min_size(left.min + vec2(k as f32 * (tw + 10.0), 0.0), vec2(tw, 84.0));
            tile(ui, t);
            rule(ui, t.left() + 16.0, t.right() - 16.0, t.top() + 34.0);
            tracked_at(ui, t.left() + 16.0, t.top() + 25.0, Align::Min, label, 12.0, theme::MUTED, tw - 30.0);
            text(ui, t.left() + 16.0, t.top() + 72.0, Align::Min, crate::library::group(value), theme::bold(34.0), colour);
        }
        // The interval on a 0-100 axis, as the win rate chart draws it: grid, even odds, whisker.
        let y = left.top() + 112.0;
        tracked_at(ui, left.left(), y, Align::Min, &format!("95% interval - {} decided battles", crate::library::group(r.decided)), 12.0, theme::MUTED, left.width());
        let axis = Rect::from_min_max(pos2(left.left() + 4.0, y + 14.0), pos2(left.right() - 24.0, y + 44.0));
        let x = |v: f64| axis.left() + axis.width() * v as f32;
        for q in 0..=5 {
            let v = q as f64 / 5.0;
            ui.painter().line_segment([pos2(x(v), axis.top()), pos2(x(v), axis.bottom())], Stroke::new(pt(0.9), Color32::from_white_alpha((GRID * 255.0) as u8)));
            text(ui, x(v), axis.bottom() + 15.0, Align::Center, format!("{}%", q * 20), reg(pt(10.0)), theme::MUTED);
        }
        dashed(ui, pos2(x(0.5), axis.top()), pos2(x(0.5), axis.bottom()));
        let bt = axis.center().y - 7.0;
        bar(ui, axis.left(), x(r.win_rate), bt, bt + 14.0, theme::accent());
        whisker(ui, pos2(x(r.ci_low), axis.center().y), pos2(x(r.ci_high), axis.center().y), 12.0);
        let py = axis.bottom() + 42.0;
        let mut px = left.left();
        let ci = plate_at(ui, pos2(px + 62.0, py), &format!("{:.1} – {:.1}%", r.ci_low * 100.0, r.ci_high * 100.0), 16.0, theme::TEXT, Color32::WHITE, 0.12);
        px = ci.right() + 10.0;
        if let Some((before, real)) = r.before {
            let d = (r.win_rate - before) * 100.0;
            let c = match (real, d > 0.0) {
                (false, _) => theme::MUTED,
                (true, true) => theme::GOOD,
                (true, false) => theme::BAD,
            };
            let pl = plate_at(ui, pos2(px + 52.0, py), &format!("{d:+.1} pts"), 16.0, c, c, 0.3);
            text(ui, pl.right() + 8.0, py + 5.0, Align::Min, format!("vs {:.1}% last run{}", before * 100.0, if real { "" } else { " (within chance)" }), reg(14.0), theme::MUTED);
        }
        // Who beats you, on the right.
        let right = Rect::from_min_max(pos2(room.left() + half + 40.0, room.top()), pos2(room.right(), room.top() + 200.0));
        let under = section(ui, right.left(), right.right(), right.top(), "Who beats you", &format!("{} losses", crate::library::group(r.losses)));
        let foes: Vec<_> = r.by_foe.iter().take(5).cloned().collect();
        if foes.is_empty() {
            text(ui, right.left(), under + 30.0, Align::Min, "no losses", reg(15.0), theme::FAINT);
        }
        count_rows(ui, Rect::from_min_max(pos2(right.left(), under + 6.0), right.max), &foes, theme::BAD, true, ((right.bottom() - under - 6.0) / 5.0).min(36.0));
        // How, and the HP left, along the bottom.
        let bottom = Rect::from_min_max(pos2(room.left(), room.top() + 222.0), room.max);
        let cause = Rect::from_min_size(bottom.min, vec2(half, bottom.height()));
        let under = section(ui, cause.left(), cause.right(), cause.top(), "Losses by cause", "");
        let causes: Vec<_> = r.by_cause.iter().take(5).cloned().collect();
        if causes.is_empty() {
            text(ui, cause.left(), under + 30.0, Align::Min, "none", reg(15.0), theme::FAINT);
        }
        count_rows(ui, Rect::from_min_max(pos2(cause.left(), under + 6.0), cause.max), &causes, theme::BAD, false, ((cause.bottom() - under - 6.0) / 5.0).min(34.0));
        let hp = Rect::from_min_max(pos2(bottom.left() + half + 40.0, bottom.top()), bottom.max);
        let under = section(ui, hp.left(), hp.right(), hp.top(), "HP left after wins", r.length.as_deref().unwrap_or(""));
        histogram(ui, Rect::from_min_max(pos2(hp.left(), under + 22.0), hp.max), &r.hp_left, theme::GOOD);
    });
}

/// Columns of a count each, as STP's bar chart: the count over each, the bucket's start under it.
fn histogram(ui: &Ui, r: Rect, buckets: &[(String, u64)], colour: Color32) {
    if buckets.is_empty() {
        return;
    }
    let max = buckets.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let plot = Rect::from_min_max(pos2(r.left(), r.top() + 4.0), pos2(r.right(), r.bottom() - 24.0));
    let n = buckets.len() as f32;
    let slot = plot.width() / n;
    let w = slot * 0.72;
    for q in 1..=3 {
        let y = plot.bottom() - plot.height() * q as f32 / 4.0;
        ui.painter().line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], Stroke::new(pt(0.9), Color32::from_white_alpha((GRID * 255.0) as u8)));
    }
    for (i, (label, v)) in buckets.iter().enumerate() {
        let cx = plot.left() + slot * (i as f32 + 0.5);
        let top = plot.bottom() - plot.height() * *v as f32 / max as f32;
        column(ui, cx - w / 2.0, cx + w / 2.0, top, plot.bottom(), colour);
        if *v > 0 {
            ui.painter().text(pos2(cx, top - 4.0), Align2::CENTER_BOTTOM, crate::library::group(*v), theme::bold(13.0), theme::TEXT);
        }
        let start = label.split(['–', '-']).next().unwrap_or(label).trim_end_matches('%');
        text(ui, cx, plot.bottom() + 18.0, Align::Center, format!("{start}%"), reg(pt(10.0)), theme::MUTED);
    }
    ui.painter().line_segment([pos2(plot.left(), plot.bottom()), pos2(plot.right(), plot.bottom())], Stroke::new(1.0, Color32::from_white_alpha((0.22 * 255.0) as u8)));
}

/// A variant's row in the ranking at most, and the axis under the rows.
const RANK_ROW_H: f32 = 96.0;
const RANK_AXIS_H: f32 = 36.0;

/// The ranking graphic's size: as tall as its rows need, up to the full 1080.
pub fn ranking_size(c: &Comparison) -> egui::Vec2 {
    let n = c.rows.len().max(1) as f32;
    let build = if c.build.is_some() { BUILD_LINE_H + BUILD_LINE_GAP } else { 0.0 };
    let h = 2.0 * MARGIN.y + BODY_TOP + BODY_BOTTOM + RANK_AXIS_H + build + n * RANK_ROW_H;
    vec2(SIZE.x, snap(h.min(SIZE.y)))
}

/// The top of a win rate axis (0-1): 1, or the next 10% over the highest value (with room for
/// its label).
fn axis_top(full: bool, values: impl Iterator<Item = f64>) -> f64 {
    if full {
        return 1.0;
    }
    let top = values.fold(0.1, f64::max);
    (((top * 1.08) * 10.0).ceil() / 10.0).min(1.0)
}

/// A comparison of the battle's variants: ranked by win rate, gold, silver and bronze for the top
/// three, each a bar on a 0-100% axis with its interval and its gap to the best; the clear
/// winner's bar green, as the win rate chart picks out its best.
pub fn ranking(ui: &mut Ui, c: &Comparison) {
    let mut order: Vec<usize> = (0..c.rows.len()).collect();
    order.sort_by(|&a, &b| c.rows[b].error.is_none().cmp(&c.rows[a].error.is_none()).then(c.rows[b].win_rate.total_cmp(&c.rows[a].win_rate)));
    let top = order.first().map(|&i| &c.rows[i]).filter(|r| r.error.is_none());
    let headline = match (c.winner.and_then(|w| c.rows.get(w)), top) {
        (Some(w), _) => Some((format!("Clear winner - {}", w.name), pct(w.win_rate), theme::GOOD)),
        (None, Some(t)) => Some((format!("Highest - {} - within chance", t.name), pct(t.win_rate), theme::accent())),
        _ => None,
    };
    let header = Header {
        title: "Variant Comparison",
        kicker: c.battle.clone(),
        headline,
        hero: c.species.clone(),
        note: joined([&c.verdict, &c.settings, "lines show the 95% confidence interval"]),
    };
    page(ui, header, |ui| {
        let room = build_header(ui, ui.max_rect(), c.build.as_ref(), false);
        let p = ui.painter().clone();
        let axis_h = RANK_AXIS_H;
        let n = order.len().max(1);
        let rh = ((room.height() - axis_h) / n as f32).min(RANK_ROW_H);
        // Rows built differently (variants with their own changes to your Pokémon) show how
        // under their names, so the names get more room.
        let row_builds = c.rows.iter().any(|r| r.build.is_some());
        let name_w = if row_builds { 660.0 } else { 330.0 };
        // Their EVs lined up, after the widest nature and item.
        let evs_at = c.rows.iter().filter_map(|r| r.build.as_ref()).map(|b| build_line_evs_x(ui, 18.0, b)).fold(0.0, f32::max);
        let note_w = 170.0;
        let track_l = room.left() + 54.0 + name_w;
        let track_r = room.right() - note_w - 76.0;
        // The axis: 0-100%, or zoomed to the next 10% over the highest interval.
        let hi = axis_top(c.full_axis, c.rows.iter().filter(|r| r.error.is_none()).map(|r| r.ci_high.max(r.win_rate)));
        let x = |v: f64| track_l + (track_r - track_l) * (v / hi).min(1.0) as f32;
        let rows_bottom = room.top() + rh * n as f32;
        // The grid every 20% (10% on a short axis), labelled along the foot, and even odds dashed.
        let step = if hi > 0.6 + 1e-9 { 0.2 } else { 0.1 };
        let mut q = 0;
        while q as f64 * step <= hi + 1e-9 {
            let v = q as f64 * step;
            p.line_segment([pos2(x(v), room.top()), pos2(x(v), rows_bottom)], Stroke::new(pt(0.9), Color32::from_white_alpha((GRID * 255.0) as u8)));
            text(ui, x(v), rows_bottom + 18.0, Align::Center, format!("{:.0}%", v * 100.0), reg(pt(12.0)), theme::MUTED);
            q += 1;
        }
        if hi >= 0.5 {
            dashed(ui, pos2(x(0.5), room.top()), pos2(x(0.5), rows_bottom));
        }
        for (k, &i) in order.iter().enumerate() {
            let row = &c.rows[i];
            let r = Rect::from_min_size(pos2(room.left(), room.top() + k as f32 * rh), vec2(room.width(), rh - 6.0));
            let win = c.winner == Some(i);
            if win {
                highlight(ui, r, theme::GOOD);
            } else if k % 2 == 1 {
                stripe(ui, r);
            }
            let (fg, bg) = medal(k);
            plate_at(ui, pos2(r.left() + 26.0, r.center().y), &(k + 1).to_string(), 17.0, fg, bg, 1.0);
            let mut nx = r.left() + 54.0;
            if let Some(s) = &row.species {
                let side = (rh - 18.0).min(46.0);
                picture(ui, s, Rect::from_center_size(pos2(nx + side / 2.0, r.center().y), vec2(side, side)));
                nx += side + 8.0;
            }
            let has_detail = !row.detail.is_empty() || row.error.is_some();
            let base = match (&row.build, has_detail) {
                (Some(_), true) => r.center().y - 16.0,
                (Some(_), false) => r.center().y - 6.0,
                (None, true) => r.center().y - 2.0,
                (None, false) => r.center().y + 7.0,
            };
            let g = fit(ui, &row.name, theme::bold(20.0), theme::TEXT, track_l - nx - 16.0);
            put(ui, nx, base, Align::Min, g, 0.0);
            let mut under = base + 19.0;
            if let Some(b) = &row.build {
                build_line(ui, nx, base + 7.0, track_l - 16.0, 18.0, b, false, Some(nx + evs_at));
                under = base + 7.0 + 18.0 + 16.0;
            }
            if let Some(e) = &row.error {
                put(ui, nx, under, Align::Min, fit(ui, e, reg(13.0), theme::BAD, track_r - nx), 0.0);
                continue;
            }
            if !row.detail.is_empty() {
                put(ui, nx, under, Align::Min, fit(ui, &format!("loses most to {}", row.detail), reg(13.0), theme::MUTED, track_l - nx - 16.0), 0.0);
            }
            let cy = r.center().y;
            let thick = (rh * 0.34).clamp(12.0, 26.0);
            let colour = if win { theme::GOOD } else { theme::accent() };
            bar(ui, x(0.0), x(row.win_rate), cy - thick / 2.0, cy + thick / 2.0, colour);
            whisker(ui, pos2(x(row.ci_low), cy), pos2(x(row.ci_high), cy), thick * 0.62);
            text(ui, x(row.win_rate.max(row.ci_high)) + pt(7.0), cy + 6.0, Align::Min, pct(row.win_rate), theme::bold(pt(12.0)), theme::TEXT);
            let note = row.note.split(',').next().unwrap_or("").trim().to_string();
            let worse = row.note.contains("clearly");
            let nc = if note == "best" { theme::GOOD } else if worse { theme::BAD } else { theme::MUTED };
            if !note.is_empty() {
                let pl = plate_at(ui, pos2(r.right() - note_w / 2.0 - 10.0, cy - 7.0), &note, 16.0, nc, nc, 0.3);
                let sub = row.note.split_once(',').map(|(_, s)| s.trim().to_string()).unwrap_or_else(|| format!("{} battles", crate::library::group(row.battles)));
                p.text(pos2(pl.center().x, pl.bottom() + 3.0), Align2::CENTER_TOP, sub, reg(11.5), theme::FAINT);
            }
        }
    });
}

/// One strategy across levels: modern_graphics.py's `win_rate_chart`, the column chart
/// win_rate_graphic.py makes. A column for each level in the run colour, the best in green (on a
/// tie, the lowest level), each with its 95% interval as a whisker and its win rate over it, a
/// dashed line at even odds, and the best as the headline with your Pokémon beside it.
pub fn levels(ui: &mut Ui, c: &Comparison) {
    // "L65" -> "Lv 65", as the reference labels its levels.
    let labels: Vec<String> = c.rows.iter().map(|r| r.name.strip_prefix('L').filter(|n| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_digit())).map(|n| format!("Lv {n}")).unwrap_or_else(|| r.name.clone())).collect();
    let all_levels = labels.iter().all(|l| l.starts_with("Lv "));
    let axis = Axis { title: "Win Rate by Level", prefix: "Lv ", suffix: "", each: if all_levels { "at each level" } else { "each" }, short: all_levels, by_value: true, fewer: false };
    columns_by(ui, c, labels, &axis);
}

/// Two setups across the same levels: [`levels`]'s chart with a pair of columns at each level, the
/// first setup's in the run colour and the second's in a colour set apart from it, a key naming
/// them, each column's 95% interval as a whisker. With a target, each setup's first level to reach
/// it has its number in green, and the headline is whichever reaches it at the lower level. Both
/// comparisons hold a row for each level, in the same order (rows named "L45").
pub fn levels_versus(ui: &mut Ui, a: &Comparison, a_name: &str, b: &Comparison, b_name: &str) {
    let ok = |r: &Row| r.error.is_none() && r.battles > 0;
    let level = |r: &Row| r.name.strip_prefix('L').unwrap_or(&r.name).to_string();
    let m = a.rows.len().max(b.rows.len()).max(1);
    let colour_a = theme::accent();
    // Set apart from the run colour: blue, or gold when the run colour is blue already.
    let near = |x: Color32, y: Color32| (x.r() as i32 - y.r() as i32).abs() + (x.g() as i32 - y.g() as i32).abs() + (x.b() as i32 - y.b() as i32).abs() < 160;
    let colour_b = if near(colour_a, theme::BLUE) { theme::GOLD } else { theme::BLUE };
    let target = a.target.or(b.target);
    let line = target.unwrap_or(0.5) * 100.0;
    let line_label = format!("{}%", trim_pct(line));
    // Each setup's first level at the target (with one), else its best.
    let first_at = |c: &Comparison| match target {
        Some(t) => c.rows.iter().position(|r| ok(r) && r.win_rate >= t - 1e-9),
        None => None,
    };
    let best_of = |c: &Comparison| c.rows.iter().enumerate().filter(|(_, r)| ok(r)).max_by(|(ia, x), (ib, y)| x.win_rate.total_cmp(&y.win_rate).then(ib.cmp(ia))).map(|(i, _)| i);
    let (fa, fb) = (first_at(a), first_at(b));
    let lv = |c: &Comparison, i: usize| format!("Lv {}", level(&c.rows[i]));
    let headline = match (target, fa, fb) {
        (Some(_), Some(i), Some(j)) if level(&b.rows[j]).parse::<u32>().unwrap_or(0) < level(&a.rows[i]).parse::<u32>().unwrap_or(0) => {
            Some((format!("Target Win Rate: {line_label} - First reached by {b_name}"), lv(b, j), colour_b))
        }
        (Some(_), Some(i), _) => Some((format!("Target Win Rate: {line_label} - First reached by {a_name}"), lv(a, i), colour_a)),
        (Some(_), None, Some(j)) => Some((format!("Target Win Rate: {line_label} - First reached by {b_name}"), lv(b, j), colour_b)),
        _ => {
            // No target, or neither reached it: the best win rate of either.
            let ba = best_of(a).map(|i| (a.rows[i].win_rate, a_name, lv(a, i), colour_a));
            let bb = best_of(b).map(|i| (b.rows[i].win_rate, b_name, lv(b, i), colour_b));
            let best = match (ba, bb) {
                (Some(x), Some(y)) => Some(if y.0 > x.0 { y } else { x }),
                (x, y) => x.or(y),
            };
            best.map(|(rate, who, at, _)| {
                let label = if target.is_some() { format!("Target Win Rate: {line_label} - Not reached, best {who} {}", at.replace("Lv ", "Lv")) } else { format!("Best win rate - {who} {at}") };
                (label, format!("{:.0}%", rate * 100.0), if target.is_some() { theme::BAD } else { theme::GOOD })
            })
        }
    };
    let mut counts: Vec<u64> = a.rows.iter().chain(&b.rows).filter(|r| ok(r)).map(|r| r.battles).collect();
    counts.sort_unstable();
    counts.dedup();
    let each = match counts[..] {
        [] => String::new(),
        [n] => format!("{} battles per setup at each level", crate::library::group(n)),
        [lo, .., hi] => format!("{}–{} battles per setup at each level", crate::library::group(lo), crate::library::group(hi)),
    };
    // The target is in the headline, so the footer leaves it out.
    let note = joined([&each, "both on the same battles", "lines show the 95% confidence interval"]);
    let header = Header { title: "Win Rate by Level", kicker: a.battle.clone(), headline, hero: a.species.clone(), note };
    page(ui, header, |ui| {
        let body = ui.max_rect();
        let p = ui.painter().clone();
        // The key, over the chart: a swatch and the name of each setup.
        let key_font = theme::bold(pt(12.0));
        let key_h = ui.fonts_mut(|f| f.row_height(&key_font));
        let body = if a.build.is_some() || b.build.is_some() {
            // Each setup on a line of its own: its swatch and name, then how it is built.
            let name_w = [a_name, b_name].iter().map(|n| width_of(ui, n, &key_font)).fold(0.0, f32::max);
            let evs_at = [&a.build, &b.build].iter().filter_map(|x| x.as_ref()).map(|bd| build_line_evs_x(ui, BUILD_LINE_H, bd)).fold(0.0, f32::max);
            let mut top = body.top();
            for (name, colour, build) in [(a_name, colour_a, &a.build), (b_name, colour_b, &b.build)] {
                let cy = top + BUILD_LINE_H / 2.0;
                let sw = Rect::from_center_size(pos2(body.left() + pt(4.0) + pt(5.0), cy), vec2(pt(10.0), pt(10.0)));
                p.rect_filled(sw, pt(2.0), colour);
                p.text(pos2(sw.right() + pt(6.0), cy), Align2::LEFT_CENTER, name, key_font.clone(), theme::TEXT);
                if let Some(bd) = build {
                    let x = sw.right() + pt(6.0) + name_w + 22.0;
                    build_line(ui, x, top, body.right(), BUILD_LINE_H, bd, true, Some(x + evs_at));
                }
                top += BUILD_LINE_H + 8.0;
            }
            Rect::from_min_max(pos2(body.left(), top - 8.0 + BUILD_LINE_GAP), body.max)
        } else {
            let mut kx = body.left() + pt(4.0);
            for (name, colour) in [(a_name, colour_a), (b_name, colour_b)] {
                let sw = Rect::from_min_size(pos2(kx, body.top() + (key_h - pt(10.0)) / 2.0), vec2(pt(10.0), pt(10.0)));
                p.rect_filled(sw, pt(2.0), colour);
                let r = p.text(pos2(sw.right() + pt(6.0), body.top() + key_h / 2.0), Align2::LEFT_CENTER, name, key_font.clone(), theme::TEXT);
                kx = r.right() + pt(22.0);
            }
            Rect::from_min_max(pos2(body.left(), body.top() + key_h + pt(10.0)), body.max)
        };
        let top = a.rows.iter().chain(&b.rows).filter(|r| ok(r)).map(|r| r.ci_high.max(r.win_rate) * 100.0).fold(10.0, f64::max).max(line);
        let full = a.full_axis || b.full_axis;
        let hi = if full { 100.0 } else { (((top * 1.08) / 10.0).ceil() * 10.0).min(100.0) };
        let step = if hi > 60.0 { 20 } else { 10 };
        let tick = reg(pt(12.0));
        let tick_w = ui.fonts_mut(|f| f.layout_no_wrap("100%".into(), tick.clone(), theme::MUTED).size().x);
        let tick_h = ui.fonts_mut(|f| f.row_height(&tick));
        let line_w = if hi >= line { ui.fonts_mut(|f| f.layout_no_wrap(line_label.clone(), theme::bold(pt(11.0)), theme::MUTED).size().x) + pt(8.0) } else { 0.0 };
        let lead = pt(3.4);
        let plot = Rect::from_min_max(pos2(body.left() + tick_w + pt(8.0), body.top() + tick_h / 2.0), pos2(body.right() - line_w, body.bottom() - tick_h - pt(8.0) + lead));
        let y = |v: f64| plot.bottom() - plot.height() * (v / hi) as f32;
        let pitch = plot.width() / (m as f32 + 0.2);
        let x = |j: usize| plot.left() + pitch * (j as f32 + 0.6);
        let grid = Stroke::new(pt(0.9), Color32::from_white_alpha((GRID * 255.0) as u8));
        let mut v = 0;
        while v as f64 <= hi + 1e-9 {
            p.line_segment([pos2(plot.left(), y(v as f64)), pos2(plot.right(), y(v as f64))], grid);
            p.text(pos2(plot.left() - pt(8.0), y(v as f64)), Align2::RIGHT_CENTER, format!("{v}%"), tick.clone(), theme::MUTED);
            v += step;
        }
        if hi >= line {
            dashed(ui, pos2(plot.left(), y(line)), pos2(plot.right(), y(line)));
            p.text(pos2(plot.right() + pt(8.0), y(line)), Align2::LEFT_CENTER, line_label.clone(), theme::bold(pt(11.0)), theme::MUTED);
        }
        // A pair of columns at each level, a little apart.
        let width = pitch * 0.36;
        let gap = pitch * 0.04;
        // The win rates over the columns, whole and without the % when they crowd; left off when
        // even that does not fit over a column.
        let fits = |s: &str, size: f32| ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), theme::bold(pt(size)), theme::TEXT).size().x) <= width + gap;
        let ran: Vec<&Row> = a.rows.iter().chain(&b.rows).filter(|r| ok(r)).collect();
        let style = [(0u8, 11.0f32), (0, 10.0), (1, 10.0), (1, 9.0)].into_iter().find(|&(st, sz)| ran.iter().all(|r| fits(&if st == 0 { format!("{:.0}%", r.win_rate * 100.0) } else { format!("{:.0}", r.win_rate * 100.0) }, sz)));
        // Under them, every level while the numbers fit, else every 2nd, 5th or 10th; each
        // setup's first level at the target always.
        let level_font = reg(pt(if m > 14 { 11.0 } else { 12.0 }));
        let names: Vec<String> = (0..m).map(|j| a.rows.get(j).or(b.rows.get(j)).map(|r| if m > 14 { level(r) } else { format!("Lv {}", level(r)) }).unwrap_or_default()).collect();
        let widest = names.iter().map(|n| ui.fonts_mut(|f| f.layout_no_wrap(n.clone(), level_font.clone(), theme::MUTED).size().x)).fold(0.0, f32::max);
        let every = [1usize, 2, 5, 10, 20].into_iter().find(|&k| widest + pt(2.0) <= pitch * k as f32).unwrap_or(50);
        let marked = |j: usize| Some(j) == fa || Some(j) == fb;
        for j in 0..m {
            let cx = x(j);
            let number: usize = names[j].trim_start_matches("Lv ").parse().unwrap_or(j);
            if number % every == 0 || marked(j) {
                let colour = if marked(j) { theme::GOOD } else { theme::MUTED };
                p.text(pos2(cx, plot.bottom() + pt(8.0) - lead), Align2::CENTER_TOP, names[j].clone(), level_font.clone(), colour);
            }
            for (k, (c, colour, first)) in [(a, colour_a, fa), (b, colour_b, fb)].into_iter().enumerate() {
                let Some(row) = c.rows.get(j) else { continue };
                let mid = if k == 0 { cx - gap / 2.0 - width / 2.0 } else { cx + gap / 2.0 + width / 2.0 };
                if !ok(row) {
                    p.text(pos2(mid, plot.bottom() - pt(7.0)), Align2::CENTER_BOTTOM, "–", theme::bold(pt(11.0)), theme::FAINT);
                    continue;
                }
                let rate = row.win_rate * 100.0;
                if rate > 0.0 {
                    column(ui, mid - width / 2.0, mid + width / 2.0, y(rate), plot.bottom(), colour);
                }
                whisker(ui, pos2(mid, y(row.ci_high * 100.0)), pos2(mid, y(row.ci_low * 100.0)), width * 0.5);
                if let Some((st, sz)) = style {
                    let s = if st == 0 { format!("{:.0}%", rate) } else { format!("{:.0}", rate) };
                    let at = y(rate.max(row.ci_high * 100.0)) - pt(5.0);
                    p.text(pos2(mid, at), Align2::CENTER_BOTTOM, s, theme::bold(pt(sz)), if first == Some(j) { theme::GOOD } else { theme::TEXT });
                }
            }
        }
        p.line_segment([pos2(plot.left(), plot.bottom()), pos2(plot.right(), plot.bottom())], Stroke::new(pt(1.0), Color32::from_white_alpha((0.22 * 255.0) as u8)));
    });
}

/// One strategy across one stat's EVs: [`levels`]'s chart, a column for each EV value. Each row's
/// name is its value ("252"); `stat` names the stat ("Atk"), `unit` what is counted ("EVs", "stat
/// exp"). In steps of 4 the values are labelled by value (0, 20, 40, ...); stat experience's are
/// uneven, so every k-th column is.
pub fn evs(ui: &mut Ui, c: &Comparison, stat: &str, unit: &str, even_steps: bool) {
    let labels: Vec<String> = c.rows.iter().map(|r| r.name.clone()).collect();
    let title = format!("Win Rate by {stat} {}", if unit == "EVs" { "EVs".to_string() } else { title_case(unit) });
    let suffix = format!(" {stat} {unit}");
    let axis = Axis { title: &title, prefix: "", suffix: &suffix, each: "at each value", short: true, by_value: even_steps, fewer: false };
    columns_by(ui, c, labels, &axis);
}

/// One strategy across a move's starting PP: [`levels`]'s chart, a column for each PP. Each row's
/// name is its PP ("12"); `mv` names the move ("Harden"). When fewer PP win more (Struggle comes
/// sooner), the column picked out is the most PP that still reaches the target.
pub fn pps(ui: &mut Ui, c: &Comparison, mv: &str) {
    let labels: Vec<String> = c.rows.iter().map(|r| r.name.clone()).collect();
    let title = format!("Win Rate by {mv} PP");
    // The title names the move.
    let axis = Axis { title: &title, prefix: "", suffix: " PP", each: "at each PP", short: true, by_value: true, fewer: true };
    columns_by(ui, c, labels, &axis);
}

/// When the win rate falls along the rows: the last row up to which every one reaches `target`
/// ("5 PP or fewer"). `None` when it does not fall, or all or none of them reach it.
fn reached_up_to(rows: &[Row], target: f64) -> Option<usize> {
    let ok = |r: &&Row| r.error.is_none() && r.battles > 0;
    let (first, last) = (rows.iter().find(ok)?, rows.iter().rfind(ok)?);
    let n = rows.iter().take_while(|r| ok(r) && r.win_rate >= target - 1e-9).count();
    (first.win_rate > last.win_rate && n > 0 && n < rows.len()).then(|| n - 1)
}

/// "stat exp" -> "Stat Exp"
fn title_case(s: &str) -> String {
    s.split(' ').map(|w| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>()).collect::<Vec<_>>().join(" ")
}

/// What a column chart's columns are: levels, a stat's EVs, or a move's PP.
struct Axis<'a> {
    title: &'a str,
    /// On each label, before its number: "Lv ", or nothing.
    prefix: &'a str,
    /// After a label in the headline: " Atk EVs", or nothing.
    suffix: &'a str,
    /// After the battles in the note: "at each level".
    each: &'a str,
    /// The labels are numbers after `prefix` (many columns: just the numbers under them).
    short: bool,
    /// Every k-th label by its number (else by its place).
    by_value: bool,
    /// Fewer can be better: see [`reached_up_to`].
    fewer: bool,
}

fn columns_by(ui: &mut Ui, c: &Comparison, labels: Vec<String>, axis: &Axis) {
    let ok = |r: &Row| r.error.is_none() && r.battles > 0;
    let highest = c.rows.iter().enumerate().filter(|(_, r)| ok(r)).max_by(|(ia, a), (ib, b)| a.win_rate.total_cmp(&b.win_rate).then(ib.cmp(ia))).map(|(i, _)| i);
    // With a target, the first level to reach it is the one picked out (none if none does);
    // without, the highest.
    let up_to = c.target.filter(|_| axis.fewer).and_then(|t| reached_up_to(&c.rows, t));
    let best = match c.target {
        Some(t) => up_to.or_else(|| c.rows.iter().position(|r| ok(r) && r.win_rate >= t - 1e-9)),
        None => highest,
    };
    let or_fewer = if up_to.is_some_and(|i| i > 0) { " or fewer" } else { "" };
    // Where the dashed line goes: the target, else even odds.
    let line = c.target.unwrap_or(0.5) * 100.0;
    let line_label = format!("{}%", trim_pct(line));
    let mut counts: Vec<u64> = c.rows.iter().filter(|r| ok(r)).map(|r| r.battles).collect();
    counts.sort_unstable();
    counts.dedup();
    let each = match counts[..] {
        [] => String::new(),
        [n] => crate::library::group(n),
        [lo, .., hi] => format!("{}–{}", crate::library::group(lo), crate::library::group(hi)),
    };
    let each_note = if each.is_empty() { String::new() } else { format!("{each} battles {}", axis.each) };
    // The target is in the headline, so the footer leaves it out.
    let note = joined([&each_note, "lines show the 95% confidence interval"]);
    let headline = match (c.target, best, highest) {
        (Some(_), Some(i), _) => Some((format!("Target Win Rate: {line_label} - Reached at {}{}{or_fewer}", labels[i].replace("Lv ", "Lv"), axis.suffix), format!("{:.0}%", c.rows[i].win_rate * 100.0), theme::GOOD)),
        (Some(_), None, Some(h)) => Some((format!("Target Win Rate: {line_label} - Not reached, best {}{}", labels[h].replace("Lv ", "Lv"), axis.suffix), format!("{:.0}%", c.rows[h].win_rate * 100.0), theme::BAD)),
        (None, Some(i), _) => Some((format!("Best win rate - {}{}", labels[i], axis.suffix), format!("{:.0}%", c.rows[i].win_rate * 100.0), theme::GOOD)),
        _ => None,
    };
    let header = Header {
        title: axis.title,
        kicker: c.battle.clone(),
        headline,
        hero: c.species.clone(),
        note,
    };
    page(ui, header, |ui| {
        let mut body = ui.max_rect();
        if let Some(b) = &c.build {
            let under = build_strip(ui, body, b);
            body = Rect::from_min_max(pos2(body.left(), under + 18.0), body.max);
        }
        let p = ui.painter().clone();
        let m = c.rows.len().max(1);
        // The axis: to the next 10% over the highest interval (with room for the labels), at
        // most 100%; ticks every 20% (10% when it stops at 60% or under).
        // The target's line always on it. Or 0-100% when asked for, to line graphics up.
        let top = c.rows.iter().filter(|r| ok(r)).map(|r| r.ci_high.max(r.win_rate) * 100.0).fold(10.0, f64::max).max(line);
        let hi = if c.full_axis { 100.0 } else { (((top * 1.08) / 10.0).ceil() * 10.0).min(100.0) };
        let step = if hi > 60.0 { 20 } else { 10 };
        let tick = reg(pt(12.0));
        let tick_w = ui.fonts_mut(|f| f.layout_no_wrap("100%".into(), tick.clone(), theme::MUTED).size().x);
        let tick_h = ui.fonts_mut(|f| f.row_height(&tick));
        let even_w = if hi >= line { ui.fonts_mut(|f| f.layout_no_wrap(line_label.clone(), theme::bold(pt(11.0)), theme::MUTED).size().x) + pt(8.0) } else { 0.0 };
        // egui's line of text has more room over the letters than matplotlib's: `lead` of it.
        let lead = pt(3.4);
        let plot = Rect::from_min_max(pos2(body.left() + tick_w + pt(8.0), body.top() + tick_h / 2.0 - lead / 2.0), pos2(body.right() - even_w, body.bottom() - tick_h - pt(8.0) + lead));
        let y = |v: f64| plot.bottom() - plot.height() * (v / hi) as f32;
        let x = |j: f32| plot.left() + plot.width() * (j + 0.6) / (m as f32 + 0.2);
        let grid = Stroke::new(pt(0.9), Color32::from_white_alpha((GRID * 255.0) as u8));
        let mut v = 0;
        while v as f64 <= hi + 1e-9 {
            p.line_segment([pos2(plot.left(), y(v as f64)), pos2(plot.right(), y(v as f64))], grid);
            p.text(pos2(plot.left() - pt(8.0), y(v as f64)), Align2::RIGHT_CENTER, format!("{v}%"), tick.clone(), theme::MUTED);
            v += step;
        }
        if hi >= line {
            dashed(ui, pos2(plot.left(), y(line)), pos2(plot.right(), y(line)));
            p.text(pos2(plot.right() + pt(8.0), y(line)), Align2::LEFT_CENTER, line_label.clone(), theme::bold(pt(11.0)), theme::MUTED);
        }
        let pitch = plot.width() / (m as f32 + 0.2);
        let width = pitch * 0.56;
        // Many levels: just the numbers under the columns so they stay level (the title says they're levels).
        let short = m > 14 && axis.short;
        let names: Vec<String> = labels.iter().map(|l| if short { l.trim_start_matches(axis.prefix).to_string() } else { l.clone() }).collect();
        // Under the columns, every level while they fit side by side, else every 2nd, 5th or
        // 10th (by level number when they are levels), the best always.
        // (A size smaller first, so every level keeps its number a while longer.)
        let gap = pt(2.0);
        let numbered = |j: usize| if short && axis.by_value { labels[j].trim_start_matches(axis.prefix).parse::<usize>().unwrap_or(j) } else { j };
        // Every k-th fits when each pair of neighbours shown does (only "100" is wide).
        let fits_every = |k: usize, size: f32| {
            let w: Vec<(usize, f32)> = (0..m).filter(|&j| numbered(j) % k == 0).map(|j| (j, ui.fonts_mut(|f| f.layout_no_wrap(names[j].clone(), reg(pt(size)), theme::MUTED).size().x))).collect();
            w.windows(2).all(|p| (p[0].1 + p[1].1) / 2.0 + gap <= (x(p[1].0 as f32) - x(p[0].0 as f32)))
        };
        let level_size = if fits_every(1, 12.0) { 12.0 } else { 11.0 };
        let level_font = reg(pt(level_size));
        let every = [1, 2, 5, 10, 20, 50].into_iter().find(|&k| fits_every(k, level_size)).unwrap_or(100);
        // Over them, the win rates: to a tenth while they all fit, else whole, then a little
        // smaller, then without the % (the axis says what they are). When even those crowd, the
        // ones that matter most go first (the best, where it passes even odds, the ends, then the
        // rest left to right); one that would touch a label already placed goes a line higher (so
        // they zig-zag) if that is clear of the other columns, else it is left off.
        let label_of = |v: f64, style: u8| match style {
            0 => pct(v),
            1 => format!("{:.0}%", v * 100.0),
            _ => format!("{:.0}", v * 100.0),
        };
        let width_at = |s: &str, size: f32| ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), theme::bold(pt(size)), theme::TEXT).size().x);
        let fit_all = |style: u8, size: f32| c.rows.iter().filter(|r| ok(r)).all(|r| width_at(&label_of(r.win_rate, style), size) + gap <= pitch);
        let (style, size) = [(0, 12.0), (1, 12.0), (1, 11.0), (2, 12.0), (2, 11.0), (2, 10.0)].into_iter().find(|&(st, sz)| fit_all(st, sz)).unwrap_or((2, 10.0));
        let value_font = theme::bold(pt(size));
        let value_h = ui.fonts_mut(|f| f.row_height(&value_font));
        let value_w = |s: &str| ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), value_font.clone(), theme::TEXT).size().x);
        let value = |r: &Row| label_of(r.win_rate, style);
        let rate = |j: usize| c.rows[j].win_rate;
        let shown: Vec<usize> = (0..m).filter(|&j| c.rows.get(j).is_some_and(ok)).collect();
        let crossing = shown.iter().copied().find(|&j| rate(j) * 100.0 >= line - 1e-7);
        let mut order: Vec<(u8, usize)> = (0..shown.len())
            .map(|k| {
                let j = shown[k];
                let rank = if Some(j) == best.or(highest) { 0 } else if Some(j) == crossing { 1 } else if k == 0 || k + 1 == shown.len() { 2 } else { 3 };
                (rank, j)
            })
            .collect();
        order.sort();
        let column_top = |j: usize| y((rate(j) * 100.0).max(c.rows[j].ci_high * 100.0));
        let columns: Vec<(usize, Rect)> = shown.iter().map(|&j| (j, Rect::from_min_max(pos2(x(j as f32) - width / 2.0, column_top(j) - pt(2.0)), pos2(x(j as f32) + width / 2.0, plot.bottom())))).collect();
        let mut placed: Vec<Rect> = vec![];
        // Where each label's bottom goes (none: left off).
        let mut labelled: Vec<Option<f32>> = vec![None; m];
        for (_, j) in order {
            let w = value_w(&value(&c.rows[j]));
            for lift in [0.0, value_h * 0.9] {
                let bottom = column_top(j) - pt(7.0) - lift;
                let rect = Rect::from_min_max(pos2(x(j as f32) - w / 2.0, bottom - value_h), pos2(x(j as f32) + w / 2.0, bottom));
                let touches = placed.iter().any(|o| o.expand(gap / 2.0).intersects(rect.expand(gap / 2.0 - 0.01)));
                let covers = columns.iter().any(|&(k, col)| k != j && col.intersects(rect));
                // The best's always goes on (it is placed first); a raised one stays under the rule.
                if Some(j) == best.or(highest) || (!touches && !covers && rect.top() >= plot.top() - value_h * 2.2) {
                    placed.push(rect);
                    labelled[j] = Some(bottom);
                    break;
                }
            }
        }
        for (j, row) in c.rows.iter().enumerate() {
            let cx = x(j as f32);
            // The best's number always, the others only clear of it.
            let level_w = |k: usize| ui.fonts_mut(|f| f.layout_no_wrap(names[k].clone(), level_font.clone(), theme::MUTED).size().x);
            let clear = best.is_none_or(|b| b == j || (x(b as f32) - cx).abs() >= (level_w(b) + level_w(j)) / 2.0 + gap);
            if (numbered(j) % every == 0 && clear) || Some(j) == best {
                let colour = if Some(j) == best && (every > 1 || c.target.is_some()) { theme::GOOD } else { theme::MUTED };
                p.text(pos2(cx, plot.bottom() + pt(8.0) - lead), Align2::CENTER_TOP, names[j].clone(), level_font.clone(), colour);
            }
            if !ok(row) {
                p.text(pos2(cx, plot.bottom() - pt(7.0)), Align2::CENTER_BOTTOM, "–", theme::bold(pt(12.0)), theme::FAINT);
                continue;
            }
            let rate = row.win_rate * 100.0;
            let fill = if Some(j) == best { theme::GOOD } else { theme::accent() };
            if rate > 0.0 {
                column(ui, cx - width / 2.0, cx + width / 2.0, y(rate), plot.bottom(), fill);
            }
            whisker(ui, pos2(cx, y(row.ci_high * 100.0)), pos2(cx, y(row.ci_low * 100.0)), width * 0.44);
            if let Some(bottom) = labelled[j] {
                p.text(pos2(cx, bottom), Align2::CENTER_BOTTOM, value(row), value_font.clone(), theme::TEXT);
            }
        }
        p.line_segment([pos2(plot.left(), plot.bottom()), pos2(plot.right(), plot.bottom())], Stroke::new(pt(1.0), Color32::from_white_alpha((0.22 * 255.0) as u8)));
    });
}

/// Every battle of a route tested: a row for each in route order, its last Pokémon's picture,
/// its win rate as a bar, the hardest picked out in red.
pub fn route(ui: &mut Ui, c: &Comparison) {
    let ok: Vec<usize> = (0..c.rows.len()).filter(|&i| c.rows[i].error.is_none() && c.rows[i].battles > 0).collect();
    let hardest = ok.iter().copied().min_by(|&a, &b| c.rows[a].win_rate.total_cmp(&c.rows[b].win_rate));
    let header = Header {
        title: "Route Test",
        kicker: c.battle.clone(),
        headline: hardest.map(|i| (format!("Hardest - {}", c.rows[i].name), pct(c.rows[i].win_rate), theme::BAD)),
        hero: hardest.and_then(|i| c.rows[i].species.clone()),
        note: joined([&format!("{} battles", c.rows.len()), &c.verdict, &c.settings]),
    };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let n = c.rows.len().max(1);
        let cols = if n > 10 { 2 } else { 1 };
        let per = n.div_ceil(cols);
        let gap = 36.0;
        let cw = (room.width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let rh = (room.height() / per as f32).min(52.0);
        for (k, row) in c.rows.iter().enumerate() {
            let (col, i) = (k / per, k % per);
            let r = Rect::from_min_size(pos2(room.left() + col as f32 * (cw + gap), room.top() + i as f32 * rh), vec2(cw, rh - 3.0));
            let hard = Some(k) == hardest;
            if hard {
                highlight(ui, r, theme::BAD);
            } else if i % 2 == 1 {
                stripe(ui, r);
            }
            let cy = r.center().y;
            let side = (rh - 8.0).min(38.0);
            if let Some(s) = &row.species {
                picture(ui, s, Rect::from_center_size(pos2(r.left() + 12.0 + side / 2.0, cy), vec2(side, side)));
            }
            let nx = r.left() + side + 22.0;
            let name_w = cw * 0.42;
            let g = fit(ui, &row.name, theme::bold(if rh > 40.0 { 17.0 } else { 15.0 }), theme::TEXT, name_w - side - 14.0);
            put(ui, nx, cy + 6.0, Align::Min, g, 0.0);
            let t = Rect::from_min_max(pos2(r.left() + name_w + 10.0, cy - 6.0), pos2(r.right() - 80.0, cy + 6.0));
            if let Some(e) = &row.error {
                put(ui, t.left(), cy + 5.0, Align::Min, fit(ui, e, reg(13.0), theme::BAD, t.width()), 0.0);
                continue;
            }
            let colour = if hard { theme::BAD } else { theme::accent() };
            track(ui, t);
            bar(ui, t.left(), t.left() + t.width() * row.win_rate as f32, t.top(), t.bottom(), colour);
            text(ui, r.right() - 8.0, cy + 6.5, Align::Max, pct(row.win_rate), theme::bold(18.0), if hard { theme::BAD } else { theme::TEXT });
        }
    });
}

// -------------------------------------------------------------------------------------------------
// Conditions in words

use strategy::ast::{CmpOp, Expr, Quantity, StatusKind, Who};

fn whose(w: Who) -> &'static str {
    match w {
        Who::Me => "my",
        Who::Foe => "foe",
    }
}

fn stat_word(s: strategy::ast::Stat) -> &'static str {
    use strategy::ast::Stat;
    match s {
        Stat::Atk => "Attack",
        Stat::Def => "Defense",
        Stat::Spe => "Speed",
        Stat::Spa => "Sp. Atk",
        Stat::Spd => "Sp. Def",
        Stat::Acc => "accuracy",
        Stat::Eva => "evasion",
    }
}

fn op_word(op: CmpOp) -> &'static str {
    match op {
        CmpOp::Eq => "is",
        CmpOp::Ne => "is not",
        CmpOp::Lt => "below",
        CmpOp::Le => "at most",
        CmpOp::Gt => "above",
        CmpOp::Ge => "at least",
    }
}

fn quantity_words(q: &Quantity) -> String {
    match q {
        Quantity::Literal(v) => v.to_string(),
        Quantity::Hp(w) => format!("{} HP", whose(*w)),
        Quantity::HpPercent(w) => format!("{} HP", whose(*w)),
        Quantity::MaxHp(w) => format!("{} max HP", whose(*w)),
        Quantity::Stage(w, s) => format!("{} {}", whose(*w), stat_word(*s)),
        Quantity::Pp(m) => format!("{} PP", name(&m.name)),
        Quantity::FoePp(m) => format!("foe {} PP", name(&m.name)),
        Quantity::WeatherTurns => "weather turns".into(),
        Quantity::Turn => "turn".into(),
        Quantity::TurnsHere => "turns against it".into(),
        Quantity::Level(w) => format!("{} level", whose(*w)),
        Quantity::FoesLeft => "enemies left".into(),
    }
}

/// A condition as words: "my HP below 50%", "foe is asleep", "Thunderbolt can KO".
pub fn words(e: &Expr) -> String {
    match e {
        Expr::Or(a, b) => format!("{} or {}", words(a), words(b)),
        Expr::And(a, b) => format!("{} and {}", words(a), words(b)),
        Expr::Not(a) => match &**a {
            Expr::FoeAlive(t) => format!("foe {t} fainted"),
            a => format!("not {}", words(a)),
        },
        Expr::Cmp(a, op, b) => {
            let pct = |q: &Quantity| matches!(q, Quantity::HpPercent(_));
            let stage = |q: &Quantity| matches!(q, Quantity::Stage(..));
            let value = |q: &Quantity, other: &Quantity| match q {
                Quantity::Literal(v) if pct(other) => format!("{v}%"),
                Quantity::Literal(v) if stage(other) => format!("{v:+}"),
                q => quantity_words(q),
            };
            match (a, b) {
                (Quantity::Turn, Quantity::Literal(v)) if *op == CmpOp::Ge => format!("from turn {v}"),
                (Quantity::Turn, Quantity::Literal(v)) if *op == CmpOp::Eq => format!("on turn {v}"),
                _ => format!("{} {} {}", value(a, b), op_word(*op), value(b, a)),
            }
        }
        Expr::StatusIs(w, s) => {
            let who = if *w == Who::Me { "I'm" } else { "foe is" };
            let what = match s {
                StatusKind::None => "healthy",
                StatusKind::Par => "paralyzed",
                StatusKind::Slp => "asleep",
                StatusKind::Psn => "poisoned",
                StatusKind::Brn => "burned",
                StatusKind::Frz => "frozen",
                StatusKind::Any => "statused",
            };
            format!("{who} {what}")
        }
        Expr::WeatherIs(k) => {
            use strategy::ast::WeatherKind;
            match k {
                WeatherKind::None => "the weather is clear",
                WeatherKind::Rain => "it's raining",
                WeatherKind::Sun => "the sun is out",
                WeatherKind::Sand => "there's a sandstorm",
                WeatherKind::Hail => "it's hailing",
                WeatherKind::Fog => "there's fog",
            }
            .into()
        }
        Expr::Flag(w, f) => {
            let n = f.name().replace('_', " ");
            let who = if *w == Who::Me { "I" } else { "foe" };
            if *f == strategy::ast::Flag::Charging {
                format!("{} charging a move", if *w == Who::Me { "I'm" } else { "foe is" })
            } else if n.ends_with("ed") || n.ends_with("ing") || n == "bound" || n == "semi invulnerable" {
                format!("{} {n}", if *w == Who::Me { "I'm" } else { "foe is" })
            } else {
                format!("{who} {} {n}", if *w == Who::Me { "have" } else { "has" })
            }
        }
        Expr::LastMoveIs(w, m) => format!("{} last move was {}", whose(*w), name(&m.name)),
        Expr::Used(w, m) => format!("{} used {}", if *w == Who::Me { "I" } else { "foe" }, name(&m.name)),
        Expr::InKoRange { mv, crit } => format!("in KO range{}{}", mv.as_ref().map(|m| format!(" of {}", name(&m.name))).unwrap_or_default(), if *crit { " (crit)" } else { "" }),
        Expr::CanKo { mv, crit, chance } => {
            let c = if *crit { " with a crit" } else { "" };
            if *chance >= 100 {
                format!("{} always KOs{c}", name(&mv.name))
            } else if *chance > 0 {
                format!("{} KOs {chance}%{c}", name(&mv.name))
            } else {
                format!("{} can KO{c}", name(&mv.name))
            }
        }
        Expr::Outspeeds(Who::Me) => "I outspeed".into(),
        Expr::Outspeeds(Who::Foe) => "foe outspeeds me".into(),
        Expr::FoeIs(t) => format!("foe out is {t}"),
        Expr::FoeAlive(t) => format!("foe {t} alive"),
        Expr::FoeJustIn => "foe just came in".into(),
        Expr::Knows(m) => format!("I know {}", name(&m.name)),
        Expr::Mimicked(None) => "Mimic copied a move".into(),
        Expr::Mimicked(Some(m)) => format!("Mimic copied {}", name(&m.name)),
        Expr::Const(true) => "always".into(),
        Expr::Const(false) => "never".into(),
    }
}

/// How long a step lasts, in words: "× 3", "until KO", "to +2 Attack", "until foe HP below 50%".
pub fn lasts(step: &strategy::ast::Step) -> String {
    use strategy::ast::Repeat;
    let mut s = match &step.repeat {
        Repeat::Once => String::new(),
        Repeat::Times(n) => format!("× {n}"),
        Repeat::Until(e) => format!("until {}", words(e)),
        Repeat::UntilKo => "until KO".into(),
        Repeat::ToStage(who, st, n) => {
            let foe = if *who == Who::Foe { " foe" } else { "" };
            format!("to {n:+}{foe}{}", st.map(|s| format!(" {}", stat_word(s))).unwrap_or_default())
        }
    };
    if step.retrap {
        s += if s.is_empty() { "retrap" } else { " - retrap" };
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_colour_knows_every_games_type_names() {
        let unknown = type_colour("???");
        // Gen 3 shortens names to six letters; Gen 4 uses mixed case; Gen 1 calls Flying "BIRD".
        for (short, full) in [("ELECTR", "ELECTRIC"), ("PSYCHC", "PSYCHIC"), ("FIGHT", "FIGHTING"), ("Electric", "ELECTRIC"), ("BIRD", "FLYING")] {
            assert_eq!(type_colour(short), type_colour(full), "{short}");
            assert_ne!(type_colour(short), unknown, "{short}");
        }
        // Every type name Gen 1 to 4 returns, except the mystery "???" type, has its own colour.
        let all = ["NORMAL", "FIGHTING", "FLYING", "POISON", "GROUND", "ROCK", "BIRD", "BUG", "GHOST", "STEEL", "FIRE", "WATER", "GRASS", "ELECTRIC", "PSYCHIC", "ICE", "DRAGON", "DARK"];
        let gen3 = ["NORMAL", "FIGHT", "FLYING", "POISON", "GROUND", "ROCK", "BUG", "GHOST", "STEEL", "FIRE", "WATER", "GRASS", "ELECTR", "PSYCHC", "ICE", "DRAGON", "DARK"];
        for k in all.iter().chain(&gen3) {
            assert_ne!(type_colour(k), unknown, "{k}");
        }
    }

    #[test]
    fn conditions_read_as_words() {
        let parse = |t: &str| strategy::parse::parse_expr(t, 0).unwrap();
        assert_eq!(words(&parse("my.hp% < 50")), "my HP below 50%");
        assert_eq!(words(&parse("foe.status == slp")), "foe is asleep");
        assert_eq!(words(&parse("my.atk < +6 and foe.reflect")), "my Attack below +6 and foe has reflect");
        assert_eq!(words(&parse("turn >= 3")), "from turn 3");
        assert_eq!(words(&parse("foe.confused")), "foe is confused");
    }

    fn mon(species: &str, level: u8, stats: [u16; 5], moves: &[(&str, &str, u8)], slot: usize) -> Mon {
        Mon {
            species: species.into(),
            level,
            hp: 200,
            max_hp: 200,
            stats,
            item: String::new(),
            moves: moves.iter().map(|(n, k, p)| Move { name: n.to_string(), kind: k.to_string(), power: *p, accuracy: 100, pp: 15, best: false }).collect(),
            slot,
            order_known: true,
        }
    }

    fn sample_setup() -> Setup {
        let me = mon("Nidoking", 65, [208, 185, 196, 182, 182], &[("Earthquake", "GROUND", 100), ("Thunderbolt", "ELECTRIC", 95), ("Ice Beam", "ICE", 95), ("Body Slam", "NORMAL", 85)], 1);
        let foes = vec![
            mon("Pidgeot", 61, [160, 152, 202, 140, 140], &[("Whirlwind", "NORMAL", 0), ("Wing Attack", "FLYING", 35), ("Sky Attack", "FLYING", 140), ("Mirror Move", "FLYING", 0)], 1),
            mon("Alakazam", 59, [110, 105, 200, 245, 245], &[("Psybeam", "PSYCHIC", 65), ("Recover", "NORMAL", 0), ("Psychic", "PSYCHIC", 90), ("Reflect", "PSYCHIC", 0)], 2),
            mon("Rhydon", 61, [230, 225, 90, 110, 110], &[("Tail Whip", "NORMAL", 0), ("Fury Attack", "NORMAL", 15), ("Horn Drill", "NORMAL", 1), ("Leer", "NORMAL", 0)], 3),
            mon("Arcanine", 61, [200, 165, 180, 165, 165], &[("Roar", "NORMAL", 0), ("Ember", "FIRE", 40), ("Leer", "NORMAL", 0), ("Take Down", "NORMAL", 90)], 4),
            mon("Exeggutor", 63, [185, 170, 115, 225, 225], &[("Barrage", "NORMAL", 15), ("Hypnosis", "PSYCHIC", 0), ("Stomp", "NORMAL", 65)], 5),
            mon("Blastoise", 65, [180, 205, 170, 185, 185], &[("Bite", "NORMAL", 60), ("Withdraw", "WATER", 0), ("Blizzard", "ICE", 120), ("Hydro Pump", "WATER", 120)], 6),
        ];
        Setup { game: "Red".into(), badges: "8 badges".into(), me, trainer: "Champion Blue".into(), foes, one_special: true, build: Some(sample_build()) }
    }

    /// A Generation 3 style build, for the panels and lines that show one.
    fn sample_build() -> Build {
        let ev = |stat: &str, value: &str, maxed: bool| EvStat { stat: stat.into(), value: value.into(), maxed, tested: false };
        let mv = |n: &str, k: &str| Move { name: n.into(), kind: k.into(), power: 90, accuracy: 100, pp: 10, best: false };
        Build {
            nature: "Brave".into(),
            nature_effect: Some(("Atk".into(), "Spe".into())),
            ev_unit: "EVs".into(),
            evs: vec![ev("HP", "0", false), ev("Spe", "104", false), ev("Atk", "252", true), ev("SpA", "116", false), ev("Def", "36", false), ev("SpD", "0", false)],
            item: "LEFTOVERS".into(),
            moves: vec![mv("Earthquake", "GROUND"), mv("Ice Beam", "ICE"), mv("Thunderbolt", "ELECTR"), mv("Substitute", "NORMAL")],
        }
    }

    /// Fewer PP winning more: the most PP with every one below it at the target too.
    #[test]
    fn the_target_is_reached_up_to_a_pp() {
        let at = |v: &[f64]| sample_comparison(&v.iter().map(|w| ("5", *w)).collect::<Vec<_>>()).rows;
        assert_eq!(reached_up_to(&at(&[0.9, 0.8, 0.6, 0.3]), 0.6), Some(2));
        assert_eq!(reached_up_to(&at(&[0.9, 0.4, 0.6, 0.3]), 0.5), Some(0));
        // More is better, all reach it, or none does: the first to reach it, as for levels.
        assert_eq!(reached_up_to(&at(&[0.3, 0.6, 0.9]), 0.5), None);
        assert_eq!(reached_up_to(&at(&[0.9, 0.8]), 0.5), None);
        assert_eq!(reached_up_to(&at(&[0.4, 0.3]), 0.5), None);
    }

    fn sample_comparison(names: &[(&str, f64)]) -> Comparison {
        let rows = names
            .iter()
            .enumerate()
            .map(|(i, (n, w))| Row {
                name: n.to_string(),
                win_rate: *w,
                ci_low: (w - 0.025).max(0.0),
                ci_high: (w + 0.025).min(1.0),
                battles: 1000,
                note: if i == 0 { "best".into() } else { format!("{:+.1} pt, clearly worse", (w - names[0].1) * 100.0) },
                detail: "Alakazam (40% of losses)".into(),
                species: None,
                error: None,
                build: None,
            })
            .collect();
        Comparison { battle: "Nidoking L65 vs Champion Blue".into(), species: Some("Nidoking".into()), settings: "1,000 battles each - native - seed 1".into(), verdict: "Earthquake first is better than every other beyond chance.".into(), rows, winner: Some(0), target: None, full_axis: false, build: None }
    }

    /// Every graphic, drawn from sample data, as PNGs in `SNAPSHOT_DIR`: run with
    /// `cargo test --release --workspace --bin battlesim-gui graphics_draw -- --ignored`.
    #[test]
    #[ignore]
    fn graphics_draw() {
        let out = std::path::PathBuf::from(std::env::var("SNAPSHOT_DIR").unwrap_or_else(|_| std::env::temp_dir().join("battlesim-snapshots").display().to_string()));
        theme::set_accent(&egui::Context::default(), crate::sprites::art_colour("Nidoking").unwrap());
        let s = sample_setup();
        save(&out.join("g1-setup.png"), |ui| setup(ui, &s)).unwrap();
        save(&out.join("g2-stats.png"), |ui| stat_sheet(ui, &s)).unwrap();
        let mv = |n: &str, k: &str| Move { name: n.into(), kind: k.into(), power: 90, accuracy: 100, pp: 10, best: false };
        let lanes = s
            .foes
            .iter()
            .enumerate()
            .map(|(i, f)| Lane {
                foe: f.clone(),
                steps: match i {
                    1 => vec![Step { moves: vec![mv("Body Slam", "NORMAL")], lasts: "until foe is paralyzed".into() }, Step { moves: vec![mv("Earthquake", "GROUND")], lasts: String::new() }],
                    2 => vec![Step { moves: vec![mv("Ice Beam", "ICE")], lasts: "until KO".into() }],
                    4 => vec![Step { moves: vec![mv("Ice Beam", "ICE"), mv("Body Slam", "NORMAL")], lasts: "× 2".into() }, Step { moves: vec![Move::named("best")], lasts: String::new() }],
                    _ => vec![Step { moves: vec![mv("Thunderbolt", "ELECTRIC")], lasts: String::new() }],
                },
                rules: if i == 1 { vec![Rule { when: "foe has reflect".into(), then: mv("Thunderbolt", "ELECTRIC") }, Rule { when: "my HP below 30%".into(), then: mv("Rest", "PSYCHIC") }] } else { vec![] },
                lose: if i == 5 { vec!["I'm frozen".into()] } else { vec![] },
                fallback: None,
                from_default: i == 3,
            })
            .collect();
        let p = Plan { setup: s.clone(), every: vec![Rule { when: "my HP below 25% and I outspeed".into(), then: mv("Rest", "PSYCHIC") }], lose: vec!["my HP below 10%".into()], learn: vec!["learn Thrash over Body Slam".into()], lanes };
        save_sized(&out.join("g3-plan.png"), plan_size(&p), |ui| plan(ui, &p)).unwrap();
        // A shorter team, a shorter graphic.
        let mut short = p.clone();
        short.lanes.truncate(3);
        (short.every, short.lose, short.learn) = (vec![], vec![], vec![]);
        save_sized(&out.join("g3-plan-short.png"), plan_size(&short), |ui| plan(ui, &short)).unwrap();
        let r = Results {
            species: "Nidoking".into(),
            battle: s.battle(),
            settings: "1,000 battles - native - seed 1".into(),
            win_rate: 0.873,
            ci_low: 0.852,
            ci_high: 0.892,
            wins: 873,
            losses: 121,
            stalled: 6,
            decided: 994,
            before: Some((0.841, true)),
            by_foe: vec![("#2 Alakazam".into(), 48), ("#6 Blastoise".into(), 31), ("#4 Arcanine".into(), 22), ("#5 Exeggutor".into(), 12), ("#3 Rhydon".into(), 5)],
            by_cause: vec![("Alakazam's Psychic".into(), 41), ("Blastoise's Hydro Pump".into(), 26), ("Arcanine's Take Down".into(), 18), ("Psychic (crit)".into(), 7)],
            hp_left: (0..10).map(|i| (format!("{}–{}%", i * 10, i * 10 + 9), [8, 14, 22, 35, 52, 70, 100, 88, 61, 30][i])).collect(),
            length: Some("An average win takes 0:14 at 4x, a loss 0:12".into()),
            build: Some(sample_build()),
        };
        save(&out.join("g4-results.png"), |ui| results(ui, &r)).unwrap();
        let c = sample_comparison(&[("Earthquake first", 0.912), ("Thunderbolt lead", 0.873), ("Ice Beam spam", 0.841), ("Body Slam para", 0.802)]);
        save_sized(&out.join("g5-variants.png"), ranking_size(&c), |ui| ranking(ui, &c)).unwrap();
        // Every variant built the same: how, along the top.
        let mut same = c.clone();
        same.build = Some(sample_build());
        save_sized(&out.join("g5-variants-build.png"), ranking_size(&same), |ui| ranking(ui, &same)).unwrap();
        // Variants built differently: each one's build under its name.
        let mut differ = c.clone();
        for (k, row) in differ.rows.iter_mut().enumerate() {
            let mut b = sample_build();
            if k % 2 == 1 {
                (b.nature, b.nature_effect) = ("Quiet".into(), Some(("SpA".into(), "Spe".into())));
                b.item = "MAGNET".into();
            }
            row.build = Some(b);
        }
        save_sized(&out.join("g5-variants-differ.png"), ranking_size(&differ), |ui| ranking(ui, &differ)).unwrap();
        // Two variants, low win rates, a long footer: a short graphic, a zoomed axis, the note fits.
        let mut two = sample_comparison(&[("IB, TB, EQ, Sub", 0.35), ("Roar", 0.199)]);
        two.verdict = "IB, TB, EQ, Sub is the best: clearly better than every other variant (95%).".into();
        two.settings = "10,000 battles each - native - seed 1".into();
        save_sized(&out.join("g5-variants-two.png"), ranking_size(&two), |ui| ranking(ui, &two)).unwrap();
        two.full_axis = true;
        save_sized(&out.join("g5-variants-two-full.png"), ranking_size(&two), |ui| ranking(ui, &two)).unwrap();
        let mut l = sample_comparison(&[("L60", 0.42), ("L61", 0.51), ("L62", 0.58), ("L63", 0.66), ("L64", 0.71), ("L65", 0.87), ("L66", 0.89), ("L67", 0.89), ("L68", 0.92), ("L69", 0.91), ("L70", 0.93)]);
        l.winner = None;
        save(&out.join("g6-levels.png"), |ui| levels(ui, &l)).unwrap();
        // A target: the first level to reach it in green, the line at it.
        l.target = Some(0.85);
        l.battle = "IB, TB, EQ, Sub - Nidoking Lv 60–70 vs Champion Blue".into();
        save(&out.join("g6-levels-target.png"), |ui| levels(ui, &l)).unwrap();
        l.target = Some(0.95);
        save(&out.join("g6-levels-target-missed.png"), |ui| levels(ui, &l)).unwrap();
        // How your Pokémon is built, over the chart.
        let ev = |stat: &str, value: &str, maxed: bool, tested: bool| EvStat { stat: stat.into(), value: value.into(), maxed, tested };
        l.target = Some(0.85);
        l.battle = "Nidoking Lv 60–70 vs Champion Blue".into();
        l.build = Some(Build {
            nature: "Brave".into(),
            nature_effect: Some(("Atk".into(), "Spe".into())),
            ev_unit: "EVs".into(),
            evs: vec![ev("HP", "0", false, false), ev("Spe", "104", false, false), ev("Atk", "252", true, false), ev("SpA", "116", false, false), ev("Def", "36", false, false), ev("SpD", "0", false, false)],
            item: "LEFTOVERS".into(),
            moves: vec![mv("Earthquake", "GROUND"), mv("Ice Beam", "ICE"), mv("Thunderbolt", "ELECTRIC"), mv("Substitute", "NORMAL")],
        });
        save(&out.join("g6-levels-build.png"), |ui| levels(ui, &l)).unwrap();
        let names: Vec<String> = (0..=63).map(|k| (k * 4).to_string()).collect();
        let mut e = sample_comparison(&names.iter().map(String::as_str).zip((0..=63).map(|k| 0.6 + k as f64 * 0.005)).collect::<Vec<_>>());
        e.winner = None;
        e.battle = "Nidoking Atk EVs 0–252 vs Champion Blue".into();
        e.build = Some(Build { evs: vec![ev("HP", "4", false, false), ev("Spe", "252", true, false), ev("Atk", "0–252", false, true), ev("SpA", "0", false, false), ev("Def", "0", false, false), ev("SpD", "0", false, false)], ..l.build.clone().unwrap() });
        save(&out.join("g6-evs-build.png"), |ui| evs(ui, &e, "Atk", "EVs", true)).unwrap();
        // A move's starting PP: more better, then fewer better (Struggle sooner).
        let names: Vec<String> = (0..=30).map(|k| k.to_string()).collect();
        let by_pp = |rate: &dyn Fn(f64) -> f64| sample_comparison(&names.iter().map(String::as_str).zip((0..=30).map(|k| rate(k as f64))).collect::<Vec<_>>());
        for (file, mut pp) in [("g6-pps.png", by_pp(&|k| 0.2 + k * 0.02)), ("g6-pps-fewer.png", by_pp(&|k| 0.8 - k * 0.02))] {
            (pp.winner, pp.target) = (None, Some(0.5));
            pp.battle = "Metapod Harden PP 0–30 vs Leader Brock".into();
            pp.build = l.build.clone();
            save(&out.join(file), |ui| pps(ui, &pp, "Harden")).unwrap();
        }
        let mut low = sample_comparison(&[("L70", 0.05), ("L71", 0.09), ("L72", 0.14), ("L73", 0.22), ("L74", 0.28)]);
        (low.winner, low.target) = (None, Some(0.25));
        save(&out.join("g6-levels-low.png"), |ui| levels(ui, &low)).unwrap();
        low.full_axis = true;
        save(&out.join("g6-levels-low-full.png"), |ui| levels(ui, &low)).unwrap();
        // Lv 60 to 100, as many as a level test can hold: the labels must not crowd.
        let rates = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.001, 0.017, 0.025, 0.045, 0.052, 0.057, 0.313, 0.687, 0.705, 0.712, 0.731, 0.774, 0.792, 0.824, 0.831, 0.849, 0.875, 0.91, 0.914, 0.926, 0.938, 0.947, 0.96, 0.968, 0.932, 0.926, 0.926, 0.926, 0.926, 0.926, 0.926, 0.915, 0.915, 0.914];
        let names: Vec<String> = (60..=100).map(|n| format!("L{n}")).collect();
        let mut many = sample_comparison(&names.iter().map(String::as_str).zip(rates).collect::<Vec<_>>());
        many.winner = None;
        save(&out.join("g6-levels-many.png"), |ui| levels(ui, &many)).unwrap();
        let names: Vec<String> = (20..=100).map(|n| format!("L{n}")).collect();
        let mut most = sample_comparison(&names.iter().map(String::as_str).zip((0..81).map(|i| (i as f64 / 60.0).min(0.97))).collect::<Vec<_>>());
        most.winner = None;
        save(&out.join("g6-levels-most.png"), |ui| levels(ui, &most)).unwrap();
        // Two setups across the same levels, side by side.
        let mut brave = sample_comparison(&[("L60", 0.42), ("L61", 0.51), ("L62", 0.58), ("L63", 0.66), ("L64", 0.71), ("L65", 0.87), ("L66", 0.89), ("L67", 0.89), ("L68", 0.92), ("L69", 0.91), ("L70", 0.93)]);
        let mut quiet = sample_comparison(&[("L60", 0.38), ("L61", 0.47), ("L62", 0.61), ("L63", 0.72), ("L64", 0.79), ("L65", 0.84), ("L66", 0.9), ("L67", 0.93), ("L68", 0.94), ("L69", 0.95), ("L70", 0.95)]);
        (brave.winner, quiet.winner) = (None, None);
        brave.battle = "Nidoking Lv 60–70 vs Champion Blue".into();
        brave.build = Some(sample_build());
        quiet.build = Some(Build { nature: "Quiet".into(), nature_effect: Some(("SpA".into(), "Spe".into())), ..sample_build() });
        save(&out.join("g6-levels-versus.png"), |ui| levels_versus(ui, &brave, "Brave", &quiet, "Quiet")).unwrap();
        (brave.target, quiet.target) = (Some(0.85), Some(0.85));
        save(&out.join("g6-levels-versus-target.png"), |ui| levels_versus(ui, &brave, "Brave", &quiet, "Quiet")).unwrap();
        let mut rt = sample_comparison(&[("1. Rival1 Squirtle", 0.99), ("2. Bug Catcher Rick", 1.0), ("3. Leader Brock", 0.83), ("4. Rival2", 0.95), ("5. Leader Misty", 0.71), ("6. Rocket", 0.97), ("7. Leader Lt. Surge", 0.96), ("8. Leader Erika", 0.99), ("9. Leader Koga", 0.92), ("10. Leader Sabrina", 0.88), ("11. Leader Blaine", 0.94), ("12. Leader Giovanni", 0.9), ("13. Lorelei", 0.86), ("14. Bruno", 0.97), ("15. Agatha", 0.78), ("16. Lance", 0.8), ("17. Champion Blue", 0.87)]);
        for (row, sp) in rt.rows.iter_mut().zip(["Squirtle", "Weedle", "Onix", "Pidgeotto", "Starmie", "Raticate", "Raichu", "Vileplume", "Weezing", "Alakazam", "Arcanine", "Rhydon", "Lapras", "Machamp", "Gengar", "Dragonite", "Blastoise"]) {
            row.species = Some(sp.into());
        }
        rt.battle = "Nidoking route".into();
        rt.verdict = String::new();
        save(&out.join("g7-route.png"), |ui| route(ui, &rt)).unwrap();
    }
}
