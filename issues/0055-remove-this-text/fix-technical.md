## Fix 1 · 2026-11-17

**Cause.** Not a bug: the top bar's trainer block ended with a "Change" link (to 1 Load) and the save state's
file name, which the report asks to remove.

**Change.**
- `crates/gui/src/app.rs`, `App::top_bar`: the link, the file name label and the `go_battle` flag they set are
  gone. The trainer's party pictures stay.

**Verified.** Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run.

**Notes.** The file name is still on 1 Load ("Save state" card) and the step bar still goes there.
