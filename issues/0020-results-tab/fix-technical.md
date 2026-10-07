## Fix 1 · 2026-10-06

**Cause.** Feature request: 3 Run held both the run settings and all the results.

**Change.**
- `crates/gui/src/app.rs`: new tab **Results** after 3 Run (`Screen::Results`, part of Build). `run_screen` (3 Run) has the settings card with Run / + Queue and a line for a run in progress or the last result with **See the results**; `results_screen` has everything else. A finished run, a result opened from History or the queue, and `battlesim replay --watch` open the Results tab.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Results has no Ctrl+number shortcut: Ctrl+4 stays Issues.
