//! Many runs in parallel: one emulator per worker thread, runs handed out by index so the
//! results do not depend on scheduling, with an optional early stop once the confidence interval
//! is narrow enough.

use crate::driver::{Driver, Outcome, RunRecord};
use crate::stats::wilson;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct StopRule {
    /// Run exactly this many (or at most this many with `until_ci`).
    pub max_runs: u64,
    /// Stop once the 95% interval's half-width is under this many percentage points.
    pub until_ci: Option<f64>,
    /// The first run's index: a later batch of the same test carries on where the last stopped,
    /// with the battles it would have played next.
    pub first: u64,
}

/// Live numbers for progress displays.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub done: u64,
    pub wins: u64,
    pub decided: u64,
    pub stalled: u64,
    pub elapsed_s: f64,
}

pub struct Runner<'d> {
    pub driver: &'d Driver<'d>,
    pub threads: usize,
    pub stop: StopRule,
}

impl Runner<'_> {
    /// Run, calling `on_progress` now and then (from worker threads) and stopping early if
    /// `cancel` is set. Records come back sorted by run index.
    pub fn run(&self, cancel: &AtomicBool, on_progress: &(dyn Fn(&Progress) + Sync)) -> Vec<RunRecord> {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(self.threads.max(1)).build().expect("thread pool");
        let next = AtomicU64::new(0);
        let wins = AtomicU64::new(0);
        let decided = AtomicU64::new(0);
        let stalled = AtomicU64::new(0);
        let done = AtomicU64::new(0);
        let stop = AtomicBool::new(false);
        let records = Mutex::new(Vec::new());
        let started = Instant::now();
        let last_report = Mutex::new(Instant::now());

        // The native engine (Crystal): set up once, shared by the workers. A run it does not cover
        // is played on the emulator, which a worker then makes when it first needs one.
        let native = self.native_setup();
        pool.broadcast(|_| {
            let mut emu: Option<Box<dyn emu::Machine>> = if native.is_some() { None } else { Some(self.driver.emulator()) };
            loop {
                if stop.load(Ordering::Relaxed) || cancel.load(Ordering::Relaxed) {
                    break;
                }
                let n = next.fetch_add(1, Ordering::Relaxed);
                if n >= self.stop.max_runs {
                    break;
                }
                let i = self.stop.first + n;
                // A user cancel abandons battles in flight; an early stop on the interval lets them
                // finish so the kept runs have no gaps.
                let mut check = |_: &dyn emu::Machine, _: &crate::driver::RunProgress| !cancel.load(Ordering::Relaxed);
                let rec = match native.as_ref().map(|(n, start)| n.run(self.driver, start, i)) {
                    Some(Ok(rec)) => rec,
                    handed => {
                        let emu = emu.get_or_insert_with(|| self.driver.emulator());
                        let mut rec = self.driver.run(emu.as_mut(), i, Some(&mut check));
                        if let Some(Err(crate::native::Unsupported(why, _))) = handed {
                            rec.handover = Some(why);
                        }
                        rec
                    }
                };
                if rec.stall_reason.as_deref() == Some(crate::driver::CANCELLED) {
                    break;
                }
                match rec.outcome {
                    Outcome::Win => {
                        wins.fetch_add(1, Ordering::Relaxed);
                        decided.fetch_add(1, Ordering::Relaxed);
                    }
                    Outcome::Loss | Outcome::Draw => {
                        decided.fetch_add(1, Ordering::Relaxed);
                    }
                    Outcome::Stalled => {
                        stalled.fetch_add(1, Ordering::Relaxed);
                    }
                }
                records.lock().unwrap().push(rec);
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                let (w, n) = (wins.load(Ordering::Relaxed), decided.load(Ordering::Relaxed));
                if let Some(target) = self.stop.until_ci {
                    // Check the interval only after a minimum sample, so early luck cannot stop it.
                    if n >= 100 {
                        let (lo, hi) = wilson(w, n);
                        if (hi - lo) / 2.0 * 100.0 < target {
                            stop.store(true, Ordering::Relaxed);
                        }
                    }
                }
                let mut last = last_report.lock().unwrap();
                if last.elapsed().as_millis() >= 1000 {
                    *last = Instant::now();
                    drop(last);
                    on_progress(&Progress {
                        done: d,
                        wins: w,
                        decided: n,
                        stalled: stalled.load(Ordering::Relaxed),
                        elapsed_s: started.elapsed().as_secs_f64(),
                    });
                }
            }
        });

        let mut records = records.into_inner().unwrap();
        records.sort_by_key(|r| r.run);
        // With an early stop, runs past the stopping point may have finished on other threads;
        // keep a gap-free prefix so the set does not depend on scheduling.
        let mut keep = 0;
        while keep < records.len() && records[keep].run == self.stop.first + keep as u64 {
            keep += 1;
        }
        records.truncate(keep);
        on_progress(&Progress {
            done: records.len() as u64,
            wins: records.iter().filter(|r| r.outcome == Outcome::Win).count() as u64,
            decided: records.iter().filter(|r| r.outcome != Outcome::Stalled).count() as u64,
            stalled: records.iter().filter(|r| r.outcome == Outcome::Stalled).count() as u64,
            elapsed_s: started.elapsed().as_secs_f64(),
        });
        records
    }

    /// The native engine and the snapshot's RAM, when this driver plays natively.
    fn native_setup(&self) -> Option<(crate::native::Native, crate::native::Start)> {
        let d = self.driver;
        if !d.config.native || d.config.accurate_time || !crate::native::Native::supports(d.game) {
            return None;
        }
        // Generation 4's parity mode is authentic mode (its battle RNG is a seeded stream).
        let same_battles = d.config.rng == crate::driver::RngMode::Parity || (d.game.generation() == 4 && d.config.rng == crate::driver::RngMode::Authentic);
        if !same_battles {
            // A battle handed to the emulator must be the same battle: that needs parity mode.
            eprintln!("the native engine needs the parity RNG mode; playing on the emulator");
            return None;
        }
        match crate::native::Native::load(d.game) {
            Ok(n) => {
                let start = n.start(d);
                Some((n, start))
            }
            Err(e) => {
                eprintln!("native engine unavailable ({e:#}); playing on the emulator");
                None
            }
        }
    }
}
