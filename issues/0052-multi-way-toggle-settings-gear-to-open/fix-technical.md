## Fix 1 · 2026-11-17

**Cause.** Not a bug: the top bar had one button ("⚙ 50 battles · authentic") that opened the run
settings, so changing the number of battles took two clicks.

**Change.** `crates/gui/src/app.rs`:
- New `App::quick_runs`: a segmented strip of `RUN_PRESETS` (50, 100, 1 000, 5 000) in the top bar,
  one click to set the number; when the current number is none of them (until ±1 pt, a typed
  number) it is shown as an extra, chosen segment. The top bar's row is right to left, so the strip
  is placed with `allocate_ui_with_layout` (left to right) at `theme::segmented_width`.
- The menu button beside it is now "⚙ authentic" (the gear and the RNG mode) and opens every run
  setting, as before.
- `RUN_PRESETS` is shared with `run_settings_ui`.
- `crates/gui/src/theme.rs`: `segmented_width` (the width a strip takes) and test
  `segmented_width_is_what_the_strip_takes`.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (52 passed, new test included), no new
clippy warnings. Not looked at in the running app; on a narrow window the scoreboard on the left
gives up room first (it truncates), as before.
