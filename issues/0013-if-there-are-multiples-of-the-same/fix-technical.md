## Fix 1 · 2026-10-06

**Cause.** The cards were built one per species: a second Koffing matched the first card and was skipped (the code's own comment promised a card per slot for repeats, but only species cards were made). The strategy language already supports per-slot sections (`#3:`), and they take priority over a species section (`exec.rs`, section lookup).

**Change.**
- `crates/gui/src/app.rs`, `strategy_screen`: a species the trainer has more than once gets one card per party slot, titled e.g. "Koffing #2", editing a `#2:` section, with its own loss count. A section already written for the whole species shows as "Koffing (all)" ("every Koffing without its own #n card"); an empty slot card says when that section covers it. Cards are described by a small `CardTarget` struct; `same_target` compares targets (species case-insensitively).

**Verified.** New test `app::tests::same_target_ignores_case`. Build, tests, clippy clean. Not checked against a trainer with repeated species (none in the states at hand). Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** New strategies from *New from this battle* still write one section per species; per-slot sections are added from the slot cards.
