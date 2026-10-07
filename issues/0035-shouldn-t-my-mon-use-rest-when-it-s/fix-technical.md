## Fix 1 · 2026-10-06

**Cause.** The simulator itself was not at fault. I replayed the reported battle with the CLI, using
the save state and strategy from the report and the Configure edits from `mon-edits.json` (Gloom
L88 with Sludge Bomb / Protect / Curse / Rest and Leftovers). What it showed:

- **Rest has no PP left by the time Venusaur comes out.** The Pikachu section has
  `when my.status == any: Rest`. While Gloom is asleep, that rule picks Rest every turn. In Gen 2
  a sleeping Pokémon still chooses a move, and the chosen Rest runs on the turn it wakes, so Gloom
  falls asleep again. All 10 Rest PP were gone by about turn 31, against Pikachu, in every run I
  looked at. Against Venusaur, `when my.hp% < 100: Rest` then holds (Gloom was at 159/267 HP) but
  Rest cannot be used, so the steps run instead.
- **The sun is still up because Gloom runs out of stalling moves, not because PP is misread.**
  I printed the battle's view every turn. Venusaur's Sunny Day PP goes 5 → 4 → 3 → 2 exactly as
  it uses it, and the weather and its turns count down correctly. Venusaur needs about 25 turns to
  use up 5 Sunny Days, but Gloom arrives with about 2–6 Curse PP (most were spent setting up on
  Pikachu) and 9 Protect PP. Once those run out, "nothing usable" picks the first move with PP,
  which is Sludge Bomb, and that KOs Venusaur with the sun still up.

The user asked for a way to alternate stalling moves (Curse → Protect → Curse → …), so that was
added.

**Change.** New step form `Move / Move ...`: moves used in turn.
- `crates/strategy/src/ast.rs`: `Step::alternate: Vec<MoveRef>` (serde default) and
  `Step::moves()`.
- `crates/strategy/src/parse.rs`: `step_moves` splits a step's move part on `/` for every repeat
  form. Empty parts are an error, and so is `retrap` on a step with several moves.
- `crates/strategy/src/print.rs`: prints `A / B`.
- `crates/strategy/src/validate.rs`: checks the alternate moves like the main one.
- `crates/strategy/src/exec.rs`: the move in turn is `moves[uses % n]`. `Once` is one round and
  `xN` is N rounds. A move that cannot be used is skipped (`Reason::Fallback`) and the rotation goes
  on after the move used. The later-steps fallback now considers every move of those steps.
- `crates/gui/src/form.rs`, `step_ui`: a "+ in turn with" button adds a move, shown as
  "Curse **then** Protect" with an × on each. The retrap checkbox is hidden on such steps.
- `README.md`: the step table documents it.

**Verified.**
- `cargo test -p strategy` passes, with new tests `exec::moves_in_turn`, `parse::moves_in_turn`
  and a round-trip case in `print::round_trips`. `cargo clippy -p strategy -p gui` is clean.
- Real battles: 16 runs on the report's state with the edited Gloom, using
  `Venusaur: Curse / Protect until foe.pp(Sunny Day) == 0 and weather == none` and
  `when my.status == any and not my.status == slp: Rest` for Pikachu. Gloom now alternates
  (CPCPCP…) against Venusaur, but it still runs out of Curse/Protect PP before Sunny Day does, then
  Sludge Bombs. That is a PP-budget problem in the strategy.
- To replay with the Configure edits I temporarily let the CLI read a `MonConfig` from an
  environment variable. That code is removed. I did not click through the new form control in the
  running app.

**Notes.** It is easy to fall into the Rest-while-asleep loop. The form's default "status is"
condition for a healing move is `my.status == any`, which for Rest includes the sleep Rest itself
causes. Consider making Rest's default `my.status == any and not my.status == slp`, or having the
CLI accept `--mon` edits so these runs can be reproduced without the GUI.
