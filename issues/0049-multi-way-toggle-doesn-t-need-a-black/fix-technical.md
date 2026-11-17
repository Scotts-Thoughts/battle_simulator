## Fix 1 · 2026-11-17

**Cause.** `theme::segmented` (every multi-way toggle) drew its chips on a `SUNKEN` (near-black)
strip, which stood out as a black box on the cards.

**Change.** `crates/gui/src/theme.rs`, `segmented_padded`: the frame behind the chips has no fill;
the chips (unchosen `PANEL2`, chosen in the run colour) stand on the card. Its 2 px margin stays,
so sizes and layout are unchanged.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (52 passed), no new clippy warnings. Not
looked at in the running app.
