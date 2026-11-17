## Fix 1 · 2026-11-17

**Cause.** Not a bug: the one-click battle counts were the fixed `RUN_PRESETS` (50, 100, 1 000, 5 000)
whatever the engine, too few for the native engine and written with a space.

**Change.**
- `crates/gui/src/app.rs`: `RUN_PRESETS` is replaced by `run_presets(mode)`: 50, 100, 250, 500, 1000 on the
  emulator (authentic, ideal), and 1000, 5000, 10 000, 100 000, 1 000 000 for `RngMode::Parity` (native).
  Used by `quick_runs` (top bar), `run_settings_ui` (gear menu, 4 Test, Settings; the "until ±1 pt" index is
  now `presets.len()`), and the two places that decide whether a loaded number is a typed one (`App::new`,
  loading a test).
- `crates/gui/src/library.rs`: new `short_count` (1000 -> "1k", 1 000 000 -> "1m", other numbers as `group`).

**Verified.** `cargo test -p gui`: `library::tests` checks `short_count`, `every_step_draws` checks both
engines' labels. Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run.

**Notes.** Switching engine keeps the number of battles. If it is not one of the new engine's choices (100
after switching to native), it shows as one more highlighted choice ("100 battles") until another is picked.
