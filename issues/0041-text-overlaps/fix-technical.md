## Fix 1 · 2026-11-12

**Cause.** On 3 Strategy each enemy card's header drew the level-and-moves label (truncating to *all* the width left), the pills, and then a `right_to_left` group of buttons (+ moves, + best, Presets, Clear) from the right edge. Nothing reserved the buttons' room, so on a narrow card (text panel open, 1421-point window) the buttons were painted over the moves text and the "when … use" pill. The cards with no section yet had the same layout.

**Change.**
- `crates/gui/src/theme.rs`: `split_row(ui, right, left)` lays out `right` first in a child ui from the right edge, then gives `left` only the room up to where `right` begins.
- `crates/gui/src/app.rs`, the strategy cards (`strategy_screen`): the open card's header puts its buttons in `right` and its info, pills and steps summary in `left`. The level and moves get at most half that room (truncated, full text on hover); the summary truncates in the rest. The cards with no section yet do the same with their hint.

**Verified.** New test `cargo test -p gui split_row_keeps_text_clear_of_the_buttons`: at 500 and 900 points the label's right edge is left of the buttons. All 48 `gui` tests pass, including `every_step_draws`, which draws 3 Strategy with a battle loaded. Not checked by eye in the running app.

**Notes.** If a card is narrower than its buttons alone (about 380 points with four moves), the buttons still reach over the title; the text is cut to nothing first.
