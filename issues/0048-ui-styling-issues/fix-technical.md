## Fix 1 · 2026-11-17

**Cause.** The top bar's run settings open in an egui menu (`ui.menu_button`). A menu applies its
own style: button padding of 2 px and no frames or strokes on inactive widgets. `run_settings_ui`
drew in that style, so the segmented strips (Battles, RNG) were cramped, with the values running
into each other, and the Seed field had no box, so its value was hard to read. The same settings
on 4 Test, in the app's normal style, looked right.

**Change.**
- `crates/gui/src/app.rs`, top bar: the menu's contents start with `ui.set_style(ui.ctx().style())`,
  so the popup draws with the app's padding and frames.
- `crates/gui/src/theme.rs`, `segmented`: the padding either side of a value is never under 8 px
  (`segment_pad`), whatever style it is drawn in.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (52 passed), no new clippy warnings. Not
looked at in the running app: open the gear in the top bar and compare it with 4 Test's Run settings.
