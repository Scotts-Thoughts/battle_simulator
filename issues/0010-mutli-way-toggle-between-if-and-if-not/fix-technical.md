## Fix 1 · 2026-10-06

**Cause.** Each condition row began with a plain "if" label followed by a checkbox labelled "not". The checkbox drew as an empty circle beside "if", so the choice between *if* and *if not* didn't read as a choice; later rows had an and/or dropdown plus the same checkbox.

**Change.**
- `crates/gui/src/form.rs`, `condition_ui`: the first row starts with a one-click toggle of its lead word and its negation (**when · when not** in *When … use* and *Count as lost when* rows, **until · until not** under a step's "until condition"; the word comes from the caller since #31); every later row with **and · and not · or · or not** (one connective for the whole condition, as before, so picking "or" on any row sets it for all). Replaces the and/or combo and the "not" checkbox.
- Uses the restyled toggle from #18.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (the existing `flatten_round_trip` still covers the negated leaves the toggle edits), `cargo clippy -p gui` clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
