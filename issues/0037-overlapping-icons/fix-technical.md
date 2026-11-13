## Fix 1 · 2026-11-12

**Cause.** The rows of a condition ("when … use", "until …", "count as lost when …") were laid out with `ui.horizontal`, which never wraps. A long row (stat stage: the seven stat buttons and the thirteen −6…+6 buttons, then "use Rest") ran past the width set aside for it, under the row's own buttons on the right (remove, duplicate, up, down), so the condition part's ✕ sat on top of the row's ✕. Switching to `horizontal_wrapped` alone was not enough: the stat and stage toggles are framed groups (`theme::segmented`), and egui can't wrap a group because it doesn't know its width before drawing it.

**Change.**
- `crates/gui/src/form.rs`, `condition_ui`: each row (and the text fallback) is `horizontal_wrapped`.
- `crates/gui/src/theme.rs`, `segmented` → `segmented_padded`: in a wrapping row, the strip measures its own width first (its labels' text plus padding) and calls `ui.end_row()` when it won't fit on the current line. `stage_toggle` passes its padding through instead of setting it in a `ui.scope` (a child ui, where `end_row` would not reach the row).

**Verified.** `cargo test -p gui long_interrupts_wrap_inside_the_card`: the issue's own interrupt (`when my.atk < +6 and my.hp% < 93: Rest`) drawn in 700 and 1000 point panels stays inside the panel. Before the change the rows reached 1123 points in a 700 point panel. All 48 `gui` tests pass. Not checked in the running app (this PC is in use, so nothing drives the UI).

**Notes.** The step rows' "to stage +N" toggle (`step_ui`) also wraps now, through the same `segmented_padded`.
