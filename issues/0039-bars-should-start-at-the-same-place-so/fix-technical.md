## Fix 1 · 2026-11-12

**Cause.** `charts::bars` set aside a label column with `allocate_ui_with_layout(vec2(label_w, 18.0), …)`, but egui only takes as much room as the contents use, so each bar started right after its own label. Bars after longer labels started further right and were drawn shorter, which made them impossible to compare.

**Change.**
- `crates/gui/src/charts.rs`, `bars`: the label column is `set_min_width(label_w)`, so every bar starts at the same x. Its width is now the widest label plus 8 points, within the old limits (45% of the width, clamped to 80–200), so short labels don't leave a gap. `bars` returns each bar's track for the test; its callers ignore it.

**Verified.** New test `cargo test -p gui bars_start_together`: three rows with labels of different lengths ("#3 Snorlax", "#4 Venusaur", "Snorlax's Body Slam (critical Hit)") give tracks with the same left edge and width. It fails with the `set_min_width` line taken out. Not checked in the running app.

**Notes.** This applies to every `bars` chart: losses by enemy, losses by cause, and interrupts fired.
