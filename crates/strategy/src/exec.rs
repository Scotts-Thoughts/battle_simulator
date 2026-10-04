//! Running a validated strategy for one battle: which move to use each turn.

use crate::ast::*;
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
    /// My four moves (0 = empty slot).
    fn my_moves(&self) -> [u16; 4];
    /// PP left in each of my slots.
    fn my_pp(&self) -> [u8; 4];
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
    /// Can this enemy move KO me right now (highest roll; with `crit`, counting a critical hit)?
    /// `None` means any of the enemy's moves.
    fn foe_can_ko_me(&self, mv: Option<u16>, crit: bool) -> bool;
    /// Can my move KO the enemy (highest roll), or always KO it (`always`: lowest roll)?
    fn i_can_ko_foe(&self, mv: u16, crit: bool, always: bool) -> bool;
}

/// Why a move was chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Reason {
    /// Step `index` of the section (0-based).
    Step(usize),
    /// Interrupt `index` of the section fired.
    Interrupt(usize),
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
    /// Moves each enemy slot has used since it last came in.
    foe_used: HashMap<u8, HashSet<u16>>,
    current_foe: Option<u8>,
    turn: u32,
    turns_here: u32,
}

impl<'s> Executor<'s> {
    pub fn new(strategy: &'s Strategy) -> Executor<'s> {
        Executor {
            strategy,
            progress: HashMap::new(),
            foe_used: HashMap::new(),
            current_foe: None,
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
        }
        let last = view.last_move(Who::Foe);
        if last != 0 {
            self.foe_used.entry(slot).or_default().insert(last);
        }
    }

    pub fn turn(&self) -> u32 {
        self.turn
    }

    pub fn turns_here(&self) -> u32 {
        self.turns_here
    }

    /// Choose this turn's move. `section` is from [`Executor::section_for`].
    pub fn decide(&mut self, view: &dyn BattleView, section_index: usize) -> Decision {
        self.turn += 1;
        self.turns_here += 1;
        let section = &self.strategy.sections[section_index];
        let usable = usable_slots(view);
        let slot_of = |id: u16| view.my_moves().iter().position(|&m| m == id && m != 0);
        let can_use = |id: u16| slot_of(id).is_some_and(|s| usable[s]);

        // Interrupts first; they do not move the step list.
        for (i, int) in section.interrupts.iter().enumerate() {
            if self.eval(&int.cond, view) {
                let id = int.action.id;
                if can_use(id) {
                    return Decision { move_id: id, slot: slot_of(id).unwrap(), reason: Reason::Interrupt(i), section: section_index };
                }
            }
        }

        // Advance past finished steps.
        let steps = &section.steps;
        let mut p = self.progress.remove(&section_index).unwrap_or_default();
        loop {
            if p.step >= steps.len() {
                break;
            }
            let step = &steps[p.step];
            let last = p.step + 1 == steps.len();
            let done = match &step.repeat {
                Repeat::Once => p.uses >= 1 && !last,
                Repeat::Times(n) => p.uses >= *n,
                Repeat::Until(c) => self.eval(c, view),
                Repeat::UntilKo => false,
                Repeat::ToStage(stat, n) => view.stage(Who::Me, stat.unwrap_or(Stat::Atk)) >= *n,
            };
            if !done {
                break;
            }
            p.step += 1;
            p.uses = 0;
        }
        // Past the end: keep using the last step's move.
        let index = p.step.min(steps.len() - 1);
        let planned = steps[index].action.id;
        let decision = if can_use(planned) {
            p.uses += 1;
            Decision { move_id: planned, slot: slot_of(planned).unwrap(), reason: Reason::Step(index), section: section_index }
        } else if let Some(next) = steps[index..].iter().map(|s| s.action.id).find(|&m| can_use(m)) {
            Decision { move_id: next, slot: slot_of(next).unwrap(), reason: Reason::Fallback { planned }, section: section_index }
        } else if let Some(fb) = section.fallback.as_ref().filter(|f| can_use(f.id)) {
            Decision { move_id: fb.id, slot: slot_of(fb.id).unwrap(), reason: Reason::Fallback { planned }, section: section_index }
        } else {
            let slot = usable.iter().position(|&u| u).unwrap_or(0);
            Decision { move_id: view.my_moves()[slot], slot, reason: Reason::AnyUsable { planned }, section: section_index }
        };
        self.progress.insert(section_index, p);
        decision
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
            Quantity::Turn => self.turn as i64,
            Quantity::TurnsHere => self.turns_here as i64,
            Quantity::Level(w) => view.level(*w) as i64,
            Quantity::FoesLeft => view.foes_left() as i64,
        }
    }

    /// Evaluate a condition for the turn being decided (`turn` counts it).
    pub fn eval(&self, e: &Expr, view: &dyn BattleView) -> bool {
        match e {
            Expr::Or(a, b) => self.eval(a, view) || self.eval(b, view),
            Expr::And(a, b) => self.eval(a, view) && self.eval(b, view),
            Expr::Not(a) => !self.eval(a, view),
            Expr::Cmp(a, op, b) => op.apply(self.quantity(a, view), self.quantity(b, view)),
            Expr::StatusIs(w, s) => view.status(*w) == *s,
            Expr::WeatherIs(k) => view.weather() == *k,
            Expr::Flag(w, f) => view.flag(*w, *f),
            Expr::LastMoveIs(w, m) => view.last_move(*w) == m.id,
            Expr::Used(Who::Foe, m) => {
                self.current_foe.and_then(|s| self.foe_used.get(&s)).is_some_and(|set| set.contains(&m.id))
            }
            Expr::Used(Who::Me, m) => view.last_move(Who::Me) == m.id,
            Expr::InKoRange { mv, crit } => view.foe_can_ko_me(mv.as_ref().map(|m| m.id), *crit),
            Expr::CanKo { mv, crit, always } => view.i_can_ko_foe(mv.id, *crit, *always),
            Expr::Const(b) => *b,
        }
    }
}

/// Which of my slots can be chosen: a move, PP left, not disabled or otherwise locked out.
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
            WeatherKind::None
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
            1
        }
        fn foes_left(&self) -> u8 {
            6
        }
        fn foe_can_ko_me(&self, _: Option<u16>, _: bool) -> bool {
            self.ko_me
        }
        fn i_can_ko_foe(&self, _: u16, _: bool, _: bool) -> bool {
            false
        }
    }

    // Move ids for the tests.
    const RETURN: u16 = 216;
    const CURSE: u16 = 174;
    const REST: u16 = 156;
    const ATTRACT: u16 = 213;
    const CHARM: u16 = 204;

    fn resolve(s: &mut Strategy) {
        let ids = |n: &str| match n {
            "Return" => RETURN,
            "Curse" => CURSE,
            "Rest" => REST,
            "Attract" => ATTRACT,
            "Charm" => CHARM,
            _ => 0,
        };
        for sec in &mut s.sections {
            for st in &mut sec.steps {
                st.action.id = ids(&st.action.name);
                if let Repeat::ToStage(stat @ None, _) = &mut st.repeat {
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
        }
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
        }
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
    fn section_lookup() {
        let s = parse("#2: Return\nPikachu: Curse\ndefault: Rest").unwrap();
        let ex = Executor::new(&s);
        assert_eq!(ex.section_for(1, |n| n == "Pikachu"), Some(0));
        assert_eq!(ex.section_for(0, |n| n == "Pikachu"), Some(1));
        assert_eq!(ex.section_for(3, |_| false), Some(2));
    }
}
