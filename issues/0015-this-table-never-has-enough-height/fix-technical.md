## Fix 1 · 2026-10-06

**Cause.** The run list sat in a scroll box capped at 240 points, at the bottom of a long page (run settings, results, charts, the session list), so it was always short. In the report it was also empty: that run had 0 battles.

**Change.**
- `crates/gui/src/app.rs`, `results_screen`: the page notes where it starts and how tall the window shows it; the run list gets the rest of the window (less 300 points for the turn log when a run is selected), never less than 240.
- The run settings and the session list moved off this page (#20, #16), so there's much more left for it.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
