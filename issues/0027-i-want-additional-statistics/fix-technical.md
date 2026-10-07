## Fix 1 · 2026-10-06

**Cause.** Feature request. Every run already records its length in frames (`RunRecord::frames`, the first turn to the knockout), so nothing new needs collecting.

**Change.**
- `crates/gui/src/app.rs`, `results_screen`: a third row of tiles under Wins/Losses/Stalled and Speed/RNG/Elapsed: **Win length · frames (avg · median)**, **Loss length · frames (avg · median)** and **Real time at 4x (avg)** (*win 17.6 s · loss 13.0 s*, at 59.7275 frames a second). Hover explains them, and warns when turbo was on (shorter than the console). `frame_stats`/`mean_median`/`at_4x` compute them; **Copy summary** includes them.

**Verified.** New test `app::tests::battle_lengths` (mean, median for even and odd counts, empty, the 4x time format). Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Frames run from the first turn to the knockout (a won battle's slide-off isn't counted), with the text-speed and animation settings as simulated (*Instant text* in Settings). Times use the Game Boy rate; the DS's is 0.2% faster.
