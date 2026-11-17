## Fix 1 · 2026-11-17

**Cause.** Not a bug: the top bar opened with a 136 pt block holding "BATTLE SIMULATOR" and the version,
before your Pokémon.

**Change.**
- `crates/gui/src/app.rs`, `App::top_bar`: the block (its allocation, the title, the version and the 4 pt
  gap) is removed, so the scoreboard starts right after the corner wedge and has 140 pt more room before
  it truncates. The window title still names the program; the version is on the rail (#56).

**Verified.** Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run.
