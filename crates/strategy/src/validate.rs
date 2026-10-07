//! Check a parsed strategy against the ROM and the battle before anything runs: every move must
//! exist and be one of mine (or, in enemy-move conditions, one the enemy knows), every section
//! must name a mon the trainer actually has, and every damage condition must be one the
//! calculator supports.

use crate::ast::*;

/// What validation needs to know about the game and this battle.
pub trait GameInfo {
    /// 1 to 4.
    fn generation(&self) -> u8;
    /// Move id by (case- and punctuation-insensitive) name.
    fn move_id(&self, name: &str) -> Option<u16>;
    fn move_name(&self, id: u16) -> String;
    /// Species id by name.
    fn species_id(&self, name: &str) -> Option<u16>;
    fn species_name(&self, id: u16) -> String;
    /// The stat a move raises, for `Move to +N`.
    fn raised_stat(&self, move_id: u16) -> Option<Stat>;
    /// Whether the damage calculator can predict this move (Err explains why not).
    fn damage_supported(&self, move_id: u16) -> Result<(), String>;
    /// My mon's moves.
    fn my_moves(&self) -> Vec<u16>;
    /// The enemy party: (species, moves) per slot. Moves may be empty if unknown.
    fn foe_party(&self) -> Vec<(u16, Vec<u16>)>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
    /// Warnings do not stop a run.
    pub warning: bool,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}{}", self.line, if self.warning { "warning: " } else { "" }, self.message)
    }
}

/// Resolve names in place. Returns errors and warnings; the strategy is usable if there are no
/// errors.
pub fn validate(strategy: &mut Strategy, info: &dyn GameInfo) -> Vec<Problem> {
    let mut problems = Vec::new();
    let my_moves = info.my_moves();
    let party = info.foe_party();
    let mut warnings = Vec::new();
    let mut error = |line: usize, message: String| problems.push(Problem { line, message, warning: false });

    let mine_list = my_moves.iter().filter(|&&m| m != 0).map(|&m| info.move_name(m)).collect::<Vec<_>>().join(", ");

    // Which enemy slots each section covers (for checking enemy-move conditions).
    let mut covered = vec![false; party.len()];
    let mut section_slots: Vec<Vec<usize>> = Vec::new();
    for section in &strategy.sections {
        let slots: Vec<usize> = match &section.target {
            Target::Species(name) => match info.species_id(name) {
                None => {
                    error(section.line, format!("`{name}` is not a Pokémon"));
                    vec![]
                }
                Some(id) => {
                    let slots: Vec<usize> = party.iter().enumerate().filter(|(_, (s, _))| *s == id).map(|(i, _)| i).collect();
                    if slots.is_empty() {
                        let names: Vec<String> = party.iter().map(|(s, _)| species_label(info, *s)).collect();
                        error(section.line, format!("the trainer has no {name} (their party: {})", names.join(", ")));
                    }
                    slots
                }
            },
            Target::Slot(n) => {
                if (*n as usize) > party.len() {
                    error(section.line, format!("the trainer has only {} Pokémon, so there is no #{n}", party.len()));
                    vec![]
                } else {
                    vec![*n as usize - 1]
                }
            }
            Target::Default => vec![],
        };
        for &s in &slots {
            covered[s] = true;
        }
        section_slots.push(slots);
    }
    let has_default = strategy.sections.iter().any(|s| s.target == Target::Default);
    for (i, (s, _)) in party.iter().enumerate() {
        if !covered[i] && !has_default {
            // A slot named by both species and #N is fine; a missing one is an error.
            error(
                strategy.sections.last().map(|s| s.line).unwrap_or(1),
                format!("no section for the trainer's {} (#{}); add one or a `default:` section", species_label(info, *s), i + 1),
            );
        }
    }

    for (si, section) in strategy.sections.iter_mut().enumerate() {
        let foe_moves: Vec<u16> = if section_slots[si].is_empty() {
            party.iter().flat_map(|(_, m)| m.iter().copied()).collect()
        } else {
            section_slots[si].iter().flat_map(|&s| party[s].1.iter().copied()).collect()
        };
        let foe_known = !foe_moves.is_empty();

        let check_mine = |m: &mut MoveRef, line: usize, error: &mut dyn FnMut(usize, String)| match info.move_id(&m.name) {
            None => error(line, format!("`{}` is not a move", m.name)),
            Some(id) => {
                m.id = id;
                if !my_moves.contains(&id) {
                    error(line, format!("your Pokémon does not know {} (it knows {mine_list})", info.move_name(id)));
                }
            }
        };

        for step in &mut section.steps {
            check_mine(&mut step.action, step.line, &mut error);
            for m in &mut step.alternate {
                check_mine(m, step.line, &mut error);
            }
            if step.retrap && step.action.id != 0 && !is_trapping_move(&info.move_name(step.action.id)) {
                warnings.push(Problem {
                    line: step.line,
                    message: format!("{} does not trap, so `retrap` never fires", info.move_name(step.action.id)),
                    warning: true,
                });
            }
            if let Repeat::ToStage(stat @ None, _) = &mut step.repeat {
                match info.raised_stat(step.action.id) {
                    Some(s) => *stat = Some(s),
                    None => error(
                        step.line,
                        format!("say which stat `{} to` counts, e.g. `{} to atk +2`", step.action.name, step.action.name),
                    ),
                }
            }
            if let Repeat::Until(cond) = &mut step.repeat {
                check_expr(cond, step.line, info, &my_moves, &foe_moves, foe_known, &mut error);
            }
        }
        for int in &mut section.interrupts {
            check_mine(&mut int.action, int.line, &mut error);
            check_expr(&mut int.cond, int.line, info, &my_moves, &foe_moves, foe_known, &mut error);
        }
        if let Some(fb) = &mut section.fallback {
            check_mine(fb, section.line, &mut error);
        }
        for rule in &mut section.lose {
            check_expr(&mut rule.cond, rule.line, info, &my_moves, &foe_moves, foe_known, &mut error);
        }
    }
    // Rules for the whole battle: any enemy's moves.
    let all_foe_moves: Vec<u16> = party.iter().flat_map(|(_, m)| m.iter().copied()).collect();
    let all_known = !all_foe_moves.is_empty();
    for rule in &mut strategy.lose {
        check_expr(&mut rule.cond, rule.line, info, &my_moves, &all_foe_moves, all_known, &mut error);
    }
    problems.extend(warnings);
    problems
}

fn species_label(info: &dyn GameInfo, id: u16) -> String {
    info.species_name(id)
}

fn check_expr(
    e: &mut Expr,
    line: usize,
    info: &dyn GameInfo,
    my_moves: &[u16],
    foe_moves: &[u16],
    foe_known: bool,
    error: &mut dyn FnMut(usize, String),
) {
    let generation = info.generation();
    e.moves_mut(&mut |m, usage| {
        let Some(id) = info.move_id(&m.name) else {
            error(line, format!("`{}` is not a move", m.name));
            return;
        };
        m.id = id;
        let name = info.move_name(id);
        match usage {
            MoveUse::Mine | MoveUse::MineDamage => {
                if !my_moves.contains(&id) {
                    error(line, format!("your Pokémon does not know {name}"));
                }
            }
            MoveUse::FoeAny | MoveUse::FoeDamage | MoveUse::FoePp => {
                if foe_known && !foe_moves.contains(&id) {
                    error(line, format!("the enemy Pokémon this section covers does not know {name}"));
                }
            }
        }
        if usage == MoveUse::FoePp && generation == 1 {
            error(line, format!("Generation 1 never uses up the enemy's PP, so `foe.pp({name})` would never change"));
        }
        if matches!(usage, MoveUse::MineDamage | MoveUse::FoeDamage)
            && let Err(why) = info.damage_supported(id) {
                error(line, why);
            }
    });
}
