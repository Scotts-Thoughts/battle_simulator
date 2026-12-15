//! Running a validated strategy for one battle: which move to use each turn.

use crate::ast::*;
pub use crate::best::MoveOutlook;
use crate::best::Situation;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// The battle as the strategy sees it at a decision point.
pub trait BattleView {
    fn hp(&self, who: Who) -> u16;
    fn max_hp(&self, who: Who) -> u16;
    fn level(&self, who: Who) -> u8;
    fn status(&self, who: Who) -> StatusKind;
    /// Stage -6..=+6.
    fn stage(&self, who: Who, stat: Stat) -> i8;
    fn flag(&self, who: Who, flag: Flag) -> bool;
    fn weather(&self) -> WeatherKind;
    /// Turns the weather has left, counting the turn being chosen (0 with none, 255 forever).
    fn weather_turns(&self) -> u8;
    /// My four moves (0 = empty slot).
    fn my_moves(&self) -> [u16; 4];
    /// PP left in each of my slots.
    fn my_pp(&self) -> [u8; 4];
    /// The enemy mon's four moves (0 = empty slot) and the PP left in each.
    fn foe_moves(&self) -> [u16; 4];
    fn foe_pp(&self) -> [u8; 4];
    /// Slot (0-3) of my disabled move, if any.
    fn my_disabled_slot(&self) -> Option<usize>;
    /// My slots the game will not let me pick for another reason (Taunt, Torment, Encore,
    /// Imprison, a Choice Band lock).
    fn my_locked_slots(&self) -> [bool; 4] {
        [false; 4]
    }
    /// The last move each side used (0 = none).
    fn last_move(&self, who: Who) -> u16;
    /// Enemy party slot (0-based) of the mon on the field.
    fn foe_slot(&self) -> u8;
    fn foe_species(&self) -> u16;
    /// Enemy mons with HP left, including the one out.
    fn foes_left(&self) -> u8;
    /// The enemy party in slot order: (species, HP left), the mon out with its HP now.
    fn foe_party(&self) -> Vec<(u16, u16)> {
        Vec::new()
    }
    /// Whether `species` is the Pokémon called `name` (case, spaces and punctuation aside).
    fn species_named(&self, _species: u16, _name: &str) -> bool {
        false
    }
    /// Can this enemy move KO me right now (highest roll; with `crit`, counting a critical hit)?
    /// `None` means any of the enemy's moves.
    fn foe_can_ko_me(&self, mv: Option<u16>, crit: bool) -> bool;
    /// Can my move KO the enemy with at least `chance` percent, over the damage roll (and the
    /// number of hits)? 0 means any chance at all (highest roll), 100 always (lowest roll).
    fn i_can_ko_foe(&self, mv: u16, crit: bool, chance: u8) -> bool;
    /// Who moves first when both use moves of the same priority, by the game's turn-order rule
    /// (Quick Claw's random chance aside): `Greater` me, `Less` the enemy, `Equal` a speed tie
    /// the game settles at random.
    fn speed_order(&self) -> std::cmp::Ordering;
    /// My move in `slot` as `best` weighs it; `None` for a move that does no damage, or one
    /// `best` should never pick (Explosion, Focus Punch, Dream Eater on a foe that is awake, ...).
    fn move_outlook(&self, _slot: usize) -> Option<MoveOutlook> {
        None
    }
}

/// The slot `best` picks among the usable ones (see [`crate::best`]); `None` if none of them does
/// damage.
pub fn best_slot(view: &dyn BattleView, usable: &[bool; 4]) -> Option<usize> {
    let moves: Vec<MoveOutlook> = (0..4).filter(|&s| usable[s]).filter_map(|s| view.move_outlook(s)).collect();
    if moves.is_empty() {
        return None;
    }
    let situation = Situation {
        foe_hp: view.hp(Who::Foe) as u32,
        my_hp: view.hp(Who::Me) as u32,
        threatened: view.foe_can_ko_me(None, false),
        speed: view.speed_order(),
    };
    crate::best::choose(&moves, &situation)
}

/// Why a move was chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Reason {
    /// Step `index` of the section (0-based).
    Step(usize),
    /// Interrupt `index` of the section fired.
    Interrupt(usize),
    /// Interrupt `index` of the whole battle's (before the first section) fired.
    GlobalInterrupt(usize),
    /// Step `index` (done, marked `retrap`) again: the enemy mon its move held got free.
    Retrap(usize),
    /// The planned move could not be used (no PP or disabled); this one was used instead.
    Fallback { planned: u16 },
    /// Nothing in the strategy was usable.
    AnyUsable { planned: u16 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub move_id: u16,
    /// Slot 0-3 on my mon.
    pub slot: usize,
    pub reason: Reason,
    /// Index of the section used.
    pub section: usize,
    /// For `Mimic(Move)`: the enemy's move to pick in Generation 1's Mimic menu.
    pub copy: Option<u16>,
}

#[derive(Clone, Debug, Default)]
struct Progress {
    step: usize,
    uses: u32,
}

/// Per-battle state of a strategy.
#[derive(Clone, Debug)]
pub struct Executor<'s> {
    strategy: &'s Strategy,
    progress: HashMap<usize, Progress>,
    /// For a section whose steps are all done: its progress through the `default:` section's.
    after: HashMap<usize, Progress>,
    /// Moves each enemy slot has used since it last came in.
    foe_used: HashMap<u8, HashSet<u16>>,
    /// Moves I have chosen since the enemy mon on the field came in.
    mine_here: HashSet<u16>,
    current_foe: Option<u8>,
    /// My slot that held Mimic when last seen: once Mimic copies a move, the move sits there.
    mimic_slot: Option<usize>,
    turn: u32,
    turns_here: u32,
}

impl<'s> Executor<'s> {
    pub fn new(strategy: &'s Strategy) -> Executor<'s> {
        Executor {
            strategy,
            progress: HashMap::new(),
            after: HashMap::new(),
            foe_used: HashMap::new(),
            mine_here: HashSet::new(),
            current_foe: None,
            mimic_slot: None,
            turn: 0,
            turns_here: 0,
        }
    }

    /// The section that covers the enemy in `slot` with `species`.
    pub fn section_for(&self, slot: u8, species_matches: impl Fn(&str) -> bool) -> Option<usize> {
        let s = &self.strategy.sections;
        s.iter()
            .position(|sec| sec.target == Target::Slot(slot + 1))
            .or_else(|| s.iter().position(|sec| matches!(&sec.target, Target::Species(n) if species_matches(n))))
            .or_else(|| s.iter().position(|sec| sec.target == Target::Default))
    }

    /// Record what happened since the last decision (call before `decide`). The game clears the
    /// enemy's last move when a new mon comes in, so a nonzero last move belongs to this mon.
    pub fn observe(&mut self, view: &dyn BattleView) {
        let slot = view.foe_slot();
        if self.current_foe != Some(slot) {
            self.current_foe = Some(slot);
            self.turns_here = 0;
            self.foe_used.insert(slot, HashSet::new());
            self.mine_here.clear();
        }
        if let Some(s) = view.my_moves().iter().position(|&m| m == MIMIC) {
            self.mimic_slot = Some(s);
        }
        let last = view.last_move(Who::Foe);
        if last != 0 {
            self.foe_used.entry(slot).or_default().insert(last);
        }
    }

    pub fn turn(&self) -> u32 {
        self.turn
    }

    /// The move my Mimic has copied: what sits now in the slot Mimic was last seen in (by
    /// [`Executor::observe`]), once it is no longer Mimic.
    pub fn mimicked(&self, view: &dyn BattleView) -> Option<u16> {
        let m = view.my_moves()[self.mimic_slot?];
        (m != 0 && m != MIMIC).then_some(m)
    }

    pub fn turns_here(&self) -> u32 {
        self.turns_here
    }

    /// Whether a strategy has any `lose when` rules (the driver then checks them every frame).
    pub fn has_loss_rules(&self) -> bool {
        !self.strategy.lose.is_empty() || self.strategy.sections.iter().any(|s| !s.lose.is_empty())
    }

    /// The first `lose when` rule that holds now, the section's (`section`, from
    /// [`Executor::section_for`]) before the whole battle's, as text: "Venusaur: foe.used(Sunny
    /// Day)", "every enemy: my.hp% < 50". Checked any time, not just at decisions: an enemy's move
    /// counts as used as soon as the game shows it as its last move.
    pub fn lost(&self, view: &dyn BattleView, section: Option<usize>) -> Option<String> {
        let sec = section.and_then(|i| self.strategy.sections.get(i));
        if let Some(r) = sec.and_then(|s| s.lose.iter().find(|r| self.eval_with(&r.cond, view, true))) {
            return Some(format!("{}: {}", sec.unwrap().target, r.cond));
        }
        self.strategy.lose.iter().find(|r| self.eval_with(&r.cond, view, true)).map(|r| format!("every enemy: {}", r.cond))
    }

    /// Choose this turn's move. `section` is from [`Executor::section_for`].
    pub fn decide(&mut self, view: &dyn BattleView, section_index: usize) -> Decision {
        let d = self.choose(view, section_index);
        self.mine_here.insert(d.move_id);
        d
    }

    fn choose(&mut self, view: &dyn BattleView, section_index: usize) -> Decision {
        self.turn += 1;
        self.turns_here += 1;
        let section = &self.strategy.sections[section_index];
        let usable = usable_slots(view);
        // `best` is worked out once a turn, and only if something asks for it.
        let best = std::cell::OnceCell::new();
        let can_use = |m: &MoveRef| can_use(view, &usable, &best, m);
        let decision = |m: &MoveRef, reason: Reason| decision(view, &usable, &best, section_index, m, reason);

        // Interrupts first, the section's then the whole battle's; they do not move the step list.
        let fired = |ints: &[Interrupt]| ints.iter().position(|int| !int.off && self.eval(&int.cond, view) && can_use(&int.action));
        if let Some(i) = fired(&section.interrupts) {
            return decision(&section.interrupts[i].action, Reason::Interrupt(i));
        }
        if let Some(i) = fired(&self.strategy.interrupts) {
            return decision(&self.strategy.interrupts[i].action, Reason::GlobalInterrupt(i));
        }

        // The section's own steps, then (once they are all done) the `default:` section's.
        let mut p = self.progress.remove(&section_index).unwrap_or_default();
        self.advance(&mut p, &section.steps, view);
        // A done `retrap` step whose move held this enemy mon, now free: trap it again.
        if let Some(d) = self.retrap(view, section_index, &p, &usable, &best) {
            self.progress.insert(section_index, p);
            return d;
        }
        // A last step with an end (`x4`, `until ...`, `to +2`) is done: the enemy is handed to the
        // `default:` section's steps, from its first, if there is one. (A plain last `Move` never
        // ends, so the enemy's own section keeps it until the KO.)
        let default = self.strategy.sections.iter().position(|s| s.target == Target::Default).filter(|&d| d != section_index);
        if p.step >= section.steps.len()
            && let Some(d) = default.filter(|&d| !self.strategy.sections[d].steps.is_empty())
        {
            self.progress.insert(section_index, p);
            let mut q = self.after.remove(&section_index).unwrap_or_default();
            self.advance(&mut q, &self.strategy.sections[d].steps, view);
            let chosen = match self.retrap(view, d, &q, &usable, &best) {
                Some(r) => r,
                None => self.play(view, d, &mut q, &usable, &best),
            };
            self.after.insert(section_index, q);
            return chosen;
        }
        let chosen = self.play(view, section_index, &mut p, &usable, &best);
        self.progress.insert(section_index, p);
        chosen
    }

    /// Move `p` past the steps that are finished.
    fn advance(&self, p: &mut Progress, steps: &[Step], view: &dyn BattleView) {
        while p.step < steps.len() {
            let step = &steps[p.step];
            let last = p.step + 1 == steps.len();
            // A step with moves in turn counts rounds: one use of each.
            let round = 1 + step.alternate.len() as u32;
            let done = match &step.repeat {
                Repeat::Once => p.uses >= round && !last,
                Repeat::Times(n) => p.uses >= n * round,
                Repeat::Until(c) => self.eval(c, view),
                Repeat::UntilKo => false,
                Repeat::ToStage(who, stat, n) => stage_reached(view.stage(*who, stat.unwrap_or(Stat::Atk)), *n),
            };
            if !done {
                break;
            }
            p.step += 1;
            p.uses = 0;
        }
    }

    /// A done `retrap` step in section `index` whose move held this enemy mon, now free: trap it
    /// again. Like an interrupt, this does not move the step list.
    fn retrap(
        &self,
        view: &dyn BattleView,
        index: usize,
        p: &Progress,
        usable: &[bool; 4],
        best: &std::cell::OnceCell<Option<usize>>,
    ) -> Option<Decision> {
        if view.flag(Who::Foe, Flag::Bound) {
            return None;
        }
        let steps = &self.strategy.sections[index].steps;
        let (i, m) = steps[..p.step.min(steps.len())]
            .iter()
            .enumerate()
            .map(|(i, s)| (i, &s.action))
            .find(|&(i, m)| steps[i].retrap && self.mine_here.contains(&m.id) && can_use(view, usable, best, m))?;
        Some(decision(view, usable, best, index, m, Reason::Retrap(i)))
    }

    /// The move for step `p` of section `index` (past the end: the last step's move again).
    fn play(
        &self,
        view: &dyn BattleView,
        index: usize,
        p: &mut Progress,
        usable: &[bool; 4],
        best: &std::cell::OnceCell<Option<usize>>,
    ) -> Decision {
        let section = &self.strategy.sections[index];
        let steps = &section.steps;
        let can_use = |m: &MoveRef| can_use(view, usable, best, m);
        let decision = |m: &MoveRef, reason: Reason| decision(view, usable, best, index, m, reason);
        let at_step = p.step.min(steps.len() - 1);
        let moves: Vec<&MoveRef> = steps[at_step].moves().collect();
        let at = p.uses as usize % moves.len();
        let planned = moves[at];
        let fallback = Reason::Fallback { planned: planned.id };
        // Moves in turn: one that cannot be used is skipped, and the turn goes on from the next.
        let in_turn = (1..moves.len()).map(|k| (k, moves[(at + k) % moves.len()])).find(|&(_, m)| can_use(m));
        if can_use(planned) {
            p.uses += 1;
            decision(planned, Reason::Step(at_step))
        } else if let Some((k, next)) = in_turn {
            p.uses += k as u32 + 1;
            decision(next, fallback)
        } else if let Some(next) = steps[at_step..].iter().flat_map(|s| s.moves()).find(|&m| can_use(m)) {
            decision(next, fallback)
        } else if let Some(fb) = section.fallback.as_ref().filter(|f| can_use(f)) {
            decision(fb, fallback)
        } else {
            // Nothing planned can be used: the best attack, else any usable move (else the game
            // uses Struggle whatever is picked).
            let slot = best_slot_once(view, usable, best).or_else(|| usable.iter().position(|&u| u)).unwrap_or(0);
            Decision { move_id: view.my_moves()[slot], slot, reason: Reason::AnyUsable { planned: planned.id }, section: index, copy: None }
        }
    }

    fn quantity(&self, q: &Quantity, view: &dyn BattleView) -> i64 {
        match q {
            Quantity::Literal(v) => *v,
            Quantity::Hp(w) => view.hp(*w) as i64,
            Quantity::MaxHp(w) => view.max_hp(*w) as i64,
            Quantity::HpPercent(w) => {
                let max = view.max_hp(*w).max(1) as i64;
                // Rounded down, so `my.hp% < 50` means strictly below half.
                view.hp(*w) as i64 * 100 / max
            }
            Quantity::Stage(w, s) => view.stage(*w, *s) as i64,
            Quantity::Pp(m) => {
                let moves = view.my_moves();
                moves.iter().position(|&x| x == m.id).map(|s| view.my_pp()[s] as i64).unwrap_or(0)
            }
            Quantity::FoePp(m) => {
                let moves = view.foe_moves();
                moves.iter().position(|&x| x == m.id).map(|s| view.foe_pp()[s] as i64).unwrap_or(0)
            }
            Quantity::WeatherTurns => view.weather_turns() as i64,
            Quantity::Turn => self.turn as i64,
            Quantity::TurnsHere => self.turns_here as i64,
            Quantity::Level(w) => view.level(*w) as i64,
            Quantity::FoesLeft => view.foes_left() as i64,
        }
    }

    /// Evaluate a condition for the turn being decided (`turn` counts it).
    pub fn eval(&self, e: &Expr, view: &dyn BattleView) -> bool {
        self.eval_with(e, view, false)
    }

    /// `live`: between decisions, also count the enemy's last move as used (the moves seen are
    /// only recorded at decisions).
    fn eval_with(&self, e: &Expr, view: &dyn BattleView, live: bool) -> bool {
        match e {
            Expr::Or(a, b) => self.eval_with(a, view, live) || self.eval_with(b, view, live),
            Expr::And(a, b) => self.eval_with(a, view, live) && self.eval_with(b, view, live),
            Expr::Not(a) => !self.eval_with(a, view, live),
            Expr::Cmp(a, op, b) => op.apply(self.quantity(a, view), self.quantity(b, view)),
            Expr::StatusIs(w, s) => s.matches(view.status(*w)),
            Expr::WeatherIs(k) => view.weather() == *k,
            Expr::Flag(w, f) => view.flag(*w, *f),
            Expr::LastMoveIs(w, m) => view.last_move(*w) == m.id,
            Expr::Used(Who::Foe, m) => {
                self.current_foe.and_then(|s| self.foe_used.get(&s)).is_some_and(|set| set.contains(&m.id))
                    || (live && self.current_foe == Some(view.foe_slot()) && view.last_move(Who::Foe) == m.id)
            }
            Expr::Used(Who::Me, m) => view.last_move(Who::Me) == m.id,
            Expr::InKoRange { mv, crit } => view.foe_can_ko_me(mv.as_ref().map(|m| m.id), *crit),
            Expr::CanKo { mv, crit, chance } => view.i_can_ko_foe(mv.id, *crit, *chance),
            Expr::Outspeeds(Who::Me) => view.speed_order().is_gt(),
            Expr::Outspeeds(Who::Foe) => view.speed_order().is_lt(),
            Expr::FoeIs(t) => foe_matches(view, t, view.foe_slot(), view.foe_species()),
            Expr::FoeAlive(t) => {
                view.foe_party().iter().enumerate().any(|(i, &(species, hp))| hp > 0 && foe_matches(view, t, i as u8, species))
            }
            // Between decisions (`lose when`), a mon that came in since the last one counts too.
            Expr::FoeJustIn => self.current_foe != Some(view.foe_slot()) || self.turns_here <= 1,
            Expr::Knows(m) => m.id != 0 && view.my_moves().contains(&m.id),
            Expr::Mimicked(m) => self.mimicked(view).is_some_and(|c| m.as_ref().is_none_or(|m| m.id == c)),
            Expr::Const(b) => *b,
        }
    }
}

/// Whether the enemy in party `slot` (0-based) with `species` is the one `target` names.
fn foe_matches(view: &dyn BattleView, target: &Target, slot: u8, species: u16) -> bool {
    match target {
        Target::Slot(n) => slot + 1 == *n,
        Target::Species(name) => view.species_named(species, name),
        Target::Default => true,
    }
}

/// Which of my slots can be chosen: a move, PP left, not disabled or otherwise locked out.
/// `best` for this turn, worked out the first time it is asked for.
fn best_slot_once(view: &dyn BattleView, usable: &[bool; 4], best: &std::cell::OnceCell<Option<usize>>) -> Option<usize> {
    *best.get_or_init(|| best_slot(view, usable))
}

fn slot_of(view: &dyn BattleView, usable: &[bool; 4], best: &std::cell::OnceCell<Option<usize>>, id: u16) -> Option<usize> {
    if id == BEST { best_slot_once(view, usable, best) } else { view.my_moves().iter().position(|&m| m == id && m != 0) }
}

/// Whether `m` can be picked now. `Mimic(Move)` also needs the enemy out to know the move.
fn can_use(view: &dyn BattleView, usable: &[bool; 4], best: &std::cell::OnceCell<Option<usize>>, m: &MoveRef) -> bool {
    slot_of(view, usable, best, m.id).is_some_and(|s| usable[s]) && m.copy_id().is_none_or(|c| view.foe_moves().contains(&c))
}

fn decision(
    view: &dyn BattleView,
    usable: &[bool; 4],
    best: &std::cell::OnceCell<Option<usize>>,
    section: usize,
    m: &MoveRef,
    reason: Reason,
) -> Decision {
    let slot = slot_of(view, usable, best, m.id).unwrap();
    Decision { move_id: view.my_moves()[slot], slot, reason, section, copy: m.copy_id() }
}

pub fn usable_slots(view: &dyn BattleView) -> [bool; 4] {
    let moves = view.my_moves();
    let pp = view.my_pp();
    let disabled = view.my_disabled_slot();
    let locked = view.my_locked_slots();
    let mut out = [false; 4];
    for s in 0..4 {
        out[s] = moves[s] != 0 && pp[s] > 0 && disabled != Some(s) && !locked[s];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    #[derive(Clone)]
    struct Mock {
        hp: [u16; 2],
        max: [u16; 2],
        stages: [[i8; 7]; 2],
        status: [StatusKind; 2],
        flags: HashSet<(Who, Flag)>,
        moves: [u16; 4],
        pp: [u8; 4],
        foe_slot: u8,
        last: [u16; 2],
        ko_me: bool,
        weather: WeatherKind,
        weather_turns: u8,
        foe_moves: [u16; 4],
        foe_pp: [u8; 4],
        order: std::cmp::Ordering,
        /// What `best` sees of each slot.
        outlooks: Vec<Option<MoveOutlook>>,
        /// The enemy party: (species, HP); species 1 is "Snorlax", 2 "Pidgeot".
        party: Vec<(u16, u16)>,
    }

    fn idx(w: Who) -> usize {
        if w == Who::Me { 0 } else { 1 }
    }

    impl BattleView for Mock {
        fn hp(&self, w: Who) -> u16 {
            self.hp[idx(w)]
        }
        fn max_hp(&self, w: Who) -> u16 {
            self.max[idx(w)]
        }
        fn level(&self, _: Who) -> u8 {
            50
        }
        fn status(&self, w: Who) -> StatusKind {
            self.status[idx(w)]
        }
        fn stage(&self, w: Who, s: Stat) -> i8 {
            self.stages[idx(w)][s.index()]
        }
        fn flag(&self, w: Who, f: Flag) -> bool {
            self.flags.contains(&(w, f))
        }
        fn weather(&self) -> WeatherKind {
            self.weather
        }
        fn weather_turns(&self) -> u8 {
            self.weather_turns
        }
        fn foe_moves(&self) -> [u16; 4] {
            self.foe_moves
        }
        fn foe_pp(&self) -> [u8; 4] {
            self.foe_pp
        }
        fn my_moves(&self) -> [u16; 4] {
            self.moves
        }
        fn my_pp(&self) -> [u8; 4] {
            self.pp
        }
        fn my_disabled_slot(&self) -> Option<usize> {
            None
        }
        fn last_move(&self, w: Who) -> u16 {
            self.last[idx(w)]
        }
        fn foe_slot(&self) -> u8 {
            self.foe_slot
        }
        fn foe_species(&self) -> u16 {
            self.party.get(self.foe_slot as usize).map_or(1, |p| p.0)
        }
        fn foe_party(&self) -> Vec<(u16, u16)> {
            self.party.clone()
        }
        fn species_named(&self, species: u16, name: &str) -> bool {
            matches!((species, name.to_ascii_lowercase().as_str()), (1, "snorlax") | (2, "pidgeot"))
        }
        fn foes_left(&self) -> u8 {
            6
        }
        fn foe_can_ko_me(&self, _: Option<u16>, _: bool) -> bool {
            self.ko_me
        }
        fn i_can_ko_foe(&self, _: u16, _: bool, _: u8) -> bool {
            false
        }
        fn speed_order(&self) -> std::cmp::Ordering {
            self.order
        }
        fn move_outlook(&self, slot: usize) -> Option<MoveOutlook> {
            self.outlooks.get(slot).cloned().flatten()
        }
    }

    // Move ids for the tests.
    const RETURN: u16 = 216;
    const CURSE: u16 = 174;
    const REST: u16 = 156;
    const ATTRACT: u16 = 213;
    const CHARM: u16 = 204;
    const SUNNY_DAY: u16 = 241;
    const MIMIC: u16 = 102;
    const AURORA_BEAM: u16 = 62;
    const WITHDRAW: u16 = 110;
    const SUPERSONIC: u16 = 48;
    const PROTECT: u16 = 182;
    const ROLLOUT: u16 = 205;

    fn resolve(s: &mut Strategy) {
        let ids = |n: &str| match n {
            "Return" => RETURN,
            "Curse" => CURSE,
            "Rest" => REST,
            "Attract" => ATTRACT,
            "Charm" => CHARM,
            "Sunny Day" => SUNNY_DAY,
            "Mimic" => MIMIC,
            "Aurora Beam" => AURORA_BEAM,
            "Withdraw" => WITHDRAW,
            "Supersonic" => SUPERSONIC,
            "Protect" => PROTECT,
            "Rollout" => ROLLOUT,
            _ => 0,
        };
        for sec in &mut s.sections {
            for st in &mut sec.steps {
                st.action.id = ids(&st.action.name);
                if let Some(c) = &mut st.action.copies {
                    c.id = ids(&c.name);
                }
                for m in &mut st.alternate {
                    m.id = ids(&m.name);
                }
                if let Repeat::ToStage(_, stat @ None, _) = &mut st.repeat {
                    *stat = Some(Stat::Atk);
                }
                if let Repeat::Until(c) = &mut st.repeat {
                    c.moves_mut(&mut |m, _| m.id = ids(&m.name));
                }
            }
            for int in &mut sec.interrupts {
                int.action.id = ids(&int.action.name);
                int.cond.moves_mut(&mut |m, _| m.id = ids(&m.name));
            }
            for r in &mut sec.lose {
                r.cond.moves_mut(&mut |m, _| m.id = ids(&m.name));
            }
        }
        for r in &mut s.lose {
            r.cond.moves_mut(&mut |m, _| m.id = ids(&m.name));
        }
        for int in &mut s.interrupts {
            int.action.id = ids(&int.action.name);
            int.cond.moves_mut(&mut |m, _| m.id = ids(&m.name));
        }
    }

    /// `Move to foe.acc -6` watches the enemy's stage going down, not mine.
    #[test]
    fn steps_to_an_enemy_stage() {
        let mut s = parse("default: Charm to foe.atk -6, Return").unwrap();
        resolve(&mut s);
        let atk = Stat::Atk.index();
        let mut e = Executor::new(&s);
        let mut v = Mock { moves: [RETURN, CHARM, REST, ATTRACT], ..mock() };
        for (mine, foe, slot) in [(0, 0, 1), (-6, -2, 1), (6, -5, 1), (0, -6, 0)] {
            v.stages[0][atk] = mine;
            v.stages[1][atk] = foe;
            assert_eq!(e.decide(&v, 0).slot, slot, "my Attack {mine:+}, the enemy's {foe:+}");
        }
        // Positive goals still mean "at least".
        assert!(stage_reached(3, 2) && !stage_reached(1, 2) && !stage_reached(-1, 0));
    }

    fn mock() -> Mock {
        Mock {
            hp: [200, 200],
            max: [200, 200],
            stages: [[0; 7]; 2],
            status: [StatusKind::None; 2],
            flags: HashSet::new(),
            moves: [RETURN, CURSE, REST, ATTRACT],
            pp: [20, 10, 10, 15],
            foe_slot: 0,
            last: [0, 0],
            ko_me: false,
            weather: WeatherKind::None,
            weather_turns: 0,
            foe_moves: [SUNNY_DAY, CHARM, 0, 0],
            foe_pp: [5, 20, 0, 0],
            order: std::cmp::Ordering::Equal,
            outlooks: vec![],
            party: vec![(1, 100), (2, 100), (1, 100)],
        }
    }

    /// A move that always connects and does `damage`.
    fn sure(slot: usize, id: u16, damage: u32) -> Option<MoveOutlook> {
        Some(MoveOutlook { slot, move_id: id, damage: vec![(damage, 1.0)], hit: 1.0, priority: 0, turns: 1, recharge: false, recoil: 0.0, pp: 10 })
    }

    #[test]
    fn best_picks_the_attack_and_stands_in_when_nothing_planned_works() {
        const TACKLE: u16 = 33;
        let mut s = parse("Snorlax: Curse, best\n").unwrap();
        resolve(&mut s);
        s.sections[0].steps[1].action.id = BEST;
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.moves = [RETURN, CURSE, REST, TACKLE];
        // Return 40 a hit, Tackle 30: 200 HP takes 5 Returns or 7 Tackles.
        v.outlooks = vec![sure(0, RETURN, 40), None, None, sure(3, TACKLE, 30)];
        ex.observe(&v);
        assert_eq!(ex.decide(&v, 0).move_id, CURSE);
        ex.observe(&v);
        let d = ex.decide(&v, 0);
        assert_eq!((d.move_id, d.slot, d.reason.clone()), (RETURN, 0, Reason::Step(1)));
        // Return out of PP: Tackle is the best left.
        v.pp[0] = 0;
        ex.observe(&v);
        assert_eq!(ex.decide(&v, 0).move_id, TACKLE);
        // A plan with nothing usable: the best attack rather than the first usable slot.
        let mut s2 = parse("Snorlax: Return\n").unwrap();
        resolve(&mut s2);
        let mut ex2 = Executor::new(&s2);
        ex2.observe(&v);
        let d = ex2.decide(&v, 0);
        assert_eq!((d.move_id, d.reason), (TACKLE, Reason::AnyUsable { planned: RETURN }));
    }

    #[test]
    fn outspeeds_follows_the_turn_order() {
        use std::cmp::Ordering::*;
        let s = parse("Snorlax: Return
").unwrap();
        let ex = Executor::new(&s);
        let mut v = mock();
        let (mine, theirs) = (Expr::Outspeeds(Who::Me), Expr::Outspeeds(Who::Foe));
        v.order = Greater;
        assert!(ex.eval(&mine, &v) && !ex.eval(&theirs, &v));
        v.order = Less;
        assert!(!ex.eval(&mine, &v) && ex.eval(&theirs, &v));
        // A speed tie is settled at random: neither side surely moves first.
        v.order = Equal;
        assert!(!ex.eval(&mine, &v) && !ex.eval(&theirs, &v));
    }

    #[test]
    fn enemy_team_conditions() {
        let s = parse("Snorlax: Return\n").unwrap();
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let e =|t: &str| crate::parse::parse_expr(t, 1).unwrap();
        ex.observe(&v);
        // Snorlax (#1) is out; Pidgeot (#2) and another Snorlax (#3) wait.
        assert!(ex.eval(&e("foe.is(Snorlax) and foe.is(#1) and not foe.is(Pidgeot)"), &v));
        assert!(ex.eval(&e("alive(Pidgeot) and alive(#3) and not fainted(Snorlax)"), &v));
        // Just in until the first move against it is chosen.
        assert!(ex.eval(&e("foe.just_in"), &v));
        ex.decide(&v, 0);
        assert!(ex.eval(&e("foe.just_in"), &v));
        ex.observe(&v);
        ex.decide(&v, 0);
        assert!(!ex.eval(&e("foe.just_in"), &v));
        // Pidgeot faints; one Snorlax fainting leaves the species alive.
        v.party[1].1 = 0;
        v.party[0].1 = 0;
        assert!(ex.eval(&e("fainted(Pidgeot) and fainted(#1) and alive(Snorlax)"), &v));
        // Roar drags out #3: it is just in again, before and after `observe`.
        v.foe_slot = 2;
        assert!(ex.eval(&e("foe.just_in and foe.is(#3)"), &v));
        ex.observe(&v);
        ex.decide(&v, 0);
        assert!(ex.eval(&e("foe.just_in"), &v));
    }

    #[test]
    fn steps_and_interrupt() {
        let mut s = parse("Snorlax:\n  when in_ko_range(Body Slam): Rest\n  Curse x2, Return\n").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let pick = |ex: &mut Executor, v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0)
        };
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        v.ko_me = true;
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.reason), (REST, Reason::Interrupt(0)));
        v.ko_me = false;
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        assert_eq!(pick(&mut ex, &v).move_id, RETURN);
        assert_eq!(pick(&mut ex, &v).move_id, RETURN);
    }

    #[test]
    fn protect_while_the_enemy_charges() {
        // (Curse standing in for Protect, which the mock does not know.)
        let mut s = parse("Snorlax:\n  when foe.charging: Curse\n  Return\n").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let mut pick = |v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0)
        };
        assert_eq!(pick(&v).move_id, RETURN);
        // The enemy spent the turn charging Solar Beam: it hits next turn.
        v.flags.insert((Who::Foe, Flag::Charging));
        let d = pick(&v);
        assert_eq!((d.move_id, d.reason), (CURSE, Reason::Interrupt(0)));
        v.flags.clear();
        assert_eq!(pick(&v).move_id, RETURN);
    }

    #[test]
    fn global_interrupt_after_the_sections() {
        let mut s = parse("when in_ko_range(any): Rest\nwhen foe.used(Charm): Curse\nSnorlax:\n  when foe.used(Charm): Attract\n  Return\ndefault: Return\n").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let mut pick = |v: &Mock, section| {
            ex.observe(v);
            ex.decide(v, section)
        };
        assert_eq!(pick(&v, 0).reason, Reason::Step(0));
        // Fires for a species with its own section, not only for `default`.
        v.ko_me = true;
        assert_eq!(pick(&v, 0).reason, Reason::GlobalInterrupt(0));
        assert_eq!(pick(&v, 1).reason, Reason::GlobalInterrupt(0));
        // The section's own interrupt comes first.
        v.ko_me = false;
        v.last[1] = CHARM;
        let d = pick(&v, 0);
        assert_eq!((d.move_id, d.reason), (ATTRACT, Reason::Interrupt(0)));
        let d = pick(&v, 1);
        assert_eq!((d.move_id, d.reason), (CURSE, Reason::GlobalInterrupt(1)));
    }

    #[test]
    fn interrupt_turned_off() {
        let mut s = parse("Snorlax:\n  off when in_ko_range(Body Slam): Rest\n  when in_ko_range(Body Slam): Attract\n  Curse x2, Return\n").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.ko_me = true;
        ex.observe(&v);
        let d = ex.decide(&v, 0);
        assert_eq!((d.move_id, d.reason), (ATTRACT, Reason::Interrupt(1)));
    }

    #[test]
    fn to_stage_until_and_foe_used() {
        let mut s = parse(
            "Pikachu:\n  when my.atk < +2 and foe.used(Charm): Curse\n  Attract, Curse to +2, Return\nSnorlax:\n  Curse until not foe.reflect\n  Return\n",
        )
        .unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let pick = |ex: &mut Executor, v: &Mock, sec: usize| {
            ex.observe(v);
            ex.decide(v, sec).move_id
        };
        assert_eq!(pick(&mut ex, &v, 0), ATTRACT);
        assert_eq!(pick(&mut ex, &v, 0), CURSE);
        v.stages[0][0] = 1;
        assert_eq!(pick(&mut ex, &v, 0), CURSE);
        v.stages[0][0] = 2;
        assert_eq!(pick(&mut ex, &v, 0), RETURN);
        // Pikachu charms: attack drops, the interrupt fires.
        v.last[1] = CHARM;
        v.stages[0][0] = 0;
        assert_eq!(pick(&mut ex, &v, 0), CURSE);
        // Next enemy mon: section 1. Reflect up: stall with Curse until it fades.
        v.foe_slot = 1;
        v.last[1] = 0;
        v.flags.insert((Who::Foe, Flag::Reflect));
        assert_eq!(pick(&mut ex, &v, 1), CURSE);
        v.flags.clear();
        assert_eq!(pick(&mut ex, &v, 1), RETURN);
    }

    #[test]
    fn moves_in_turn() {
        let mut s = parse("Venusaur:
  Curse / Rest until foe.pp(Sunny Day) == 0
  Attract / Curse x2
  Return
").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let pick = |ex: &mut Executor, v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0)
        };
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        assert_eq!(pick(&mut ex, &v).move_id, REST);
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        // Rest out of PP: Curse every turn.
        v.pp[2] = 0;
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.reason), (CURSE, Reason::Fallback { planned: REST }));
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        v.pp[2] = 10;
        assert_eq!(pick(&mut ex, &v).move_id, REST);
        // Sunny Day used up: two rounds of Attract / Curse, then Return.
        v.foe_pp[0] = 0;
        let rest: Vec<u16> = (0..5).map(|_| pick(&mut ex, &v).move_id).collect();
        assert_eq!(rest, [ATTRACT, CURSE, ATTRACT, CURSE, RETURN]);
    }

    #[test]
    fn fallback_when_out_of_pp() {
        let mut s = parse("Pikachu: Curse x3, Return").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.pp[1] = 0;
        ex.observe(&v);
        let d = ex.decide(&v, 0);
        assert_eq!(d.move_id, RETURN);
        assert_eq!(d.reason, Reason::Fallback { planned: CURSE });
    }

    #[test]
    fn retrap_when_the_hold_wears_off() {
        // RETURN stands in for Wrap: the executor only cares about the `retrap` mark and the flag.
        let mut s = parse("Onix: Return retrap, Curse x5").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let pick = |ex: &mut Executor, v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0)
        };
        assert_eq!(pick(&mut ex, &v).reason, Reason::Step(0));
        v.flags.insert((Who::Foe, Flag::Bound));
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        // Free again: trap it again, and the steps wait.
        v.flags.clear();
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.reason), (RETURN, Reason::Retrap(0)));
        v.flags.insert((Who::Foe, Flag::Bound));
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        // Out of PP: no retrap, the steps go on.
        v.flags.clear();
        v.pp[0] = 0;
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
        v.pp[0] = 20;
        // A new enemy mon was never held by it, so the steps go on there too.
        v.foe_slot = 1;
        assert_eq!(pick(&mut ex, &v).move_id, CURSE);
    }

    #[test]
    fn stall_out_enemy_pp_and_weather() {
        // Stall until Sunny Day is out of PP and the sun is gone, or the sun is on its last turn.
        let mut s = parse(
            "Ho-Oh:
  Curse until (foe.pp(Sunny Day) == 0 and weather != sun) or (weather == sun and weather_turns == 1)
  Return
",
        )
        .unwrap();
        resolve(&mut s);
        let mut v = mock();
        let pick = |ex: &mut Executor, v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0).move_id
        };
        let mut ex = Executor::new(&s);
        v.weather = WeatherKind::Sun;
        v.weather_turns = 5;
        v.foe_pp[0] = 0;
        assert_eq!(pick(&mut ex, &v), CURSE);
        v.weather_turns = 2;
        assert_eq!(pick(&mut ex, &v), CURSE);
        v.weather_turns = 1;
        assert_eq!(pick(&mut ex, &v), RETURN);

        // Fresh battle: PP left keeps it stalling even with clear skies.
        let mut ex = Executor::new(&s);
        v.weather = WeatherKind::None;
        v.weather_turns = 0;
        v.foe_pp[0] = 1;
        assert_eq!(pick(&mut ex, &v), CURSE);
        v.foe_pp[0] = 0;
        assert_eq!(pick(&mut ex, &v), RETURN);
    }

    #[test]
    fn loss_rules() {
        let mut s = parse("lose when my.hp% < 50\nPikachu:\n  Return\n  lose when foe.used(Sunny Day)\nSnorlax: Return\n").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        assert!(ex.has_loss_rules());
        let mut v = mock();
        ex.observe(&v);
        ex.decide(&v, 0);
        assert_eq!(ex.lost(&v, Some(0)), None);
        // Sunny Day shows as the enemy's last move mid-turn: lost at once, before the next decision.
        v.last[1] = SUNNY_DAY;
        assert_eq!(ex.lost(&v, Some(0)).as_deref(), Some("Pikachu: foe.used(Sunny Day)"));
        // Snorlax's section has no rules of its own; the whole battle's still apply.
        v.last[1] = 0;
        v.foe_slot = 1;
        assert_eq!(ex.lost(&v, Some(1)), None);
        v.hp[0] = 99;
        assert_eq!(ex.lost(&v, Some(1)).as_deref(), Some("every enemy: my.hp% < 50"));
        assert!(!Executor::new(&parse("Pikachu: Return").unwrap()).has_loss_rules());
    }

    #[test]
    fn mimic_copies_a_move_the_enemy_knows() {
        let mut s = parse("Venusaur: Mimic(Charm), Charm x2, Return").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.moves = [RETURN, MIMIC, 0, 0];
        let pick = |ex: &mut Executor, v: &Mock| {
            ex.observe(v);
            ex.decide(v, 0)
        };
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.slot, d.copy, d.reason), (MIMIC, 1, Some(CHARM), Reason::Step(0)));
        // Copied: Charm now sits in Mimic's slot.
        v.moves = [RETURN, CHARM, 0, 0];
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.slot, d.copy), (CHARM, 1, None));
        // An enemy that does not know the move: Mimic(Charm) is not usable.
        let mut ex = Executor::new(&s);
        v.moves = [RETURN, MIMIC, 0, 0];
        v.foe_moves = [SUNNY_DAY, 0, 0, 0];
        let d = pick(&mut ex, &v);
        assert_eq!((d.move_id, d.reason), (RETURN, Reason::Fallback { planned: MIMIC }));
    }

    /// `mimicked(Move)` / `mimicked` / `knows(Move)`: what Mimic copied, for the rest of the battle
    /// and against the next enemy too.
    #[test]
    fn conditions_on_the_move_mimic_copied() {
        let mut s = parse(
            "Snorlax:\n  when mimicked(Charm) and foe.atk > -2: Charm\n  Mimic(Charm), Return\nPidgeot:\n  when knows(Charm) and turns_here <= 1: Charm\n  when not mimicked: Mimic\n  Return\n",
        )
        .unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.moves = [RETURN, MIMIC, 0, 0];
        let mimicked = |ex: &Executor, v: &Mock, m: Option<u16>| {
            ex.eval(&Expr::Mimicked(m.map(|id| MoveRef { id, ..MoveRef::new("x") })), v)
        };
        ex.observe(&v);
        assert!(!mimicked(&ex, &v, None) && !mimicked(&ex, &v, Some(CHARM)));
        assert_eq!(ex.decide(&v, 0).move_id, MIMIC);
        // Charm takes Mimic's slot: the interrupt fires until the enemy's Attack is at -2.
        v.moves = [RETURN, CHARM, 0, 0];
        ex.observe(&v);
        assert!(mimicked(&ex, &v, None) && mimicked(&ex, &v, Some(CHARM)) && !mimicked(&ex, &v, Some(RETURN)));
        let d = ex.decide(&v, 0);
        assert_eq!((d.move_id, d.reason), (CHARM, Reason::Interrupt(0)));
        v.stages[1][Stat::Atk.index()] = -2;
        ex.observe(&v);
        assert_eq!(ex.decide(&v, 0).move_id, RETURN);
        // The next enemy: the copied move is still mine.
        v.foe_slot = 1;
        v.foe_moves = [SUNNY_DAY, 0, 0, 0];
        v.stages[1][Stat::Atk.index()] = 0;
        ex.observe(&v);
        let d = ex.decide(&v, 1);
        assert_eq!((d.move_id, d.slot, d.reason), (CHARM, 1, Reason::Interrupt(0)));
        ex.observe(&v);
        assert_eq!(ex.decide(&v, 1).move_id, RETURN, "mimicked: no second Mimic");
        // Without Mimic ever seen, nothing counts as mimicked.
        let ex = Executor::new(&s);
        assert!(!mimicked(&ex, &v, None));
    }

    #[test]
    fn finished_section_falls_back_to_default() {
        // Scott's Cloyster vs Whitney: Clefairy gets Withdraw x4, then the `default:` steps.
        let mut s = parse(
            "# Cloyster vs Whitney
default: Aurora Beam until KO
Clefairy: Withdraw x4
Miltank:
  Supersonic until foe.confused
  Aurora Beam until KO
  when foe.last_move == Rollout and not my.last_move == Protect: Protect
  off when not foe.confused: Supersonic
",
        )
        .unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        v.moves = [AURORA_BEAM, WITHDRAW, SUPERSONIC, PROTECT];
        v.pp = [20, 40, 20, 10];
        let clefairy = ex.section_for(0, |n| n == "Clefairy").unwrap();
        let default = ex.section_for(0, |_| false).unwrap();
        let mut pick = |v: &Mock| {
            ex.observe(v);
            ex.decide(v, clefairy)
        };
        for _ in 0..4 {
            let d = pick(&v);
            assert_eq!((d.move_id, d.reason, d.section), (WITHDRAW, Reason::Step(0), clefairy));
        }
        for _ in 0..5 {
            let d = pick(&v);
            assert_eq!((d.move_id, d.reason, d.section), (AURORA_BEAM, Reason::Step(0), default));
        }
    }

    #[test]
    fn finished_section_without_default_keeps_its_last_move() {
        let mut s = parse("Pikachu: Curse x2").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let v = mock();
        let picks: Vec<u16> = (0..4)
            .map(|_| {
                ex.observe(&v);
                ex.decide(&v, 0).move_id
            })
            .collect();
        assert_eq!(picks, [CURSE; 4]);
    }

    #[test]
    fn default_steps_start_fresh_for_a_finished_section() {
        // The default's own enemies and a finished section each go through the default's steps.
        let mut s = parse("Pikachu: Attract x1\ndefault: Curse, Return").unwrap();
        resolve(&mut s);
        let mut ex = Executor::new(&s);
        let mut v = mock();
        let mut pick = |v: &Mock, sec| {
            ex.observe(v);
            ex.decide(v, sec).move_id
        };
        v.foe_slot = 1;
        assert_eq!(pick(&v, 1), CURSE);
        assert_eq!(pick(&v, 1), RETURN);
        v.foe_slot = 0;
        assert_eq!(pick(&v, 0), ATTRACT);
        assert_eq!(pick(&v, 0), CURSE);
        assert_eq!(pick(&v, 0), RETURN);
        assert_eq!(pick(&v, 0), RETURN);
    }

    #[test]
    fn section_lookup() {
        let s = parse("#2: Return\nPikachu: Curse\ndefault: Rest").unwrap();
        let ex = Executor::new(&s);
        assert_eq!(ex.section_for(1, |n| n == "Pikachu"), Some(0));
        assert_eq!(ex.section_for(0, |n| n == "Pikachu"), Some(1));
        assert_eq!(ex.section_for(3, |_| false), Some(2));
    }
}
