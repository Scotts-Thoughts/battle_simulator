//! Variants: for each battle, any number of named ways to fight it, each a strategy and changes to
//! your Pokémon (2 Configure). The one being edited is kept as it changes, and comes back when the
//! battle is loaded again; 4 Test compares them all on the same battles (`compare`).
//!
//! A battle is a save state, so every battle of a replay has its own variants (a rematch too), and
//! so does a save state loaded on its own. One file per battle under
//! `%APPDATA%\battlesim\variants\`, found by the state's path, or by a hash of the state if the
//! file has moved since.

use crate::issues::now;
use crate::prefs;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sim::driver::{Outcome, RunRecord};
use sim::edit::MonConfig;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Variant {
    pub id: u64,
    pub name: String,
    pub strategy: String,
    /// The file the strategy was last saved to or opened from, if any.
    pub strategy_path: Option<String>,
    /// Changes to your Pokémon (`None`: as the save state has it).
    pub mon: Option<MonConfig>,
    pub modified: String,
    /// Left out of comparisons.
    pub skip_compare: bool,
    /// The batch it was made in (`VariantSet::batches`); `None`: made on its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch: Option<u64>,
    /// Its latest numbers, from Run or a comparison.
    pub last: Option<VariantResult>,
}

/// How a batch of variants was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchKind {
    /// From a step's copy menu (3 Strategy): one for each stage or number of uses.
    #[default]
    Step,
    /// Several copies of one variant at once.
    Copies,
    /// Copied from another playthrough.
    Elsewhere,
}

/// Variants made together, listed together on 4 Test.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Batch {
    pub id: u64,
    pub kind: BatchKind,
    /// "Tail Whip, 0 to -6"
    pub name: String,
    /// What else tells it from others like it: "against Pidgey · from Variant 1".
    pub about: String,
    pub made: String,
}

/// One finished run of a variant, in brief.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VariantResult {
    pub finished: String,
    pub battles: u64,
    pub decided: u64,
    pub wins: u64,
    pub win_rate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    /// "Espeon (70% of losses)"
    pub top_foe: String,
    /// "Espeon's Psychic (62% of losses)"
    pub top_cause: String,
    /// "1,000 battles · authentic · seed 1"
    pub settings: String,
    /// The result's folder (History).
    pub dir: PathBuf,
    /// The strategy and Pokémon it ran with, to tell whether the variant changed since.
    pub strategy: String,
    pub mon: Option<MonConfig>,
    /// How long the wins and the losses took, in the game's frames: (mean, median); None when
    /// there were none (or the result predates these).
    pub win_frames: Option<(f64, f64)>,
    pub loss_frames: Option<(f64, f64)>,
    /// The wins and the losses in which your Pokémon came to Struggle; None when the result
    /// predates these.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub struggled: Option<(u64, u64)>,
}

impl VariantResult {
    pub fn from_summary(s: &sim::stats::Summary, records: &[RunRecord], settings: String, dir: PathBuf, strategy: &str, mon: Option<&MonConfig>) -> VariantResult {
        let share = |c: &sim::stats::Count| format!("{} ({:.0}% of losses)", crate::form::display_name(&c.label), c.count as f64 * 100.0 / s.losses.max(1) as f64);
        VariantResult {
            finished: now(),
            battles: records.len() as u64,
            decided: s.wins + s.losses + s.draws,
            wins: s.wins,
            win_rate: s.win_rate,
            ci_low: s.ci_low,
            ci_high: s.ci_high,
            top_foe: s.losses_by_foe.first().map(share).unwrap_or_default(),
            top_cause: s.losses_by_cause.first().map(share).unwrap_or_default(),
            settings,
            dir,
            strategy: strategy.to_owned(),
            mon: mon.cloned(),
            win_frames: crate::app::frame_stats(records, Outcome::Win),
            loss_frames: crate::app::frame_stats(records, Outcome::Loss),
            struggled: Some((s.struggle_wins, s.struggle_losses)),
        }
    }
}

/// A comparison of a battle's variants, as it finished.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Comparison {
    pub finished: String,
    /// "until a clear winner, at most 5,000 each · authentic · seed 1"
    pub settings: String,
    pub rows: Vec<CompareRow>,
    /// The best variant, when it is better than every other beyond chance.
    pub winner: Option<u64>,
    /// One line: who won, or why nobody did.
    pub verdict: String,
    /// A test across levels, EVs or PP: the strategy (variant) it tested.
    pub subject: String,
    /// A test across EVs: the stat whose EVs (stat experience) it tested, as its short name
    /// ("Atk", "Spc"). A test across PP: the move ("Harden").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stat: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompareRow {
    pub id: u64,
    pub name: String,
    pub result: Option<VariantResult>,
    /// Against the best: "best", "−6.2 pt, clearly worse", "−1.0 pt, within chance".
    pub vs_best: String,
    /// Why it could not run.
    pub error: Option<String>,
    /// Two setups tested across levels against each other: this level against the other setup at
    /// the same level, on the same battles ("+3.1 pt, clearly better", "-0.4 pt, within chance").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub vs_other: String,
}

/// Every variant of one battle.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VariantSet {
    pub state: String,
    /// SHA-1 of the save state, to find the set again if the file moves.
    pub state_hash: String,
    pub game: String,
    /// The trainer: "class:id".
    pub trainer: String,
    /// "Leader Falkner"
    pub trainer_name: String,
    /// "Nidorina L78 vs Pkmn Trainer Red"
    pub battle: String,
    /// Where the battle comes from: the replay's file name, or the save state's.
    pub source: String,
    /// The variant last edited (the one to bring back).
    pub active: Option<u64>,
    pub variants: Vec<Variant>,
    /// The batches variants were made in, oldest first.
    pub batches: Vec<Batch>,
    /// Whether variants from before batches were kept have been put in theirs, by their names
    /// ([`VariantSet::find_batches`]).
    pub batches_found: bool,
    pub comparison: Option<Comparison>,
    /// The last test across levels (each row's id is its level).
    pub levels: Option<Comparison>,
    /// When that test ran two setups against each other: the second setup's rows (each row's id
    /// its level; `levels` holds the first's), its subject the second setup's name, its verdict
    /// how the two compare level by level. `None` when the last test ran one setup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels_vs: Option<Comparison>,
    /// The last test across EVs (each row's id is the stat's EVs, or stat experience).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evs: Option<Comparison>,
    /// The last test across a move's starting PP (each row's id is the PP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pps: Option<Comparison>,
    #[serde(skip)]
    pub file: PathBuf,
}

impl VariantSet {
    pub fn get(&self, id: u64) -> Option<&Variant> {
        self.variants.iter().find(|v| v.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Variant> {
        self.variants.iter_mut().find(|v| v.id == id)
    }

    /// The variant to bring back: the last one edited, else the first.
    pub fn current(&self) -> Option<&Variant> {
        self.active.and_then(|id| self.get(id)).or(self.variants.first())
    }

    /// `base`, or "base 2", "base 3", … if a variant already has that name.
    pub fn unique_name(&self, base: &str) -> String {
        let base = base.trim();
        let base = if base.is_empty() { "Variant" } else { base };
        let taken = |n: &str| self.variants.iter().any(|v| v.name.eq_ignore_ascii_case(n));
        if !taken(base) {
            return base.to_owned();
        }
        (2..).map(|i| format!("{base} {i}")).find(|n| !taken(n)).unwrap()
    }

    /// The next "Variant N".
    pub fn next_name(&self) -> String {
        let n = (1..).find(|i| !self.variants.iter().any(|v| v.name.eq_ignore_ascii_case(&format!("Variant {i}")))).unwrap();
        format!("Variant {n}")
    }

    /// Add a variant; returns its id.
    pub fn add(&mut self, name: &str, strategy: String, strategy_path: Option<String>, mon: Option<MonConfig>) -> u64 {
        let id = self.variants.iter().map(|v| v.id).max().unwrap_or(0) + 1;
        let name = self.unique_name(name);
        self.variants.push(Variant { id, name, strategy, strategy_path, mon, modified: now(), ..Default::default() });
        id
    }

    /// Add variants made together, (name, strategy, Pokémon) each, as a batch; returns their ids.
    pub fn add_batch(&mut self, kind: BatchKind, name: &str, about: String, made: Vec<(String, String, Option<MonConfig>)>) -> Vec<u64> {
        let batch = self.next_batch();
        self.batches.push(Batch { id: batch, kind, name: name.to_owned(), about, made: now() });
        made.into_iter()
            .map(|(name, strategy, mon)| {
                let id = self.add(&name, strategy, None, mon);
                self.get_mut(id).unwrap().batch = Some(batch);
                id
            })
            .collect()
    }

    fn next_batch(&self) -> u64 {
        self.batches.iter().map(|b| b.id).max().unwrap_or(0) + 1
    }

    /// Compare these variants and no others.
    pub fn compare_only(&mut self, ids: &[u64]) {
        for v in &mut self.variants {
            v.skip_compare = !ids.contains(&v.id);
        }
    }

    /// The variants by how they were made: each batch, the newest first, then those made on their
    /// own (`None`). Never an empty group.
    pub fn groups(&self) -> Vec<(Option<&Batch>, Vec<&Variant>)> {
        let mut out: Vec<(Option<&Batch>, Vec<&Variant>)> = self.batches.iter().rev().map(|b| (Some(b), self.variants.iter().filter(|v| v.batch == Some(b.id)).collect())).collect();
        out.push((None, self.variants.iter().filter(|v| v.batch.is_none_or(|b| !self.batches.iter().any(|x| x.id == b))).collect()));
        out.retain(|(_, vs)| !vs.is_empty());
        out
    }

    /// Give a variant another name (kept apart from the others' names), in the last comparison
    /// too. An empty name changes nothing.
    pub fn rename(&mut self, id: u64, name: &str) {
        let name = name.trim();
        if name.is_empty() || self.get(id).is_none_or(|v| v.name == name) {
            return;
        }
        let taken = self.variants.iter().any(|v| v.id != id && v.name.eq_ignore_ascii_case(name));
        let name = if taken { self.unique_name(name) } else { name.to_owned() };
        if let Some(c) = &mut self.comparison {
            let names: Vec<String> = c.rows.iter().map(|r| r.name.clone()).collect();
            if let Some(k) = c.rows.iter().position(|r| r.id == id) {
                c.verdict = rename_in(&c.verdict, &names, k, &name);
                c.rows[k].name = name.clone();
            }
        }
        if let Some(v) = self.get_mut(id) {
            v.name = name;
        }
    }

    /// Variants made from a step before batches were kept: three or more in a row named for one
    /// move and one value after the other ("Tail Whip to -0 2", "Tail Whip to -1 2", …).
    fn find_batches(&mut self) {
        if std::mem::replace(&mut self.batches_found, true) {
            return;
        }
        let own: Vec<String> = self.variants.iter().map(|v| if v.batch.is_none() { v.name.clone() } else { String::new() }).collect();
        let names: Vec<_> = own.iter().map(|n| step_name(n)).collect();
        let mut i = 0;
        while i < names.len() {
            let mut end = i + 1;
            while end < names.len()
                && let (Some(a), Some(b)) = (&names[end - 1], &names[end])
                && (a.0, a.2, b.1) == (b.0, b.2, a.1 + 1)
            {
                end += 1;
            }
            if end - i >= 3 {
                // The names without the number that keeps them apart from an earlier batch's.
                let plain = |k: usize| names[k].and_then(|n| own[k].strip_suffix(n.2)).unwrap_or_default();
                let name = batch_name(plain(i), plain(end - 1));
                let made = self.variants[i..end].iter().map(|v| v.modified.clone()).min().unwrap_or_default();
                let id = self.next_batch();
                self.batches.push(Batch { id, kind: BatchKind::Step, name, about: String::new(), made });
                for k in i..end {
                    self.variants[k].batch = Some(id);
                }
            }
            i = end;
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.variants.retain(|v| v.id != id);
        self.batches.retain(|b| self.variants.iter().any(|v| v.batch == Some(b.id)));
        if self.active == Some(id) {
            self.active = self.variants.first().map(|v| v.id);
        }
    }

    /// The variants a comparison runs.
    pub fn to_compare(&self) -> Vec<&Variant> {
        self.variants.iter().filter(|v| !v.skip_compare).collect()
    }

    /// The best win rate among the variants' latest runs.
    pub fn best(&self) -> Option<f64> {
        self.variants.iter().filter_map(|v| v.last.as_ref()).map(|r| r.win_rate).max_by(|a, b| a.total_cmp(b))
    }
}

/// `text` with the name `names[k]` written as `new`, where it stands for that variant and is not
/// part of a longer one of `names` ("Variant 1" in "Variant 12").
fn rename_in(text: &str, names: &[String], k: usize, new: &str) -> String {
    let mut by_length: Vec<usize> = (0..names.len()).filter(|&i| !names[i].is_empty()).collect();
    by_length.sort_by_key(|&i| std::cmp::Reverse(names[i].len()));
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let boundary = !out.chars().last().is_some_and(char::is_alphanumeric);
        let found = by_length.iter().copied().find(|&i| boundary && rest.strip_prefix(names[i].as_str()).is_some_and(|after| !after.starts_with(char::is_alphanumeric)));
        let len = match found {
            Some(i) => {
                out += if i == k { new } else { &names[i] };
                names[i].len()
            }
            None => {
                out.push(c);
                c.len_utf8()
            }
        };
        rest = &rest[len..];
    }
    out
}

/// A name a step's menu gives, as (what comes before the value, the value without its sign, what
/// comes after it): "Tail Whip to -3 2" is ("Tail Whip to", 3, " 2"), "Tackle x4" ("Tackle x", 4, "").
fn step_name(name: &str) -> Option<(&str, u32, &str)> {
    let parse = |name: &'_ str| -> Option<(usize, u32)> {
        let (stem, value) = name.rsplit_once(' ')?;
        if let Some(n) = value.strip_prefix('x') {
            return Some((stem.len() + 2, n.parse().ok()?));
        }
        stem.ends_with(" to").then_some(())?;
        Some((stem.len(), value.trim_start_matches(['+', '-']).parse().ok()?))
    };
    if let Some((stem, value)) = parse(name) {
        return Some((&name[..stem], value, ""));
    }
    let (first, n) = name.rsplit_once(' ')?;
    n.parse::<u32>().ok()?;
    let (stem, value) = parse(first)?;
    Some((&name[..stem], value, &name[first.len()..]))
}

/// What to call variants made from a step, from the first's and the last's names: "Tail Whip to 0"
/// and "Tail Whip to -6" are "Tail Whip, 0 to -6".
pub fn batch_name(first: &str, last: &str) -> String {
    match (first.rsplit_once(' '), last.rsplit_once(' ')) {
        (Some((stem, a)), Some((other, b))) if stem == other && a != b => {
            let a = if a == "-0" || a == "+0" { "0" } else { a };
            format!("{}, {a} to {b}", stem.strip_suffix(" to").unwrap_or(stem))
        }
        _ => first.to_owned(),
    }
}

fn root() -> Option<PathBuf> {
    let d = prefs::dir()?.join("variants");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// The file for a save state's variants: "<state's name>-<hash of its path>.json".
fn file_for(state: &str) -> Option<PathBuf> {
    let state = state.trim();
    let stem: String = Path::new(state).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(60).collect();
    Some(root()?.join(format!("{}-{:016x}.json", stem.trim(), fnv(&state.to_lowercase()))))
}

fn read(path: &Path) -> Option<VariantSet> {
    let mut set: VariantSet = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    set.file = path.to_owned();
    set.find_batches();
    Some(set)
}

fn all() -> Vec<VariantSet> {
    let Some(dir) = root() else { return vec![] };
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| read(&e.path())).collect()
}

/// A save state's SHA-1.
pub fn state_hash(state: &str) -> String {
    std::fs::read(state.trim()).map(|b| sim::sha1::sha1_hex(&b)).unwrap_or_default()
}

/// The variants kept for a save state, if any: by its path, else (the file moved) by its contents.
pub fn load_for(state: &str) -> Option<VariantSet> {
    let state = state.trim();
    if state.is_empty() {
        return None;
    }
    let file = file_for(state)?;
    if let Some(mut set) = read(&file) {
        set.state = state.to_owned();
        return Some(set);
    }
    // Moved or renamed: the same bytes under a path that no longer exists.
    let hash = state_hash(state);
    if hash.is_empty() {
        return None;
    }
    let mut set = all().into_iter().find(|s| s.state_hash == hash && !Path::new(&s.state).exists())?;
    let old = std::mem::replace(&mut set.file, file);
    set.state = state.to_owned();
    if save(&set).is_ok() {
        let _ = std::fs::remove_file(old);
    }
    Some(set)
}

/// A new set for a save state, with nothing in it yet.
pub fn new_for(state: &str) -> VariantSet {
    let state = state.trim();
    VariantSet { state: state.to_owned(), state_hash: state_hash(state), source: source_of(state), batches_found: true, file: file_for(state).unwrap_or_default(), ..Default::default() }
}

/// Keep a set whose file holds variants for another battle (the save state was overwritten with a
/// new one): renamed aside, not lost.
pub fn put_aside(set: &VariantSet) {
    if set.file.exists() {
        let aside = set.file.with_extension(format!("{}.old", crate::issues::now().chars().filter(|c| c.is_ascii_digit()).collect::<String>()));
        let _ = std::fs::rename(&set.file, aside);
    }
}

pub fn save(set: &VariantSet) -> Result<()> {
    let path = if set.file.as_os_str().is_empty() { file_for(&set.state).context("no folder for variants")? } else { set.file.clone() };
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(set)?).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, &path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// Change the set kept for `state` on disk (for a run that finished after another battle was
/// loaded).
pub fn update(state: &str, change: impl FnOnce(&mut VariantSet)) {
    if let Some(mut set) = load_for(state) {
        change(&mut set);
        let _ = save(&set);
    }
}

/// Where a save state comes from, for lists: a replay's battles say which replay.
fn source_of(state: &str) -> String {
    let replay = crate::replays::replay_of_state(Path::new(state)).map(|r| prefs::file_name(&r.display().to_string()));
    replay.unwrap_or_else(|| prefs::file_name(state))
}

/// In brief, for lists of battles: how many variants and the best win rate among them.
#[derive(Clone, Debug, Default)]
pub struct Brief {
    pub count: usize,
    pub best: Option<f64>,
}

/// Every save state with variants, by its path (lower case).
pub fn briefs() -> HashMap<String, Brief> {
    all().into_iter().filter(|s| !s.variants.is_empty()).map(|s| (s.state.to_lowercase(), Brief { count: s.variants.len(), best: s.best() })).collect()
}

/// Other battles against the same trainer with variants (other playthroughs, other save states),
/// to copy from: (where from, its file, how many variants).
pub fn others(game: &str, trainer: &str, except: &str) -> Vec<(String, PathBuf, usize)> {
    let mut out: Vec<(String, PathBuf, usize)> = all()
        .into_iter()
        .filter(|s| s.game == game && s.trainer == trainer && !s.state.eq_ignore_ascii_case(except.trim()) && !s.variants.is_empty())
        .map(|s| (format!("{} · {}", s.source, s.battle), s.file, s.variants.len()))
        .collect();
    out.sort();
    out
}

/// The variants kept in a set's file (for copying).
pub fn read_file(path: &Path) -> Option<VariantSet> {
    read(path)
}

// -------------------------------------------------------------------------------------------------
// Telling variants apart

/// Whether `a` beats `b` beyond chance, from battles played with the same seed (run `i` of each
/// starts from the same random numbers): McNemar's test on the runs only one of them won.
/// Returns z (positive: `a` better) and how many runs went differently. Stalled runs count for
/// neither.
pub fn paired_z(a: &[RunRecord], b: &[RunRecord]) -> (f64, u64) {
    let wins: HashMap<u64, bool> = b.iter().filter(|r| r.outcome != Outcome::Stalled).map(|r| (r.run, r.outcome == Outcome::Win)).collect();
    let (mut only_a, mut only_b) = (0u64, 0u64);
    for r in a.iter().filter(|r| r.outcome != Outcome::Stalled) {
        let Some(&bw) = wins.get(&r.run) else { continue };
        match (r.outcome == Outcome::Win, bw) {
            (true, false) => only_a += 1,
            (false, true) => only_b += 1,
            _ => {}
        }
    }
    let n = only_a + only_b;
    if n == 0 {
        return (0.0, 0);
    }
    ((only_a as f64 - only_b as f64) / (n as f64).sqrt(), n)
}

/// 95%, for one look at the numbers.
pub const Z_ONCE: f64 = 1.96;
/// 99%, for a comparison that looks after every round (looking often would otherwise call a
/// winner by luck too easily).
pub const Z_ROUNDS: f64 = 2.576;

/// Rank variants by win rate and say how each stands against the best. `results` holds each
/// variant's records (empty when it could not run); returns (the clear winner, each one's line
/// against the best, the best's index).
pub fn standings(results: &[(&str, &[RunRecord], f64)], z_needed: f64) -> (Option<usize>, Vec<String>, Option<usize>) {
    let best = results.iter().enumerate().filter(|(_, r)| !r.1.is_empty()).max_by(|a, b| a.1.2.total_cmp(&b.1.2)).map(|(i, _)| i);
    let Some(best) = best else { return (None, vec![String::new(); results.len()], None) };
    let mut clear = results.iter().filter(|r| !r.1.is_empty()).count() > 1;
    let lines = results
        .iter()
        .enumerate()
        .map(|(i, r)| {
            if r.1.is_empty() {
                return String::new();
            }
            if i == best {
                return "best".into();
            }
            let (z, _) = paired_z(results[best].1, r.1);
            let d = (r.2 - results[best].2) * 100.0;
            if z >= z_needed {
                format!("{d:+.1} pt, clearly worse")
            } else {
                clear = false;
                format!("{d:+.1} pt, within chance")
            }
        })
        .collect();
    (clear.then_some(best), lines, Some(best))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(run: u64, outcome: Outcome) -> RunRecord {
        RunRecord { run, outcome, ..serde_json::from_str(r#"{"run":0,"outcome":"Win","stall_reason":null,"turns":0,"frames":0,"my_hp":0,"my_max_hp":0,"foe_slot":0,"foe_species":0,"foes_left":0,"ko":null,"interrupts":[],"fallbacks":0,"log":[]}"#).unwrap() }
    }

    #[test]
    fn paired_test_counts_only_runs_that_differ() {
        // Both win runs 0-49; a also wins 50-79, b also wins 80-84.
        let a: Vec<RunRecord> = (0..100).map(|i| rec(i, if i < 80 { Outcome::Win } else { Outcome::Loss })).collect();
        let b: Vec<RunRecord> = (0..100).map(|i| rec(i, if i < 50 || (80..85).contains(&i) { Outcome::Win } else { Outcome::Loss })).collect();
        let (z, n) = paired_z(&a, &b);
        assert_eq!(n, 35);
        assert!((z - 25.0 / 35f64.sqrt()).abs() < 1e-9);
        let (z2, _) = paired_z(&b, &a);
        assert!((z + z2).abs() < 1e-9);
        // Identical: nothing to tell them apart.
        assert_eq!(paired_z(&a, &a), (0.0, 0));
    }

    #[test]
    fn standings_name_a_clear_winner_only_when_every_other_is_behind() {
        let a: Vec<RunRecord> = (0..400).map(|i| rec(i, if i < 300 { Outcome::Win } else { Outcome::Loss })).collect();
        let b: Vec<RunRecord> = (0..400).map(|i| rec(i, if i < 200 { Outcome::Win } else { Outcome::Loss })).collect();
        let c: Vec<RunRecord> = (0..400).map(|i| rec(i, if i < 295 { Outcome::Win } else { Outcome::Loss })).collect();
        let (w, lines, best) = standings(&[("a", &a, 0.75), ("b", &b, 0.5)], Z_ROUNDS);
        assert_eq!((w, best), (Some(0), Some(0)));
        assert_eq!(lines[0], "best");
        assert!(lines[1].contains("clearly worse"), "{lines:?}");
        let (w, lines, _) = standings(&[("a", &a, 0.75), ("b", &b, 0.5), ("c", &c, 0.7375)], Z_ROUNDS);
        assert_eq!(w, None);
        assert!(lines[2].contains("within chance"), "{lines:?}");
        // A variant that could not run is left out.
        let (w, _, _) = standings(&[("a", &a, 0.75), ("b", &b, 0.5), ("x", &[], 0.0)], Z_ROUNDS);
        assert_eq!(w, Some(0));
    }

    /// Variants from before batches were kept are grouped by the names a step's menu gave them,
    /// once; a run of names of the user's own is left alone.
    #[test]
    fn old_variants_are_put_in_their_batches() {
        let mut set = VariantSet::default();
        set.add("Variant 1", String::new(), None, None);
        for again in ["", " 2"] {
            for n in 0..=6 {
                set.add(&format!("Tail Whip to -{n}{again}"), String::new(), None, None);
            }
        }
        for name in ["PidgeyTW", "Tackle x0", "Tackle x1", "Tackle x2", "Lv7 Abe", "Lv8 Abe", "Lv9 Abe", "lv78", "lv79", "Sub x1", "Sub x2"] {
            set.add(name, String::new(), None, None);
        }
        set.find_batches();
        let groups: Vec<(String, usize)> = set.groups().iter().map(|(b, vs)| (b.map(|b| b.name.clone()).unwrap_or_default(), vs.len())).collect();
        let expected = [("Tackle, x0 to x2", 3), ("Tail Whip, 0 to -6", 7), ("Tail Whip, 0 to -6", 7), ("", 9)];
        assert_eq!(groups, expected.map(|(n, c)| (n.to_owned(), c)));
        // Only once: names given later are the user's own.
        for n in 3..6 {
            set.add(&format!("Growl x{n}"), String::new(), None, None);
        }
        set.find_batches();
        assert_eq!(set.batches.len(), 3);
        // A batch goes with its last variant.
        let tackles: Vec<u64> = set.groups()[0].1.iter().map(|v| v.id).collect();
        tackles.into_iter().for_each(|id| set.remove(id));
        assert_eq!(set.batches.len(), 2);
    }

    #[test]
    fn a_new_name_reaches_the_last_comparison() {
        let mut set = VariantSet::default();
        let a = set.add("Variant 1", String::new(), None, None);
        let b = set.add("Variant 12", String::new(), None, None);
        let row = |id, name: &str| CompareRow { id, name: name.into(), ..Default::default() };
        set.comparison = Some(Comparison { rows: vec![row(a, "Variant 1"), row(b, "Variant 12")], verdict: "Variant 12 leads, but Variant 1 could be as good.".into(), ..Default::default() });
        set.rename(a, " Growl first ");
        let c = set.comparison.as_ref().unwrap();
        assert_eq!((c.rows[0].name.as_str(), c.verdict.as_str()), ("Growl first", "Variant 12 leads, but Growl first could be as good."));
        // A name already taken gets a number; an empty one changes nothing.
        set.rename(b, "growl first");
        assert_eq!(set.get(b).unwrap().name, "growl first 2");
        set.rename(b, "  ");
        assert_eq!(set.get(b).unwrap().name, "growl first 2");
    }

    #[test]
    fn sets_name_and_keep_variants() {
        prefs::use_temp_dir();
        let dir = prefs::dir().unwrap().join("variants-test");
        std::fs::create_dir_all(&dir).unwrap();
        let state = dir.join("falkner.save_state");
        std::fs::write(&state, b"a save state").unwrap();
        let state = state.display().to_string();
        assert!(load_for(&state).is_none());
        let mut set = new_for(&state);
        let a = set.add("Variant 1", "default: Tackle\n".into(), None, None);
        assert_eq!(set.next_name(), "Variant 2");
        let b = set.add("Variant 1", "default: Growl\n".into(), None, None);
        assert_eq!(set.get(b).unwrap().name, "Variant 1 2");
        set.active = Some(b);
        save(&set).unwrap();
        let back = load_for(&state).unwrap();
        assert_eq!(back.current().unwrap().id, b);
        assert_eq!(back.variants.len(), 2);

        // Moved: found again by its contents, under the new path.
        let moved = dir.join("falkner-moved.save_state");
        std::fs::rename(&state, &moved).unwrap();
        let moved = moved.display().to_string();
        let found = load_for(&moved).unwrap();
        assert_eq!(found.state, moved);
        assert_eq!(found.get(a).unwrap().strategy, "default: Tackle\n");
        assert!(load_for(&moved).is_some());
        assert!(!briefs().is_empty());
    }
}
