## Fix 1 · 2026-11-17

**Cause.** A step of the steps bar is a chevron: a point on its right and a notch on its left, so
the shape is not convex. It was drawn with `Shape::convex_polygon` (and, for the open step,
`fill_convex`), both of which fan triangles out from the first corner (top-left). From there the
last triangle is the notch itself, so the notch was filled. Each step overlaps the one before by
10 px, so its filled notch was painted over the point of the previous step's arrow: the arrows
vanished and only odd dark seams were left where they met.

**Change.**
- `crates/gui/src/theme.rs`, `chevron`: the points start at the notch's point, from which every
  corner is in sight, so a fan from the first point fills the shape and leaves the notch empty.
- `theme::step`: every step is filled with `fill_convex` (that fan) plus a 1 px outline of the
  same colour to smooth the slanted edges (a mesh is not anti-aliased). The open step is flat now
  (no gradient, see #47).
- Test `theme::tests::a_step_leaves_its_notch_empty`: a point in the notch is not covered, the
  arrow's point and the body are.

**Verified.** `cargo test -p gui` (51 passed, new test included); `cargo build -p gui`, `cargo
clippy -p gui` with no new warnings. Not looked at in the running app (no UI driving on this PC):
check the bar on any Build screen.

**Notes.** With `DEPTH` 14 and `OVERLAP` 10 the steps sit 4 px apart along the arrow. The graphics
exports draw their own chevrons in `graphics.rs` and are not affected.
