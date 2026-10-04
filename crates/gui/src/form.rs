//! The form builder: one card per enemy Pokémon, steps and interrupts picked from dropdowns, and
//! a condition builder, all editing the same syntax tree the text editor shows.

use crate::theme;
use strategy::ast::*;

/// What the dropdowns offer.
pub struct FormCtx {
    /// My four moves (names, empty slots left out).
    pub my_moves: Vec<String>,
    /// Parallel to `my_moves`: what each move does, for the repeat a new step gets.
    pub my_kinds: Vec<MoveKind>,
    /// The enemy party: (species name, its move names).
    pub foes: Vec<(String, Vec<String>)>,
}

impl FormCtx {
    fn foe_moves(&self, target: &Target) -> Vec<String> {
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

    fn kind(&self, mv: &MoveRef) -> MoveKind {
        self.my_moves
            .iter()
            .zip(&self.my_kinds)
            .find(|(m, _)| m.eq_ignore_ascii_case(&mv.name))
            .map(|(_, k)| k.clone())
            .unwrap_or(MoveKind::Other)
    }

    /// A new step using `mv`: until KO if it deals damage, since a new step is the last one.
    pub fn new_step(&self, mv: &str) -> Step {
        let action = MoveRef::new(mv);
        let repeat = if self.kind(&action) == MoveKind::Damaging { Repeat::UntilKo } else { Repeat::Once };
        Step { action, repeat, line: 0 }
    }

    /// The repeat a step gets once another step follows it: once for attacks and plain status
    /// moves, to the stage limit for stat moves, and until it has worked for moves like Hypnosis.
    fn repeat_before_more(&self, mv: &MoveRef) -> Repeat {
        match self.kind(mv) {
            MoveKind::Damaging | MoveKind::Other => Repeat::Once,
            MoveKind::Raises(stat) => Repeat::ToStage(Some(stat), 6),
            MoveKind::Lowers(stat) => Repeat::Until(Expr::Cmp(Quantity::Stage(Who::Foe, stat), CmpOp::Le, Quantity::Literal(-6))),
            MoveKind::Inflicts(cond) => Repeat::Until(cond),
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
    Other,
}

/// Classify one of my moves. `raises` is the game's own answer for stat-raising moves; moves
/// that lower the enemy's stats or inflict a condition are known by name (Gen 1 to 3).
pub fn classify(name: &str, damaging: bool, raises: Option<Stat>) -> MoveKind {
    if damaging {
        return MoveKind::Damaging;
    }
    if let Some(stat) = raises {
        return MoveKind::Raises(stat);
    }
    let key: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    let status = |k| MoveKind::Inflicts(Expr::StatusIs(Who::Foe, k));
    let flag = |f| MoveKind::Inflicts(Expr::Flag(Who::Foe, f));
    match key.as_str() {
        "growl" | "charm" | "featherdance" | "tickle" => MoveKind::Lowers(Stat::Atk),
        "leer" | "tailwhip" | "screech" => MoveKind::Lowers(Stat::Def),
        "stringshot" | "scaryface" | "cottonspore" => MoveKind::Lowers(Stat::Spe),
        "faketears" | "metalsound" => MoveKind::Lowers(Stat::Spd),
        "sandattack" | "smokescreen" | "kinesis" | "flash" => MoveKind::Lowers(Stat::Acc),
        "sweetscent" => MoveKind::Lowers(Stat::Eva),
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

/// A one-click toggle over the stats.
fn stat_toggle(ui: &mut egui::Ui, stat: &mut Stat) -> bool {
    let items: Vec<(String, bool)> = Stat::ALL.iter().map(|&s| (s.name().to_string(), s == *stat)).collect();
    match theme::segmented(ui, &items, 22.0) {
        Some(i) if Stat::ALL[i] != *stat => {
            *stat = Stat::ALL[i];
            true
        }
        _ => false,
    }
}

fn move_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, m: &mut MoveRef, options: &[String]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).selected_text(m.name.clone()).width(130.0).show_ui(ui, |ui| {
        for o in options {
            if ui.selectable_label(m.name.eq_ignore_ascii_case(o), o).clicked() {
                *m = MoveRef::new(o);
                changed = true;
            }
        }
    });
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
    title_case(s)
}

/// One line describing a section's steps, for a collapsed card.
pub fn summary(section: &Section) -> String {
    section.steps.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("  →  ")
}

#[derive(Copy, Clone)]
pub enum Icon {
    Up,
    Down,
    Cross,
}

/// A small painted icon button (the default fonts lack arrow glyphs).
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str) -> bool {
    let b = egui::Button::new("").fill(egui::Color32::TRANSPARENT).stroke(egui::Stroke::NONE).min_size(egui::vec2(24.0, 24.0));
    let resp = ui.add(b).on_hover_text(tip);
    let c = resp.rect.center();
    let color = if ui.is_enabled() { theme::MUTED } else { theme::BORDER2 };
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
    }
    resp.clicked()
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

const KINDS: [&str; 12] = [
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
];

fn kind_of(e: &Expr) -> usize {
    match e {
        Expr::InKoRange { .. } => 0,
        Expr::CanKo { always: false, .. } => 1,
        Expr::CanKo { always: true, .. } => 2,
        Expr::Cmp(Quantity::HpPercent(_), ..) => 3,
        Expr::Cmp(Quantity::Stage(..), ..) => 4,
        Expr::StatusIs(..) => 5,
        Expr::Flag(..) => 6,
        Expr::Used(..) => 7,
        Expr::LastMoveIs(..) => 8,
        Expr::WeatherIs(..) => 9,
        Expr::Cmp(Quantity::TurnsHere, ..) => 10,
        Expr::Cmp(Quantity::Pp(_), ..) => 11,
        _ => usize::MAX,
    }
}

fn default_leaf(kind: usize, ctx: &FormCtx, foe_moves: &[String]) -> Expr {
    let mine = ctx.my_moves.first().cloned().unwrap_or_default();
    let foe = foe_moves.first().cloned().unwrap_or_default();
    match kind {
        0 => Expr::InKoRange { mv: (!foe.is_empty()).then(|| MoveRef::new(&foe)), crit: false },
        1 => Expr::CanKo { mv: MoveRef::new(&mine), crit: false, always: false },
        2 => Expr::CanKo { mv: MoveRef::new(&mine), crit: false, always: true },
        3 => Expr::Cmp(Quantity::HpPercent(Who::Me), CmpOp::Lt, Quantity::Literal(50)),
        4 => Expr::Cmp(Quantity::Stage(Who::Me, Stat::Atk), CmpOp::Lt, Quantity::Literal(2)),
        5 => Expr::StatusIs(Who::Me, StatusKind::Par),
        6 => Expr::Flag(Who::Foe, Flag::Reflect),
        7 => Expr::Used(Who::Foe, MoveRef::new(&foe)),
        8 => Expr::LastMoveIs(Who::Foe, MoveRef::new(&foe)),
        9 => Expr::WeatherIs(WeatherKind::Rain),
        10 => Expr::Cmp(Quantity::TurnsHere, CmpOp::Ge, Quantity::Literal(3)),
        _ => Expr::Cmp(Quantity::Pp(MoveRef::new(&mine)), CmpOp::Gt, Quantity::Literal(0)),
    }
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

fn leaf_ui(ui: &mut egui::Ui, id: egui::Id, leaf: &mut Expr, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let mut changed = false;
    let mut kind = kind_of(leaf);
    let label = KINDS.get(kind).copied().unwrap_or("(custom)");
    egui::ComboBox::from_id_salt(id.with("kind")).selected_text(label).width(170.0).show_ui(ui, |ui| {
        for (i, k) in KINDS.iter().enumerate() {
            if ui.selectable_value(&mut kind, i, *k).changed() {
                *leaf = default_leaf(i, ctx, foe_moves);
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
        Expr::CanKo { mv, crit, .. } => {
            changed |= move_combo(ui, id.with("canko"), mv, &ctx.my_moves);
            changed |= ui.checkbox(crit, "with a crit").changed();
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
                for k in [StatusKind::Par, StatusKind::Slp, StatusKind::Psn, StatusKind::Brn, StatusKind::Frz, StatusKind::None] {
                    changed |= ui.selectable_value(s, k, k.name()).changed();
                }
            });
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
        other => {
            ui.monospace(other.to_string());
        }
    }
    changed
}

/// Edit a condition as rows joined by one connective; falls back to a text field when the
/// condition is too nested for rows.
fn condition_ui(ui: &mut egui::Ui, id: egui::Id, cond: &mut Expr, ctx: &FormCtx, foe_moves: &[String]) -> bool {
    let Some((mut conn, mut leaves)) = flatten(cond) else {
        let mut text = cond.to_string();
        ui.horizontal(|ui| {
            ui.label("condition:");
            if ui.add(egui::TextEdit::singleline(&mut text).desired_width(360.0)).changed()
                && let Ok(e) = strategy::parse::parse_expr(&text, 0) {
                    *cond = e;
                }
        });
        return false;
    };
    let mut changed = false;
    let mut remove = None;
    let count = leaves.len();
    for (i, (neg, leaf)) in leaves.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if i == 0 {
                ui.label("    if");
            } else {
                let mut c = conn;
                egui::ComboBox::from_id_salt(id.with(("conn", i))).selected_text(if c == Conn::And { "and" } else { "or" }).width(45.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut c, Conn::And, "and");
                    ui.selectable_value(&mut c, Conn::Or, "or");
                });
                if c != conn {
                    conn = c;
                    changed = true;
                }
            }
            changed |= ui.checkbox(neg, "not").changed();
            changed |= leaf_ui(ui, id.with(("leaf", i)), leaf, ctx, foe_moves);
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
        leaves.push((false, default_leaf(0, ctx, foe_moves)));
        changed = true;
    }
    if changed {
        *cond = rebuild(conn, &leaves);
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
        changed |= move_combo(ui, id.with("mv"), &mut step.action, &ctx.my_moves);
        let mut k = repeat_kind(&step.repeat);
        egui::ComboBox::from_id_salt(id.with("rep")).selected_text(REPEATS[k]).width(150.0).show_ui(ui, |ui| {
            for (i, r) in REPEATS.iter().enumerate() {
                if ui.selectable_value(&mut k, i, *r).changed() {
                    step.repeat = match i {
                        0 => Repeat::Once,
                        1 => Repeat::Times(2),
                        2 => Repeat::UntilKo,
                        3 => Repeat::ToStage(Some(Stat::Atk), 2),
                        _ => Repeat::Until(default_leaf(6, ctx, foe_moves)),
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
            Repeat::ToStage(stat, n) => {
                let mut s = stat.unwrap_or(Stat::Atk);
                changed |= stat_toggle(ui, &mut s);
                *stat = Some(s);
                ui.label(egui::RichText::new("to").color(theme::MUTED));
                let mut v = *n as i64;
                if theme::stage_toggle(ui, &mut v, 1..=6) {
                    *n = v as i8;
                    changed = true;
                }
            }
            _ => {}
        }
    });
    if let Repeat::Until(cond) = &mut step.repeat {
        changed |= condition_ui(ui, id.with("until"), cond, ctx, foe_moves);
    }
    changed
}

/// One enemy mon's card. Returns true if anything changed.
pub fn section_ui(ui: &mut egui::Ui, section: &mut Section, ctx: &FormCtx) -> bool {
    let id = egui::Id::new(("section", section.target.to_string()));
    let foe_moves = ctx.foe_moves(&section.target);
    let mut changed = false;

    theme::caption(ui, "Steps · in order; the last one repeats until the enemy faints");
    let n = section.steps.len();
    let mut action: Option<(usize, i32)> = None; // (index, -1 up / +1 down / 0 delete)
    for (i, step) in section.steps.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add_sized([20.0, 24.0], egui::Label::new(egui::RichText::new((i + 1).to_string()).monospace().size(12.0).color(theme::FAINT)));
            // Leave room on the right for the move and remove buttons.
            let w = (ui.available_width() - 100.0).max(200.0);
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
            });
        });
    }
    // Where the step that was last before this edit ends up, if it is still there.
    let mut prev_last = n.checked_sub(1);
    match action {
        Some((i, 0)) => {
            section.steps.remove(i);
            prev_last = prev_last.filter(|&l| l != i).map(|l| l - 1);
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
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("add step:").size(12.0).color(theme::FAINT));
        for mv in &ctx.my_moves {
            if ui.add(theme::dashed(&format!("+ {mv}"))).on_hover_text(format!("add a step using {mv}")).clicked() {
                section.steps.push(ctx.new_step(mv));
                changed = true;
            }
        }
    });
    if changed {
        settle_last(&mut section.steps, ctx, prev_last);
    }

    ui.add_space(6.0);
    theme::caption(ui, "Interrupts · checked every turn before the steps, first match wins; the steps wait");
    let mut remove_int = None;
    for (i, int) in section.interrupts.iter_mut().enumerate() {
        theme::well().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("when").color(theme::WARN).strong());
                ui.label(egui::RichText::new("…").weak());
                ui.label("use");
                changed |= move_combo(ui, id.with(("int-mv", i)), &mut int.action, &ctx.my_moves);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, Icon::Cross, "remove this interrupt") {
                        remove_int = Some(i);
                    }
                });
            });
            changed |= condition_ui(ui, id.with(("int", i)), &mut int.cond, ctx, &foe_moves);
        });
    }
    if let Some(i) = remove_int {
        section.interrupts.remove(i);
        changed = true;
    }
    if ui.add(theme::dashed("+ interrupt")).clicked() {
        let mv = ctx.my_moves.first().cloned().unwrap_or_default();
        section.interrupts.push(Interrupt { cond: default_leaf(0, ctx, &foe_moves), action: MoveRef::new(&mv), line: 0 });
        changed = true;
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        theme::caption(ui, "Fallback");
        let none = "next usable step";
        let mut picked: Option<Option<String>> = None;
        egui::ComboBox::from_id_salt(id.with("fallback")).selected_text(section.fallback.as_ref().map(|m| m.name.clone()).unwrap_or_else(|| none.into())).width(130.0).show_ui(ui, |ui| {
            if ui.selectable_label(section.fallback.is_none(), none).clicked() {
                picked = Some(None);
            }
            for m in &ctx.my_moves {
                if ui.selectable_label(section.fallback.as_ref().is_some_and(|f| f.name.eq_ignore_ascii_case(m)), m).clicked() {
                    picked = Some(Some(m.clone()));
                }
            }
        });
        ui.label(egui::RichText::new("used when the planned move has no PP or is disabled").size(12.0).color(theme::FAINT));
        if let Some(p) = picked {
            section.fallback = p.map(|m| MoveRef::new(&m));
            changed = true;
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn steps_get_repeats_by_move_kind() {
        let ctx = FormCtx {
            my_moves: ["Slash", "Swords Dance", "Hypnosis", "Growl"].iter().map(|s| s.to_string()).collect(),
            my_kinds: vec![
                classify("SLASH", true, None),
                classify("SWORDS DANCE", false, Some(Stat::Atk)),
                classify("HYPNOSIS", false, None),
                classify("GROWL", false, None),
            ],
            foes: vec![],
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
                Repeat::ToStage(Some(Stat::Atk), 6),
                Repeat::Until(Expr::StatusIs(Who::Foe, StatusKind::Slp)),
                Repeat::Until(Expr::Cmp(Quantity::Stage(Who::Foe, Stat::Atk), CmpOp::Le, Quantity::Literal(-6))),
                Repeat::UntilKo,
            ]
        );
        // The app reparses the printed text after every form edit, so the repeats must survive it.
        let section = Section { target: Target::Default, interrupts: vec![], steps: steps.clone(), fallback: None, line: 0 };
        let printed = Strategy { sections: vec![section] }.to_string();
        let reparsed: Vec<_> = strategy::parse::parse(&printed).unwrap().sections[0].steps.iter().map(|s| s.repeat.clone()).collect();
        assert_eq!(reparsed, repeats, "{printed}");
        // Moving the attack up a place: it is no longer last, so it becomes once.
        steps.swap(3, 4);
        settle_last(&mut steps, &ctx, Some(3));
        assert_eq!(steps[3].repeat, Repeat::Once);
        assert!(matches!(steps[4].repeat, Repeat::Until(_)));
    }
}
