## Fix 1 · 2026-10-06

**Cause.** Feature request (scope confirmed with the reporter: rules per enemy card and for the whole battle). A battle only ended on a knockout, so losses that were decided early kept running and inflated the loss lengths (#27).

**Change.**
- `crates/strategy`: `lose when <condition>` (also `lost when`). In a section it applies while that enemy is out; before the first section, to the whole battle (`Strategy::lose`, `Section::lose`, `LossRule`). Parsed, printed back, validated (enemy moves against the section's enemies, or any enemy's for whole-battle rules). `Executor::has_loss_rules` and `Executor::lost` (section rules first, then the whole battle's; between decisions an enemy move counts as used as soon as the game shows it as its last move).
- `crates/sim/src/driver.rs`: when the strategy has loss rules, every frame after the natural-outcome checks it reads the battle state and asks `lost`; if one holds the run ends as a **Loss** with `RunRecord::gave_up` set to the rule ("Venusaur: foe.used(Sunny Day)", "every enemy: my.hp% < 50") and no KO cause. `frames` stops there, so #27's loss lengths stop counting.
- `crates/sim/src/stats.rs`: such losses are grouped as "counted as lost: <rule>" (losses by cause and the example labels).
- `crates/cli`: the replay result line says which rule; the CSV gets a `lost_when` column (quoted); JSON has `gave_up`.
- `crates/gui`: *Count as lost when …* rows on every card (`form::loss_rules_ui`, "when *condition* → count as lost") and an **Every enemy** card at the top for whole-battle rules; a "lost when ×N" pill on card headers; the run list shows "counted as lost" (rule on hover); the turn-log and viewer result lines name the rule.
- README: the language section and the app description.

**Verified.** New tests: `strategy parse::tests::loss_rules` (whole-battle vs section rules, `lost when`, errors), `print::tests::round_trips` (a strategy with both kinds), `exec::tests::loss_rules` (a section rule firing mid-turn on Sunny Day, the whole battle's applying under another section). End to end with the CLI (debug build) on the reporter's Crystal battle with `lose when my.hp% < 50` and a Venusaur `lose when foe.used(Sunny Day)`: both runs ended as losses the moment HP went under half (4 503 and 8 624 frames instead of ~19 000), CSV `lost_when` = "every enemy: my.hp% < 50", grouped as "counted as lost" in the report. `cargo test -p strategy -p gui -p sim --lib`, workspace clippy clean (only the existing gen3 warnings). Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Checking every frame calls the backend's state read once a frame, only for strategies with loss rules. Flinching is visible this way (`my.flinched` is set during the turn it happens and cleared after, so a check only at decisions would miss it). A rule using `in_ko_range` would run the damage calculator every frame: slow, but allowed.
