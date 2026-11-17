## Fix 1 · 2026-11-17

**Cause.** Not a bug: the version was drawn under the program title in the top bar; the report's arrow moves
it to the bottom-left corner, under Report.

**Change.**
- `crates/gui/src/app.rs`, `App::top_bar`: the version text is no longer drawn there (the whole title block
  went with #57).
- `crates/gui/src/app.rs`, `App::rail`: the bottom-up group now starts with a 16 pt row that paints
  `v<CARGO_PKG_VERSION>` in the faint colour, lined up with the rail's labels; Report and Settings sit above it.

**Verified.** Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run.
