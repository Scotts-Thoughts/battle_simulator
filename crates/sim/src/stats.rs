//! Turning run records into the answer: win rate with a confidence interval, and where and why
//! the losses happen.

use crate::driver::{EVERY_ENEMY, LevelUp, Outcome, RunRecord};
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
    /// Losses after my mon ran out of damaging moves, before it ever used Struggle.
    pub out_of_attacks_losses: u64,
    /// Wins and losses where my mon used Struggle.
    pub struggle_wins: u64,
    pub struggle_losses: u64,
    /// Where my Pokémon levelled up, by level, then the most common first.
    #[serde(default)]
    pub level_ups: Vec<LevelUpCount>,
    pub mean_frames: f64,
    pub stall_reasons: Vec<Count>,
    /// A few runs worth watching: one loss to each enemy mon, one loss to a critical hit, one
    /// typical win, one loss and one win where my mon picked up a status, one loss after running
    /// out of attacks, and one loss and one win using Struggle.
    pub examples: Vec<Example>,
}

/// One way a level-up came about, and in how many battles.
#[derive(Clone, Debug, Serialize)]
pub struct LevelUpCount {
    /// "Lv 26 after knocking out #1 GEODUDE: learned SWIFT over GROWL"
    pub label: String,
    pub level: u8,
    /// The enemy whose knockout gave the experience.
    pub foe_slot: u8,
    pub count: u64,
    /// The earliest and latest turn of the knockout.
    pub turns: (u32, u32),
    /// Battles won and lost of those `count`.
    pub wins: u64,
    pub losses: u64,
    /// The first battle it happened in, to watch.
    pub run: u64,
}

/// A level-up in words: "Lv 26 after knocking out #1 GEODUDE: learned SWIFT over GROWL, did not
/// learn THUNDER".
pub fn level_up_text(game: &Game, l: &LevelUp) -> String {
    let mut out = format!("Lv {} after knocking out #{} {}", l.level, l.foe_slot + 1, game.data.species_name(l.foe_species));
    let mut what: Vec<String> = l
        .learned
        .iter()
        .map(|&(slot, old, new)| match old {
            0 => format!("learned {} (slot {})", game.data.move_name(new), slot + 1),
            _ => format!("learned {} over {}", game.data.move_name(new), game.data.move_name(old)),
        })
        .collect();
    what.extend(l.declined.iter().map(|&m| format!("did not learn {}", game.data.move_name(m))));
    if !what.is_empty() {
        out.push_str(": ");
        out.push_str(&what.join(", "));
    }
    out
}

/// A run picked as an illustration of one kind of result.
#[derive(Clone, Debug, Serialize)]
pub struct Example {
    pub kind: ExampleKind,
    pub run: u64,
    pub label: String,
    /// The turn worth watching: the KO turn, the crit turn, the final turn of a win, the first
    /// turn with the status, the first turn out of attacks, or the first turn of Struggle.
    pub key_turn: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum ExampleKind {
    LossTo { foe_slot: u8 },
    CritLoss,
    Win,
    /// A loss / a win where my mon picked up a status during the battle (`psn`, `par`, ...).
    StatusLoss { status: String },
    StatusWin { status: String },
    /// A loss after my mon ran out of damaging moves, before it got to use Struggle.
    OutOfAttacksLoss,
    /// A loss / a win where my mon used Struggle.
    StruggleLoss,
    StruggleWin,
    /// My mon levelling up to `level` (the most common way, opening at the knockout).
    LevelUp { level: u8 },
}

/// "poisoned", "asleep", ... for a turn log's status name.
pub fn status_word(status: &str) -> &str {
    match status {
        "slp" => "asleep",
        "psn" => "poisoned",
        "brn" => "burned",
        "frz" => "frozen",
        "par" => "paralyzed",
        other => other,
    }
}

/// The first turn my mon started with a status it did not have at the start of the battle, and
/// that status. A status carried in from the save state is not counted.
fn status_picked_up(r: &RunRecord) -> Option<(u32, &str)> {
    let start = r.log.first().map_or("none", |t| t.my_status.as_str());
    r.log.iter().find(|t| t.my_status != "none" && t.my_status != start).map(|t| (t.turn, t.my_status.as_str()))
}

/// Of `runs`, one where my mon picked up a status: the most common status, then the lowest run.
/// Also how many of `runs` picked one up.
fn pick_status_run<'r>(runs: &[&'r RunRecord]) -> Option<(&'r RunRecord, u32, String, usize)> {
    let with: Vec<(&RunRecord, u32, &str)> = runs.iter().filter_map(|r| status_picked_up(r).map(|(turn, s)| (*r, turn, s))).collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, _, s) in &with {
        *counts.entry(s).or_insert(0) += 1;
    }
    let (r, turn, s) = with.iter().min_by_key(|(r, _, s)| (std::cmp::Reverse(counts[s]), r.run))?;
    Some((r, *turn, s.to_string(), with.len()))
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
            let c = loss_cause(game, r);
            *causes.entry(c).or_insert(0) += if crit { 0 } else { 1 };
        }
        let best = vs
            .iter()
            .min_by_key(|r| {
                let crit = r.ko.as_ref().is_some_and(|k| k.crit);
                let c = loss_cause(game, r);
                (crit, std::cmp::Reverse(causes[&c]), r.run)
            })
            .unwrap();
        let cause = match (&best.ko, &best.gave_up) {
            (Some(k), _) => format!(" ({}{})", cause_text(game, k), if k.crit { ", critical hit" } else { "" }),
            (None, Some(rule)) => format!(" (counted as lost: {rule})"),
            (None, None) => String::new(),
        };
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

    // A loss and a win where my mon picked up a status.
    let of = |n: usize, all: usize, one: &str, many: &str| format!("{n} of {all} {}", if all == 1 { one } else { many });
    // Out of the runs that kept their turn log: the others can't say.
    let logged = |runs: &[&RunRecord]| runs.iter().filter(|r| !r.log.is_empty()).count();
    if let Some((r, turn, status, n)) = pick_status_run(&losses) {
        out.push(Example {
            label: format!("Loss while {} (from turn {turn}); {} picked up a status", status_word(&status), of(n, logged(&losses), "loss", "losses")),
            kind: ExampleKind::StatusLoss { status },
            run: r.run,
            key_turn: turn,
        });
    }
    if let Some((r, turn, status, n)) = pick_status_run(&wins) {
        out.push(Example {
            label: format!("Win while {} (from turn {turn}, {}/{} HP left); {} picked up a status", status_word(&status), r.my_hp, r.my_max_hp, of(n, logged(&wins), "win", "wins")),
            kind: ExampleKind::StatusWin { status },
            run: r.run,
            key_turn: turn,
        });
    }

    // A loss after running out of attacks (before Struggle), and a loss and a win using Struggle.
    let out_of_attacks: Vec<&&RunRecord> = losses.iter().filter(|r| r.lost_out_of_attacks()).collect();
    if let Some(r) = out_of_attacks.first() {
        let turn = r.out_of_attacks.unwrap_or(r.turns);
        out.push(Example {
            kind: ExampleKind::OutOfAttacksLoss,
            run: r.run,
            label: format!(
                "Loss out of attacks (no damaging move with PP from turn {turn}), before using Struggle; {}",
                of(out_of_attacks.len(), losses.len(), "loss", "losses")
            ),
            key_turn: turn,
        });
    }
    let struggled = |runs: &[&'_ RunRecord]| -> Option<(u64, u32, usize)> {
        let with: Vec<&&RunRecord> = runs.iter().filter(|r| r.struggled.is_some()).collect();
        with.first().map(|r| (r.run, r.struggled.unwrap_or(r.turns), with.len()))
    };
    if let Some((run, turn, n)) = struggled(&losses) {
        out.push(Example {
            kind: ExampleKind::StruggleLoss,
            run,
            label: format!("Loss using Struggle (from turn {turn}); {}", of(n, losses.len(), "loss", "losses")),
            key_turn: turn,
        });
    }
    if let Some((run, turn, n)) = struggled(&wins) {
        let r = wins.iter().find(|r| r.run == run).unwrap();
        out.push(Example {
            kind: ExampleKind::StruggleWin,
            run,
            label: format!("Win using Struggle (from turn {turn}, {}/{} HP left); {}", r.my_hp, r.my_max_hp, of(n, wins.len(), "win", "wins")),
            key_turn: turn,
        });
    }
    // Each level reached: the most common way it came about.
    let ups = level_up_counts(game, records);
    let mut levels: Vec<u8> = ups.iter().map(|u| u.level).collect();
    levels.dedup();
    for level in levels {
        let best = ups.iter().filter(|u| u.level == level).max_by_key(|u| (u.count, std::cmp::Reverse(u.run))).unwrap();
        out.push(Example {
            kind: ExampleKind::LevelUp { level },
            run: best.run,
            label: format!("{}; {}", best.label, of(best.count as usize, records.len(), "battle", "battles")),
            key_turn: records
                .iter()
                .find(|r| r.run == best.run)
                .and_then(|r| r.level_ups.iter().find(|l| l.level == level))
                .map_or(best.turns.0, |l| l.turn),
        });
    }
    out
}

/// The level-ups over `records`, grouped by what happened (level, the enemy knocked out, the moves
/// learned and not), by level and then the most common first.
pub fn level_up_counts(game: &Game, records: &[RunRecord]) -> Vec<LevelUpCount> {
    let mut by: BTreeMap<(u8, u8, String), LevelUpCount> = BTreeMap::new();
    for r in records {
        for l in &r.level_ups {
            let label = level_up_text(game, l);
            let e = by.entry((l.level, l.foe_slot, label.clone())).or_insert(LevelUpCount {
                label,
                level: l.level,
                foe_slot: l.foe_slot,
                count: 0,
                turns: (l.turn, l.turn),
                wins: 0,
                losses: 0,
                run: r.run,
            });
            e.count += 1;
            e.turns = (e.turns.0.min(l.turn), e.turns.1.max(l.turn));
            e.wins += (r.outcome == Outcome::Win) as u64;
            e.losses += (r.outcome == Outcome::Loss) as u64;
            e.run = e.run.min(r.run);
        }
    }
    let mut out: Vec<LevelUpCount> = by.into_values().collect();
    out.sort_by(|a, b| a.level.cmp(&b.level).then(b.count.cmp(&a.count)).then(a.label.cmp(&b.label)));
    out
}

fn sorted(map: BTreeMap<String, u64>) -> Vec<Count> {
    let mut v: Vec<Count> = map.into_iter().map(|(label, count)| Count { label, count }).collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(a.label.cmp(&b.label)));
    v
}

/// How a loss came about, for grouping: the knockout, or the `lose when` rule that ended it.
fn loss_cause(game: &Game, r: &RunRecord) -> String {
    match (&r.ko, &r.gave_up) {
        (Some(k), _) => cause_text(game, k),
        (None, Some(rule)) => format!("counted as lost: {rule}"),
        (None, None) => "unknown".into(),
    }
}

/// Wins over decided battles (stalled ones left out).
pub fn win_rate(records: &[RunRecord]) -> f64 {
    let decided = records.iter().filter(|r| r.outcome != Outcome::Stalled).count();
    records.iter().filter(|r| r.outcome == Outcome::Win).count() as f64 / decided.max(1) as f64
}

/// The average length in frames of the battles that ended in `outcome`.
pub fn mean_frames(records: &[RunRecord], outcome: Outcome) -> Option<f64> {
    let (n, sum) = records.iter().filter(|r| r.outcome == outcome).fold((0u64, 0u64), |(n, s), r| (n + 1, s + r.frames));
    (n > 0).then(|| sum as f64 / n as f64)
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
            None if r.gave_up.is_some() => format!("counted as lost: {}", r.gave_up.as_deref().unwrap_or_default()),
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
            let (target, int) = if sec == EVERY_ENEMY {
                ("every enemy".to_string(), &strategy.interrupts[i as usize])
            } else {
                let s = &strategy.sections[sec as usize];
                (s.target.to_string(), &s.interrupts[i as usize])
            };
            let label = format!("{target}: when line {} -> {}", int.line, int.action.name);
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
        out_of_attacks_losses: records.iter().filter(|r| r.lost_out_of_attacks()).count() as u64,
        struggle_wins: records.iter().filter(|r| r.outcome == Outcome::Win && r.struggled.is_some()).count() as u64,
        struggle_losses: records.iter().filter(|r| r.outcome == Outcome::Loss && r.struggled.is_some()).count() as u64,
        level_ups: level_up_counts(game, records),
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

    /// A run whose turn log has my status at the start of each turn as given.
    fn run_with(run: u64, statuses: &[&str]) -> RunRecord {
        let log = statuses
            .iter()
            .enumerate()
            .map(|(i, s)| crate::driver::TurnLog {
                turn: i as u32 + 1,
                foe_slot: 0,
                foe_species: 0,
                my_move: 0,
                reason: None,
                foe_move: 0,
                my_hp: 0,
                foe_hp: 0,
                my_status: s.to_string(),
                foe_status: "none".into(),
                my_stages: [0; 7],
                hits: Vec::new(),
            })
            .collect();
        RunRecord {
            run,
            outcome: Outcome::Loss,
            stall_reason: None,
            turns: statuses.len() as u32,
            frames: 0,
            my_hp: 0,
            my_max_hp: 0,
            foe_slot: 0,
            foe_species: 0,
            foes_left: 0,
            ko: None,
            interrupts: Vec::new(),
            fallbacks: 0,
            log,
            gave_up: None,
            out_of_attacks: None,
            struggled: None,
            level_ups: Vec::new(),
            inputs: None,
            handover: None,
            native: false,
        }
    }

    #[test]
    fn status_runs_pick_the_most_common_status_picked_up() {
        let runs = [
            run_with(0, &["none", "none", "none"]),
            run_with(1, &["none", "par", "par"]),
            run_with(2, &["psn", "psn"]),         // carried in from the save state: not counted
            run_with(3, &["none", "none", "psn"]),
            run_with(4, &["none", "psn"]),
            run_with(5, &["psn", "slp"]),         // a different status from the one it started with
        ];
        let refs: Vec<&RunRecord> = runs.iter().collect();
        let (r, turn, status, n) = pick_status_run(&refs).unwrap();
        assert_eq!((r.run, turn, status.as_str(), n), (3, 3, "psn", 4));
        assert!(pick_status_run(&refs[..1]).is_none());
        assert_eq!(status_word("frz"), "frozen");
    }
}
