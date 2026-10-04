//! Turning run records into the answer: win rate with a confidence interval, and where and why
//! the losses happen.

use crate::driver::{Outcome, RunRecord};
use crate::game::Game;
use serde::Serialize;
use std::collections::BTreeMap;

/// 95% Wilson score interval for `wins` out of `n`.
pub fn wilson(wins: u64, n: u64) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let z = 1.959_963_984_540_054_f64;
    let n_f = n as f64;
    let p = wins as f64 / n_f;
    let denom = 1.0 + z * z / n_f;
    let centre = (p + z * z / (2.0 * n_f)) / denom;
    let half = z * ((p * (1.0 - p) / n_f + z * z / (4.0 * n_f * n_f)).sqrt()) / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

#[derive(Clone, Debug, Serialize)]
pub struct Count {
    pub label: String,
    pub count: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub runs: u64,
    pub wins: u64,
    pub losses: u64,
    pub draws: u64,
    pub stalled: u64,
    /// Over decided runs (stalled runs excluded).
    pub win_rate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    /// Losses by the enemy mon on the field.
    pub losses_by_foe: Vec<Count>,
    /// Losses by cause: the move that landed the KO, and whether it was a critical hit.
    pub losses_by_cause: Vec<Count>,
    /// Turns per battle: (turns, runs).
    pub turns_histogram: Vec<(u32, u64)>,
    /// Remaining HP% in wins, in 10% buckets: (bucket start, runs).
    pub hp_left_histogram: Vec<(u32, u64)>,
    pub interrupts: Vec<Count>,
    pub runs_with_fallbacks: u64,
    pub mean_frames: f64,
    pub stall_reasons: Vec<Count>,
    /// A few runs worth watching: one loss to each enemy mon, one loss to a critical hit, one
    /// typical win.
    pub examples: Vec<Example>,
}

/// A run picked as an illustration of one kind of result.
#[derive(Clone, Debug, Serialize)]
pub struct Example {
    pub kind: ExampleKind,
    pub run: u64,
    pub label: String,
    /// The turn worth watching: the KO turn, the crit turn, or the final turn of a win.
    pub key_turn: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum ExampleKind {
    LossTo { foe_slot: u8 },
    CritLoss,
    Win,
}

fn cause_text(game: &Game, k: &crate::driver::KoCause) -> String {
    if k.move_id != 0 {
        format!("{}'s {}", game.data.species_name(k.foe_species), game.data.move_name(k.move_id))
    } else {
        format!("residual damage vs {}", game.data.species_name(k.foe_species))
    }
}

/// Pick the example runs (see [`Example`]). Deterministic: ties go to the lowest run index.
pub fn pick_examples(game: &Game, records: &[RunRecord]) -> Vec<Example> {
    let mut out = Vec::new();
    let losses: Vec<&RunRecord> = records.iter().filter(|r| r.outcome == Outcome::Loss).collect();

    // One loss per enemy mon on the field at the end: the most common (non-crit) way to lose to it.
    let mut foes: Vec<(u8, u16)> = losses.iter().map(|r| (r.foe_slot, r.foe_species)).collect();
    foes.sort();
    foes.dedup();
    for (slot, species) in foes {
        let vs: Vec<&&RunRecord> = losses.iter().filter(|r| r.foe_slot == slot && r.foe_species == species).collect();
        let mut causes: BTreeMap<String, u64> = BTreeMap::new();
        for r in &vs {
            let crit = r.ko.as_ref().is_some_and(|k| k.crit);
            let c = r.ko.as_ref().map(|k| cause_text(game, k)).unwrap_or_else(|| "unknown".into());
            *causes.entry(c).or_insert(0) += if crit { 0 } else { 1 };
        }
        let best = vs
            .iter()
            .min_by_key(|r| {
                let crit = r.ko.as_ref().is_some_and(|k| k.crit);
                let c = r.ko.as_ref().map(|k| cause_text(game, k)).unwrap_or_else(|| "unknown".into());
                (crit, std::cmp::Reverse(causes[&c]), r.run)
            })
            .unwrap();
        let cause = best
            .ko
            .as_ref()
            .map(|k| format!(" ({}{})", cause_text(game, k), if k.crit { ", critical hit" } else { "" }))
            .unwrap_or_default();
        out.push(Example {
            kind: ExampleKind::LossTo { foe_slot: slot },
            run: best.run,
            label: format!("Loss to #{} {}{cause}", slot + 1, game.data.species_name(species)),
            key_turn: best.turns,
        });
    }

    // A loss where the KO hit was a critical hit; failing that, any loss that took a crit.
    if let Some(r) = losses.iter().filter(|r| r.ko.as_ref().is_some_and(|k| k.crit)).min_by_key(|r| r.run) {
        let k = r.ko.as_ref().unwrap();
        out.push(Example {
            kind: ExampleKind::CritLoss,
            run: r.run,
            label: format!("Loss to a critical hit: #{} {}", k.foe_slot + 1, cause_text(game, k)),
            key_turn: r.turns,
        });
    } else if let Some((r, turn)) = losses
        .iter()
        .filter_map(|r| r.log.iter().find(|t| t.hits.iter().any(|h| h.on_me && h.crit)).map(|t| (r, t.turn)))
        .min_by_key(|(r, _)| r.run)
    {
        out.push(Example {
            kind: ExampleKind::CritLoss,
            run: r.run,
            label: format!("Loss with a critical hit on turn {turn}"),
            key_turn: turn,
        });
    }

    // A typical win: HP left closest to the median over wins.
    let mut wins: Vec<&RunRecord> = records.iter().filter(|r| r.outcome == Outcome::Win).collect();
    if !wins.is_empty() {
        wins.sort_by_key(|r| (r.my_hp, r.run));
        let median = wins[wins.len() / 2].my_hp;
        let r = wins.iter().min_by_key(|r| (r.my_hp.abs_diff(median), r.run)).unwrap();
        out.push(Example {
            kind: ExampleKind::Win,
            run: r.run,
            label: format!("Win after {} turns with {}/{} HP left", r.turns, r.my_hp, r.my_max_hp),
            key_turn: r.turns,
        });
    }
    out
}

fn sorted(map: BTreeMap<String, u64>) -> Vec<Count> {
    let mut v: Vec<Count> = map.into_iter().map(|(label, count)| Count { label, count }).collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(a.label.cmp(&b.label)));
    v
}

pub fn summarize(game: &Game, strategy: &strategy::Strategy, records: &[RunRecord]) -> Summary {
    let count = |o: Outcome| records.iter().filter(|r| r.outcome == o).count() as u64;
    let (wins, losses, draws, stalled) = (count(Outcome::Win), count(Outcome::Loss), count(Outcome::Draw), count(Outcome::Stalled));
    let decided = wins + losses + draws;
    let (ci_low, ci_high) = wilson(wins, decided);

    let mut by_foe = BTreeMap::new();
    let mut by_cause = BTreeMap::new();
    for r in records.iter().filter(|r| r.outcome == Outcome::Loss) {
        let foe = format!("#{} {}", r.foe_slot + 1, game.data.species_name(r.foe_species));
        *by_foe.entry(foe).or_insert(0) += 1;
        let cause = match &r.ko {
            Some(k) if k.move_id != 0 => format!(
                "{}'s {}{}",
                game.data.species_name(k.foe_species),
                game.data.move_name(k.move_id),
                if k.crit { " (critical hit)" } else { "" }
            ),
            Some(k) => format!("residual damage vs {}", game.data.species_name(k.foe_species)),
            None => "unknown".into(),
        };
        *by_cause.entry(cause).or_insert(0) += 1;
    }

    let mut turns = BTreeMap::new();
    let mut hp_left = BTreeMap::new();
    let mut interrupts = BTreeMap::new();
    let mut stall_reasons = BTreeMap::new();
    for r in records {
        *turns.entry(r.turns).or_insert(0u64) += 1;
        if r.outcome == Outcome::Win && r.my_max_hp > 0 {
            let pct = (r.my_hp as u32 * 100 / r.my_max_hp as u32).min(100);
            *hp_left.entry((pct / 10 * 10).min(90)).or_insert(0u64) += 1;
        }
        for &(sec, i) in &r.interrupts {
            let s = &strategy.sections[sec as usize];
            let label = format!("{}: when line {} -> {}", s.target, s.interrupts[i as usize].line, s.interrupts[i as usize].action.name);
            *interrupts.entry(label).or_insert(0) += 1;
        }
        if let Some(why) = &r.stall_reason
            && r.outcome == Outcome::Stalled {
                *stall_reasons.entry(why.clone()).or_insert(0) += 1;
            }
    }

    Summary {
        runs: records.len() as u64,
        wins,
        losses,
        draws,
        stalled,
        win_rate: if decided > 0 { wins as f64 / decided as f64 } else { 0.0 },
        ci_low,
        ci_high,
        losses_by_foe: sorted(by_foe),
        losses_by_cause: sorted(by_cause),
        turns_histogram: turns.into_iter().collect(),
        hp_left_histogram: hp_left.into_iter().collect(),
        interrupts: sorted(interrupts),
        runs_with_fallbacks: records.iter().filter(|r| r.fallbacks > 0).count() as u64,
        mean_frames: if records.is_empty() { 0.0 } else { records.iter().map(|r| r.frames as f64).sum::<f64>() / records.len() as f64 },
        stall_reasons: sorted(stall_reasons),
        examples: pick_examples(game, records),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilson_known_values() {
        let (lo, hi) = wilson(50, 100);
        assert!((lo - 0.4038).abs() < 1e-3 && (hi - 0.5962).abs() < 1e-3, "{lo} {hi}");
        let (lo, hi) = wilson(0, 10);
        assert!(lo.abs() < 1e-9 && (hi - 0.2775).abs() < 1e-3);
        let (lo, hi) = wilson(10, 10);
        assert!((lo - 0.7225).abs() < 1e-3 && (hi - 1.0).abs() < 1e-9);
    }
}
