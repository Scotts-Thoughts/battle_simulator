## Fix 1 · 2026-11-17

**Cause.** Not a bug: since issue #47 a card's run colour is only the small mark on its cut corner. In the
strategy list, where cards are stacked 2 px apart on a dark ground, that leaves little to show where one card
ends and the next starts. The report's marking runs along the top edge of a card, starting at that mark.

**Change.**
- `crates/gui/src/theme.rs`, `Card`: new `top_line()` option. `Card::show` then adds a 2 px strip of the run
  colour (same 0.7 alpha as the cut's wedge) from the cut to the top-right corner.
- `crates/gui/src/app.rs`, `strategy_screen`: the enemy cards that have a section, "Every enemy" and
  "Level-up moves" use `top_line()`. The outlined "no section yet" rows are unchanged, and so are the cards
  on every other screen (#47 took the strip off those on purpose).

**Verified.** Not looked at in the running app (the app is not driven from here): the build, `cargo test -p gui` (59 passed) and `cargo clippy -p gui` (no new warnings) are what was run. `every_step_draws` draws 3 Strategy with a battle loaded.

**Notes.** The report has no description, so this is a reading of the marking: a line of the run colour across
the top of each strategy card. If the outlined "no section yet" rows, or every card in the app, were meant,
`top_line()` is the one switch to add there.
