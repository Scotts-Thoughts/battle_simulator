//! Graphics to export, in the Scott's Thoughts (STP) broadcast look: each one an STP card on a
//! transparent 1920 x 1080 frame (laid out on a 1280 x 720 canvas drawn at 1.5x), so it drops
//! into a 1080p video unscaled, as ScottsThoughtsData's STP graphics do.
//!
//! - [`setup`]: the battle before it starts, your Pokémon against the trainer's team in the order
//!   they come out.
//! - [`stat_sheet`]: every Pokémon's stats side by side, the enemy's better than yours lit up.
//! - [`plan`]: the strategy as what will happen: against each enemy, the moves in order, what
//!   breaks into them and when the battle counts as lost.
//! - [`results`]: a run's win rate, who beats you and how.
//! - [`ranking`]: a comparison of the battle's variants.
//! - [`levels`]: one strategy tested across levels.
//! - [`route`]: every battle of a route tested.
//!
//! Each draws from plain data (built from the app in `app/graphics_ui.rs`), so a test can draw
//! them all without a game.

use crate::theme;
use egui::{Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Ui, pos2, vec2};
use std::path::Path;

/// The canvas, in points; drawn at [`PPP`] it is 1920 x 1080.
pub const SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);
pub const PPP: f32 = 1.5;
/// Transparent space round the card (STP's `FRAME_MARGIN`, 40 px).
const MARGIN: f32 = 26.0;
/// From the card's edge to its contents.
const PAD: f32 = 34.0;

/// Save `draw` as an STP graphic at `path`.
pub fn save(path: &Path, draw: impl FnMut(&mut Ui)) -> anyhow::Result<()> {
    save_sized(path, SIZE, draw)
}

/// Save `draw` as an STP graphic `size` points big (for graphics whose height follows their
/// contents).
pub fn save_sized(path: &Path, size: egui::Vec2, draw: impl FnMut(&mut Ui)) -> anyhow::Result<()> {
    crate::export::save_png(path, size, PPP, draw)
}

/// Above the card's contents: the title and subtitle.
const HEADER_H: f32 = 112.0;
/// Below the card's contents.
const FOOTER_H: f32 = 26.0;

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
        parts.join(" · ")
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
    /// "1 000 battles · native · seed 1"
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
        "ELECTRIC" => 0xF7D02C,
        "GRASS" => 0x7AC74C,
        "ICE" => 0x96D9D6,
        "FIGHTING" => 0xC22E28,
        "POISON" => 0xA33EA1,
        "GROUND" => 0xE2BF65,
        "FLYING" | "BIRD" => 0xA98FF3,
        "PSYCHIC" | "PSYCHICTYPE" => 0xF95587,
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

/// Upper case, spaced: STP's small labels.
fn tracked(text: &str, size: f32, colour: Color32) -> egui::text::LayoutJob {
    egui::text::LayoutJob::single_section(text.to_uppercase(), egui::TextFormat { font_id: theme::bold(size), extra_letter_spacing: size * 0.14, color: colour, ..Default::default() })
}

/// Paint a species' picture into `rect`, faded by `alpha`.
fn picture(ui: &Ui, species: &str, rect: Rect, alpha: f32) {
    if let Some(tex) = crate::sprites::texture_id(ui.ctx(), species) {
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        ui.painter().image(tex, rect, uv, Color32::from_white_alpha((alpha * 255.0) as u8));
    }
}

/// The STP card with its header, and the room under it for `body`.
struct Header<'a> {
    title: &'a str,
    subtitle: String,
    /// Top right: a small label over a big number, in a colour.
    headline: Option<(String, String, Color32)>,
    /// A picture beside the headline.
    hero: Option<String>,
}

fn page(ui: &mut Ui, h: Header, body: impl FnOnce(&mut Ui)) {
    let card = ui.max_rect().shrink(MARGIN);
    ui.painter().extend(theme::card_shapes(card, 34.0));
    let p = ui.painter();
    let left = card.left() + PAD;
    let right = card.right() - PAD;
    let title = p.text(pos2(left, card.top() + 26.0), Align2::LEFT_TOP, h.title, theme::bold(38.0), theme::TEXT);
    p.text(pos2(left, title.bottom() + 4.0), Align2::LEFT_TOP, &h.subtitle, FontId::proportional(16.0), theme::MUTED);
    if let Some((label, value, colour)) = &h.headline {
        let v = ui.fonts_mut(|f| f.layout_no_wrap(value.clone(), theme::bold(44.0), *colour));
        let l = ui.fonts_mut(|f| f.layout_job(tracked(label, 12.0, theme::MUTED)));
        let vx = right - v.size().x;
        p.galley(pos2(right - l.size().x, card.top() + 26.0), l, theme::MUTED);
        p.galley(pos2(vx, card.top() + 42.0), v.clone(), *colour);
        if let Some(s) = &h.hero {
            let side = 96.0;
            picture(ui, s, Rect::from_min_size(pos2(vx - side - 8.0, card.top() + 14.0), vec2(side, side)), 1.0);
        }
    }
    let room = Rect::from_min_max(pos2(left, card.top() + HEADER_H), pos2(right, card.bottom() - FOOTER_H));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(card);
    body(&mut child);
}

/// A move chip: a slanted plate tinted with the move's type, a bar of the type's colour on its
/// left, the name, and under it `sub` (or the move's type, power, accuracy and PP).
fn move_chip(ui: &Ui, at: Pos2, m: &Move, height: f32, size: f32, sub: Option<&str>) -> Rect {
    let c = m.colour();
    let label = if m.best { "Best move".to_string() } else { name(&m.name) };
    let g = ui.fonts_mut(|f| f.layout_no_wrap(label, theme::bold(size), theme::TEXT));
    let sub_text = sub.map(str::to_owned).unwrap_or_else(|| if m.best { "picked each turn".into() } else { m.detail() });
    let sg = ui.fonts_mut(|f| f.layout_no_wrap(sub_text.clone(), FontId::proportional(size * 0.68), theme::MUTED));
    let two = !sub_text.is_empty() && height >= size * 2.2;
    let w = g.size().x.max(if two { sg.size().x } else { 0.0 }) + 30.0;
    let rect = Rect::from_min_size(at, vec2(w, height));
    let p = ui.painter();
    p.add(Shape::convex_polygon(theme::slanted(rect, 7.0), theme::mix(theme::PANEL, c, 0.22), Stroke::new(1.0, theme::alpha(c, 0.55))));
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

/// A hex plate with `text`, centred at `c`.
fn plate_at(ui: &Ui, c: Pos2, text: &str, size: f32, fg: Color32, bg: Color32) -> Rect {
    let g = ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), theme::bold(size), fg));
    let h = g.size().y + 6.0;
    let rect = Rect::from_center_size(c, vec2((g.size().x + h * 0.9 + 6.0).max(h * 1.4), h));
    ui.painter().add(Shape::convex_polygon(theme::hex(rect, h * 0.3), bg, Stroke::NONE));
    ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    rect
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

/// A bar from `track.left()`, `frac` of the track long, graded from a lighter `colour` on top.
fn bar(ui: &Ui, track: Rect, frac: f32, colour: Color32) -> Rect {
    ui.painter().add(Shape::convex_polygon(theme::slanted(track, 3.0), Color32::from_white_alpha(12), Stroke::NONE));
    let fill = Rect::from_min_size(track.min, vec2((track.width() * frac.clamp(0.0, 1.0)).max(3.0), track.height()));
    let top = theme::lighten(colour, 0.25);
    let mut mesh = egui::epaint::Mesh::default();
    for (pos, c) in [(fill.left_top(), top), (fill.right_top(), top), (fill.right_bottom(), colour), (fill.left_bottom(), colour)] {
        mesh.colored_vertex(pos, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
    fill
}

/// Text that stops with "…" before `width`.
fn fit(ui: &Ui, text: &str, font: FontId, colour: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat::simple(font, colour));
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    ui.fonts_mut(|f| f.layout_job(job))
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

// -------------------------------------------------------------------------------------------------
// The graphics

/// The battle before it starts: your Pokémon (stats as bars against the strongest in the battle,
/// its moves) against the trainer's team in send-out order, each enemy's speed against yours.
pub fn setup(ui: &mut Ui, s: &Setup) {
    let faster = s.foes.iter().filter(|f| f.stats[2] > s.me.stats[2]).count();
    let header = Header {
        title: "Battle Setup",
        subtitle: [s.battle(), s.game.clone(), s.badges.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "),
        headline: Some(("Faster than you".into(), format!("{faster} of {}", s.foes.len()), if faster == 0 { theme::GOOD } else { theme::BAD })),
        hero: None,
    };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let a = theme::accent();
        // Your Pokémon on the left.
        let left = Rect::from_min_size(room.min, vec2(410.0, room.height()));
        let p = ui.painter().clone();
        p.extend(theme::tile_shapes(left));
        let pic = Rect::from_min_size(left.min + vec2(10.0, 4.0), vec2(150.0, 150.0));
        p.circle_filled(pic.center(), 58.0, theme::alpha(a, 0.14));
        picture(ui, &s.me.species, pic, 1.0);
        let x = pic.right() + 8.0;
        p.galley(pos2(x, left.top() + 18.0), ui.fonts_mut(|f| f.layout_job(tracked("Your Pokémon", 11.0, theme::MUTED))), theme::MUTED);
        let n = p.text(pos2(x, left.top() + 36.0), Align2::LEFT_TOP, name(&s.me.species), theme::bold(32.0), a);
        let mut line = format!("L{}", s.me.level);
        if !s.me.item.is_empty() && s.me.item != "no item" {
            line += &format!(" · {}", name(&s.me.item));
        }
        let l = p.text(pos2(x, n.bottom() + 2.0), Align2::LEFT_TOP, line, FontId::proportional(16.0), theme::TEXT2);
        p.text(pos2(x, l.bottom() + 4.0), Align2::LEFT_TOP, format!("{}/{} HP", s.me.hp, s.me.max_hp), FontId::proportional(14.0), theme::MUTED);
        // Stats: each bar against the highest of that stat in the battle.
        let mut y = pic.bottom() + 12.0;
        for (label, i) in stat_labels(s.one_special) {
            let top = std::iter::once(&s.me).chain(&s.foes).map(|m| stat(m, i)).max().unwrap_or(1).max(1);
            let mine = stat(&s.me, i);
            p.text(pos2(left.left() + 18.0, y + 9.0), Align2::LEFT_CENTER, label.to_uppercase(), theme::bold(12.0), theme::MUTED);
            bar(ui, Rect::from_min_size(pos2(left.left() + 64.0, y + 3.0), vec2(250.0, 12.0)), mine as f32 / top as f32, a);
            p.text(pos2(left.right() - 18.0, y + 9.0), Align2::RIGHT_CENTER, mine.to_string(), theme::bold(18.0), theme::TEXT);
            y += 25.0;
        }
        // Moves, two by two.
        y += 6.0;
        for (k, m) in s.me.moves.iter().enumerate() {
            let at = pos2(left.left() + 16.0 + (k % 2) as f32 * 192.0, y + (k / 2) as f32 * 52.0);
            move_chip(ui, at, m, 46.0, 15.0, None);
        }

        // The enemy team on the right, in send-out order.
        let right = Rect::from_min_max(pos2(left.right() + 22.0, room.top()), room.max);
        let vs = plate_at(ui, pos2(right.left() + 26.0, right.top() + 16.0), "VS", 16.0, theme::TEXT, theme::RAISED);
        let t = p.text(pos2(vs.right() + 12.0, vs.center().y), Align2::LEFT_CENTER, &s.trainer, theme::bold(26.0), theme::TEXT);
        p.galley(pos2(t.right() + 14.0, vs.center().y - 7.0), ui.fonts_mut(|f| f.layout_job(tracked("in the order they come out", 11.0, theme::MUTED))), theme::MUTED);
        let grid = Rect::from_min_max(pos2(right.left(), right.top() + 42.0), right.max);
        let cols = 2;
        let rows = s.foes.len().div_ceil(cols).max(1);
        let gap = 12.0;
        let cw = (grid.width() - gap) / 2.0;
        let ch = ((grid.height() - gap * (rows as f32 - 1.0)) / rows as f32).min(170.0);
        for (k, f) in s.foes.iter().enumerate() {
            let cell = Rect::from_min_size(grid.min + vec2((k % cols) as f32 * (cw + gap), (k / cols) as f32 * (ch + gap)), vec2(cw, ch));
            p.extend(theme::tile_shapes(cell));
            let num = if f.order_known { (k + 1).to_string() } else { "?".into() };
            plate_at(ui, cell.left_top() + vec2(26.0, 20.0), &num, 15.0, theme::INK, if f.order_known { a } else { theme::MUTED });
            let side = (ch - 34.0).min(92.0);
            picture(ui, &f.species, Rect::from_min_size(cell.left_top() + vec2(6.0, 34.0), vec2(side, side)), 1.0);
            let x = cell.left() + side + 16.0;
            let n = p.text(pos2(x, cell.top() + 10.0), Align2::LEFT_TOP, name(&f.species), theme::bold(21.0), theme::TEXT);
            p.text(pos2(n.right() + 8.0, n.center().y + 1.0), Align2::LEFT_CENTER, format!("#{}", f.slot), FontId::proportional(12.0), theme::FAINT);
            let info = p.text(pos2(x, n.bottom() + 1.0), Align2::LEFT_TOP, format!("L{} · {} HP", f.level, f.max_hp), FontId::proportional(14.0), theme::TEXT2);
            let sp = f.stats[2];
            tag_at(ui, pos2(info.right() + 10.0, info.center().y), &format!("Spe {sp}"), 12.5, speed_colour(s.me.stats[2], sp));
            // Its moves, small, two by two.
            let my = info.bottom() + 8.0;
            let mw = (cell.right() - x - 10.0) / 2.0;
            for (j, m) in f.moves.iter().enumerate() {
                let r = Rect::from_min_size(pos2(x + (j % 2) as f32 * mw, my + (j / 2) as f32 * 24.0), vec2(mw - 6.0, 20.0));
                p.add(Shape::convex_polygon(theme::slanted(r, 4.0), theme::mix(theme::PANEL, type_colour(&m.kind), 0.25), Stroke::NONE));
                p.add(Shape::convex_polygon(theme::slanted(Rect::from_min_size(r.min, vec2(7.0, r.height())), 4.0), type_colour(&m.kind), Stroke::NONE));
                p.galley(pos2(r.left() + 12.0, r.center().y - 7.5), fit(ui, &name(&m.name), FontId::proportional(13.0), theme::TEXT, r.width() - 16.0), theme::TEXT);
            }
        }
    });
}

/// Every Pokémon's stats side by side: yours on top in the run colour, then the enemy team in
/// send-out order, each value bright where it beats yours, dim where it doesn't, and the speed
/// gap as a plate (red: it moves first).
pub fn stat_sheet(ui: &mut Ui, s: &Setup) {
    let header = Header { title: "Stat Sheet", subtitle: [s.battle(), s.game.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), headline: Some(("Your speed".into(), s.me.stats[2].to_string(), theme::accent())), hero: Some(s.me.species.clone()) };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let p = ui.painter().clone();
        let stats = stat_labels(s.one_special);
        // Columns: picture, name, level, the stats, the speed gap.
        let name_w = 250.0;
        let col0 = room.left() + 70.0 + name_w;
        let gap_w = 120.0;
        let sw = (room.right() - col0 - 70.0 - gap_w) / stats.len() as f32;
        let x_level = col0 + 35.0;
        let x_stat = |k: usize| col0 + 70.0 + sw * (k as f32 + 0.5);
        let x_gap = room.right() - gap_w / 2.0;
        // Header row on a lighter strip, as the STP tables.
        let head = Rect::from_min_size(room.min, vec2(room.width(), 32.0));
        p.rect_filled(head, 0.0, Color32::from_white_alpha(10));
        p.line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0, theme::BORDER2));
        let cap = |x: f32, t: &str, c: Color32| {
            let g = ui.fonts_mut(|f| f.layout_job(tracked(t, 12.0, c)));
            p.galley(pos2(x - g.size().x / 2.0, head.center().y - g.size().y / 2.0), g, c);
        };
        cap(room.left() + 70.0 + 46.0, "Pokémon", theme::MUTED);
        cap(x_level, "Lv", theme::MUTED);
        for (k, (label, _)) in stats.iter().enumerate() {
            cap(x_stat(k), label, if *label == "Spe" { theme::accent() } else { theme::MUTED });
        }
        cap(x_gap, "Speed gap", theme::MUTED);
        let n = s.foes.len() + 1;
        let rh = ((room.height() - 40.0) / n as f32).min(80.0);
        for (r, m) in std::iter::once(&s.me).chain(&s.foes).enumerate() {
            let row = Rect::from_min_size(pos2(room.left(), head.bottom() + 6.0 + r as f32 * rh), vec2(room.width(), rh - 4.0));
            let me = r == 0;
            if me {
                p.rect_filled(row, 0.0, theme::alpha(theme::accent(), 0.12));
                p.rect_filled(Rect::from_min_size(row.min, vec2(4.0, row.height())), 0.0, theme::accent());
            } else if r % 2 == 0 {
                p.rect_filled(row, 0.0, Color32::from_white_alpha(6));
            }
            let side = (rh - 4.0).min(72.0);
            picture(ui, &m.species, Rect::from_center_size(pos2(row.left() + 40.0, row.center().y), vec2(side, side)), 1.0);
            let label = if me { name(&m.species) } else { format!("{}", name(&m.species)) };
            let nm = p.text(pos2(row.left() + 80.0, row.center().y), Align2::LEFT_CENTER, label, theme::bold(22.0), if me { theme::accent() } else { theme::TEXT });
            let tagline = if me { "you".to_string() } else if m.order_known { format!("{} out", ordinal(r)) } else { "order varies".into() };
            p.text(pos2(nm.right() + 10.0, row.center().y + 1.0), Align2::LEFT_CENTER, tagline, FontId::proportional(13.0), theme::FAINT);
            p.text(pos2(x_level, row.center().y), Align2::CENTER_CENTER, m.level.to_string(), theme::bold(20.0), theme::TEXT2);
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
                p.text(pos2(x_stat(k), row.center().y), Align2::CENTER_CENTER, v.to_string(), theme::bold(22.0), colour);
            }
            if !me {
                let d = m.stats[2] as i32 - s.me.stats[2] as i32;
                let c = speed_colour(s.me.stats[2], m.stats[2]);
                let text = if d == 0 { "tie".to_string() } else { format!("{d:+}") };
                plate_at(ui, pos2(x_gap, row.center().y), &text, 17.0, c, theme::alpha(c, 0.2));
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
const LANE_H: f32 = 120.0;
const LANE_GAP: f32 = 8.0;

/// The plan graphic's size: as tall as its lanes need (one per enemy), up to the full 1080.
pub fn plan_size(plan: &Plan) -> egui::Vec2 {
    let n = plan.lanes.len().max(1) as f32;
    let strip = if plan.every.is_empty() && plan.lose.is_empty() && plan.learn.is_empty() { 0.0 } else { PLAN_STRIP_H };
    let h = 2.0 * MARGIN + HEADER_H + FOOTER_H + strip + n * LANE_H + (n - 1.0) * LANE_GAP;
    vec2(SIZE.x, h.min(SIZE.y).round())
}

/// The strategy as what will happen: a lane for each enemy in send-out order, its moves as a
/// flow of chips from left to right, and what can break into them on the right; rules that hold
/// whichever enemy is out along the top.
pub fn plan(ui: &mut Ui, plan: &Plan) {
    let s = &plan.setup;
    let header = Header {
        title: "Battle Plan",
        subtitle: format!("{} · what happens against each enemy, in the order they come out", s.battle()),
        headline: Some(("Your Pokémon".into(), name(&s.me.species), theme::accent())),
        hero: Some(s.me.species.clone()),
    };
    page(ui, header, |ui| {
        let room = ui.max_rect();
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
            let g = ui.fonts_mut(|f| f.layout_job(tracked("Every turn", 12.0, theme::MUTED)));
            p.galley(pos2(room.left(), top + 10.0), g.clone(), theme::MUTED);
            let mut x = room.left() + g.size().x + 14.0;
            for (text, mv, colour) in globals {
                let t = fit(ui, &text, theme::bold(15.0), colour, 420.0);
                let mut w = t.size().x + 24.0;
                let chip_w = mv.map(|m| ui.fonts_mut(|f| f.layout_no_wrap(name(&m.name), theme::bold(14.0), theme::TEXT).size().x) + 44.0).unwrap_or(0.0);
                w += chip_w;
                if x + w > room.right() {
                    break;
                }
                let r = Rect::from_min_size(pos2(x, top), vec2(w, 34.0));
                p.add(Shape::convex_polygon(theme::slanted(r, 7.0), theme::alpha(colour, 0.14), Stroke::new(1.0, theme::alpha(colour, 0.5))));
                p.galley(pos2(r.left() + 12.0, r.center().y - t.size().y / 2.0), t.clone(), colour);
                if let Some(m) = mv {
                    let at = pos2(r.left() + 12.0 + t.size().x + 8.0, r.top() + 4.0);
                    arrow(ui, at + vec2(14.0, 13.0), colour);
                    move_chip(ui, at + vec2(20.0, 0.0), m, 26.0, 14.0, Some(""));
                }
                x = r.right() + 10.0;
            }
            top += PLAN_STRIP_H;
        }
        // One lane per enemy.
        let n = plan.lanes.len().max(1);
        let gap = LANE_GAP;
        let lh = ((room.bottom() - top - gap * (n as f32 - 1.0)) / n as f32).min(LANE_H);
        let flow_right = room.left() + room.width() * 0.64;
        for (k, lane) in plan.lanes.iter().enumerate() {
            let r = Rect::from_min_size(pos2(room.left(), top + k as f32 * (lh + gap)), vec2(room.width(), lh));
            p.extend(theme::tile_shapes(r));
            // The enemy.
            let num = if lane.foe.order_known { (k + 1).to_string() } else { "?".into() };
            plate_at(ui, pos2(r.left() + 24.0, r.center().y), &num, 15.0, theme::INK, if lane.foe.order_known { a } else { theme::MUTED });
            let side = (lh - 10.0).min(76.0);
            picture(ui, &lane.foe.species, Rect::from_center_size(pos2(r.left() + 52.0 + side / 2.0, r.center().y), vec2(side, side)), 1.0);
            let nx = r.left() + 60.0 + side;
            let nm = p.text(pos2(nx, r.center().y - 2.0), Align2::LEFT_BOTTOM, name(&lane.foe.species), theme::bold(19.0), theme::TEXT);
            let mut sub = format!("L{}", lane.foe.level);
            if lane.from_default {
                sub += " · default plan";
            }
            p.text(pos2(nx, nm.bottom() + 1.0), Align2::LEFT_TOP, sub, FontId::proportional(13.0), theme::MUTED);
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
                let lasts = if step.moves.len() > 1 && !lasts.is_empty() { format!("in turn · {lasts}") } else if step.moves.len() > 1 { "in turn".into() } else { lasts };
                if !lasts.is_empty() {
                    // The step is as wide as its label, so the next one starts after it.
                    let g = fit(ui, &lasts.to_uppercase(), theme::bold(11.0), a, flow_right - start - 10.0);
                    x = x.max(start + 4.0 + g.size().x + 6.0);
                    p.galley(pos2(start + 4.0, cy + chip_h / 2.0 + 4.0), g, a);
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
            p.line_segment([pos2(flow_right, r.top() + 10.0), pos2(flow_right, r.bottom() - 10.0)], Stroke::new(1.0, Color32::from_white_alpha(16)));
            let mut lines: Vec<(String, Option<&Move>, Color32)> = lane.rules.iter().map(|ru| (format!("If {}", ru.when), Some(&ru.then), theme::TEXT2)).collect();
            lines.extend(lane.lose.iter().map(|l| (format!("Reset if {l}"), None, theme::BAD)));
            if let Some(f) = &lane.fallback {
                lines.push(("Out of PP".into(), Some(f), theme::MUTED));
            }
            if lines.is_empty() {
                p.text(pos2(rx + 4.0, r.center().y), Align2::LEFT_CENTER, "no interruptions", FontId::proportional(13.0), theme::FAINT);
            }
            let line_h = 24.0;
            let fits = ((lh - 12.0) / line_h).floor().max(1.0) as usize;
            let shown = if lines.len() > fits { fits - 1 } else { lines.len() };
            let y0 = r.center().y - (shown.min(lines.len()) + usize::from(lines.len() > shown)) as f32 * line_h / 2.0;
            for (li, (text, mv, colour)) in lines.iter().take(shown).enumerate() {
                let y = y0 + li as f32 * line_h + line_h / 2.0;
                let chip_w = mv.map(|m| ui.fonts_mut(|f| f.layout_no_wrap(name(&m.name), theme::bold(13.0), theme::TEXT).size().x) + 34.0).unwrap_or(0.0);
                let t = fit(ui, text, FontId::proportional(14.0), *colour, r.right() - rx - chip_w - 30.0);
                p.galley(pos2(rx + 4.0, y - t.size().y / 2.0), t.clone(), *colour);
                if let Some(m) = mv {
                    let ax = rx + 4.0 + t.size().x + 6.0;
                    arrow(ui, pos2(ax + 12.0, y), theme::MUTED);
                    move_chip(ui, pos2(ax + 18.0, y - 10.0), m, 20.0, 13.0, Some(""));
                }
            }
            if lines.len() > shown {
                let y = y0 + shown as f32 * line_h + line_h / 2.0;
                p.text(pos2(rx + 4.0, y), Align2::LEFT_CENTER, format!("+{} more", lines.len() - shown), theme::bold(13.0), theme::MUTED);
            }
        }
    });
}

/// A run: the win rate as the headline; wins, losses and the interval; who beats you; how; and
/// the HP left after wins.
pub fn results(ui: &mut Ui, r: &Results) {
    let header = Header {
        title: "Results",
        subtitle: [r.battle.clone(), r.settings.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "),
        headline: Some(("Win rate".into(), format!("{:.1}%", r.win_rate * 100.0), theme::accent())),
        hero: Some(r.species.clone()).filter(|s| !s.is_empty()),
    };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let p = ui.painter().clone();
        let left = Rect::from_min_size(room.min, vec2(room.width() * 0.42, 268.0));
        // Wins, losses, stalled as tiles.
        let tw = (left.width() - 20.0) / 3.0;
        for (k, (label, value, colour)) in [("Wins", r.wins, theme::GOOD), ("Losses", r.losses, theme::BAD), ("Stalled", r.stalled, if r.stalled > 0 { theme::WARN } else { theme::TEXT })].into_iter().enumerate() {
            let t = Rect::from_min_size(left.min + vec2(k as f32 * (tw + 10.0), 0.0), vec2(tw, 92.0));
            p.extend(theme::tile_shapes(t));
            p.galley(t.left_top() + vec2(16.0, 14.0), ui.fonts_mut(|f| f.layout_job(tracked(label, 12.0, theme::MUTED))), theme::MUTED);
            p.text(t.left_top() + vec2(16.0, 34.0), Align2::LEFT_TOP, crate::library::group(value), theme::bold(40.0), colour);
        }
        // The interval on a 0-100 track.
        let y = left.top() + 120.0;
        p.galley(pos2(left.left(), y), ui.fonts_mut(|f| f.layout_job(tracked(&format!("95% interval · {} decided battles", crate::library::group(r.decided)), 12.0, theme::MUTED))), theme::MUTED);
        let track = Rect::from_min_size(pos2(left.left(), y + 24.0), vec2(left.width(), 16.0));
        p.add(Shape::convex_polygon(theme::slanted(track, 5.0), Color32::from_white_alpha(14), Stroke::NONE));
        let x = |v: f64| track.left() + track.width() * v as f32;
        p.rect_filled(Rect::from_min_max(pos2(x(r.ci_low), track.top()), pos2(x(r.ci_high).max(x(r.ci_low) + 4.0), track.bottom())), 0.0, theme::GOOD);
        p.rect_filled(Rect::from_center_size(pos2(x(r.win_rate), track.center().y), vec2(3.0, 24.0)), 0.0, theme::TEXT);
        for (t, at, al) in [("0%", track.left(), Align2::LEFT_TOP), ("50%", track.center().x, Align2::CENTER_TOP), ("100%", track.right(), Align2::RIGHT_TOP)] {
            p.text(pos2(at, track.bottom() + 6.0), al, t, FontId::proportional(12.0), theme::FAINT);
        }
        let mut px = left.left();
        let py = track.bottom() + 46.0;
        let ci = plate_at(ui, pos2(px + 90.0, py), &format!("{:.1} – {:.1}", r.ci_low * 100.0, r.ci_high * 100.0), 18.0, theme::TEXT, Color32::from_white_alpha(20));
        px = ci.right() + 10.0;
        if let Some((before, real)) = r.before {
            let d = (r.win_rate - before) * 100.0;
            let c = match (real, d > 0.0) {
                (false, _) => theme::MUTED,
                (true, true) => theme::GOOD,
                (true, false) => theme::BAD,
            };
            let pl = plate_at(ui, pos2(px + 60.0, py), &format!("{d:+.1} pts"), 18.0, c, theme::alpha(c, 0.18));
            p.text(pos2(pl.right() + 8.0, py), Align2::LEFT_CENTER, format!("vs {:.1}% last run{}", before * 100.0, if real { "" } else { " (within chance)" }), FontId::proportional(14.0), theme::MUTED);
        }
        if let Some(len) = &r.length {
            p.text(pos2(left.left(), py + 32.0), Align2::LEFT_TOP, len, FontId::proportional(15.0), theme::TEXT2);
        }
        // Who beats you, on the right.
        let right = Rect::from_min_max(pos2(left.right() + 30.0, room.top()), pos2(room.right(), room.top() + 268.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(egui::Layout::top_down(egui::Align::Min)));
        crate::charts::ranking(&mut child, "Who beats you", &format!("{} losses", r.losses), &r.by_foe.iter().take(6).cloned().collect::<Vec<_>>(), theme::BAD);
        // How, and the HP left, along the bottom.
        let bottom = Rect::from_min_max(pos2(room.left(), room.top() + 290.0), room.max);
        let half = (bottom.width() - 30.0) / 2.0;
        let mut l = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(bottom.min, vec2(half, bottom.height()))).layout(egui::Layout::top_down(egui::Align::Min)));
        crate::charts::bars(&mut l, "Losses by cause", &r.by_cause.iter().take(6).cloned().collect::<Vec<_>>(), theme::BAD);
        let mut h = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(bottom.min + vec2(half + 30.0, 0.0), vec2(half, bottom.height()))).layout(egui::Layout::top_down(egui::Align::Min)));
        crate::charts::histogram(&mut h, "HP left after wins", &r.hp_left, theme::GOOD, ["0%", "50%", "100%"]);
    });
}

/// A comparison of the battle's variants: ranked by win rate, gold, silver and bronze for the top
/// three, each a bar with its interval and its gap to the best.
pub fn ranking(ui: &mut Ui, c: &Comparison) {
    let mut order: Vec<usize> = (0..c.rows.len()).collect();
    order.sort_by(|&a, &b| c.rows[b].error.is_none().cmp(&c.rows[a].error.is_none()).then(c.rows[b].win_rate.total_cmp(&c.rows[a].win_rate)));
    let headline = match c.winner.and_then(|w| c.rows.get(w)) {
        Some(w) => ("Clear winner".to_string(), w.name.clone(), theme::GOOD),
        None => ("No clear winner".to_string(), order.first().map(|&i| c.rows[i].name.clone()).unwrap_or_default(), theme::MUTED),
    };
    let header = Header { title: "Variant Comparison", subtitle: [c.battle.clone(), c.settings.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), headline: Some(headline), hero: c.species.clone() };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let p = ui.painter().clone();
        let foot = 30.0;
        let n = order.len().max(1);
        let rh = ((room.height() - foot) / n as f32).min(108.0);
        let name_w = 300.0;
        let note_w = 200.0;
        let track_l = room.left() + 60.0 + name_w;
        let track_r = room.right() - note_w - 70.0;
        // Faint lines at the quarters, and their labels along the top.
        for q in 0..=4 {
            let x = track_l + (track_r - track_l) * q as f32 / 4.0;
            p.line_segment([pos2(x, room.top()), pos2(x, room.top() + rh * n as f32)], Stroke::new(1.0, Color32::from_white_alpha(if q == 0 { 24 } else { 10 })));
        }
        for (k, &i) in order.iter().enumerate() {
            let row = &c.rows[i];
            let r = Rect::from_min_size(pos2(room.left(), room.top() + k as f32 * rh), vec2(room.width(), rh - 6.0));
            if k % 2 == 0 {
                p.rect_filled(r, 0.0, Color32::from_white_alpha(6));
            }
            let (fg, bg) = match k {
                0 => (theme::INK, theme::GOLD),
                1 => (theme::INK, theme::SILVER),
                2 => (theme::INK, theme::BRONZE),
                _ => (theme::TEXT, theme::RAISED),
            };
            plate_at(ui, pos2(r.left() + 26.0, r.center().y), &(k + 1).to_string(), 18.0, fg, bg);
            let mut nx = r.left() + 54.0;
            if let Some(s) = &row.species {
                let side = (rh - 14.0).min(50.0);
                picture(ui, s, Rect::from_center_size(pos2(nx + side / 2.0, r.center().y), vec2(side, side)), 1.0);
                nx += side + 6.0;
            }
            let win = c.winner == Some(i);
            let has_detail = !row.detail.is_empty() || row.error.is_some();
            let ny = if has_detail { r.center().y - 2.0 } else { r.center().y + 10.0 };
            let g = fit(ui, &row.name, theme::bold(20.0), if win { theme::accent() } else { theme::TEXT }, track_l - nx - 14.0);
            p.galley(pos2(nx, ny - g.size().y), g, theme::TEXT);
            if let Some(e) = &row.error {
                p.galley(pos2(nx, ny + 2.0), fit(ui, e, FontId::proportional(13.0), theme::BAD, track_r - nx), theme::BAD);
                continue;
            }
            if !row.detail.is_empty() {
                p.galley(pos2(nx, ny + 2.0), fit(ui, &format!("loses most to {}", row.detail), FontId::proportional(13.0), theme::MUTED, track_l - nx - 14.0), theme::MUTED);
            }
            let track = Rect::from_min_max(pos2(track_l, r.center().y - 9.0), pos2(track_r, r.center().y + 9.0));
            let colour = if win || (c.winner.is_none() && k == 0) { theme::accent() } else { theme::mix(theme::accent(), theme::MUTED, 0.55) };
            let fill = bar(ui, track, row.win_rate as f32, colour);
            // The interval as a whisker.
            let x = |v: f64| track.left() + track.width() * v as f32;
            let wy = track.center().y;
            p.line_segment([pos2(x(row.ci_low), wy), pos2(x(row.ci_high), wy)], Stroke::new(2.0, theme::TEXT));
            for v in [row.ci_low, row.ci_high] {
                p.line_segment([pos2(x(v), wy - 6.0), pos2(x(v), wy + 6.0)], Stroke::new(2.0, theme::TEXT));
            }
            tag_at(ui, pos2(fill.right().max(x(row.ci_high)) + 8.0, wy), &format!("{:.1}%", row.win_rate * 100.0), 15.0, colour);
            let note = row.note.split(',').next().unwrap_or("").trim().to_string();
            let worse = row.note.contains("clearly");
            let (nc, nb) = if note == "best" { (theme::INK, theme::GOOD) } else if worse { (theme::BAD, theme::alpha(theme::BAD, 0.18)) } else { (theme::MUTED, Color32::from_white_alpha(18)) };
            if !note.is_empty() {
                let pl = plate_at(ui, pos2(r.right() - note_w / 2.0 - 40.0, wy - 6.0), &note, 16.0, nc, nb);
                let sub = row.note.split_once(',').map(|(_, s)| s.trim().to_string()).unwrap_or_else(|| format!("{} battles", crate::library::group(row.battles)));
                p.text(pos2(pl.center().x, pl.bottom() + 3.0), Align2::CENTER_TOP, sub, FontId::proportional(11.5), theme::FAINT);
            }
        }
        p.galley(pos2(room.left(), room.bottom() - 20.0), fit(ui, &c.verdict, FontId::proportional(15.0), theme::TEXT2, room.width()), theme::TEXT2);
    });
}

/// One strategy across levels: a bar for each level, the best in green with its value on a tag,
/// each with its interval.
pub fn levels(ui: &mut Ui, c: &Comparison) {
    // The best: the highest win rate, the lowest level on a tie (as win_rate_graphic.py).
    let best = c.rows.iter().enumerate().filter(|(_, r)| r.error.is_none() && r.battles > 0).max_by(|(ia, a), (ib, b)| a.win_rate.total_cmp(&b.win_rate).then(ib.cmp(ia))).map(|(i, _)| i);
    let headline = best.map(|i| ("Best level".to_string(), format!("{} · {:.1}%", c.rows[i].name, c.rows[i].win_rate * 100.0), theme::GOOD));
    let header = Header { title: "Win Rate by Level", subtitle: [c.battle.clone(), c.settings.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), headline, hero: c.species.clone() };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let p = ui.painter().clone();
        let plot = Rect::from_min_max(room.min + vec2(56.0, 26.0), room.max - vec2(0.0, 34.0));
        let y = |v: f64| plot.bottom() - plot.height() * v as f32;
        for q in 0..=4 {
            let v = q as f64 / 4.0;
            p.line_segment([pos2(plot.left(), y(v)), pos2(plot.right(), y(v))], Stroke::new(1.0, Color32::from_white_alpha(if q == 0 { 30 } else { 10 })));
            p.text(pos2(plot.left() - 12.0, y(v)), Align2::RIGHT_CENTER, format!("{}%", q * 25), FontId::proportional(14.0), theme::MUTED);
        }
        let n = c.rows.len().max(1) as f32;
        let slot = plot.width() / n;
        let bw = (slot * 0.62).min(80.0);
        for (i, row) in c.rows.iter().enumerate() {
            let cx = plot.left() + slot * (i as f32 + 0.5);
            p.text(pos2(cx, plot.bottom() + 10.0), Align2::CENTER_TOP, &row.name, theme::bold(16.0), if Some(i) == best { theme::GOOD } else { theme::TEXT2 });
            if row.error.is_some() || row.battles == 0 {
                p.text(pos2(cx, plot.bottom() - 14.0), Align2::CENTER_CENTER, "–", theme::bold(18.0), theme::FAINT);
                continue;
            }
            let colour = if Some(i) == best { theme::GOOD } else { theme::accent() };
            let r = Rect::from_min_max(pos2(cx - bw / 2.0, y(row.win_rate)), pos2(cx + bw / 2.0, plot.bottom()));
            let top = theme::lighten(colour, 0.3);
            let mut mesh = egui::epaint::Mesh::default();
            for (pos, c) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), theme::mix(colour, theme::PANEL, 0.35)), (r.left_bottom(), theme::mix(colour, theme::PANEL, 0.35))] {
                mesh.colored_vertex(pos, c);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            p.add(Shape::mesh(mesh));
            // The interval.
            p.line_segment([pos2(cx, y(row.ci_high)), pos2(cx, y(row.ci_low))], Stroke::new(2.0, theme::TEXT));
            for v in [row.ci_low, row.ci_high] {
                p.line_segment([pos2(cx - 7.0, y(v)), pos2(cx + 7.0, y(v))], Stroke::new(2.0, theme::TEXT));
            }
            let label = format!("{:.0}%", row.win_rate * 100.0);
            let at = pos2(cx, y(row.ci_high) - 16.0);
            if Some(i) == best {
                let g = ui.fonts_mut(|f| f.layout_no_wrap(format!("{:.1}%", row.win_rate * 100.0), theme::bold(17.0), theme::INK));
                tag_at(ui, pos2(cx - g.size().x / 2.0 - 8.0, at.y), &format!("{:.1}%", row.win_rate * 100.0), 17.0, theme::GOOD);
            } else {
                p.text(at, Align2::CENTER_CENTER, label, theme::bold(15.0), theme::TEXT2);
            }
        }
    });
}

/// Every battle of a route tested: a row for each in route order, its last Pokémon's picture,
/// its win rate as a bar, the hardest in red.
pub fn route(ui: &mut Ui, c: &Comparison) {
    let ok: Vec<usize> = (0..c.rows.len()).filter(|&i| c.rows[i].error.is_none() && c.rows[i].battles > 0).collect();
    let hardest = ok.iter().copied().min_by(|&a, &b| c.rows[a].win_rate.total_cmp(&c.rows[b].win_rate));
    let headline = hardest.map(|i| ("Hardest battle".to_string(), format!("{:.1}%", c.rows[i].win_rate * 100.0), theme::BAD));
    let header = Header { title: "Route Test", subtitle: [c.battle.clone(), c.settings.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), headline, hero: hardest.and_then(|i| c.rows[i].species.clone()) };
    page(ui, header, |ui| {
        let room = ui.max_rect();
        let p = ui.painter().clone();
        let n = c.rows.len().max(1);
        let cols = if n > 12 { 2 } else { 1 };
        let per = n.div_ceil(cols);
        let gap = 28.0;
        let cw = (room.width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let rh = ((room.height() - 26.0) / per as f32).min(52.0);
        for (k, row) in c.rows.iter().enumerate() {
            let (col, i) = (k / per, k % per);
            let r = Rect::from_min_size(pos2(room.left() + col as f32 * (cw + gap), room.top() + i as f32 * rh), vec2(cw, rh - 3.0));
            if i % 2 == 0 {
                p.rect_filled(r, 0.0, Color32::from_white_alpha(6));
            }
            let hard = Some(k) == hardest;
            if hard {
                p.rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 0.0, theme::BAD);
            }
            let side = (rh - 6.0).min(40.0);
            if let Some(s) = &row.species {
                picture(ui, s, Rect::from_center_size(pos2(r.left() + 10.0 + side / 2.0, r.center().y), vec2(side, side)), 1.0);
            }
            let nx = r.left() + side + 18.0;
            let name_w = cw * 0.42;
            p.galley(pos2(nx, r.center().y - 10.0), fit(ui, &row.name, theme::bold(if rh > 40.0 { 17.0 } else { 15.0 }), theme::TEXT, name_w - side - 10.0), theme::TEXT);
            let track = Rect::from_min_max(pos2(r.left() + name_w + 10.0, r.center().y - 7.0), pos2(r.right() - 84.0, r.center().y + 7.0));
            if let Some(e) = &row.error {
                p.galley(pos2(track.left(), r.center().y - 8.0), fit(ui, e, FontId::proportional(13.0), theme::BAD, track.width()), theme::BAD);
                continue;
            }
            let colour = if hard { theme::BAD } else if row.win_rate >= 0.9 { theme::GOOD } else { theme::accent() };
            let fill = bar(ui, track, row.win_rate as f32, colour);
            let _ = fill;
            p.text(pos2(r.right() - 6.0, r.center().y), Align2::RIGHT_CENTER, format!("{:.1}%", row.win_rate * 100.0), theme::bold(18.0), if hard { theme::BAD } else { theme::TEXT });
        }
        let note = if c.verdict.is_empty() { format!("{} battles", c.rows.len()) } else { c.verdict.clone() };
        p.galley(pos2(room.left(), room.bottom() - 20.0), fit(ui, &note, FontId::proportional(14.0), theme::MUTED, room.width()), theme::MUTED);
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
        Expr::Not(a) => format!("not {}", words(a)),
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
            if n.ends_with("ed") || n.ends_with("ing") || n == "bound" {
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
        Repeat::ToStage(st, n) => format!("to {n:+}{}", st.map(|s| format!(" {}", stat_word(s))).unwrap_or_default()),
    };
    if step.retrap {
        s += if s.is_empty() { "retrap" } else { " · retrap" };
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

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
        Setup { game: "Red".into(), badges: "8 badges".into(), me, trainer: "Champion Blue".into(), foes, one_special: true }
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
            })
            .collect();
        Comparison { battle: "Nidoking L65 vs Champion Blue".into(), species: Some("Nidoking".into()), settings: "1 000 battles each · native · seed 1".into(), verdict: "Earthquake first is better than every other beyond chance.".into(), rows, winner: Some(0) }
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
            settings: "1 000 battles · native · seed 1".into(),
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
        };
        save(&out.join("g4-results.png"), |ui| results(ui, &r)).unwrap();
        let c = sample_comparison(&[("Earthquake first", 0.912), ("Thunderbolt lead", 0.873), ("Ice Beam spam", 0.841), ("Body Slam para", 0.802)]);
        save(&out.join("g5-variants.png"), |ui| ranking(ui, &c)).unwrap();
        let mut l = sample_comparison(&[("L60", 0.42), ("L61", 0.51), ("L62", 0.58), ("L63", 0.66), ("L64", 0.71), ("L65", 0.87), ("L66", 0.89), ("L67", 0.89), ("L68", 0.92), ("L69", 0.91), ("L70", 0.93)]);
        l.winner = None;
        save(&out.join("g6-levels.png"), |ui| levels(ui, &l)).unwrap();
        let mut rt = sample_comparison(&[("1. Rival1 Squirtle", 0.99), ("2. Bug Catcher Rick", 1.0), ("3. Leader Brock", 0.83), ("4. Rival2", 0.95), ("5. Leader Misty", 0.71), ("6. Rocket", 0.97), ("7. Leader Lt. Surge", 0.96), ("8. Leader Erika", 0.99), ("9. Leader Koga", 0.92), ("10. Leader Sabrina", 0.88), ("11. Leader Blaine", 0.94), ("12. Leader Giovanni", 0.9), ("13. Lorelei", 0.86), ("14. Bruno", 0.97), ("15. Agatha", 0.78), ("16. Lance", 0.8), ("17. Champion Blue", 0.87)]);
        for (row, sp) in rt.rows.iter_mut().zip(["Squirtle", "Weedle", "Onix", "Pidgeotto", "Starmie", "Raticate", "Raichu", "Vileplume", "Weezing", "Alakazam", "Arcanine", "Rhydon", "Lapras", "Machamp", "Gengar", "Dragonite", "Blastoise"]) {
            row.species = Some(sp.into());
        }
        rt.battle = "Nidoking route".into();
        rt.verdict = String::new();
        save(&out.join("g7-route.png"), |ui| route(ui, &rt)).unwrap();
    }
}
