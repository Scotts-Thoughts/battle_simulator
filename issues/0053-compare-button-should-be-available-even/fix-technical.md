## Fix 1 · 2026-11-17

**Cause.** The variant bar's Compare button was disabled until the battle had two variants. It only
switches to 4 Test, which also holds "Across levels" (one strategy at each level of a range), so
with a single strategy that test could not be reached from the button.

**Change.** `crates/gui/src/app/variant_ui.rs`, `variant_bar`: Compare is always enabled; its
tooltip says what 4 Test offers (with one variant: test it across levels; add a second to compare).

**Verified.** `cargo build -p gui`, `cargo test -p gui` (52 passed), no new clippy warnings. Not
clicked in the running app.
