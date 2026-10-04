//! Checks that need the real game. Each backend gathers the evidence its own way (Game Boy games
//! with breakpoints, Game Boy Advance games frame by frame); this module holds what is common:
//!
//! - **Damage calculator vs the game.** At the moment the game holds a hit's damage with everything
//!   but the random roll applied, the calculator, fed the same RAM, must produce exactly that value.
//! - **RNG gate.** Critical-hit rates against the game's own chances, where the damage rolls land in
//!   their range, and the enemy AI's choices in one mode compared with another.

use crate::driver::{Driver, RunRecord};
use crate::game::Game;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize)]
pub struct Mismatch {
    pub run: u64,
    pub attacker_is_me: bool,
    pub move_name: String,
    pub crit: bool,
    pub game: u32,
    pub calculator: Option<u32>,
    pub detail: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DamageCheck {
    pub hits: u64,
    pub matched: u64,
    pub mismatched: u64,
    /// Hits by moves the calculator refuses (random power, escalating, ...); not compared.
    pub unsupported: u64,
    /// Attacks that had already missed when the roll came (moves that check accuracy first).
    pub missed: u64,
    /// The first mismatches, in detail.
    pub mismatches: Vec<Mismatch>,
}

impl DamageCheck {
    pub fn merge(&mut self, other: DamageCheck) {
        self.hits += other.hits;
        self.matched += other.matched;
        self.mismatched += other.mismatched;
        self.unsupported += other.unsupported;
        self.missed += other.missed;
        self.mismatches.extend(other.mismatches);
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CritRow {
    pub stage: u8,
    /// The game's chance of a critical hit at this stage.
    pub expected: f64,
    pub trials: u64,
    pub crits: u64,
    /// Two-sided binomial z-score of the observed count.
    pub z: f64,
}

impl CritRow {
    pub fn new(stage: u8, expected: f64, trials: u64, crits: u64) -> CritRow {
        let p = expected;
        let sd = (trials as f64 * p * (1.0 - p)).sqrt().max(1e-9);
        CritRow { stage, expected, trials, crits, z: (crits as f64 - trials as f64 * p) / sd }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RngGate {
    pub crit: Vec<CritRow>,
    /// Damage-roll position transformed to uniform [0,1), in 10 bins.
    pub roll_bins: Vec<u64>,
    pub roll_chi2: f64,
    pub roll_p: f64,
    pub rolls: u64,
}

impl RngGate {
    /// Bin roll positions (uniform on [0,1) if the rolls are uniform) and test them.
    pub fn from_positions(crit: Vec<CritRow>, positions: &[f64], bins: usize) -> RngGate {
        let mut counts = vec![0u64; bins];
        for &u in positions {
            counts[((u * bins as f64) as usize).min(bins - 1)] += 1;
        }
        let n = positions.len() as f64;
        let expect = n / bins as f64;
        let chi2 = if n > 0.0 { counts.iter().map(|&b| (b as f64 - expect).powi(2) / expect).sum() } else { 0.0 };
        RngGate { crit, roll_bins: counts, roll_chi2: chi2, roll_p: chi2_sf(chi2, (bins - 1) as f64), rolls: positions.len() as u64 }
    }
}

/// Where a damage roll landed among the values the roll can produce, as a uniform [0,1) number when
/// the roll is uniform (a randomized probability-integral transform; ties share their interval). The
/// jitter comes from a hash of (run, sample), so the check is reproducible. `None` if `observed` is
/// not one of the values.
pub fn roll_position(values: &[u16], observed: u16, run: u64, sample: usize) -> Option<f64> {
    let below = values.iter().filter(|&&v| v < observed).count();
    let equal = values.iter().filter(|&&v| v == observed).count();
    if equal == 0 {
        return None;
    }
    let mut h = run.wrapping_mul(1 << 20).wrapping_add(sample as u64);
    let jitter = (crate::rng::splitmix64(&mut h) >> 11) as f64 / (1u64 << 53) as f64;
    Some((below as f64 + jitter * equal as f64) / values.len() as f64)
}

/// Run `runs` battles with the game's own checks on, and gather them.
pub fn collect(driver: &Driver, runs: u64, threads: usize) -> anyhow::Result<(DamageCheck, RngGate, Vec<RunRecord>)> {
    let c = driver.game.backend.calibrate(driver, runs, threads)?;
    Ok((c.damage, c.gate, c.records))
}

/// Contingency-table chi-square test that two samples of categories come from one distribution.
/// Returns (statistic, degrees of freedom, p-value).
pub fn homogeneity(a: &BTreeMap<String, u64>, b: &BTreeMap<String, u64>) -> (f64, f64, f64) {
    let keys: Vec<&String> = a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let na: f64 = a.values().sum::<u64>() as f64;
    let nb: f64 = b.values().sum::<u64>() as f64;
    if na == 0.0 || nb == 0.0 || keys.len() < 2 {
        return (0.0, 0.0, 1.0);
    }
    let mut chi2 = 0.0;
    let mut df = 0.0;
    for k in &keys {
        let (oa, ob) = (*a.get(*k).unwrap_or(&0) as f64, *b.get(*k).unwrap_or(&0) as f64);
        let total = oa + ob;
        if total == 0.0 {
            continue;
        }
        let (ea, eb) = (total * na / (na + nb), total * nb / (na + nb));
        chi2 += (oa - ea).powi(2) / ea + (ob - eb).powi(2) / eb;
        df += 1.0;
    }
    df -= 1.0;
    (chi2, df, chi2_sf(chi2, df))
}

/// Upper tail of the chi-square distribution.
pub fn chi2_sf(x: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return 1.0;
    }
    1.0 - lower_gamma_regularized(k / 2.0, x / 2.0)
}

fn ln_gamma(x: f64) -> f64 {
    // Lanczos approximation.
    let g = 7.0;
    let c = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = c[0];
    let t = x + g + 0.5;
    for (i, &ci) in c.iter().enumerate().skip(1) {
        a += ci / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

fn lower_gamma_regularized(s: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x < s + 1.0 {
        let mut sum = 1.0 / s;
        let mut term = sum;
        let mut n = s;
        for _ in 0..500 {
            n += 1.0;
            term *= x / n;
            sum += term;
            if term.abs() < sum.abs() * 1e-15 {
                break;
            }
        }
        (sum.ln() - x + s * x.ln() - ln_gamma(s)).exp()
    } else {
        // Continued fraction for the upper tail.
        let mut b = x + 1.0 - s;
        let mut c = 1.0 / 1e-300;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..500 {
            let an = -(i as f64) * (i as f64 - s);
            b += 2.0;
            d = an * d + b;
            if d.abs() < 1e-300 {
                d = 1e-300;
            }
            c = b + an / c;
            if c.abs() < 1e-300 {
                c = 1e-300;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() < 1e-15 {
                break;
            }
        }
        1.0 - (-x + s * x.ln() - ln_gamma(s)).exp() * h
    }
}

/// The enemy AI's choice on the first turn against each of its mons, by species.
pub fn ai_first_choices(game: &Game, records: &[RunRecord]) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for r in records {
        let mut seen = std::collections::HashSet::new();
        for t in &r.log {
            if t.foe_move != 0 && seen.insert(t.foe_slot) {
                let key = format!("{}:{}", game.data.species_name(t.foe_species), game.data.move_name(t.foe_move));
                *out.entry(key).or_insert(0) += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi2_tail() {
        // Known values: P(chi2_9 > 16.919) = 0.05; P(chi2_1 > 3.841) = 0.05.
        assert!((chi2_sf(16.919, 9.0) - 0.05).abs() < 1e-3);
        assert!((chi2_sf(3.841, 1.0) - 0.05).abs() < 1e-3);
        assert!((chi2_sf(0.0, 4.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn crit_row_z() {
        let r = CritRow::new(0, 0.5, 100, 50);
        assert!(r.z.abs() < 1e-9);
        let r = CritRow::new(0, 0.5, 100, 60);
        assert!((r.z - 2.0).abs() < 1e-9);
    }
}
