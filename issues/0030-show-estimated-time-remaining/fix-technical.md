## Fix 1 · 2026-10-06

**Cause.** Feature request: the strip along the bottom showed progress, win rate and speed, but not how long was left.

**Change.**
- `crates/gui/src/app.rs`, `status_strip`: "about 4 min left" from the speed so far (`time_left`); with *stop early* on it reads "… left at most", as the run may stop sooner. A queued test shows "about … left for this test" (`QueueJob::started` added).

**Verified.** New test `app::tests::time_left_reads_well` (seconds, minutes, hours, nothing before the first battle or after the last). Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
