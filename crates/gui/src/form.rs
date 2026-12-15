//! The form builder: one card per enemy Pokémon, steps and interrupts picked from dropdowns, and
//! a condition builder, all editing the same syntax tree the text editor shows.

use crate::theme::Bold;
use crate::theme;
use strategy::ast::*;

/// What the dropdowns offer.
#[derive(Default)]
pub struct FormCtx {
    /// My four moves (names, empty slots left out).
    pub my_moves: Vec<String>,
    /// Parallel to `my_moves`: what each move does, for the repeat a new step gets.
    pub my_kinds: Vec<MoveKind>,
    /// The enemy party: (species name, its move names).
    pub foes: Vec<(String, Vec<String>)>,
    /// With Mimic: the enemies' moves it can copy (not already mine), and what each does.
    pub mimic_moves: Vec<String>,
    pub mimic_kinds: Vec<MoveKind>,
    /// The moves of mine (or Mimic's) that change a stat, attacks like Mud-Slap included: whose
    /// stat, and which. What "until stat stage" starts from.
    pub stat_moves: Vec<(String, Who, Stat)>,
    /// Generation 1, where the player picks the move Mimic copies (`Mimic(Leer)`).
    pub mimic_picks: bool,
    /// My moves as the battle starts (`my_moves` also has the moves `learn` rules add).
    pub start_moves: Vec<String>,
    /// The moves my Pokémon learns by levelling up from its level now: (level, name).
    pub learnable: Vec<(u8, String)>,
    /// My Pokémon's level as the battle starts.
    pub level: u8,
    /// The simulator can pick the move to forget for a new one in this game.
    pub can_forget: bool,
    /// Saved `when … use` rules, a tile each beside `+ when … use`.
    pub rule_presets: Vec<crate::presets::RulePreset>,
}

impl FormCtx {
    /// The moves of the enemies `target` covers (every enemy's for `default`).
    pub fn foe_moves(&self, target: &Target) -> Vec<String> {
        let mut out: Vec<String> = match target {
            Target::Species(n) => self
                .foes
                .iter()
                .filter(|(s, _)| s.eq_ignore_ascii_case(n))
                .flat_map(|(_, m)| m.iter().cloned())
                .collect(),
            Target::Slot(i) => self.foes.get(*i as usize - 1).map(|f| f.1.clone()).unwrap_or_default(),
            Target::Default => self.foes.iter().flat_map(|(_, m)| m.iter().cloned()).collect(),
        };
        out.sort();
        out.dedup();
        out
    }

    /// The moves a step can use: mine, then those Mimic can copy, then `best` (the best attack
    /// each turn).
    pub fn move_options(&self) -> Vec<String> {
        self.my_moves.iter().chain(&self.mimic_moves).cloned().chain(std::iter::once("best".to_string())).collect()
    }

    /// Whether a step or rule can use `mv`: one of my moves, one Mimic can copy, or `best`.
    pub fn can_use(&self, mv: &str) -> bool {
        is_best(mv) || self.my_moves.iter().chain(&self.mimic_moves).any(|m| m.eq_ignore_ascii_case(mv))
    }

    /// The moves a section's steps, rules and fallback use that my Pokémon can't (each once, in
    /// the order they come).
    pub fn missing_moves(&self, section: &Section) -> Vec<String> {
        let used = section
            .steps
            .iter()
            .flat_map(|s| s.moves())
            .chain(section.interrupts.iter().map(|i| &i.action))
            .chain(section.fallback.iter());
        let mut out: Vec<String> = Vec::new();
        for m in used {
            if !self.can_use(&m.name) && !out.iter().any(|o| o.eq_ignore_ascii_case(&m.name)) {
                out.push(m.name.clone());
            }
        }
        out
    }

    fn kind(&self, mv: &MoveRef) -> MoveKind {
        if strategy::ast::is_best(&mv.name) {
            return MoveKind::Damaging;
        }
        self.my_moves
            .iter()
            .zip(&self.my_kinds)
            .chain(self.mimic_moves.iter().zip(&self.mimic_kinds))
            .find(|(m, _)| m.eq_ignore_ascii_case(&mv.name))
            .map(|(_, k)| k.clone())
            .unwrap_or(MoveKind::Other)
    }

    /// A new step using `mv`: until KO if it deals damage, since a new step is the last one.
    pub fn new_step(&self, mv: &str) -> Step {
        let action = MoveRef::new(mv);
        let repeat = if self.kind(&action) == MoveKind::Damaging { Repeat::UntilKo } else { Repeat::Once };
        Step { action, alternate: vec![], repeat, retrap: false, line: 0 }
    }

    /// The repeat a step gets once another step follows it: once for attacks and plain status
    /// moves, to the stage limit for stat moves, and until it has worked for moves like Hypnosis.
    fn repeat_before_more(&self, mv: &MoveRef) -> Repeat {
        match self.kind(mv) {
            MoveKind::Damaging | MoveKind::Heals | MoveKind::Other => Repeat::Once,
            MoveKind::Raises(stat) => Repeat::ToStage(Who::Me, Some(stat), 6),
            MoveKind::Lowers(stat) => Repeat::ToStage(Who::Foe, Some(stat), -6),
            MoveKind::Inflicts(cond) => Repeat::Until(cond),
        }
    }

    /// What "until stat stage" starts as for a step: the enemy's stat at -6 for a move that lowers
    /// one (Growl, Mud-Slap), my stat at +2 for one that raises it, my Attack otherwise.
    fn stage_default(&self, step: &Step) -> Repeat {
        let known = step.moves().find_map(|m| self.stat_moves.iter().find(|(n, ..)| n.eq_ignore_ascii_case(&m.name)));
        match known {
            Some(&(_, Who::Foe, stat)) => Repeat::ToStage(Who::Foe, Some(stat), -6),
            Some(&(_, Who::Me, stat)) => Repeat::ToStage(Who::Me, Some(stat), 2),
            None => Repeat::ToStage(Who::Me, Some(Stat::Atk), 2),
        }
    }

    /// What a new "status is" condition starts as, for a move used when it holds: the enemy
    /// having no status for a move that gives one, any status of mine for a move that heals.
    fn status_default(&self, mv: Option<&MoveRef>) -> Expr {
        match mv.map(|m| self.kind(m)) {
            Some(MoveKind::Inflicts(Expr::StatusIs(Who::Foe, _))) => Expr::StatusIs(Who::Foe, StatusKind::None),
            Some(MoveKind::Heals) => Expr::StatusIs(Who::Me, StatusKind::Any),
            _ => Expr::StatusIs(Who::Me, StatusKind::Par),
        }
    }
}

/// What a move does, as far as picking a step's repeat goes.
#[derive(Clone, Debug, PartialEq)]
pub enum MoveKind {
    Damaging,
    /// Raises one of my stats.
    Raises(Stat),
    /// Lowers one of the enemy's stats.
    Lowers(Stat),
    /// Puts a status or condition on the enemy; the condition holds once it has worked.
    Inflicts(Expr),
    /// Restores my HP or cures my status.
    Heals,
    Other,
}

/// Classify one of my moves. `raises` and `lowers` are the game's own answers for the stat of mine
/// it raises or of the enemy's it lowers; moves that inflict a condition are known by name.
pub fn classify(name: &str, damaging: bool, raises: Option<Stat>, lowers: Option<Stat>) -> MoveKind {
    if damaging {
        return MoveKind::Damaging;
    }
    if let Some(stat) = raises {
        return MoveKind::Raises(stat);
    }
    if let Some(stat) = lowers {
        return MoveKind::Lowers(stat);
    }
    let key: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    let status = |k| MoveKind::Inflicts(Expr::StatusIs(Who::Foe, k));
    let flag = |f| MoveKind::Inflicts(Expr::Flag(Who::Foe, f));
    match key.as_str() {
        "hypnosis" | "sleeppowder" | "sing" | "lovelykiss" | "spore" | "grasswhistle" => status(StatusKind::Slp),
        "thunderwave" | "stunspore" | "glare" => status(StatusKind::Par),
        "poisonpowder" | "poisongas" | "toxic" => status(StatusKind::Psn),
        "willowisp" => status(StatusKind::Brn),
        "confuseray" | "supersonic" | "sweetkiss" | "teeterdance" | "swagger" | "flatter" => flag(Flag::Confused),
        "leechseed" => flag(Flag::Seeded),
        "attract" => flag(Flag::Attracted),
        "meanlook" | "block" | "spiderweb" => flag(Flag::Trapped),
        "encore" => flag(Flag::Encored),
        "disable" => flag(Flag::Disabled),
        "foresight" | "odorsleuth" => flag(Flag::Identified),
        "rest" | "recover" | "softboiled" | "milkdrink" | "moonlight" | "morningsun" | "synthesis" | "slackoff" | "roost" | "healorder" | "wish"
        | "refresh" | "healbell" | "aromatherapy" => MoveKind::Heals,
        _ => MoveKind::Other,
    }
}

/// Give the step that was last before an edit (now at `prev`, if still there) the repeat it needs
/// now that steps follow it, and show a damaging last step as "until KO": the last step repeats
/// until the enemy faints either way.
fn settle_last(steps: &mut [Step], ctx: &FormCtx, prev: Option<usize>) {
    let n = steps.len();
    if let Some(s) = prev.filter(|&i| i + 1 < n).and_then(|i| steps.get_mut(i))
        && matches!(s.repeat, Repeat::Once | Repeat::UntilKo)
    {
        s.repeat = ctx.repeat_before_more(&s.action);
    }
    if let Some(last) = steps.last_mut()
        && last.repeat == Repeat::Once
        && ctx.kind(&last.action) == MoveKind::Damaging
    {
        last.repeat = Repeat::UntilKo;
    }
}

/// Add a step using `mv` at the end of a section, and give the step that was last the repeat it
/// needs now that one follows it.
pub fn add_step(section: &mut Section, ctx: &FormCtx, mv: &str) {
    let prev = section.steps.len().checked_sub(1);
    section.steps.push(ctx.new_step(mv));
    settle_last(&mut section.steps, ctx, prev);
}

/// A one-click toggle for whose stat it is.
fn who_toggle(ui: &mut egui::Ui, who: &mut Who) -> bool {
    match theme::segmented(ui, &[("my".to_string(), *who == Who::Me), ("enemy's".to_string(), *who == Who::Foe)]) {
        Some(i) if (i == 0) != (*who == Who::Me) => {
            *who = if i == 0 { Who::Me } else { Who::Foe };
            true
        }
        _ => false,
    }
}

/// A one-click toggle over the stats.
fn stat_toggle(ui: &mut egui::Ui, stat: &mut Stat) -> bool {
    let items: Vec<(String, bool)> = Stat::ALL.iter().map(|&s| (s.name().to_string(), s == *stat)).collect();
    match theme::segmented(ui, &items) {
        Some(i) if Stat::ALL[i] != *stat => {
            *stat = Stat::ALL[i];
            true
        }
        _ => false,
    }
}

/// A move dropdown. A move that isn't one of `options` (one my Pokémon no longer knows, say) is
/// drawn in red, so the step or rule using it stands out.
fn move_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, m: &mut MoveRef, options: &[String]) -> bool {
    let mut changed = false;
    let missing = !options.iter().any(|o| o.eq_ignore_ascii_case(&m.name));
    ui.scope(|ui| {
        let mut text = egui::RichText::new(m.name.clone());
        if missing {
            let v = &mut ui.visuals_mut().widgets;
            for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
                w.bg_fill = theme::BAD_BG;
                w.weak_bg_fill = theme::BAD_BG;
                w.bg_stroke = egui::Stroke::new(1.5, theme::BAD);
            }
            text = text.color(theme::BAD).strong();
        }
        let r = egui::ComboBox::from_id_salt(id).selected_text(text).width(130.0).show_ui(ui, |ui| {
            for o in options {
                if ui.selectable_label(m.name.eq_ignore_ascii_case(o), o).clicked() {
                    *m = MoveRef::new(o);
                    changed = true;
                }
            }
        });
        if missing {
            r.response.on_hover_text(format!("Your Pokémon doesn't know {} any more: pick another move", if m.name.is_empty() { "this move".to_string() } else { m.name.clone() }));
        }
    });
    changed
}

/// The move a step, interrupt or fallback uses, and in Generation 1 the move Mimic copies.
fn action_combo(ui: &mut egui::Ui, id: egui::Id, m: &mut MoveRef, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let changed = move_combo(ui, id, m, &ctx.move_options());
    changed | copy_combo(ui, id.with("copies"), m, ctx, foe_moves)
}

/// For Mimic in Generation 1: "copying <enemy move>" (the enemy's first move to start with).
fn copy_combo(ui: &mut egui::Ui, id: egui::Id, m: &mut MoveRef, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let Some(first) = foe_moves.first().filter(|_| ctx.mimic_picks && is_mimic(&m.name)) else { return false };
    let mut changed = m.copies.is_none();
    let copies = m.copies.get_or_insert_with(|| Box::new(MoveRef::new(first)));
    ui.label(egui::RichText::new("copying").color(theme::MUTED));
    changed |= move_combo(ui, id, copies, foe_moves);
    changed
}

fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.extend(c.to_lowercase());
        }
        start = c == ' ' || c == '-';
    }
    out
}

pub fn display_name(s: &str) -> String {
    // "PKMN TRAINER" -> "PKMN Trainer", as the games print it (not "Pkmn").
    title_case(s).split(' ').map(|w| if w == "Pkmn" { "PKMN" } else { w }).collect::<Vec<_>>().join(" ")
}

/// One line describing a section's steps, for a collapsed card.
pub fn summary(section: &Section) -> String {
    section.steps.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("  →  ") // monospace only: the arrow is in the monospace font
}

#[derive(Copy, Clone)]
pub enum Icon {
    Up,
    Down,
    Cross,
    /// Two overlapping squares: make a copy.
    Duplicate,
    /// A floppy disk: save.
    Save,
}

/// A small painted icon button (the default fonts lack arrow glyphs): a square button, cut as
/// every button is, as tall as the other controls.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str) -> bool {
    icon_button_response(ui, icon, tip).clicked()
}

/// [`icon_button`], giving its response (to open a menu under it).
pub fn icon_button_response(ui: &mut egui::Ui, icon: Icon, tip: &str) -> egui::Response {
    let resp = ui.add(theme::ghost("").width(theme::CONTROL_H)).on_hover_text(tip);
    let c = resp.rect.center();
    let color = if !ui.is_enabled() { theme::BORDER2 } else if resp.hovered() { theme::TEXT } else { theme::MUTED };
    let p = ui.painter();
    match icon {
        Icon::Up => {
            p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-5.0, 3.0), c + egui::vec2(5.0, 3.0), c + egui::vec2(0.0, -4.0)], color, egui::Stroke::NONE));
        }
        Icon::Down => {
            p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-5.0, -3.0), c + egui::vec2(5.0, -3.0), c + egui::vec2(0.0, 4.0)], color, egui::Stroke::NONE));
        }
        Icon::Cross => {
            p.line_segment([c + egui::vec2(-4.0, -4.0), c + egui::vec2(4.0, 4.0)], egui::Stroke::new(1.5, color));
            p.line_segment([c + egui::vec2(-4.0, 4.0), c + egui::vec2(4.0, -4.0)], egui::Stroke::new(1.5, color));
        }
        Icon::Duplicate => {
            // The front square whole, and of the one behind only what shows round it (the
            // button's fill is see-through, so the front can't hide it by painting over it).
            let stroke = egui::Stroke::new(1.3, color);
            let at = |x: f32, y: f32| c + egui::vec2(x, y);
            p.rect_stroke(egui::Rect::from_min_max(at(-2.0, -2.0), at(5.0, 5.0)), 1.0, stroke, egui::StrokeKind::Middle);
            p.line_segment([at(-5.0, -5.0), at(2.0, -5.0)], stroke);
            p.line_segment([at(2.0, -5.0), at(2.0, -2.0)], stroke);
            p.line_segment([at(-5.0, -5.0), at(-5.0, 2.0)], stroke);
            p.line_segment([at(-5.0, 2.0), at(-2.0, 2.0)], stroke);
        }
        Icon::Save => {
            // The disk's outline with its top-right corner cut, the shutter at the top and the
            // label at the bottom.
            let stroke = egui::Stroke::new(1.3, color);
            let at = |x: f32, y: f32| c + egui::vec2(x, y);
            let outline = vec![at(-5.0, -5.0), at(3.0, -5.0), at(5.0, -3.0), at(5.0, 5.0), at(-5.0, 5.0)];
            p.add(egui::Shape::closed_line(outline, stroke));
            p.rect_stroke(egui::Rect::from_min_max(at(-2.5, -5.0), at(2.0, -1.5)), 0.0, stroke, egui::StrokeKind::Middle);
            p.rect_filled(egui::Rect::from_min_max(at(-3.0, 1.5), at(3.0, 5.0)), 0.0, color);
        }
    }
    resp
}

/// A grip of dots to drag a row by, with the id `id`. Returns its response (for the drag).
fn drag_handle(ui: &mut egui::Ui, id: egui::Id, tip: &str) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, theme::CONTROL_H), egui::Sense::hover());
    let resp = ui.interact(rect, id, egui::Sense::drag()).on_hover_text(tip);
    let color = if resp.hovered() || resp.dragged() { theme::TEXT } else { theme::FAINT };
    for dx in [-2.5, 2.5] {
        for dy in [-5.0, 0.0, 5.0] {
            ui.painter().circle_filled(rect.center() + egui::vec2(dx, dy), 1.3, color);
        }
    }
    resp
}

// ---------------------------------------------------------------------------------------------
// Conditions

#[derive(Copy, Clone, PartialEq, Eq)]
enum Conn {
    And,
    Or,
}

/// Flatten a chain of one connective into (negated?, leaf) pairs. `None` if the condition mixes
/// `and` and `or` in a way rows cannot show.
fn flatten(e: &Expr) -> Option<(Conn, Vec<(bool, Expr)>)> {
    fn leaf(e: &Expr) -> Option<(bool, Expr)> {
        match e {
            Expr::Not(inner) if !matches!(**inner, Expr::And(..) | Expr::Or(..) | Expr::Not(..)) => Some((true, (**inner).clone())),
            Expr::And(..) | Expr::Or(..) | Expr::Not(..) => None,
            other => Some((false, other.clone())),
        }
    }
    fn chain(e: &Expr, conn: Conn, out: &mut Vec<(bool, Expr)>) -> bool {
        match (e, conn) {
            (Expr::And(a, b), Conn::And) | (Expr::Or(a, b), Conn::Or) => chain(a, conn, out) && chain(b, conn, out),
            _ => match leaf(e) {
                Some(l) => {
                    out.push(l);
                    true
                }
                None => false,
            },
        }
    }
    let conn = match e {
        Expr::Or(..) => Conn::Or,
        _ => Conn::And,
    };
    let mut out = Vec::new();
    chain(e, conn, &mut out).then_some((conn, out))
}

fn rebuild(conn: Conn, leaves: &[(bool, Expr)]) -> Expr {
    let mut it = leaves.iter().map(|(neg, e)| if *neg { Expr::Not(Box::new(e.clone())) } else { e.clone() });
    let first = it.next().unwrap_or(Expr::Const(true));
    it.fold(first, |acc, e| match conn {
        Conn::And => Expr::And(Box::new(acc), Box::new(e)),
        Conn::Or => Expr::Or(Box::new(acc), Box::new(e)),
    })
}

const KINDS: [&str; 23] = [
    "enemy move can KO me",
    "my move can KO enemy",
    "my move always KOs enemy",
    "HP %",
    "stat stage",
    "status is",
    "has / is",
    "enemy has used",
    "last move was",
    "weather is",
    "turns against this mon",
    "PP left of",
    "enemy PP left of",
    "weather turns left",
    "I outspeed enemy",
    "enemy outspeeds me",
    "enemy out is",
    "enemy's Pokémon is alive",
    "enemy just came in",
    "enemies left",
    "enemy is charging a move",
    "Mimic has copied",
    "I know move",
];

/// The kind "Mimic has copied", offered only to a Pokémon with Mimic.
const MIMICKED_KIND: usize = 21;

fn kind_of(e: &Expr) -> usize {
    match e {
        Expr::InKoRange { .. } => 0,
        Expr::CanKo { chance: 100.., .. } => 2,
        Expr::CanKo { .. } => 1,
        Expr::Cmp(Quantity::HpPercent(_), ..) => 3,
        Expr::Cmp(Quantity::Stage(..), ..) => 4,
        Expr::StatusIs(..) => 5,
        Expr::Flag(Who::Foe, Flag::Charging) => 20,
        Expr::Flag(..) => 6,
        Expr::Used(..) => 7,
        Expr::LastMoveIs(..) => 8,
        Expr::WeatherIs(..) => 9,
        Expr::Cmp(Quantity::TurnsHere, ..) => 10,
        Expr::Cmp(Quantity::Pp(_), ..) => 11,
        Expr::Cmp(Quantity::FoePp(_), ..) => 12,
        Expr::Cmp(Quantity::WeatherTurns, ..) => 13,
        Expr::Outspeeds(Who::Me) => 14,
        Expr::Outspeeds(Who::Foe) => 15,
        Expr::FoeIs(_) => 16,
        Expr::FoeAlive(_) => 17,
        Expr::FoeJustIn => 18,
        Expr::Cmp(Quantity::FoesLeft, ..) => 19,
        Expr::Mimicked(_) => 21,
        Expr::Knows(_) => 22,
        _ => usize::MAX,
    }
}

/// A new condition part of `kind`; `action` is the move used when it holds (an interrupt's).
fn default_leaf(kind: usize, ctx: &FormCtx, foe_moves: &[String], action: Option<&MoveRef>) -> Expr {
    let mine = ctx.my_moves.first().cloned().unwrap_or_default();
    let foe = foe_moves.first().cloned().unwrap_or_default();
    match kind {
        0 => Expr::InKoRange { mv: (!foe.is_empty()).then(|| MoveRef::new(&foe)), crit: false },
        1 => Expr::CanKo { mv: MoveRef::new(&mine), crit: false, chance: 0 },
        2 => Expr::CanKo { mv: MoveRef::new(&mine), crit: false, chance: 100 },
        3 => Expr::Cmp(Quantity::HpPercent(Who::Me), CmpOp::Lt, Quantity::Literal(50)),
        4 => Expr::Cmp(Quantity::Stage(Who::Me, Stat::Atk), CmpOp::Lt, Quantity::Literal(2)),
        5 => ctx.status_default(action),
        6 => Expr::Flag(Who::Foe, Flag::Reflect),
        7 => Expr::Used(Who::Foe, MoveRef::new(&foe)),
        8 => Expr::LastMoveIs(Who::Foe, MoveRef::new(&foe)),
        9 => Expr::WeatherIs(WeatherKind::Rain),
        10 => Expr::Cmp(Quantity::TurnsHere, CmpOp::Ge, Quantity::Literal(3)),
        11 => Expr::Cmp(Quantity::Pp(MoveRef::new(&mine)), CmpOp::Gt, Quantity::Literal(0)),
        12 => Expr::Cmp(Quantity::FoePp(MoveRef::new(&foe)), CmpOp::Eq, Quantity::Literal(0)),
        14 => Expr::Outspeeds(Who::Me),
        15 => Expr::Outspeeds(Who::Foe),
        16 => Expr::FoeIs(first_foe(ctx)),
        17 => Expr::FoeAlive(first_foe(ctx)),
        18 => Expr::FoeJustIn,
        19 => Expr::Cmp(Quantity::FoesLeft, CmpOp::Gt, Quantity::Literal(1)),
        20 => Expr::Flag(Who::Foe, Flag::Charging),
        21 => Expr::Mimicked(ctx.mimic_moves.first().or(foe_moves.first()).map(|m| MoveRef::new(m))),
        22 => Expr::Knows(MoveRef::new(ctx.mimic_moves.first().unwrap_or(&mine))),
        _ => Expr::Cmp(Quantity::WeatherTurns, CmpOp::Eq, Quantity::Literal(1)),
    }
}

/// The trainer's first Pokémon, for a new "enemy out is" or "is alive" part.
fn first_foe(ctx: &FormCtx) -> Target {
    ctx.foes.first().map_or(Target::Slot(1), |(s, _)| Target::Species(s.clone()))
}

/// One of the trainer's Pokémon: by species, or (for a species the trainer has more than once)
/// by party slot as well.
fn foe_combo(ui: &mut egui::Ui, id: egui::Id, t: &mut Target, ctx: &FormCtx) -> bool {
    let mut options: Vec<Target> = Vec::new();
    for (s, _) in &ctx.foes {
        if !options.iter().any(|o| matches!(o, Target::Species(n) if n.eq_ignore_ascii_case(s))) {
            options.push(Target::Species(s.clone()));
        }
    }
    for (i, (s, _)) in ctx.foes.iter().enumerate() {
        if ctx.foes.iter().filter(|(x, _)| x.eq_ignore_ascii_case(s)).count() > 1 {
            options.push(Target::Slot(i as u8 + 1));
        }
    }
    let same = |a: &Target, b: &Target| match (a, b) {
        (Target::Species(x), Target::Species(y)) => sim::backend::normalize(x) == sim::backend::normalize(y),
        (a, b) => a == b,
    };
    if !options.iter().any(|o| same(o, t)) {
        options.push(t.clone());
    }
    let label = |o: &Target| match o {
        Target::Slot(n) => match ctx.foes.get(*n as usize - 1) {
            Some((s, _)) => format!("#{n} {s}"),
            None => format!("#{n}"),
        },
        o => o.to_string(),
    };
    let list: Vec<(u16, String)> = options.iter().enumerate().map(|(i, o)| (i as u16, label(o))).collect();
    let now = options.iter().position(|o| same(o, t)).unwrap_or(0) as u16;
    let mut value = now;
    let changed = crate::mon_edit::search_combo(ui, id, &label(&options[now as usize]), &list, &mut value, 130.0, now);
    if changed && value != now {
        *t = options[value as usize].clone();
        return true;
    }
    false
}

fn who_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, w: &mut Who) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).selected_text(if *w == Who::Me { "my" } else { "enemy's" }).width(70.0).show_ui(ui, |ui| {
        changed |= ui.selectable_value(w, Who::Me, "my").changed();
        changed |= ui.selectable_value(w, Who::Foe, "enemy's").changed();
    });
    changed
}

fn op_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, op: &mut CmpOp) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).selected_text(op.symbol()).width(45.0).show_ui(ui, |ui| {
        for o in [CmpOp::Lt, CmpOp::Le, CmpOp::Eq, CmpOp::Ne, CmpOp::Ge, CmpOp::Gt] {
            changed |= ui.selectable_value(op, o, o.symbol()).changed();
        }
    });
    changed
}

fn literal(ui: &mut egui::Ui, q: &mut Quantity, range: std::ops::RangeInclusive<i64>, suffix: &str) -> bool {
    if !matches!(q, Quantity::Literal(_)) {
        *q = Quantity::Literal(0);
    }
    let Quantity::Literal(v) = q else { unreachable!() };
    theme::stepper(ui, v, range, "", suffix)
}

/// A stat stage to compare against: one click among −6 to +6.
fn stage_literal(ui: &mut egui::Ui, q: &mut Quantity) -> bool {
    if !matches!(q, Quantity::Literal(_)) {
        *q = Quantity::Literal(0);
    }
    let Quantity::Literal(v) = q else { unreachable!() };
    theme::stage_toggle(ui, v, -6..=6)
}

fn leaf_ui(ui: &mut egui::Ui, id: egui::Id, leaf: &mut Expr, ctx: &FormCtx, foe_moves: &[String], action: Option<&MoveRef>) -> bool {
    let mut changed = false;
    let mut kind = kind_of(leaf);
    let label = KINDS.get(kind).copied().unwrap_or("(custom)");
    egui::ComboBox::from_id_salt(id.with("kind")).selected_text(label).width(170.0).show_ui(ui, |ui| {
        for (i, k) in KINDS.iter().enumerate() {
            if i == MIMICKED_KIND && ctx.mimic_moves.is_empty() && kind != i {
                continue;
            }
            if ui.selectable_value(&mut kind, i, *k).changed() {
                *leaf = default_leaf(i, ctx, foe_moves, action);
                changed = true;
            }
        }
    });
    match leaf {
        Expr::InKoRange { mv, crit } => {
            let mut opts = vec!["any".to_string()];
            opts.extend(foe_moves.iter().cloned());
            let mut m = mv.clone().unwrap_or_else(|| MoveRef::new("any"));
            if move_combo(ui, id.with("ko"), &mut m, &opts) {
                *mv = (!m.name.eq_ignore_ascii_case("any")).then_some(m);
                changed = true;
            }
            changed |= ui.checkbox(crit, "counting a crit").changed();
        }
        Expr::CanKo { mv, crit, chance } => {
            changed |= move_combo(ui, id.with("canko"), mv, &ctx.my_moves);
            changed |= ui.checkbox(crit, "with a crit").changed();
            if *chance < 100 {
                ui.label("chance at least").on_hover_text(
                    "How likely the move's damage roll (and, for a multi-hit move, its number of hits) is to KO.                      0% means any chance at all: the highest roll KOs.",
                );
                let mut v = *chance as i64;
                if theme::stepper(ui, &mut v, 0..=99, "", "%") {
                    *chance = v as u8;
                    changed = true;
                }
            }
        }
        Expr::Cmp(Quantity::HpPercent(w), op, rhs) => {
            changed |= who_combo(ui, id.with("who"), w);
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=100, "%");
        }
        Expr::Cmp(Quantity::Stage(w, stat), op, rhs) => {
            changed |= who_combo(ui, id.with("who"), w);
            changed |= stat_toggle(ui, stat);
            changed |= op_combo(ui, id.with("op"), op);
            changed |= stage_literal(ui, rhs);
        }
        Expr::StatusIs(w, s) => {
            changed |= who_combo(ui, id.with("who"), w);
            egui::ComboBox::from_id_salt(id.with("st")).selected_text(s.name()).width(60.0).show_ui(ui, |ui| {
                for k in [StatusKind::Par, StatusKind::Slp, StatusKind::Psn, StatusKind::Brn, StatusKind::Frz, StatusKind::Any, StatusKind::None] {
                    let r = ui.selectable_value(s, k, k.name());
                    let r = if k == StatusKind::Any { r.on_hover_text("any of par, slp, psn, brn, frz (what Rest cures)") } else { r };
                    changed |= r.changed();
                }
            });
        }
        Expr::Flag(Who::Foe, Flag::Charging) => {
            ui.label(egui::RichText::new("hits next turn").color(theme::MUTED)).on_hover_text(concat!(
                "The enemy Pokémon spent this turn charging a two-turn move (Solar Beam, Razor Wind, Skull Bash, Sky Attack, ",
                "Fly, Dig, Dive, Bounce, Shadow Force) and lets it loose next turn: the turn to use Protect or Detect. ",
                "Fly, Dig, Dive, Bounce and Shadow Force also hide it: \"has / is\" semi_invulnerable for just those.",
            ));
        }
        Expr::Flag(w, f) => {
            changed |= who_combo(ui, id.with("who"), w);
            egui::ComboBox::from_id_salt(id.with("flag")).selected_text(f.name()).width(110.0).show_ui(ui, |ui| {
                for k in Flag::ALL {
                    changed |= ui.selectable_value(f, k, k.name()).changed();
                }
            });
        }
        Expr::Used(_, m) => changed |= move_combo(ui, id.with("used"), m, foe_moves),
        Expr::LastMoveIs(w, m) => {
            changed |= who_combo(ui, id.with("who"), w);
            let opts = if *w == Who::Me { &ctx.my_moves[..] } else { foe_moves };
            changed |= move_combo(ui, id.with("last"), m, opts);
        }
        Expr::WeatherIs(k) => {
            egui::ComboBox::from_id_salt(id.with("w")).selected_text(k.name()).width(60.0).show_ui(ui, |ui| {
                for w in [WeatherKind::Rain, WeatherKind::Sun, WeatherKind::Sand, WeatherKind::Hail, WeatherKind::None] {
                    changed |= ui.selectable_value(k, w, w.name()).changed();
                }
            });
        }
        Expr::Cmp(Quantity::TurnsHere, op, rhs) => {
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=100, "");
        }
        Expr::Cmp(Quantity::Pp(m), op, rhs) => {
            changed |= move_combo(ui, id.with("pp"), m, &ctx.my_moves);
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=64, "");
        }
        Expr::Cmp(Quantity::FoePp(m), op, rhs) => {
            changed |= move_combo(ui, id.with("foepp"), m, foe_moves);
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=64, "");
        }
        Expr::Cmp(Quantity::WeatherTurns, op, rhs) => {
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=8, "");
        }
        Expr::Outspeeds(_) => {
            let tip = concat!(
                "Moves first when both sides use moves of the same priority, by the game's own turn order: ",
                "speed with its stage, paralysis, items and abilities (and Trick Room in Generation 4). ",
                "A speed tie, which the game settles at random, counts for neither side; Quick Claw's chance does not count.",
            );
            ui.label(egui::RichText::new("same-priority moves").color(theme::MUTED)).on_hover_text(tip);
        }
        Expr::FoeIs(t) => changed |= foe_combo(ui, id.with("foeis"), t, ctx),
        Expr::FoeAlive(t) => {
            changed |= foe_combo(ui, id.with("alive"), t, ctx);
            ui.label(egui::RichText::new("out or in the party").color(theme::MUTED))
                .on_hover_text("Has HP left, whether it is out now or still waiting. Pick \"not\" for one that has fainted.");
        }
        Expr::FoeJustIn => {
            ui.label(egui::RichText::new("first move against it").color(theme::MUTED)).on_hover_text(
                "The enemy Pokémon out has just come in, sent out or dragged out by Roar or Whirlwind: this is the first move chosen against it.",
            );
        }
        Expr::Mimicked(mv) => {
            let mut opts = vec!["any move".to_string()];
            opts.extend(ctx.mimic_moves.iter().cloned());
            let mut m = mv.clone().unwrap_or_else(|| MoveRef::new("any move"));
            if move_combo(ui, id.with("mimicked"), &mut m, &opts) {
                *mv = (!m.name.eq_ignore_ascii_case("any move")).then_some(m);
                changed = true;
            }
            ui.label(egui::RichText::new("for the rest of the battle").color(theme::MUTED)).on_hover_text(
                "Mimic has copied this move, which now sits in Mimic's slot until the battle ends (or my Pokémon leaves the field). \
                 In Generation 1 the strategy picks the move (Mimic(Leer)); later, Mimic copies the enemy's last move.",
            );
        }
        Expr::Knows(m) => {
            let opts: Vec<String> = ctx.my_moves.iter().chain(&ctx.mimic_moves).cloned().collect();
            changed |= move_combo(ui, id.with("knows"), m, &opts);
            ui.label(egui::RichText::new("right now").color(theme::MUTED))
                .on_hover_text("One of my moves right now is this one, a move Mimic copied included.");
        }
        Expr::Cmp(Quantity::FoesLeft, op, rhs) => {
            changed |= op_combo(ui, id.with("op"), op);
            changed |= literal(ui, rhs, 0..=6, "");
            ui.label(egui::RichText::new("counting the one out").color(theme::MUTED))
                .on_hover_text("Enemy Pokémon with HP left, the one out included: above 1, the one out is not their last.");
        }
        other => {
            ui.monospace(other.to_string());
        }
    }
    changed
}

/// Edit a condition as rows joined by one connective; falls back to a text field when the
/// condition is too nested for rows. `action` is the move used when it holds (an interrupt's);
/// `lead` is the first row's word ("when", "until"); `tail` adds to the end of a row (given its
/// index), e.g. "→ use Rest" on the first.
#[allow(clippy::too_many_arguments)]
fn condition_ui(
    ui: &mut egui::Ui,
    id: egui::Id,
    cond: &mut Expr,
    ctx: &FormCtx,
    foe_moves: &[String],
    action: Option<&MoveRef>,
    lead: &str,
    tail: &mut dyn FnMut(&mut egui::Ui, usize) -> bool,
) -> bool {
    let Some((mut conn, mut leaves)) = flatten(cond) else {
        // The text is kept as typed, not made again from the condition each frame (that threw
        // away whatever did not parse yet, a half-typed word or a space, and reformatted the
        // rest under the cursor). It takes effect when the typing ends: Enter, Tab or a click
        // elsewhere. Text that does not parse stays as typed, with the reason, until it does or
        // the condition is changed some other way.
        let now = cond.to_string();
        let key = id.with("condition-text");
        let mut text = ui.data(|d| d.get_temp::<(String, String)>(key)).filter(|(over, _)| *over == now).map(|(_, t)| t).unwrap_or_else(|| now.clone());
        let mut changed = false;
        let mut applied = false;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(14.0);
            ui.label(egui::RichText::new(lead).color(theme::MUTED));
            let r = ui.add(theme::text_field(&mut text).desired_width(360.0));
            if !r.has_focus() && text != now {
                match strategy::parse::parse_expr(&text, 0) {
                    Ok(e) => {
                        *cond = e;
                        changed = true;
                        applied = true;
                    }
                    Err(e) => {
                        ui.label(egui::RichText::new(format!("not used yet: {}", e.message)).size(12.0).color(theme::BAD));
                    }
                }
            }
            changed |= tail(ui, 0);
        });
        ui.data_mut(|d| {
            if applied || text == now {
                d.remove::<(String, String)>(key);
            } else {
                d.insert_temp(key, (now, text));
            }
        });
        return changed;
    };
    let mut changed = false;
    let mut remove = None;
    let count = leaves.len();
    for (i, (neg, leaf)) in leaves.iter_mut().enumerate() {
        // Wraps rather than running on under the row's buttons on the right.
        ui.horizontal_wrapped(|ui| {
            ui.add_space(14.0);
            // One click picks the word that joins this part on: "when" or "when not" first, then
            // "and", "and not", "or" or "or not" (one connective for the whole condition).
            let words: Vec<(Conn, bool, String)> = if i == 0 {
                vec![(Conn::And, false, lead.to_string()), (Conn::And, true, format!("{lead} not"))]
            } else {
                [(Conn::And, false, "and"), (Conn::And, true, "and not"), (Conn::Or, false, "or"), (Conn::Or, true, "or not")].map(|(c, n, w)| (c, n, w.to_string())).to_vec()
            };
            let items: Vec<(String, bool)> = words.iter().map(|(c, n, w)| (w.clone(), *neg == *n && (i == 0 || conn == *c))).collect();
            if let Some(k) = theme::segmented(ui, &items) {
                let (c, n) = (words[k].0, words[k].1);
                if *neg != n || (i > 0 && conn != c) {
                    *neg = n;
                    if i > 0 {
                        conn = c;
                    }
                    changed = true;
                }
            }
            changed |= leaf_ui(ui, id.with(("leaf", i)), leaf, ctx, foe_moves, action);
            changed |= tail(ui, i);
            if count > 1 && icon_button(ui, Icon::Cross, "remove this part") {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        leaves.remove(i);
        changed = true;
    }
    if ui.add(theme::dashed("+ and / or")).on_hover_text("add another part to this condition").clicked() {
        leaves.push((false, default_leaf(0, ctx, foe_moves, action)));
        changed = true;
    }
    if changed {
        *cond = rebuild(conn, &leaves);
    }
    changed
}

/// "Count as lost when …": the `lose when` rules of a section, or of the whole battle.
pub fn loss_rules_ui(ui: &mut egui::Ui, id: egui::Id, rules: &mut Vec<LossRule>, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let mut changed = false;
    if !rules.is_empty() {
        theme::caption(ui, "Count as lost when · checked every frame: the battle stops there and counts as a loss, so its length stops counting too");
    }
    let mut remove = None;
    for (i, rule) in rules.iter_mut().enumerate() {
        theme::well().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let w = (ui.available_width() - 30.0).max(200.0);
                ui.allocate_ui_with_layout(egui::vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    let mut lost = |ui: &mut egui::Ui, row: usize| {
                        if row == 0 {
                            ui.label(egui::RichText::new("then count as lost").color(theme::BAD).bold());
                        }
                        false
                    };
                    changed |= condition_ui(ui, id.with(i), &mut rule.cond, ctx, foe_moves, None, "when", &mut lost);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if icon_button(ui, Icon::Cross, "remove this rule") {
                        remove = Some(i);
                    }
                });
            });
        });
    }
    if let Some(i) = remove {
        rules.remove(i);
        changed = true;
    }
    let b = ui.add(theme::dashed("+ count as lost when …"));
    if b.on_hover_text("stop the battle and count it as a loss once something happens that means it is lost anyway (the enemy uses Sunny Day, your HP falls under half, ...)").clicked() {
        rules.push(LossRule { cond: Expr::Cmp(Quantity::HpPercent(Who::Me), CmpOp::Lt, Quantity::Literal(50)), line: 0 });
        changed = true;
    }
    changed
}

/// What a `learn` rule's dropdown shows for it.
fn learn_choice_text(slot: Option<&LearnSlot>) -> String {
    match slot {
        None | Some(LearnSlot::Skip) => "don't learn".into(),
        Some(LearnSlot::Over(m)) => format!("learn it over {}", m.name),
        Some(LearnSlot::Slot(n)) => format!("learn it in slot {n}"),
    }
}

/// Level-up moves: for each move my Pokémon learns from its level now (and any other move a
/// `learn` line names), whether to learn it when every slot is full, and over which move.
pub fn learn_rules_ui(ui: &mut egui::Ui, id: egui::Id, rules: &mut Vec<LearnRule>, ctx: &FormCtx) -> bool {
    let mut changed = false;
    theme::caption(
        ui,
        "Level-up moves · a move a level-up offers with every slot full is learned only as set here; once learned it can be used like the rest (it shows on every card)",
    );
    if !ctx.can_forget {
        ui.label(
            egui::RichText::new("In this game the simulator cannot pick the move to forget yet, so such a move is not learned (one going into an empty slot is).")
                .size(12.0)
                .color(theme::WARN),
        );
    }
    if ctx.start_moves.len() < 4 {
        ui.label(
            egui::RichText::new(format!("{} of 4 slots are empty: the next new move goes into one without asking.", 4 - ctx.start_moves.len()))
                .size(12.0)
                .color(theme::MUTED),
        );
    }
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    // The upcoming moves within ten levels, any with a rule, and the rules for other moves.
    let mut rows: Vec<(Option<u8>, String)> = ctx
        .learnable
        .iter()
        .filter(|(l, m)| *l <= ctx.level.saturating_add(10) || rules.iter().any(|r| same(&r.mv.name, m)))
        .map(|(l, m)| (Some(*l), m.clone()))
        .collect();
    for r in rules.iter() {
        if !rows.iter().any(|(_, m)| same(m, &r.mv.name)) {
            rows.push((None, r.mv.name.clone()));
        }
    }
    let later = ctx.learnable.len() - rows.iter().filter(|(l, _)| l.is_some()).count();
    let mut remove: Option<usize> = None;
    for (level, name) in &rows {
        let at = rules.iter().position(|r| same(&r.mv.name, name));
        ui.horizontal(|ui| {
            let lv = level.map(|l| format!("L{l}")).unwrap_or_else(|| "L?".into());
            ui.label(egui::RichText::new(lv).monospace().size(12.5).color(theme::MUTED));
            ui.add_sized([130.0, 20.0], egui::Label::new(egui::RichText::new(name).bold()).truncate());
            let current = at.map(|i| &rules[i].slot);
            let learns = matches!(current, Some(LearnSlot::Over(_) | LearnSlot::Slot(_)));
            let mut pick: Option<Option<LearnSlot>> = None;
            ui.scope(|ui| {
                if learns {
                    ui.visuals_mut().override_text_color = Some(theme::accent());
                }
                egui::ComboBox::from_id_salt(id.with(("learn", name.as_str()))).selected_text(learn_choice_text(current)).width(190.0).show_ui(ui, |ui| {
                    if ui.selectable_label(!learns, "don't learn").clicked() {
                        pick = Some(None);
                    }
                    // Over one of the moves known then: those at the start and those other rules teach.
                    let mut over: Vec<String> = ctx.start_moves.clone();
                    over.extend(rules.iter().filter(|r| !matches!(r.slot, LearnSlot::Skip) && !same(&r.mv.name, name)).map(|r| r.mv.name.clone()));
                    for m in over {
                        let on = matches!(current, Some(LearnSlot::Over(o)) if same(&o.name, &m));
                        if ui.selectable_label(on, format!("learn it over {m}")).clicked() {
                            pick = Some(Some(LearnSlot::Over(MoveRef::new(&m))));
                        }
                    }
                    for n in 1..=4u8 {
                        let on = matches!(current, Some(LearnSlot::Slot(k)) if *k == n);
                        if ui.selectable_label(on, format!("learn it in slot {n}")).clicked() {
                            pick = Some(Some(LearnSlot::Slot(n)));
                        }
                    }
                });
            });
            match (pick, at) {
                (Some(Some(slot)), Some(i)) => {
                    rules[i].slot = slot;
                    changed = true;
                }
                (Some(Some(slot)), None) => {
                    rules.push(LearnRule { mv: MoveRef::new(name), slot, line: 0 });
                    changed = true;
                }
                // Not learning it is what happens without a rule.
                (Some(None), Some(i)) => remove = Some(i),
                _ => {}
            }
            if level.is_none() && at.is_some() {
                ui.label(egui::RichText::new("not one it learns by levelling up from here").size(11.5).color(theme::WARN));
            }
        });
    }
    if let Some(i) = remove {
        rules.remove(i);
        changed = true;
    }
    if rows.is_empty() {
        ui.label(egui::RichText::new("It learns no more moves by levelling up.").size(12.0).color(theme::FAINT));
    } else if later > 0 {
        let next: Vec<String> = ctx.learnable.iter().filter(|(_, m)| !rows.iter().any(|(_, r)| same(r, m))).take(3).map(|(l, m)| format!("L{l} {m}")).collect();
        ui.label(egui::RichText::new(format!("{later} more later ({}{})", next.join(", "), if later > 3 { ", …" } else { "" })).size(11.5).color(theme::FAINT));
    }
    changed
}

// ---------------------------------------------------------------------------------------------
// Steps and sections

const REPEATS: [&str; 5] = ["once (last: until KO)", "N times", "until KO", "until stat stage", "until condition"];

fn repeat_kind(r: &Repeat) -> usize {
    match r {
        Repeat::Once => 0,
        Repeat::Times(_) => 1,
        Repeat::UntilKo => 2,
        Repeat::ToStage(..) => 3,
        Repeat::Until(_) => 4,
    }
}

fn step_ui(ui: &mut egui::Ui, id: egui::Id, step: &mut Step, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let mut changed = false;
    // Wraps when the card is narrow (the text open beside it).
    ui.horizontal_wrapped(|ui| {
        if action_combo(ui, id.with("mv"), &mut step.action, ctx, foe_moves) {
            step.retrap &= is_trapping_move(&step.action.name);
            changed = true;
        }
        // Moves used in turn with the first: "Curse then Protect" is Curse, Protect, Curse, ...
        let mut remove_alt = None;
        for (k, m) in step.alternate.iter_mut().enumerate() {
            ui.label(egui::RichText::new("then").color(theme::MUTED));
            changed |= action_combo(ui, id.with(("alt", k)), m, ctx, foe_moves);
            if icon_button(ui, Icon::Cross, "stop using this move in turn") {
                remove_alt = Some(k);
            }
        }
        if let Some(k) = remove_alt {
            step.alternate.remove(k);
            changed = true;
        }
        if ui
            .add(theme::dashed("+ in turn with"))
            .on_hover_text("use another move in turn with this one: Curse, Protect, Curse, Protect, ... (\"once\" and \"N times\" count rounds)")
            .clicked()
        {
            let unused = ctx.my_moves.iter().find(|o| !step.moves().any(|m| m.name.eq_ignore_ascii_case(o)));
            if let Some(o) = unused.or(ctx.my_moves.first()) {
                step.alternate.push(MoveRef::new(o));
                step.retrap = false;
                changed = true;
            }
        }
        let mut k = repeat_kind(&step.repeat);
        egui::ComboBox::from_id_salt(id.with("rep")).selected_text(REPEATS[k]).width(150.0).show_ui(ui, |ui| {
            for (i, r) in REPEATS.iter().enumerate() {
                if ui.selectable_value(&mut k, i, *r).changed() {
                    step.repeat = match i {
                        0 => Repeat::Once,
                        1 => Repeat::Times(2),
                        2 => Repeat::UntilKo,
                        3 => ctx.stage_default(step),
                        _ => Repeat::Until(default_leaf(6, ctx, foe_moves, None)),
                    };
                    changed = true;
                }
            }
        });
        match &mut step.repeat {
            Repeat::Times(n) => {
                let mut v = *n as i64;
                if theme::stepper(ui, &mut v, 1..=64, "x", "") {
                    *n = v as u32;
                    changed = true;
                }
            }
            Repeat::ToStage(who, stat, n) => {
                if who_toggle(ui, who) {
                    // Mine is raised and the enemy's lowered, to start with.
                    *n = if *who == Who::Foe { -n.abs() } else { n.abs() };
                    changed = true;
                }
                let mut s = stat.unwrap_or(Stat::Atk);
                changed |= stat_toggle(ui, &mut s);
                *stat = Some(s);
                ui.label(egui::RichText::new("to").color(theme::MUTED));
                let mut v = *n as i64;
                if theme::stage_toggle(ui, &mut v, (-6..=6).filter(|&v| v != 0)) {
                    *n = v as i8;
                    changed = true;
                }
            }
            _ => {}
        }
        if step.alternate.is_empty() && (step.retrap || is_trapping_move(&step.action.name)) {
            changed |= ui
                .checkbox(&mut step.retrap, "reuse when the trap wears off")
                .on_hover_text("once this step is done, use the move again whenever the enemy it held gets free (the steps wait, like an interrupt)")
                .changed();
        }
    });
    if let Repeat::Until(cond) = &mut step.repeat {
        changed |= condition_ui(ui, id.with("until"), cond, ctx, foe_moves, None, "until", &mut |_, _| false);
    }
    changed
}

// ---------------------------------------------------------------------------------------------
// Variants from a step

/// Variants asked for from a step's menu: the strategy once per entry, with the section for
/// `target` replaced by the entry's (named by its label, "Withdraw x3"). Taken by the app with
/// [`take_sweep`], once the cards are drawn.
#[derive(Clone)]
pub struct Sweep {
    pub target: Target,
    pub sections: Vec<(String, Section)>,
}

fn sweep_id() -> egui::Id {
    egui::Id::new("step-sweep")
}

/// The variants asked for this frame, if any.
pub fn take_sweep(ctx: &egui::Context) -> Option<Sweep> {
    ctx.data_mut(|d| d.remove_temp::<Option<Sweep>>(sweep_id())).flatten()
}

enum SweepAct {
    Make(Vec<(String, Section)>),
    CopyStep,
}

/// What a step's variants change: how many times it is used, or the stage it takes a stat to.
#[derive(Clone, Copy, PartialEq)]
enum SweepBy {
    Times,
    Stage,
}

/// The sections for each value from `lo` to `hi`: step `i` used that many times (`SweepBy::Times`)
/// or until that stage (`SweepBy::Stage`: below 0 if the step's is); 0 leaves the step out (not when it is the only one).
/// The value the step has now gets one too, so every value in the range has its own variant.
fn sweep_sections(section: &Section, i: usize, by: SweepBy, lo: i64, hi: i64) -> Vec<(String, Section)> {
    let Some(step) = section.steps.get(i) else { return vec![] };
    let name = display_name(&step.action.name);
    let name = step.alternate.iter().fold(name, |n, m| format!("{n}/{}", display_name(&m.name)));
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let (who, stat, down) = match &step.repeat {
        Repeat::ToStage(w, s, n) => (*w, *s, *n < 0),
        _ => (Who::Me, None, false),
    };
    let sign = if down { "-" } else { "+" };
    (lo..=hi)
        .filter_map(|v| {
            let mut sec = section.clone();
            if v == 0 {
                if sec.steps.len() < 2 {
                    return None;
                }
                sec.steps.remove(i);
            }
            let label = match by {
                SweepBy::Times => format!("{name} x{v}"),
                SweepBy::Stage if v == 0 => format!("{name} to 0"),
                SweepBy::Stage => format!("{name} to {sign}{v}"),
            };
            if v == 0 {
                return Some((label, sec));
            }
            let repeat = match by {
                SweepBy::Times => Repeat::Times(v as u32),
                SweepBy::Stage => Repeat::ToStage(who, stat, if down { -v as i8 } else { v as i8 }),
            };
            sec.steps[i].repeat = repeat;
            Some((label, sec))
        })
        .collect()
}

/// A step's variants menu: a range of how many times to use it (or of the stage to take a stat
/// to), a variant of the strategy for each; or a copy of the step.
fn sweep_menu(ui: &mut egui::Ui, id: egui::Id, section: &Section, i: usize) -> Option<SweepAct> {
    let step = section.steps.get(i)?;
    let mut out = None;
    let staged = matches!(step.repeat, Repeat::ToStage(..));
    let by_key = id.with("by");
    let mut by: SweepBy = ui.data(|d| d.get_temp(by_key)).unwrap_or(if staged { SweepBy::Stage } else { SweepBy::Times });
    let name = display_name(&step.action.name);
    ui.label(egui::RichText::new("Variants of this strategy, one for each").size(12.0).color(theme::MUTED));
    if staged {
        if let Some(k) = theme::segmented(ui, &[("stage".to_string(), by == SweepBy::Stage), ("number of uses".to_string(), by == SweepBy::Times)]) {
            by = if k == 0 { SweepBy::Stage } else { SweepBy::Times };
        }
    }
    // Where the range starts out: 0 up to two more than now (x4: 0 to 6; a stage: 0 to 6).
    let (now, max) = match (&step.repeat, by) {
        (Repeat::Times(n), SweepBy::Times) => (*n as i64, 64),
        (Repeat::ToStage(_, _, n), SweepBy::Stage) => (n.abs() as i64, 6),
        (_, SweepBy::Stage) => (2, 6),
        _ => (1, 64),
    };
    let range_key = id.with(("range", by == SweepBy::Stage));
    let default = match by {
        SweepBy::Times => (0, (now + 2).max(6).min(max)),
        SweepBy::Stage => (0, 6),
    };
    let (mut lo, mut hi): (i64, i64) = ui.data(|d| d.get_temp(range_key)).unwrap_or(default);
    ui.horizontal(|ui| {
        match by {
            SweepBy::Times => ui.label(format!("{name} used")),
            SweepBy::Stage if matches!(step.repeat, Repeat::ToStage(_, _, n) if n < 0) => ui.label(format!("{name} down to stage -")),
            SweepBy::Stage => ui.label(format!("{name} up to stage +")),
        };
        theme::stepper(ui, &mut lo, 0..=max, "", "");
        ui.label("to");
        theme::stepper(ui, &mut hi, 0..=max, "", "");
        if by == SweepBy::Times {
            ui.label("times");
        }
    });
    ui.data_mut(|d| {
        d.insert_temp(by_key, by);
        d.insert_temp(range_key, (lo, hi));
    });
    let sections = sweep_sections(section, i, by, lo, hi);
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let note = if names.is_empty() { "Nothing in that range.".to_string() } else { format!("{} (0 leaves the step out; this variant keeps its name)", names.join(", ")) };
    ui.add(egui::Label::new(egui::RichText::new(note).size(11.5).color(theme::FAINT)).wrap());
    let label = format!("Make {} variant{}", sections.len(), if sections.len() == 1 { "" } else { "s" });
    if ui.add_enabled(!sections.is_empty(), theme::action(&label)).on_hover_text("Each is added to this battle's variants, named for what it changes; you stay on this one. Compare them on 4 Test.").clicked() {
        out = Some(SweepAct::Make(sections));
        ui.close();
    }
    ui.separator();
    if ui.button("Copy this step").on_hover_text("The same step again, just after this one").clicked() {
        out = Some(SweepAct::CopyStep);
        ui.close();
    }
    out
}

/// Which list of interrupts: the whole battle's, or the section for one enemy.
#[derive(Clone, Debug, PartialEq)]
pub enum IntList {
    Every,
    Section(Target),
}

impl IntList {
    fn same(&self, other: &IntList) -> bool {
        match (self, other) {
            (IntList::Section(Target::Species(a)), IntList::Section(Target::Species(b))) => a.eq_ignore_ascii_case(b),
            (a, b) => a == b,
        }
    }

    fn of<'a>(&self, s: &'a mut Strategy) -> Option<&'a mut Vec<Interrupt>> {
        match self {
            IntList::Every => Some(&mut s.interrupts),
            IntList::Section(_) => s.sections.iter_mut().find(|sec| self.same(&IntList::Section(sec.target.clone()))).map(|sec| &mut sec.interrupts),
        }
    }
}

/// What is carried while an interrupt is dragged by its handle.
#[derive(Clone)]
pub struct IntDrag {
    pub from: IntList,
    pub index: usize,
}

/// An interrupt let go of this frame: moved (with Alt held, copied) from `from`'s `index` to
/// before `at` in `to` (`at` past the end: last). Carried out by [`apply_int_drop`] once the whole
/// form is drawn, since the two lists can be in different cards.
#[derive(Clone, Debug, PartialEq)]
pub struct IntDrop {
    pub from: IntList,
    pub index: usize,
    pub to: IntList,
    pub at: usize,
    pub copy: bool,
}

fn drop_id() -> egui::Id {
    egui::Id::new("interrupt-drop")
}

/// If an interrupt being dragged is let go of now, note that it goes to `at` in `to`, for
/// [`take_int_drop`]. The caller checks the pointer is over the place that takes it.
pub fn release_int_drag(ui: &egui::Ui, to: IntList, at: usize) {
    if !ui.input(|i| i.pointer.any_released()) {
        return;
    }
    let Some(drag) = egui::DragAndDrop::take_payload::<IntDrag>(ui.ctx()) else { return };
    let copy = ui.input(|i| i.modifiers.alt);
    let drop = IntDrop { from: drag.from.clone(), index: drag.index, to, at, copy };
    ui.ctx().data_mut(|d| d.insert_temp(drop_id(), Some(drop)));
}

/// A whole card taking a dragged interrupt (it goes last there): for a closed card, or the
/// pointer outside its list. Call once the card is drawn, with the card's response.
pub fn card_int_drop(ui: &egui::Ui, card: &egui::Response, to: IntList) {
    if !egui::DragAndDrop::has_payload_of_type::<IntDrag>(ui.ctx()) || !card.contains_pointer() {
        return;
    }
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, card.id.with("drop")));
    painter.rect_stroke(card.rect, 10.0, egui::Stroke::new(2.0, theme::accent()), egui::StrokeKind::Inside);
    release_int_drag(ui, to, usize::MAX);
}

/// The interrupt let go of this frame, if any (see [`apply_int_drop`]).
pub fn take_int_drop(ctx: &egui::Context) -> Option<IntDrop> {
    ctx.data_mut(|d| d.remove_temp::<Option<IntDrop>>(drop_id())).flatten()
}

/// Carry out a drop. Returns true if the strategy changed.
pub fn apply_int_drop(s: &mut Strategy, d: &IntDrop) -> bool {
    let same = d.from.same(&d.to);
    // Let go of just above or below itself: nothing moves.
    if same && !d.copy && (d.at == d.index || d.at == d.index + 1) {
        return false;
    }
    let Some(int) = d.from.of(s).and_then(|l| l.get(d.index)).cloned() else { return false };
    // A card with no section yet (cleared, or never given one) gets one for the rule.
    if d.to.of(s).is_none() {
        let IntList::Section(t) = &d.to else { return false };
        s.sections.push(placeholder_section(t));
    }
    let mut at = d.at;
    if !d.copy {
        d.from.of(s).unwrap().remove(d.index);
        if same && at > d.index {
            at -= 1;
        }
    }
    let to = d.to.of(s).unwrap();
    to.insert(at.min(to.len()), Interrupt { line: 0, ..int });
    true
}

/// While an interrupt is dragged: what letting go would do, beside the pointer.
fn drag_label(ui: &egui::Ui, id: egui::Id, label: &str) {
    let Some(p) = ui.ctx().pointer_interact_pos() else { return };
    let copy = ui.input(|i| i.modifiers.alt);
    ui.ctx().set_cursor_icon(if copy { egui::CursorIcon::Copy } else { egui::CursorIcon::Grabbing });
    egui::Area::new(id.with("drag-label")).order(egui::Order::Tooltip).fixed_pos(p + egui::vec2(16.0, 10.0)).interactable(false).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (verb, color) = if copy { ("Copy", theme::accent()) } else { ("Move", theme::WARN) };
                ui.label(egui::RichText::new(verb).bold().color(color));
                ui.label(egui::RichText::new(label).monospace().size(12.5));
            });
            let hint = if copy { "let go of Alt to move it instead" } else { "hold Alt to copy it instead" };
            ui.label(egui::RichText::new(hint).size(11.5).color(theme::FAINT));
        });
    });
}

/// A button pressed on one row of a list.
#[derive(Copy, Clone)]
enum RowOp {
    Up,
    Down,
    Duplicate,
    Remove,
}

/// A list of `when … use` interrupts (a section's, or the whole battle's: `list` says which, for
/// dragging them between lists). Returns true if anything changed here; a drag let go of here
/// lands later, see [`apply_int_drop`].
pub fn interrupts_ui(ui: &mut egui::Ui, id: egui::Id, list: IntList, ints: &mut Vec<Interrupt>, ctx: &FormCtx, foe_moves: &[String], caption: &str) -> bool {
    let mut changed = false;
    theme::caption(ui, caption);
    let top = ui.cursor().min.y;
    let n = ints.len();
    let mut rows: Vec<egui::Rect> = Vec::with_capacity(n);
    let mut op: Option<(usize, RowOp)> = None;
    for (i, int) in ints.iter_mut().enumerate() {
        let handle = id.with(("int-drag", i));
        let dragged = ui.ctx().is_being_dragged(handle);
        let row = theme::well().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if dragged {
                ui.multiply_opacity(0.4);
            }
            ui.horizontal_top(|ui| {
                let grip = drag_handle(ui, handle, "drag to put this elsewhere in the list or on another Pokémon's card; hold Alt as you let go to copy it");
                grip.dnd_set_drag_payload(IntDrag { from: list.clone(), index: i });
                // On/off: an interrupt turned off stays in the strategy but is never used.
                let mut on = !int.off;
                let tip = if on { "on: used when its condition holds (untick to turn it off without deleting it)" } else { "off: never used (tick to turn it back on)" };
                if ui.checkbox(&mut on, "").on_hover_text(tip).changed() {
                    int.off = !on;
                    changed = true;
                }
                // "when <condition> → use <move>", the condition's other parts below; room on the
                // right for the five buttons.
                let w = (ui.available_width() - 5.0 * 28.0).max(200.0);
                ui.allocate_ui_with_layout(egui::vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    // Still editable when off, just dimmed.
                    if int.off {
                        ui.multiply_opacity(0.45);
                    }
                    let before = int.action.clone();
                    let Interrupt { cond, action, .. } = int;
                    let mut use_move = |ui: &mut egui::Ui, row: usize| {
                        row == 0 && {
                            ui.label(egui::RichText::new("use").color(theme::WARN).bold());
                            action_combo(ui, id.with(("int-mv", i)), action, ctx, foe_moves)
                        }
                    };
                    changed |= condition_ui(ui, id.with(("int", i)), cond, ctx, foe_moves, Some(&before), "when", &mut use_move);
                    // A "status is" condition still as it started follows the move.
                    if !action.name.eq_ignore_ascii_case(&before.name) && *cond == ctx.status_default(Some(&before)) {
                        *cond = ctx.status_default(Some(action));
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if icon_button(ui, Icon::Cross, "remove this") {
                        op = Some((i, RowOp::Remove));
                    }
                    if icon_button(ui, Icon::Duplicate, "duplicate this (the copy goes just below)") {
                        op = Some((i, RowOp::Duplicate));
                    }
                    save_rule_button(ui, id.with(("int-save", i)), int, &ctx.rule_presets);
                    ui.add_enabled_ui(i + 1 < n, |ui| {
                        if icon_button(ui, Icon::Down, "move down (checked later)") {
                            op = Some((i, RowOp::Down));
                        }
                    });
                    ui.add_enabled_ui(i > 0, |ui| {
                        if icon_button(ui, Icon::Up, "move up (checked sooner)") {
                            op = Some((i, RowOp::Up));
                        }
                    });
                });
            });
        });
        rows.push(row.response.rect);
        if dragged {
            drag_label(ui, id, &int.to_string());
        }
    }
    match op {
        Some((i, RowOp::Remove)) => {
            ints.remove(i);
        }
        Some((i, RowOp::Duplicate)) => {
            let copy = Interrupt { line: 0, ..ints[i].clone() };
            ints.insert(i + 1, copy);
        }
        Some((i, RowOp::Up)) => ints.swap(i, i - 1),
        Some((i, RowOp::Down)) => ints.swap(i, i + 1),
        None => {}
    }
    changed |= op.is_some();
    ui.horizontal_wrapped(|ui| {
        if ui.add(theme::dashed("+ when … use")).on_hover_text("use a move whenever a condition holds (stat stages, HP, status, weather, ...)").clicked() {
            ints.push(new_interrupt(ctx, foe_moves));
            changed = true;
        }
        // Saved rules: a click puts one here, last.
        if let Some(int) = rule_preset_tiles(ui, ctx) {
            ints.push(int);
            changed = true;
        }
    });
    // A dragged interrupt over this list: it goes between the rows nearest the pointer.
    let zone = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().min.y);
    if egui::DragAndDrop::has_payload_of_type::<IntDrag>(ui.ctx())
        && let Some(p) = ui.ctx().pointer_interact_pos()
        && zone.contains(p)
        && ui.clip_rect().contains(p)
    {
        let at = rows.iter().filter(|r| r.center().y < p.y).count();
        let y = match (at.checked_sub(1).and_then(|k| rows.get(k)), rows.get(at)) {
            (Some(a), Some(b)) => (a.bottom() + b.top()) / 2.0,
            (Some(a), None) => a.bottom() + 2.0,
            (None, Some(b)) => b.top() - 2.0,
            (None, None) => top,
        };
        let x = zone.x_range();
        let painter = ui.painter().clone().with_layer_id(egui::LayerId::new(egui::Order::Foreground, id.with("drop-line")));
        painter.line_segment([egui::pos2(x.min + 4.0, y), egui::pos2(x.max, y)], egui::Stroke::new(2.5, theme::accent()));
        painter.circle_filled(egui::pos2(x.min + 4.0, y), 4.0, theme::accent());
        release_int_drag(ui, list, at);
    }
    changed
}

/// A section to hold a rule put on a card that has none: a section needs a step, so it gets
/// `best` (the best attack each turn) until a move is added.
pub fn placeholder_section(t: &Target) -> Section {
    let step = Step { action: MoveRef::new("best"), alternate: vec![], repeat: Repeat::UntilKo, retrap: false, line: 0 };
    Section { target: t.clone(), interrupts: vec![], steps: vec![step], fallback: None, lose: vec![], line: 0 }
}

/// A new `when … use` rule: my first move, when the enemy can knock me out.
pub fn new_interrupt(ctx: &FormCtx, foe_moves: &[String]) -> Interrupt {
    let mv = ctx.my_moves.first().cloned().unwrap_or_default();
    let action = MoveRef::new(&mv);
    Interrupt { cond: default_leaf(0, ctx, foe_moves, Some(&action)), action, off: false, line: 0 }
}

/// The save button on a rule's row: a name, then Save keeps the rule as a preset (a tile beside
/// `+ when … use` on every card).
fn save_rule_button(ui: &mut egui::Ui, id: egui::Id, int: &Interrupt, saved: &[crate::presets::RulePreset]) {
    let r = icon_button_response(ui, Icon::Save, "save this rule as a preset: a tile beside \"+ when … use\" on every card puts it there with one click");
    theme::menu_under(ui, &r, |ui| {
        ui.set_min_width(260.0);
        ui.label(egui::RichText::new("Save this rule as a preset").size(12.0).color(theme::MUTED));
        let name_id = id.with("name");
        let mut name: String = ui.data(|d| d.get_temp(name_id)).unwrap_or_else(|| display_name(&int.action.name));
        ui.horizontal(|ui| {
            let r = ui.add(theme::text_field(&mut name).hint_text("name").desired_width(170.0));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let exists = saved.iter().any(|p| p.name.eq_ignore_ascii_case(name.trim()));
            let ok = !name.trim().is_empty();
            let b = ui.add_enabled(ok, theme::ghost(if exists { "Replace" } else { "Save" })).on_hover_text(if exists { "Replaces the preset with this name" } else { "Keep this rule to put on any card with a click" });
            if ok && (b.clicked() || enter) {
                crate::presets::ask_rule_act(ui.ctx(), crate::presets::RuleAct::Save(crate::presets::RulePreset::new(&name, int)));
                ui.data_mut(|d| d.remove::<String>(name_id));
                ui.close();
            } else {
                ui.data_mut(|d| d.insert_temp(name_id, name.clone()));
            }
        });
        ui.label(egui::RichText::new(int.to_string()).monospace().size(11.5).color(theme::FAINT));
    });
}

/// The saved rules, a tile each: a click gives the rule to put on this list; right-click deletes
/// one. A tile whose move this Pokémon doesn't have is drawn in the warning colour.
fn rule_preset_tiles(ui: &mut egui::Ui, ctx: &FormCtx) -> Option<Interrupt> {
    let mut out = None;
    for p in &ctx.rule_presets {
        let int = p.interrupt();
        let missing = match &int {
            Ok(int) => {
                let n = display_name(&int.action.name);
                !(is_best(&n) || ctx.my_moves.iter().chain(&ctx.mimic_moves).any(|m| m.eq_ignore_ascii_case(&n)))
            }
            Err(_) => true,
        };
        let mut tip = match &int {
            Ok(_) => p.rule.clone(),
            Err(e) => format!("{}\n\ncan't be used: {e}", p.rule),
        };
        if missing && int.is_ok() {
            tip = format!("Uses a move this Pokémon doesn't have\n\n{tip}");
        }
        tip.push_str("\n\nClick to add it here; right-click to delete the preset");
        let tile = if missing { theme::tinted(&p.name, theme::WARN, theme::WARN_BG, theme::WARN) } else { theme::ghost(&p.name) };
        let r = ui.add(tile.small()).on_hover_text(egui::RichText::new(tip).monospace());
        if r.clicked()
            && let Ok(int) = int
        {
            out = Some(int);
        }
        r.context_menu(|ui| {
            if ui.add(theme::danger("Delete preset").small()).clicked() {
                crate::presets::ask_rule_act(ui.ctx(), crate::presets::RuleAct::Delete(p.name.clone()));
                ui.close();
            }
        });
    }
    out
}

/// One enemy mon's card. Returns true if anything changed.
pub fn section_ui(ui: &mut egui::Ui, section: &mut Section, ctx: &FormCtx) -> bool {
    let id = egui::Id::new(("section", section.target.to_string()));
    let foe_moves = ctx.foe_moves(&section.target);
    let mut changed = false;

    theme::caption(ui, "Steps · in order; the last one repeats until the enemy faints; the move buttons above add one");
    let n = section.steps.len();
    let mut action: Option<(usize, i32)> = None; // (index, -1 up / +1 down / 0 delete / 2 copy)
    let mut sweep = None;
    // The section as it was before this frame's edits, for the variants menu.
    let snapshot = section.clone();
    for (i, step) in section.steps.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            // The number in red when the step uses a move my Pokémon doesn't know.
            let known = step.moves().all(|m| ctx.can_use(&m.name));
            ui.add_sized([20.0, 24.0], egui::Label::new(egui::RichText::new((i + 1).to_string()).monospace().size(12.0).color(if known { theme::FAINT } else { theme::BAD })));
            // Leave room on the right for the variants, move and remove buttons.
            let w = (ui.available_width() - 134.0).max(200.0);
            ui.allocate_ui_with_layout(egui::vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                changed |= step_ui(ui, id.with(("step", i)), step, ctx, &foe_moves);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                ui.add_enabled_ui(n > 1, |ui| {
                    if icon_button(ui, Icon::Cross, "remove this step") {
                        action = Some((i, 0));
                    }
                });
                ui.add_enabled_ui(i + 1 < n, |ui| {
                    if icon_button(ui, Icon::Down, "move down") {
                        action = Some((i, 1));
                    }
                });
                ui.add_enabled_ui(i > 0, |ui| {
                    if icon_button(ui, Icon::Up, "move up") {
                        action = Some((i, -1));
                    }
                });
                let r = icon_button_response(ui, Icon::Duplicate, "variants: this strategy with the step used 0, 1, 2 … times (or to each stage), one variant each; or a copy of the step");
                match theme::menu_under(ui, &r, |ui| sweep_menu(ui, id.with(("sweep", i)), &snapshot, i)).flatten() {
                    Some(SweepAct::Make(sections)) => sweep = Some(Sweep { target: snapshot.target.clone(), sections }),
                    Some(SweepAct::CopyStep) => action = Some((i, 2)),
                    None => {}
                }
            });
        });
    }
    if let Some(s) = sweep {
        ui.ctx().data_mut(|d| d.insert_temp(sweep_id(), Some(s)));
    }
    // Where the step that was last before this edit ends up, if it is still there.
    let mut prev_last = n.checked_sub(1);
    match action {
        Some((i, 0)) => {
            section.steps.remove(i);
            prev_last = prev_last.filter(|&l| l != i).map(|l| l - 1);
            changed = true;
        }
        Some((i, 2)) => {
            // A copy just after it (the last step stays last: the copy follows it).
            let copy = Step { line: 0, ..section.steps[i].clone() };
            section.steps.insert(i + 1, copy);
            changed = true;
        }
        Some((i, d)) => {
            let j = (i as i32 + d) as usize;
            section.steps.swap(i, j);
            prev_last = prev_last.map(|l| if l == i { j } else if l == j { i } else { l });
            changed = true;
        }
        None => {}
    }
    if changed {
        settle_last(&mut section.steps, ctx, prev_last);
    }

    ui.add_space(6.0);
    changed |= interrupts_ui(ui, id, IntList::Section(section.target.clone()), &mut section.interrupts, ctx, &foe_moves, "When … use · checked every turn before the steps; the first that holds is used, and the steps wait; untick one to turn it off");

    ui.add_space(6.0);
    changed |= loss_rules_ui(ui, id.with("lose"), &mut section.lose, ctx, &foe_moves);

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        theme::caption(ui, "Fallback");
        let none = "next usable step";
        let mut picked: Option<Option<String>> = None;
        let mut fb_text = egui::RichText::new(section.fallback.as_ref().map(|m| m.name.clone()).unwrap_or_else(|| none.into()));
        if section.fallback.as_ref().is_some_and(|m| !ctx.can_use(&m.name)) {
            fb_text = fb_text.color(theme::BAD).strong();
        }
        egui::ComboBox::from_id_salt(id.with("fallback")).selected_text(fb_text).width(130.0).show_ui(ui, |ui| {
            if ui.selectable_label(section.fallback.is_none(), none).clicked() {
                picked = Some(None);
            }
            for m in &ctx.move_options() {
                if ui.selectable_label(section.fallback.as_ref().is_some_and(|f| f.name.eq_ignore_ascii_case(m)), m).clicked() {
                    picked = Some(Some(m.clone()));
                }
            }
        });
        if let Some(p) = picked {
            section.fallback = p.map(|m| MoveRef::new(&m));
            changed = true;
        }
        if let Some(fb) = section.fallback.as_mut() {
            changed |= copy_combo(ui, id.with("fallback-copies"), fb, ctx, &foe_moves);
        }
        ui.label(egui::RichText::new("used when the planned move has no PP or is disabled").size(12.0).color(theme::FAINT));
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind in the dropdown makes a part that shows as that kind again and survives being
    /// written out and read back.
    #[test]
    fn every_condition_kind_round_trips() {
        let ctx = FormCtx {
            my_moves: vec!["Roar".into()],
            foes: vec![("Pidgeot".into(), vec!["Gust".into()]), ("Mr. Mime".into(), vec![])],
            ..Default::default()
        };
        for kind in 0..KINDS.len() {
            let leaf = default_leaf(kind, &ctx, &["Gust".into()], None);
            assert_eq!(kind_of(&leaf), kind, "{}", KINDS[kind]);
            assert_eq!(strategy::parse::parse_expr(&leaf.to_string(), 1).unwrap(), leaf, "{}", KINDS[kind]);
        }
        let mime = Expr::Not(Box::new(Expr::FoeAlive(Target::Species("Mr. Mime".into()))));
        assert_eq!(strategy::parse::parse_expr(&mime.to_string(), 1).unwrap().to_string(), mime.to_string());
    }

    #[test]
    fn flatten_round_trip() {
        for src in ["paralyzed or in_ko_range(Body Slam)", "my.atk < +2 and foe.used(Charm)", "not foe.reflect"] {
            let e = strategy::parse::parse_expr(src, 0).unwrap();
            let (conn, leaves) = flatten(&e).unwrap();
            assert_eq!(rebuild(conn, &leaves), e);
        }
        let mixed = strategy::parse::parse_expr("(my.hp% < 50 or paralyzed) and foe.reflect", 0).unwrap();
        assert!(flatten(&mixed).is_none());
    }

    #[test]
    fn status_conditions_start_from_the_move() {
        let ctx = FormCtx {
            my_moves: ["Thunder Wave", "Rest", "Slash"].iter().map(|s| s.to_string()).collect(),
            my_kinds: vec![classify("THUNDER WAVE", false, None, None), classify("REST", false, None, None), classify("SLASH", true, None, None)],
            foes: vec![],
            ..Default::default()
        };
        let leaf = |mv: &str| default_leaf(5, &ctx, &[], Some(&MoveRef::new(mv)));
        assert_eq!(leaf("Thunder Wave"), Expr::StatusIs(Who::Foe, StatusKind::None));
        assert_eq!(leaf("Rest"), Expr::StatusIs(Who::Me, StatusKind::Any));
        assert_eq!(leaf("Slash"), Expr::StatusIs(Who::Me, StatusKind::Par));
        // "any" is written out and read back.
        let printed = leaf("Rest").to_string();
        assert_eq!(printed, "my.status == any");
        assert_eq!(strategy::parse::parse_expr(&printed, 0).unwrap(), leaf("Rest"));
    }

    #[test]
    fn moves_my_pokemon_lost_are_found() {
        let ctx = FormCtx { my_moves: vec!["Slash".into(), "Protect".into()], ..Default::default() };
        let s = strategy::parse("Onix:\n  when in_ko_range(any): Recover\n  Swords Dance / Protect x2, Slash, best\n  fallback: Tackle\n").unwrap();
        assert_eq!(ctx.missing_moves(&s.sections[0]), ["Swords Dance", "Recover", "Tackle"]);
    }

    #[test]
    fn add_step_settles_the_step_before() {
        let ctx = FormCtx {
            my_moves: ["Swords Dance", "Slash"].iter().map(|s| s.to_string()).collect(),
            my_kinds: vec![classify("SWORDS DANCE", false, Some(Stat::Atk), None), classify("SLASH", true, None, None)],
            foes: vec![],
            ..Default::default()
        };
        let mut section = Section { target: Target::Slot(2), interrupts: vec![], steps: vec![], fallback: None, lose: vec![], line: 0 };
        add_step(&mut section, &ctx, "Swords Dance");
        add_step(&mut section, &ctx, "Slash");
        let repeats: Vec<_> = section.steps.iter().map(|s| s.repeat.clone()).collect();
        assert_eq!(repeats, [Repeat::ToStage(Who::Me, Some(Stat::Atk), 6), Repeat::UntilKo]);
    }

    #[test]
    fn a_step_sweeps_into_variants() {
        let s = strategy::parse::parse("Snorlax:\n  Withdraw x4, Swords Dance to +2, Return\n").unwrap();
        let sec = &s.sections[0];
        // Withdraw x0 to x6, x4 (as it is now) included; x0 leaves the step out.
        let made = sweep_sections(sec, 0, SweepBy::Times, 0, 6);
        let names: Vec<&str> = made.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["Withdraw x0", "Withdraw x1", "Withdraw x2", "Withdraw x3", "Withdraw x4", "Withdraw x5", "Withdraw x6"]);
        assert_eq!(made[0].1.steps.len(), 2);
        assert_eq!(made[4].1, *sec);
        assert_eq!(made[6].1.steps[0].repeat, Repeat::Times(6));
        // The other steps are untouched, and the range can be given either way round.
        assert_eq!(made[6].1.steps[1..], sec.steps[1..]);
        assert_eq!(sweep_sections(sec, 0, SweepBy::Times, 6, 0).len(), 7);
        // Stages: 0 to +3; 0 leaves the step out.
        let made = sweep_sections(sec, 1, SweepBy::Stage, 0, 3);
        let staged: Vec<&str> = made.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(staged, ["Swords Dance to 0", "Swords Dance to +1", "Swords Dance to +2", "Swords Dance to +3"]);
        assert_eq!(made[0].1.steps, [sec.steps[0].clone(), sec.steps[2].clone()]);
        // Stages of the enemy's go down.
        let s = strategy::parse::parse("Snorlax:\n  Mud-Slap to foe.acc -6, Return\n").unwrap();
        let lowered: Vec<String> = sweep_sections(&s.sections[0], 0, SweepBy::Stage, 0, 2).into_iter().map(|(n, s)| format!("{n}: {}", s.steps[0])).collect();
        assert_eq!(lowered, ["Mud-Slap to 0: Return", "Mud-Slap to -1: Mud-Slap to foe.acc -1", "Mud-Slap to -2: Mud-Slap to foe.acc -2"]);
        // A lone step is never left out.
        let lone = strategy::parse::parse("Snorlax: Curse x2\n").unwrap();
        assert_eq!(sweep_sections(&lone.sections[0], 0, SweepBy::Times, 0, 1).len(), 1);
    }

    #[test]
    fn steps_get_repeats_by_move_kind() {
        let ctx = FormCtx {
            my_moves: ["Slash", "Swords Dance", "Hypnosis", "Growl"].iter().map(|s| s.to_string()).collect(),
            my_kinds: vec![
                classify("SLASH", true, None, None),
                classify("SWORDS DANCE", false, Some(Stat::Atk), None),
                classify("HYPNOSIS", false, None, None),
                classify("GROWL", false, None, Some(Stat::Atk)),
            ],
            foes: vec![],
            ..Default::default()
        };
        // Adding moves one after another: each step that stops being last gets its move's repeat.
        let mut steps = Vec::new();
        for mv in ["Slash", "Swords Dance", "Hypnosis", "Growl", "Slash"] {
            let prev = steps.len().checked_sub(1);
            steps.push(ctx.new_step(mv));
            settle_last(&mut steps, &ctx, prev);
        }
        let repeats: Vec<_> = steps.iter().map(|s| s.repeat.clone()).collect();
        assert_eq!(
            repeats,
            [
                Repeat::Once,
                Repeat::ToStage(Who::Me, Some(Stat::Atk), 6),
                Repeat::Until(Expr::StatusIs(Who::Foe, StatusKind::Slp)),
                Repeat::ToStage(Who::Foe, Some(Stat::Atk), -6),
                Repeat::UntilKo,
            ]
        );
        // The app reparses the printed text after every form edit, so the repeats must survive it.
        let section = Section { target: Target::Default, interrupts: vec![], steps: steps.clone(), fallback: None, lose: vec![], line: 0 };
        let printed = Strategy { sections: vec![section], lose: vec![], interrupts: vec![], learn: vec![] }.to_string();
        let reparsed: Vec<_> = strategy::parse::parse(&printed).unwrap().sections[0].steps.iter().map(|s| s.repeat.clone()).collect();
        assert_eq!(reparsed, repeats, "{printed}");
        // Moving the attack up a place: it is no longer last, so it becomes once.
        steps.swap(3, 4);
        settle_last(&mut steps, &ctx, Some(3));
        assert_eq!(steps[3].repeat, Repeat::Once);
        assert_eq!(steps[4].repeat, Repeat::ToStage(Who::Foe, Some(Stat::Atk), -6));
    }

    /// "until stat stage" starts from what the move does, an attack like Mud-Slap included.
    #[test]
    fn stat_stage_starts_from_the_move() {
        let ctx = FormCtx {
            stat_moves: vec![("Mud-Slap".into(), Who::Foe, Stat::Acc), ("Agility".into(), Who::Me, Stat::Spe)],
            ..Default::default()
        };
        let text = |mv: &str| {
            let step = ctx.new_step(mv);
            Step { repeat: ctx.stage_default(&step), ..step }.to_string()
        };
        assert_eq!(text("Mud-Slap"), "Mud-Slap to foe.acc -6");
        assert_eq!(text("Agility"), "Agility to spe +2");
        assert_eq!(text("Slash"), "Slash to atk +2");
    }

    /// The stat stage row (whose, which stat, -6 to +6) wraps inside the card.
    #[test]
    fn stat_stage_steps_wrap_inside_the_card() {
        let fctx = FormCtx { my_moves: vec!["Mud-Slap".into(), "Return".into()], ..Default::default() };
        let mut s = strategy::parse::parse("Pikachu:\n  Mud-Slap to foe.acc -6\n  Return until KO\n").unwrap();
        for width in [700.0, 1000.0] {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let room = ui.max_rect();
                    section_ui(ui, &mut s.sections[0], &fctx);
                    assert!(ui.min_rect().right() <= room.right() + 0.5, "width {width}: the rows reach {} past {}", ui.min_rect().right(), room.right());
                });
            });
            assert_eq!(s.sections[0].steps[0].to_string(), "Mud-Slap to foe.acc -6", "drawing it changes nothing");
        }
    }

    #[test]
    fn interrupts_drag_between_lists() {
        let text = "when my.hp% < 25: Rest\nKoffing:\n  when my.hp% < 50: Rest\n  when foe.reflect: Return\n  Return\nArbok: Return\n";
        let names = |l: &[Interrupt]| l.iter().map(|i| i.to_string()).collect::<Vec<_>>();
        let koffing = IntList::Section(Target::Species("KOFFING".into()));
        let arbok = IntList::Section(Target::Species("Arbok".into()));
        let drop = |from: &IntList, index, to: &IntList, at, copy| IntDrop { from: from.clone(), index, to: to.clone(), at, copy };

        // Down one within Koffing's list (let go below the second).
        let mut s = strategy::parse::parse(text).unwrap();
        assert!(apply_int_drop(&mut s, &drop(&koffing, 0, &koffing, 2, false)));
        assert_eq!(names(&s.sections[0].interrupts), ["when foe.reflect: Return", "when my.hp% < 50: Rest"]);
        // Let go of just where it was: nothing.
        assert!(!apply_int_drop(&mut s, &drop(&koffing, 0, &koffing, 1, false)));

        // Moved to Arbok's card (last there), gone from Koffing's.
        let mut s = strategy::parse::parse(text).unwrap();
        assert!(apply_int_drop(&mut s, &drop(&koffing, 1, &arbok, usize::MAX, false)));
        assert_eq!(names(&s.sections[0].interrupts), ["when my.hp% < 50: Rest"]);
        assert_eq!(names(&s.sections[1].interrupts), ["when foe.reflect: Return"]);

        // Copied (Alt) to the top of the whole battle's: still in Koffing's.
        let mut s = strategy::parse::parse(text).unwrap();
        assert!(apply_int_drop(&mut s, &drop(&koffing, 0, &IntList::Every, 0, true)));
        assert_eq!(names(&s.interrupts), ["when my.hp% < 50: Rest", "when my.hp% < 25: Rest"]);
        assert_eq!(s.sections[0].interrupts.len(), 2);

        // A card with no section gets one for it, with `best` as its step, and the strategy
        // still parses.
        let mut s = strategy::parse::parse(text).unwrap();
        let ekans = IntList::Section(Target::Species("Ekans".into()));
        assert!(apply_int_drop(&mut s, &drop(&koffing, 0, &ekans, 0, false)));
        assert_eq!(s.sections[0].interrupts.len(), 1);
        let new = s.sections.iter().find(|x| x.target == Target::Species("Ekans".into())).unwrap();
        assert_eq!(names(&new.interrupts), ["when my.hp% < 50: Rest"]);
        assert_eq!(new.steps.len(), 1);
        assert!(strategy::parse::parse(&s.to_string()).is_ok());
    }

    /// The level-up moves lay out headless, a row per upcoming move and per other rule, and
    /// drawing them changes nothing.
    #[test]
    fn level_up_moves_lay_out() {
        let fctx = FormCtx {
            my_moves: vec!["Thunder Shock".into(), "Growl".into(), "Thunder Wave".into(), "Quick Attack".into(), "Swift".into()],
            start_moves: vec!["Thunder Shock".into(), "Growl".into(), "Thunder Wave".into(), "Quick Attack".into()],
            learnable: vec![(26, "Swift".into()), (33, "Agility".into()), (43, "Thunder".into())],
            level: 25,
            can_forget: true,
            ..Default::default()
        };
        let mut s = strategy::parse::parse("learn Swift over Growl
learn Surf in slot 2
Pikachu: Swift
").unwrap();
        let before = s.learn.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 400.0))), ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                assert!(!learn_rules_ui(ui, egui::Id::new("learn"), &mut s.learn, &fctx));
            });
        });
        assert_eq!(s.learn, before);
        assert_eq!(learn_choice_text(Some(&s.learn[0].slot)), "learn it over Growl");
        assert_eq!(learn_choice_text(None), "don't learn");
    }

    /// Drag a handle with the mouse, headless: from Koffing's list onto Arbok's, with and
    /// without Alt held as it is let go of.
    #[test]
    fn dragging_a_handle_moves_or_copies() {
        let text = "Koffing:\n  when my.hp% < 50: Rest\n  when foe.reflect: Return\n  Return\nArbok:\n  when my.hp% < 10: Rest\n  Return\n";
        let fctx = FormCtx { my_moves: vec!["Rest".into(), "Return".into()], ..Default::default() };
        let koffing = IntList::Section(Target::Species("Koffing".into()));
        let arbok = IntList::Section(Target::Species("Arbok".into()));
        let (ka, kb) = (egui::Id::new("koffing"), egui::Id::new("arbok"));

        let run = |alt: bool| {
            let mut s = strategy::parse::parse(text).unwrap();
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let frame = |s: &mut Strategy, events: Vec<egui::Event>| {
                let modifiers = egui::Modifiers { alt, ..Default::default() };
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 900.0))),
                    modifiers,
                    events,
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let (a, b) = s.sections.split_at_mut(1);
                        interrupts_ui(ui, ka, koffing.clone(), &mut a[0].interrupts, &fctx, &[], "Koffing");
                        ui.add_space(20.0);
                        interrupts_ui(ui, kb, arbok.clone(), &mut b[0].interrupts, &fctx, &[], "Arbok");
                    });
                });
                if let Some(d) = take_int_drop(&ctx) {
                    apply_int_drop(s, &d);
                }
            };
            frame(&mut s, vec![]);
            // From the second Koffing interrupt's handle to just under Arbok's one interrupt.
            let from = ctx.read_response(ka.with(("int-drag", 1))).unwrap().rect.center();
            // Below the middle of that row however many lines it wraps to (the drop goes after a
            // row once the pointer passes its middle).
            let to = ctx.read_response(kb.with(("int-drag", 0))).unwrap().rect.center() + egui::vec2(40.0, 36.0);
            let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers { alt, ..Default::default() } };
            frame(&mut s, vec![egui::Event::PointerMoved(from), button(from, true)]);
            for k in 1..=10 {
                let p = from + (to - from) * (k as f32 / 10.0);
                frame(&mut s, vec![egui::Event::PointerMoved(p)]);
            }
            frame(&mut s, vec![button(to, false)]);
            frame(&mut s, vec![]);
            let names = |l: &[Interrupt]| l.iter().map(|i| i.to_string()).collect::<Vec<_>>();
            (names(&s.sections[0].interrupts), names(&s.sections[1].interrupts))
        };

        let (k, a) = run(false);
        assert_eq!(k, ["when my.hp% < 50: Rest"]);
        assert_eq!(a, ["when my.hp% < 10: Rest", "when foe.reflect: Return"]);
        let (k, a) = run(true);
        assert_eq!(k, ["when my.hp% < 50: Rest", "when foe.reflect: Return"]);
        assert_eq!(a, ["when my.hp% < 10: Rest", "when foe.reflect: Return"]);
    }

    /// Issue 37: a long "when … use" row (stat stages from -6 to +6, then "and HP %") wraps
    /// inside its room instead of running on under the row's own buttons.
    #[test]
    fn long_interrupts_wrap_inside_the_card() {
        let fctx = FormCtx { my_moves: vec!["Curse".into(), "Rest".into(), "Sludge Bomb".into(), "Protect".into()], ..Default::default() };
        let mut s = strategy::parse::parse("Pikachu:\n  Sludge Bomb until KO\n  when my.atk < +6 and my.hp% < 93: Rest\n").unwrap();
        for width in [700.0, 1000.0] {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let room = ui.max_rect();
                    section_ui(ui, &mut s.sections[0], &fctx);
                    assert!(ui.min_rect().right() <= room.right() + 0.5, "width {width}: the rows reach {} past {}", ui.min_rect().right(), room.right());
                });
            });
        }
    }
}

