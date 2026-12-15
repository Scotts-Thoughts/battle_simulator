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
    /// The enemy's stat a move lowers (always or by chance), for `Move to -N`.
    fn lowered_stat(&self, move_id: u16) -> Option<Stat>;
    /// Whether the damage calculator can predict this move (Err explains why not).
    fn damage_supported(&self, move_id: u16) -> Result<(), String>;
    /// My mon's moves.
    fn my_moves(&self) -> Vec<u16>;
    /// The enemy party: (species, moves) per slot. Moves may be empty if unknown.
    fn foe_party(&self) -> Vec<(u16, Vec<u16>)>;
    /// My mon's level now.
    fn my_level(&self) -> u8 {
        0
    }
    /// The moves my mon's species learns by levelling up: (level, move). Empty if unknown.
    fn learnset(&self) -> Vec<(u8, u16)> {
        Vec::new()
    }
    /// Whether the simulator can answer the game's "which move should be forgotten?" (so a
    /// `learn` rule that forgets a move can be followed).
    fn can_forget_moves(&self) -> bool {
        true
    }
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
    // With Mimic, any enemy's move can become one of mine (it takes Mimic's slot once copied).
    let knows_mimic = my_moves.iter().any(|&m| m != 0 && is_mimic(&info.move_name(m)));
    let original_moves = my_moves.clone();
    let mut my_moves: Vec<u16> = if knows_mimic {
        my_moves.iter().copied().chain(party.iter().flat_map(|(_, m)| m.iter().copied())).collect()
    } else {
        my_moves
    };
    let generation = info.generation();

    // Moves a level-up can add: those the `learn` rules take and, while a slot is empty, any the
    // species learns from here on (the game fills an empty slot without asking).
    let level = info.my_level();
    let upcoming: Vec<(u8, u16)> = info.learnset().into_iter().filter(|&(l, m)| l > level && m != 0).collect();
    let learned: Vec<u16> = strategy
        .learn
        .iter()
        .filter(|r| !matches!(r.slot, LearnSlot::Skip))
        .filter_map(|r| info.move_id(&r.mv.name))
        .collect();
    for rule in &mut strategy.learn {
        let Some(id) = info.move_id(&rule.mv.name) else {
            error(rule.line, format!("`{}` is not a move", rule.mv.name));
            continue;
        };
        rule.mv.id = id;
        let name = info.move_name(id);
        if original_moves.contains(&id) {
            warnings.push(Problem { line: rule.line, message: format!("your Pokémon already knows {name}"), warning: true });
        } else if !upcoming.is_empty() && !upcoming.iter().any(|&(_, m)| m == id) {
            warnings.push(Problem {
                line: rule.line,
                message: format!("your Pokémon does not learn {name} by levelling up after level {level}, so this never happens"),
                warning: true,
            });
        }
        match &mut rule.slot {
            LearnSlot::Over(old) => match info.move_id(&old.name) {
                None => error(rule.line, format!("`{}` is not a move", old.name)),
                Some(oid) => {
                    old.id = oid;
                    if oid == id {
                        error(rule.line, format!("{name} cannot replace itself"));
                    } else if !original_moves.contains(&oid) && !learned.contains(&oid) {
                        error(rule.line, format!("your Pokémon does not know {} (it knows {mine_list}), so it cannot forget it", info.move_name(oid)));
                    }
                }
            },
            LearnSlot::Slot(_) | LearnSlot::Skip => {}
        }
        if !matches!(rule.slot, LearnSlot::Skip) && !info.can_forget_moves() {
            error(
                rule.line,
                format!("in Generation {generation} the simulator cannot yet pick the move to forget, so a move offered with every slot full is not learned; use `don't learn {name}`"),
            );
        }
    }
    my_moves.extend(&learned);
    if original_moves.iter().filter(|&&m| m != 0).count() < 4 {
        my_moves.extend(upcoming.iter().map(|&(_, m)| m));
    }
    // "it learns it at level 31: add `learn Thunderbolt over ...`" for a move not known yet.
    let learn_hint = |id: u16| -> String {
        match upcoming.iter().find(|&&(_, m)| m == id) {
            Some(&(l, _)) => format!("; it learns it at level {l}: add `learn {} over <move>` (or `in slot N`) to learn it then", info.move_name(id)),
            None => String::new(),
        }
    };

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

    // One of my moves to use; `foe_moves` are those of the enemies it is used against.
    let check_mine = |m: &mut MoveRef, line: usize, foe_moves: &[u16], error: &mut dyn FnMut(usize, String), warnings: &mut Vec<Problem>| {
        // `best`: whichever of my attacks is best this turn.
        if is_best(&m.name) {
            m.id = BEST;
            if m.copies.is_some() {
                error(line, "`best` picks an attack itself; it takes no move in parentheses".into());
            }
            return;
        }
        match info.move_id(&m.name) {
            None => error(line, format!("`{}` is not a move", m.name)),
            Some(id) => {
                m.id = id;
                if !my_moves.contains(&id) {
                    let mimic = if knows_mimic { ", and Mimic can copy the enemies' moves" } else { "" };
                    error(line, format!("your Pokémon does not know {} (it knows {mine_list}{mimic}){}", info.move_name(id), learn_hint(id)));
                }
            }
        }
        let name = info.move_name(m.id);
        match &mut m.copies {
            Some(_) if m.id != 0 && !is_mimic(&name) => {
                error(line, format!("only Mimic takes a move in parentheses (`Mimic(Leer)`), not {name}"))
            }
            Some(_) if generation != 1 => error(
                line,
                format!(
                    "in Generation {generation} Mimic copies the enemy's last move, so there is none to pick; write e.g. `when foe.last_move == Leer: Mimic`"
                ),
            ),
            Some(c) => match info.move_id(&c.name) {
                None => error(line, format!("`{}` is not a move", c.name)),
                Some(cid) => {
                    c.id = cid;
                    if !foe_moves.is_empty() && !foe_moves.contains(&cid) {
                        error(line, format!("Mimic cannot copy {}: the enemy Pokémon it is used against does not know it", info.move_name(cid)));
                    }
                }
            },
            None if generation == 1 && is_mimic(&name) => warnings.push(Problem {
                line,
                message: "Mimic without a move copies the enemy's first one; write e.g. `Mimic(Leer)` to choose".into(),
                warning: true,
            }),
            None => {}
        }
    };

    for (si, section) in strategy.sections.iter_mut().enumerate() {
        let foe_moves: Vec<u16> = if section_slots[si].is_empty() {
            party.iter().flat_map(|(_, m)| m.iter().copied()).collect()
        } else {
            section_slots[si].iter().flat_map(|&s| party[s].1.iter().copied()).collect()
        };
        let foe_known = !foe_moves.is_empty();

        for step in &mut section.steps {
            check_mine(&mut step.action, step.line, &foe_moves, &mut error, &mut warnings);
            for m in &mut step.alternate {
                check_mine(m, step.line, &foe_moves, &mut error, &mut warnings);
            }
            if step.retrap && step.action.id != 0 && (step.action.id == BEST || !is_trapping_move(&info.move_name(step.action.id))) {
                let name = if step.action.id == BEST { "`best`".to_string() } else { info.move_name(step.action.id) };
                warnings.push(Problem {
                    line: step.line,
                    message: format!("{name} does not trap, so `retrap` never fires"),
                    warning: true,
                });
            }
            if let Repeat::ToStage(who, stat @ None, _) = &mut step.repeat {
                let id = step.action.id;
                let (known, example) = match who {
                    _ if id == BEST => (None, "atk +2"),
                    Who::Me => (info.raised_stat(id), "atk +2"),
                    Who::Foe => (info.lowered_stat(id), "foe.acc -6"),
                };
                match known {
                    Some(s) => *stat = Some(s),
                    None => error(step.line, format!("say which stat `{} to` counts, e.g. `{} to {example}`", step.action.name, step.action.name)),
                }
            }
            if let Repeat::Until(cond) = &mut step.repeat {
                check_expr(cond, step.line, info, &my_moves, &foe_moves, foe_known, &mut error);
            }
        }
        for int in section.interrupts.iter_mut().filter(|i| !i.off) {
            check_mine(&mut int.action, int.line, &foe_moves, &mut error, &mut warnings);
            check_expr(&mut int.cond, int.line, info, &my_moves, &foe_moves, foe_known, &mut error);
        }
        if let Some(fb) = &mut section.fallback {
            check_mine(fb, section.line, &foe_moves, &mut error, &mut warnings);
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
    for int in strategy.interrupts.iter_mut().filter(|i| !i.off) {
        check_mine(&mut int.action, int.line, &all_foe_moves, &mut error, &mut warnings);
        check_expr(&mut int.cond, int.line, info, &my_moves, &all_foe_moves, all_known, &mut error);
    }
    problems.extend(warnings);
    problems
}

/// Whether a condition asks about `mimicked`.
fn mentions_mimicked(e: &Expr) -> bool {
    match e {
        Expr::Or(a, b) | Expr::And(a, b) => mentions_mimicked(a) || mentions_mimicked(b),
        Expr::Not(a) => mentions_mimicked(a),
        Expr::Mimicked(_) => true,
        _ => false,
    }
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
    // `mimicked`: only with Mimic.
    let knows_mimic = || info.my_moves().iter().any(|&m| m != 0 && is_mimic(&info.move_name(m)));
    if mentions_mimicked(e) && !knows_mimic() {
        error(line, "your Pokémon does not know Mimic, so `mimicked` never holds".into());
    }
    // `foe.is(...)`, `alive(...)`: a mon the trainer has.
    e.foes(&mut |t| {
        let party = info.foe_party();
        let names = || party.iter().map(|(s, _)| species_label(info, *s)).collect::<Vec<_>>().join(", ");
        match t {
            Target::Species(name) => match info.species_id(name) {
                None => error(line, format!("`{name}` is not a Pokémon")),
                Some(id) if !party.is_empty() && !party.iter().any(|(s, _)| *s == id) => {
                    error(line, format!("the trainer has no {name} (their party: {})", names()))
                }
                Some(_) => {}
            },
            Target::Slot(n) if !party.is_empty() && (*n as usize) > party.len() => {
                error(line, format!("the trainer has only {} Pokémon, so there is no #{n}", party.len()))
            }
            _ => {}
        }
    });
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
            // A move Mimic copied from any enemy in the battle, not just the one out.
            MoveUse::Mimicked => {
                let party = info.foe_party();
                let all: Vec<u16> = party.iter().flat_map(|(_, m)| m.iter().copied()).collect();
                if !all.is_empty() && !all.contains(&id) {
                    error(line, format!("no enemy Pokémon in this battle knows {name}, so Mimic cannot copy it"));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    /// Pikachu at level 25 with Thunder Shock, Growl, Thunder Wave and Quick Attack, against a
    /// trainer with a Rattata; it learns Swift at 26 and Agility at 33.
    struct Info {
        generation: u8,
        moves: Vec<u16>,
    }

    const NAMES: [(u16, &str); 8] =
        [(84, "THUNDERSHOCK"), (45, "GROWL"), (86, "THUNDER WAVE"), (98, "QUICK ATTACK"), (129, "SWIFT"), (97, "AGILITY"), (87, "THUNDER"), (33, "TACKLE")];

    impl GameInfo for Info {
        fn generation(&self) -> u8 {
            self.generation
        }
        fn move_id(&self, name: &str) -> Option<u16> {
            let n: String = name.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
            NAMES.iter().find(|(_, m)| m.replace(' ', "") == n).map(|(id, _)| *id)
        }
        fn move_name(&self, id: u16) -> String {
            NAMES.iter().find(|(i, _)| *i == id).map(|(_, n)| n.to_string()).unwrap_or_default()
        }
        fn species_id(&self, name: &str) -> Option<u16> {
            name.eq_ignore_ascii_case("rattata").then_some(19)
        }
        fn species_name(&self, _: u16) -> String {
            "RATTATA".into()
        }
        fn raised_stat(&self, _: u16) -> Option<Stat> {
            None
        }
        fn lowered_stat(&self, _: u16) -> Option<Stat> {
            None
        }
        fn damage_supported(&self, _: u16) -> Result<(), String> {
            Ok(())
        }
        fn my_moves(&self) -> Vec<u16> {
            self.moves.clone()
        }
        fn foe_party(&self) -> Vec<(u16, Vec<u16>)> {
            vec![(19, vec![33])]
        }
        fn my_level(&self) -> u8 {
            25
        }
        fn learnset(&self) -> Vec<(u8, u16)> {
            vec![(1, 84), (9, 86), (16, 98), (26, 129), (33, 97)]
        }
        fn can_forget_moves(&self) -> bool {
            self.generation <= 2
        }
    }

    fn check(text: &str, generation: u8, moves: &[u16]) -> Vec<Problem> {
        let mut s = parse(text).unwrap();
        validate(&mut s, &Info { generation, moves: moves.to_vec() })
    }

    #[test]
    fn learned_moves_count_as_mine() {
        let full = [84, 45, 86, 98];
        assert_eq!(check("learn Swift over Growl\nRattata: Thunder Shock, Swift\n", 1, &full), vec![]);
        assert_eq!(check("learn Swift in slot 2\nRattata: Swift\n", 2, &full), vec![]);
        // Without a rule, a move it learns later is not one of its own, and the error says how.
        let p = check("Rattata: Swift\n", 1, &full);
        assert!(p.len() == 1 && !p[0].warning && p[0].message.contains("learns it at level 26"), "{p:?}");
        // With a slot free, the game learns it without asking.
        assert_eq!(check("Rattata: Agility, Swift\n", 1, &[84, 45, 0, 0]), vec![]);
    }

    #[test]
    fn mimic_conditions_are_checked() {
        let mimic = [84, 102, 0, 0];
        // Mimic is not in the test's names; any id named MIMIC counts.
        struct WithMimic(Info);
        impl GameInfo for WithMimic {
            fn generation(&self) -> u8 { self.0.generation() }
            fn move_id(&self, n: &str) -> Option<u16> { if n.eq_ignore_ascii_case("mimic") { Some(102) } else { self.0.move_id(n) } }
            fn move_name(&self, id: u16) -> String { if id == 102 { "MIMIC".into() } else { self.0.move_name(id) } }
            fn species_id(&self, n: &str) -> Option<u16> { self.0.species_id(n) }
            fn species_name(&self, id: u16) -> String { self.0.species_name(id) }
            fn raised_stat(&self, _: u16) -> Option<Stat> { None }
            fn lowered_stat(&self, _: u16) -> Option<Stat> { None }
            fn damage_supported(&self, _: u16) -> Result<(), String> { Ok(()) }
            fn my_moves(&self) -> Vec<u16> { self.0.my_moves() }
            fn foe_party(&self) -> Vec<(u16, Vec<u16>)> { self.0.foe_party() }
        }
        let run = |text: &str, generation: u8, moves: &[u16]| {
            let mut s = parse(text).unwrap();
            validate(&mut s, &WithMimic(Info { generation, moves: moves.to_vec() }))
        };
        assert_eq!(run("Rattata:\n  when mimicked(Tackle): Tackle\n  Mimic(Tackle), Thunder Shock\n", 1, &mimic), vec![]);
        assert_eq!(run("Rattata:\n  when not mimicked and foe.last_move == Tackle: Mimic\n  when knows(Tackle): Tackle\n  Thunder Shock\n", 2, &mimic), vec![]);
        // No enemy knows Swift; no Mimic at all.
        let p = run("Rattata:\n  when mimicked(Swift): Thunder Shock\n  Thunder Shock\n", 1, &mimic);
        assert!(p.len() == 1 && p[0].message.contains("no enemy"), "{p:?}");
        let p = run("Rattata:\n  when mimicked: Growl\n  Thunder Shock\n", 1, &[84, 45, 0, 0]);
        assert!(p.iter().any(|p| p.message.contains("does not know Mimic")), "{p:?}");
    }

    #[test]
    fn enemy_mons_named_in_conditions_are_checked() {
        let full = [84, 45, 86, 98];
        assert_eq!(check("Rattata:\n  when foe.is(Rattata) and alive(#1): Growl\n  Thunder Shock\n", 1, &full), vec![]);
        let p = check("Rattata:\n  when alive(Pidgey): Growl\n  Thunder Shock\n", 1, &full);
        assert!(p.len() == 1 && p[0].message.contains("not a Pokémon"), "{p:?}");
        let p = check("Rattata: Thunder Shock until foe.is(#2)\n", 1, &full);
        assert!(p.len() == 1 && p[0].message.contains("no #2"), "{p:?}");
    }

    #[test]
    fn learn_rules_are_checked() {
        let full = [84, 45, 86, 98];
        // Forgetting a move it does not know, or the move itself.
        let p = check("learn Swift over Tackle\nRattata: Swift\n", 1, &full);
        assert!(p.iter().any(|p| !p.warning && p.message.contains("does not know TACKLE")), "{p:?}");
        assert!(check("learn Swift over Swift\nRattata: Swift\n", 1, &full).iter().any(|p| !p.warning));
        // Over a move an earlier rule teaches is fine.
        assert_eq!(check("learn Swift over Growl\nlearn Agility over Swift\nRattata: Agility\n", 1, &full), vec![]);
        // A move it does not learn by levelling up: a warning.
        let p = check("learn Thunder over Growl\nRattata: Thunder Shock\n", 1, &full);
        assert!(p.len() == 1 && p[0].warning, "{p:?}");
        // Where the simulator cannot pick the move to forget, only `don't learn` is allowed.
        assert!(check("learn Swift over Growl\nRattata: Thunder Shock\n", 3, &full).iter().any(|p| !p.warning));
        assert_eq!(check("don't learn Swift\nRattata: Thunder Shock\n", 3, &full), vec![]);
    }
}
