## Fix 1 · 2026-10-06

**Cause.** `sim::stats::pick_examples` only picked one loss per enemy, a crit loss and a typical win, so nothing showed runs where the player's Pokémon was statused.

**Change.**
- `crates/sim/src/stats.rs`: two new `ExampleKind`s, `StatusLoss { status }` and `StatusWin { status }`. `status_picked_up` finds the first turn whose start-of-turn `my_status` is set and differs from turn 1's, so a status carried in from the save state doesn't count. `pick_status_run` takes the most common such status among losses (or wins), then the lowest run, and counts how many had one. `key_turn` is the turn the status first shows. Labels look like "Loss while paralyzed (from turn 2); 1 of 1 loss picked up a status". Also new: `status_word` (`par` → "paralyzed", …) and a unit test, `stats::tests::status_runs_pick_the_most_common_status_picked_up`.
- `crates/gui/src/app.rs`, Results "Watch" row: chips "Loss while …" (red, plain border) and "Win while …" (green), with the full label on hover. The caption below lists the new picks.
- `README.md`, "Example replays": describes the new picks and notes that the CLI needs `--logs` for them (the turn log is cleared otherwise, as for the crit-on-an-earlier-turn pick).

**Verified.** The unit test passes. I also did a real run of the reported battle with the release CLI (`battlesim run --state ".../weepinbell-ping - growth turn 1-8b43d844/battle.save_state" --strategy <Vine Whip / Growth to spa +1> --runs 300 --threads 4 --logs`). It printed "Loss while paralyzed (from turn 2); 1 of 1 loss picked up a status, run 35, turn 2" (run 35 is one of the two losses in the report's screenshot) and "Win while paralyzed (from turn 2, 92/95 HP left); 24 of 299 wins picked up a status, run 6". Build and clippy are clean. I didn't look at the chips in the running app, because I don't drive the UI on this PC.

**Notes.** The status comes from the turn log's start-of-turn value, so a status picked up on the final turn isn't seen. That turn was the KO or the win anyway. Gen 3/4 toxic shows as `psn` like the rest of the strategy language.
