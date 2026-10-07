## Fix 1 · 2026-10-06

**Cause.** The three chart cards (losses by enemy, by cause, HP left) each took their own content's height.

**Change.**
- `crates/gui/src/app.rs`, `results_screen`: the three cards are drawn through `theme::SameHeight`, so they all take the tallest one's height. Same mechanism as #19.

**Verified.** Covered by `theme::tests::same_height_cards_match_the_tallest` (three cards in columns, different content, equal after the first frame). Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
