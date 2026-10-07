## Fix 1 · 2026-10-06

**Cause.** The six tiles beside the win rate kept their natural height, leaving an empty band under them next to the taller win-rate card.

**Change.**
- `crates/gui/src/theme.rs`: `SameHeight` stretches cards in a row to the tallest one's height (measured the frame before; asks for a repaint when it changes) and `stretch_to` grows a ui from its top (egui's `set_min_height` counts from the next widget's place, which over-stretched).
- `crates/gui/src/app.rs`, `results_screen`: the tiles (now three rows, see #27) share the win-rate card's height, and the win-rate card grows if the tiles are taller.

**Verified.** New test `theme::tests::same_height_cards_match_the_tallest` (it first failed on a negative minimum height and then on egui's cursor-relative minimum; both fixed). Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Same mechanism as #24.
