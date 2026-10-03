//! Checks that need the real game:
//!
//! - **Damage calculator vs the game.** A breakpoint at the entry of
//!   `BattleCommand_DamageVariation` copies RAM at the moment `wCurDamage` holds the whole
//!   formula except the random roll. The calculator, fed the same RAM, must produce exactly that
//!   value for every hit.
//! - **RNG gate.** Critical-hit rates per crit stage against the game's own chance table (stage
//!   read from register C at `BattleCommand_Critical.Tally`), uniformity of the 39 damage rolls
//!   (pre- and post-roll damage paired across the routine), and the enemy AI's move choices in
//!   "authentic" mode compared with "ideal" mode.

use crate::driver::{Driver, RunRecord};
use crate::game::Game;
use crystal::damage::Attack;
use crystal::state::BattleState;
use emu::{Breakpoint, Mem, RamCopy};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize)]
pub struct Mismatch {
    pub run: u64,
    pub attacker_is_me: bool,
    pub move_name: String,
    pub crit: bool,
    pub game: u16,
    pub calculator: Option<u16>,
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

#[derive(Clone, Debug, Default, Serialize)]
pub struct CritRow {
    pub stage: u8,
    pub chance_256: u8,
    pub trials: u64,
    pub crits: u64,
    /// Two-sided binomial z-score of the observed count.
    pub z: f64,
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

#[derive(Default)]
struct Collected {
    damage: DamageCheck,
    crit: BTreeMap<u8, (u64, u64)>,
    roll_positions: Vec<f64>,
}

const HRAM_ROM_BANK: usize = 0x1d;

fn breakpoints(game: &Game) -> anyhow::Result<Vec<Breakpoint>> {
    let s = &game.syms;
    let dv = s.require("BattleCommand_DamageVariation")?;
    let check_hit = s.require("BattleCommand_CheckHit")?;
    let tally = s.require("BattleCommand_Critical.Tally")?;
    let ret = check_hit.offset(0xffff); // the `ret` just before the next routine
    if game.rom[ret.rom_offset()] != 0xc9 {
        anyhow::bail!("expected `ret` at the end of BattleCommand_DamageVariation");
    }
    Ok(vec![
        Breakpoint { bank: dv.bank, addr: dv.addr },
        Breakpoint { bank: ret.bank, addr: ret.addr },
        Breakpoint { bank: tally.bank, addr: tally.addr },
    ])
}

fn process(game: &Game, run: u64, hits: Vec<(usize, RamCopy)>, out: &mut Collected, mismatch_limit: usize) {
    let a = &game.addrs;
    let mut pending_pre: Option<u16> = None;
    let mut pending_stage: Option<u8> = None;
    for (bp, ram) in hits {
        let r = |s: crystal::Sym| ram.read(s.bank, s.addr);
        match bp {
            2 => {
                // BattleCommand_Critical.Tally: crit stage in C.
                pending_stage = Some((ram.regs[1] & 0xff) as u8);
            }
            0 => {
                let observed = ram.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr);
                let me = r(a.hBattleTurn) == 0;
                let crit = r(a.wCriticalHit) != 0;
                let move_id = if me { r(a.wCurPlayerMove) } else { r(a.wCurEnemyMove) };
                if let Some(stage) = pending_stage.take() {
                    let e = out.crit.entry(stage).or_default();
                    e.0 += 1;
                    if crit {
                        e.1 += 1;
                    }
                }
                pending_pre = Some(observed);
                out.damage.hits += 1;
                if r(a.wAttackMissed) != 0 {
                    out.damage.missed += 1;
                    pending_pre = None;
                    continue;
                }
                if crystal::damage::is_supported(&game.data, move_id).is_err() {
                    out.damage.unsupported += 1;
                    continue;
                }
                let state = BattleState::read(&ram, a);
                let (att, def) = if me { (&state.me, &state.foe) } else { (&state.foe, &state.me) };
                let attack = Attack {
                    rom: &game.data,
                    ids: &game.ids,
                    attacker: att,
                    defender: def,
                    attacker_is_player: me,
                    field: crystal::damage::Field {
                        weather: state.weather_byte(),
                        johto_badges: state.johto_badges,
                        kanto_badges: state.kanto_badges,
                    },
                };
                let predicted = attack.pre_variation(move_id, crit).ok().flatten();
                if predicted == Some(observed) {
                    out.damage.matched += 1;
                    continue;
                }
                out.damage.mismatched += 1;
                if out.damage.mismatches.len() < mismatch_limit {
                    out.damage.mismatches.push(Mismatch {
                        run,
                        attacker_is_me: me,
                        move_name: game.data.move_name(move_id).to_string(),
                        crit,
                        game: observed,
                        calculator: predicted,
                        detail: format!(
                            "attacker L{} stats {:?} stages {:?} item {}; defender stats {:?} stages {:?} screens {:02x}; weather {}",
                            att.mon.level,
                            att.mon.stats,
                            att.stat_levels,
                            game.data.item_name(att.mon.item),
                            def.mon.stats,
                            def.stat_levels,
                            def.screens,
                            state.weather_byte()
                        ),
                    });
                }
            }
            1 => {
                // End of the roll: the final damage for the pre-roll value seen at entry.
                let Some(pre) = pending_pre.take() else { continue };
                if pre < 2 {
                    continue;
                }
                let fin = ram.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr);
                let rolls = Attack::rolls(pre);
                let below = rolls.iter().filter(|&&v| v < fin).count();
                let equal = rolls.iter().filter(|&&v| v == fin).count();
                if equal == 0 {
                    continue;
                }
                // Randomized probability-integral transform: uniform if the roll is uniform.
                // The jitter comes from a hash of (run, sample) so the check is reproducible.
                let mut h = run.wrapping_mul(1 << 20).wrapping_add(out.roll_positions.len() as u64);
                let jitter = (crate::rng::splitmix64(&mut h) >> 11) as f64 / (1u64 << 53) as f64;
                out.roll_positions.push((below as f64 + jitter * equal as f64) / rolls.len() as f64);
            }
            _ => {}
        }
    }
}

/// Run `runs` battles with the breakpoints on and gather both checks.
pub fn collect(driver: &Driver, runs: u64, threads: usize) -> anyhow::Result<(DamageCheck, RngGate, Vec<RunRecord>)> {
    let bps = breakpoints(driver.game)?;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
    let chunks: Vec<Vec<u64>> = (0..runs).collect::<Vec<_>>().chunks(((runs as usize) / threads.max(1)).max(1)).map(|c| c.to_vec()).collect();
    let results: Vec<(Collected, Vec<RunRecord>)> = pool.install(|| {
        chunks
            .par_iter()
            .map(|chunk| {
                let mut emu = driver.emulator();
                emu.set_breakpoints(bps.clone(), HRAM_ROM_BANK);
                let mut c = Collected::default();
                let mut recs = Vec::new();
                for &i in chunk {
                    let rec = driver.run(&mut emu, i, None);
                    let hits = emu.take_hits();
                    process(driver.game, i, hits, &mut c, 50);
                    recs.push(rec);
                }
                (c, recs)
            })
            .collect()
    });

    let mut damage = DamageCheck::default();
    let mut crit: BTreeMap<u8, (u64, u64)> = BTreeMap::new();
    let mut positions = Vec::new();
    let mut records = Vec::new();
    for (c, recs) in results {
        damage.hits += c.damage.hits;
        damage.matched += c.damage.matched;
        damage.mismatched += c.damage.mismatched;
        damage.unsupported += c.damage.unsupported;
        damage.missed += c.damage.missed;
        damage.mismatches.extend(c.damage.mismatches);
        for (k, (t, n)) in c.crit {
            let e = crit.entry(k).or_default();
            e.0 += t;
            e.1 += n;
        }
        positions.extend(c.roll_positions);
        records.extend(recs);
    }
    records.sort_by_key(|r| r.run);
    damage.mismatches.truncate(50);

    let chances = &driver.game.data.crit_chances;
    let crit_rows = crit
        .into_iter()
        .map(|(stage, (trials, crits))| {
            let chance = chances.get(stage as usize).copied().unwrap_or(0);
            let p = chance as f64 / 256.0;
            let sd = (trials as f64 * p * (1.0 - p)).sqrt().max(1e-9);
            CritRow { stage, chance_256: chance, trials, crits, z: (crits as f64 - trials as f64 * p) / sd }
        })
        .collect();
    let mut bins = vec![0u64; 10];
    for &u in &positions {
        bins[((u * 10.0) as usize).min(9)] += 1;
    }
    let n = positions.len() as f64;
    let expect = n / 10.0;
    let chi2 = if n > 0.0 { bins.iter().map(|&b| (b as f64 - expect).powi(2) / expect).sum() } else { 0.0 };
    let gate = RngGate { crit: crit_rows, roll_bins: bins, roll_chi2: chi2, roll_p: chi2_sf(chi2, 9.0), rolls: positions.len() as u64 };
    Ok((damage, gate, records))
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
}
