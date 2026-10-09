//! `best`: the attack to use this turn, worked out from the battle as it stands rather than
//! written down. The backend describes each usable move ([`MoveOutlook`]: its damage roll by roll,
//! its chance to connect, its priority and its costs), and [`choose`] ranks them:
//!
//! 1. When the enemy can knock my Pokémon out this turn, the move most likely to knock the enemy
//!    out first: its chance to KO this turn (connecting and rolling enough), counted in full when
//!    it moves first (higher priority, or the same priority and faster; half on a speed tie) and
//!    at half when it moves second.
//! 2. Otherwise (or when nothing can KO this turn), the move that knocks the enemy out in the
//!    fewest turns on average: an exact expectation over the damage rolls, the number of hits and
//!    the chance to miss, with the best move chosen again after every hit, counting turns spent
//!    charging (Solar Beam) and recharging (Hyper Beam).
//! 3. Ties go to the higher chance to KO this turn, then the surer move, then the higher priority,
//!    then the more damage a turn, then the more PP left, then the earlier slot.
//!
//! A move whose recoil could knock my Pokémon out is left out (unless every move is like that).
//! Critical hits are not counted (every move alike).

use std::cmp::Ordering;

/// One of my moves, as `best` weighs it.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveOutlook {
    /// Slot 0-3.
    pub slot: usize,
    pub move_id: u16,
    /// The damage of one use that connects: (damage, chance), the chances summing to 1. Damage at
    /// or past the enemy's HP may be lumped together.
    pub damage: Vec<(u32, f64)>,
    /// The chance that it connects (accuracy with the stat stages), 0 to 1.
    pub hit: f64,
    pub priority: i8,
    /// Turns one use takes: 2 for a move that charges first (Solar Beam, Fly, ...).
    pub turns: u8,
    /// A hit that leaves the enemy standing costs a turn recharging (Hyper Beam).
    pub recharge: bool,
    /// The share of the damage dealt that comes back as recoil.
    pub recoil: f64,
    /// PP left.
    pub pp: u8,
}

impl MoveOutlook {
    /// The chance one use knocks out an enemy with `hp` left, counting the miss chance.
    pub fn ko_chance(&self, hp: u32) -> f64 {
        self.hit * self.damage.iter().filter(|&&(d, _)| d >= hp).map(|&(_, p)| p).sum::<f64>()
    }

    /// The damage one use does on average, counting the miss chance (none past `hp`).
    pub fn mean_damage(&self, hp: u32) -> f64 {
        self.hit * self.damage.iter().map(|&(d, p)| d.min(hp) as f64 * p).sum::<f64>()
    }

    fn max_damage(&self) -> u32 {
        self.damage.iter().filter(|(_, p)| *p > 0.0).map(|&(d, _)| d).max().unwrap_or(0)
    }

    fn deals_damage(&self) -> bool {
        self.hit > 0.0 && self.max_damage() > 0
    }
}

/// What `best` needs to know besides the moves.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Situation {
    pub foe_hp: u32,
    pub my_hp: u32,
    /// The enemy can knock my Pokémon out this turn (any of its moves, its highest roll).
    pub threatened: bool,
    /// Who moves first at the same priority: `Greater` me.
    pub speed: Ordering,
}

/// The chance that a move of `priority` goes before the enemy's (assumed to have priority 0).
fn first_chance(priority: i8, speed: Ordering) -> f64 {
    match priority.cmp(&0) {
        Ordering::Greater => 1.0,
        Ordering::Less => 0.0,
        Ordering::Equal => match speed {
            Ordering::Greater => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Less => 0.0,
        },
    }
}

/// Numbers compared as numbers (an empty sum is -0.0, which `total_cmp` puts below 0.0).
fn cmp(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// The slot of the move to use, or `None` if no move does damage.
pub fn choose(moves: &[MoveOutlook], s: &Situation) -> Option<usize> {
    let hp = s.foe_hp.max(1);
    let damaging: Vec<&MoveOutlook> = moves.iter().filter(|m| m.deals_damage()).collect();
    // Recoil that could knock me out: the most it can be is a share of the most damage dealt
    // (never more than the enemy's HP), at least 1.
    let safe = |m: &&MoveOutlook| m.recoil <= 0.0 || ((m.max_damage().min(hp) as f64 * m.recoil).floor().max(1.0) as u32) < s.my_hp;
    let safe_moves: Vec<&MoveOutlook> = damaging.iter().copied().filter(safe).collect();
    let pool = if safe_moves.is_empty() { damaging } else { safe_moves };
    if pool.is_empty() {
        return None;
    }
    let ko_now = |m: &MoveOutlook| if m.turns <= 1 { m.ko_chance(hp) } else { 0.0 };

    // Ties: KO now, then sure to connect, priority, damage a turn, PP, slot.
    let tie = |a: &MoveOutlook, b: &MoveOutlook| -> Ordering {
        cmp(ko_now(b), ko_now(a))
            .then(cmp(b.hit, a.hit))
            .then(b.priority.cmp(&a.priority))
            .then(cmp(b.mean_damage(hp) / b.turns.max(1) as f64, a.mean_damage(hp) / a.turns.max(1) as f64))
            .then(b.pp.cmp(&a.pp))
            .then(a.slot.cmp(&b.slot))
    };

    if s.threatened {
        let score = |m: &MoveOutlook| {
            let first = first_chance(m.priority, s.speed);
            ko_now(m) * (first + (1.0 - first) * 0.5)
        };
        let best = pool.iter().copied().max_by(|a, b| cmp(score(a), score(b)).then(tie(b, a)));
        if let Some(m) = best.filter(|m| score(m) > 0.0) {
            return Some(m.slot);
        }
    }

    let turns = expected_turns(&pool, hp);
    pool.iter()
        .enumerate()
        .min_by(|(i, a), (j, b)| {
            let (x, y) = (turns[*i], turns[*j]);
            if (x - y).abs() <= 1e-9 * x.max(y).max(1.0) { tie(a, b) } else { cmp(x, y) }
        })
        .map(|(_, m)| m.slot)
}

/// For each move: the expected number of turns to knock out an enemy with `hp` left using it now
/// and then the best move after every hit (a miss changes nothing, so the same move is tried
/// again). Worked out for every HP from 1 up, as later hits leave less.
pub fn expected_turns(moves: &[&MoveOutlook], hp: u32) -> Vec<f64> {
    let h = hp as usize;
    // v[x]: the fewest expected turns from x HP left.
    let mut v = vec![0.0f64; h + 1];
    let q = |m: &MoveOutlook, x: usize, v: &[f64]| -> f64 {
        let mut after = 0.0;
        for &(d, p) in &m.damage {
            let d = d as usize;
            after += p * if d >= x { 0.0 } else { v[x - d] + if m.recharge { 1.0 } else { 0.0 } };
        }
        (m.turns.max(1) as f64 + m.hit * after) / m.hit
    };
    for x in 1..=h {
        v[x] = moves.iter().map(|m| q(m, x, &v)).fold(f64::INFINITY, f64::min);
    }
    moves.iter().map(|m| q(m, h, &v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn even(lo: u32, hi: u32) -> Vec<(u32, f64)> {
        let n = (hi - lo + 1) as f64;
        (lo..=hi).map(|d| (d, 1.0 / n)).collect()
    }

    fn mv(slot: usize, damage: Vec<(u32, f64)>, hit: f64) -> MoveOutlook {
        MoveOutlook { slot, move_id: slot as u16 + 1, damage, hit, priority: 0, turns: 1, recharge: false, recoil: 0.0, pp: 10 }
    }

    fn calm(foe_hp: u32) -> Situation {
        Situation { foe_hp, my_hp: 100, threatened: false, speed: Ordering::Greater }
    }

    #[test]
    fn the_surer_knockout_wins() {
        // 50 HP: a 70% move that always KOs (0.70) against a sure one that KOs half its rolls (0.5,
        // then a second hit): 1/0.7 = 1.43 turns against 1.5.
        let thunder = mv(0, vec![(60, 1.0)], 0.7);
        let bolt = mv(1, even(40, 59), 1.0);
        assert_eq!(choose(&[bolt.clone(), thunder.clone()], &calm(50)), Some(0));
        // At 55 HP the sure move rarely KOs (5 of 20 rolls) but always 2HKOs: 1.75 turns, and
        // the 70% one still needs 1.43.
        assert_eq!(choose(&[bolt.clone(), thunder.clone()], &calm(55)), Some(0));
        // A 50% move that always KOs takes 2 turns on average: the sure move's 1.75 wins.
        let coin = mv(0, vec![(60, 1.0)], 0.5);
        assert_eq!(choose(&[coin, bolt], &calm(55)), Some(1));
    }

    #[test]
    fn fewest_turns_beats_a_small_chance_now() {
        // 100 HP. A KOs now 1 time in 71 but often leaves too much for one more hit; B always
        // takes exactly two.
        let a = mv(0, even(30, 100), 1.0);
        let b = mv(1, vec![(50, 1.0)], 1.0);
        let t = expected_turns(&[&a, &b], 100);
        assert!((t[1] - 2.0).abs() < 1e-9 && t[0] > t[1], "{t:?}");
        assert_eq!(choose(&[a, b], &calm(100)), Some(1));
    }

    #[test]
    fn under_threat_go_for_the_knockout_first() {
        // The enemy can KO me. A priority move that KOs half the time beats a stronger one that
        // goes second and KOs every time (0.5 against 1.0 × 0.5, then ties: KO now).
        let mut quick = mv(0, even(10, 29), 1.0);
        quick.priority = 1;
        let slow = mv(1, vec![(40, 1.0)], 1.0);
        let s = Situation { foe_hp: 20, my_hp: 10, threatened: true, speed: Ordering::Less };
        assert_eq!(choose(&[quick.clone(), slow.clone()], &s), Some(1));
        let s = Situation { foe_hp: 15, ..s };
        // Now the quick one KOs 15/20 = 0.75 > 0.5.
        assert_eq!(choose(&[quick.clone(), slow.clone()], &s), Some(0));
        // Faster than the enemy: the sure KO.
        let s = Situation { speed: Ordering::Greater, ..s };
        assert_eq!(choose(&[quick, slow], &s), Some(1));
    }

    #[test]
    fn charging_and_recharging_cost_turns() {
        // Solar Beam KOs in one use but takes two turns; a move that always 2HKOs is as fast and
        // does more damage a turn, so it wins the tie.
        let mut solar = mv(0, vec![(100, 1.0)], 1.0);
        solar.turns = 2;
        let mid = mv(1, even(50, 60), 1.0);
        assert_eq!(choose(&[solar, mid.clone()], &calm(100)), Some(1));
        // Hyper Beam that 2HKOs costs 3 turns.
        let mut beam = mv(0, vec![(55, 1.0)], 1.0);
        beam.recharge = true;
        let t = expected_turns(&[&beam], 100);
        assert!((t[0] - 3.0).abs() < 1e-9, "{t:?}");
        assert_eq!(choose(&[beam, mid], &calm(100)), Some(1));
    }

    #[test]
    fn recoil_that_could_faint_me_is_left_out() {
        let mut edge = mv(0, vec![(90, 1.0)], 1.0);
        edge.recoil = 1.0 / 3.0;
        let weak = mv(1, vec![(30, 1.0)], 1.0);
        // 90 dealt -> 30 back: fine at 31 HP, not at 30.
        let s = Situation { foe_hp: 200, my_hp: 31, threatened: false, speed: Ordering::Greater };
        assert_eq!(choose(&[edge.clone(), weak.clone()], &s), Some(0));
        assert_eq!(choose(&[edge.clone(), weak.clone()], &Situation { my_hp: 30, ..s }), Some(1));
        // Alone, it is still used.
        assert_eq!(choose(&[edge], &Situation { my_hp: 30, ..s }), Some(0));
    }

    #[test]
    fn nothing_damaging_means_no_choice() {
        assert_eq!(choose(&[mv(0, vec![(0, 1.0)], 1.0)], &calm(10)), None);
        assert_eq!(choose(&[], &calm(10)), None);
    }

    #[test]
    fn ties_go_to_the_surer_then_stronger_move() {
        // Both always KO in one hit: the 100% one.
        let a = mv(0, vec![(50, 1.0)], 0.9);
        let b = mv(1, vec![(50, 1.0)], 1.0);
        assert_eq!(choose(&[a, b], &calm(40)), Some(1));
        // Identical: the earlier slot.
        let c = mv(2, vec![(50, 1.0)], 1.0);
        let d = mv(3, vec![(50, 1.0)], 1.0);
        assert_eq!(choose(&[d, c], &calm(40)), Some(2));
    }
}
