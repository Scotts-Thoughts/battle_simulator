## Fix 1 · 2026-10-06

**Cause.** Runs keep only their results, so watching one first simulated the whole battle again on one core and showed nothing but "Simulating the battle… frame N" until it finished. It runs at the same speed per battle as during the test (measured: about 1 440 frames a second on one core for this Gloom vs Red battle, 19 223 frames a battle on average, so ~13 s for a long one); the test only looked faster because it ran 24 battles at once.

**Change.**
- `crates/gui/src/viewer.rs`: the simulation runs on its own thread and emulator and hands over each frame's buttons, a checkpoint every 120 frames and where each turn starts (`Feed`); the player plays them back as they arrive, so playback starts at once. Seeking or a turn past what is simulated waits for it (`pending_turn`); watch chips open at their turn once it is reached. Export waits for the whole battle. While regenerating, a spinner, *"Waiting… regenerating the battle: frame N of about M"* (or *"Regenerating the rest… watch meanwhile"* when playback isn't blocked) and a progress bar show under the picture; M comes from the run's record (`ViewerJob::expected_frames`).
- `crates/sim/src/driver.rs`: `RunProgress::buttons`, the buttons held on each frame, for the frame hook.

**Verified.** The existing `viewer::tests::ds_seeks_show_the_frames_of_a_straight_playback` (Platinum, runs here) passes on the new code: after seeks back and forth, every frame matches a straight playback pixel for pixel. Timing with `battlesim run --threads 1`: 1 440 frames/s single-core vs 239 frames/s needed for 4x playback, so playback up to 16x shouldn't catch up. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** At *max* speed playback can catch up with the simulation and waits for it, with the message shown.
