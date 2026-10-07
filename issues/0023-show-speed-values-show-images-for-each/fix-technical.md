## Fix 1 · 2026-10-06

**Cause.** Feature request: the battle screen showed no pictures and no enemy Speed.

**Change.**
- `crates/gui/src/app.rs`, `setup_screen`: the *You* card shows your Pokémon's picture (64 px); each enemy card shows its picture (48 px) and **Spe N**, green when yours is higher, red when theirs is, amber on a tie, with both values on hover (before stages, paralysis, items and priority). Pictures from #14's `sprites` module.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
