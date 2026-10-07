## Fix 1 · 2026-10-06

**Cause.** Yes: *This session* is every run since the app opened (kept in memory only), shown in the middle of the results.

**Change.**
- `crates/gui/src/app.rs`: the rail's **Results** is now **History** (`Screen::History`). `history_screen` shows *This session* (moved out of the results, no 150-point cap, a wider "Changed" column with the full text on hover) and below it *All runs*, the finished runs kept on disk, as the old Results page did. Messages that pointed at "Results" now say "History".
- README updated.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
