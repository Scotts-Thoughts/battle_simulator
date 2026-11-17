## Fix 1 · 2026-11-17

**Cause.** On 2 Configure the left column's heading row holds two buttons and is as tall as they are; the
right column's heading was a bare label, so its card started about 13 pt higher.

**Change.**
- `crates/gui/src/app.rs`, `App::configure_screen`: the left heading row's height is kept (`head_h`) and the
  "Your Pokémon" heading is laid out in a row of that height, centred, so both cards start at the same y.

**Verified.** `cargo test -p gui every_step_draws`: with a battle loaded, the y where each column's card
starts is recorded (test builds only) and the two are equal. Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run.

**Notes.** With a route open, its card sits above "Your Pokémon" in the right column, and the two columns
can't line up there.
