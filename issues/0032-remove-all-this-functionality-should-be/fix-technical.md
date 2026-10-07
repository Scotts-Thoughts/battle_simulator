## Fix 1 · 2026-10-06

**Cause.** The steps bar (`App::steps_bar`) had a right-aligned "Test [name] New test" group next to the six step tabs. The 6 Save tab already had the same test-name field on its Test card, so the bar duplicated it and crowded the tabs.

**Change.**
- `crates/gui/src/app.rs`, `App::steps_bar`: removed the test-name field, **New test** and its unsaved-edits confirmation (and the `new` flag that ran `new_test()`).
- `crates/gui/src/app.rs`, `App::save_screen`: the Test card now has **New test** under Save test / + Queue, with the same behaviour as before: with unsaved strategy edits in a saved file it asks first ("The strategy has unsaved edits." Discard / Cancel via `confirm_new`), otherwise it calls `new_test()` after the frame. The name field was already there.

**Verified.** `cargo build --workspace` and `cargo clippy -p sim -p gui` are clean. `app::tests::every_step_draws` draws every step, Save included, without a game before it fails later. That failure comes from an existing integer underflow in `crates/gen1/src/rom.rs:231` (the `TypeNames` table read with the current Red symbols), which this change doesn't touch. `mon_edit` and `replays` tests fail on the same panic. I didn't check this in the running app, because I don't drive the UI on this PC.

**Notes.** Ctrl+6 still opens the Save tab, so a new test is two keystrokes away.
