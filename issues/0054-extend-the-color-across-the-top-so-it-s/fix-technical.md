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

## Fix 2 · 2026-11-17

**Cause.** Fix 1 put the line on 3 Strategy only, as an opt-in (`Card::top_line()`). The request (in
chat, 2026-11-17) is the same line on every screen.

**Change.**
- `crates/gui/src/theme.rs`: the line is now part of the card itself. `card_shapes` adds it (after the
  cut's wedge, same 0.7 alpha, new `CARD_ACCENT`), so every `theme::card()` and `SameHeight` card on every
  screen has it; the `top_line` field and method on `Card` are gone. `tile_shapes` (the stat tiles on
  5 Results) adds it from the notch to the top-right corner. New `frame_top_line` / `dialog_top_line`
  paint it, clear of the rounded corners, on panels drawn from a plain `egui::Frame`. The top bar
  (`card_shapes` with a cut of 0) is unchanged.
- `crates/gui/src/app.rs`: the three `.top_line()` calls on 3 Strategy dropped (now the default); the
  drop zone on 1 Load and the watch window (`egui::Window`) get `frame_top_line` / `dialog_top_line`.
- `crates/gui/src/app/roms_ui.rs`: the "Add your own hack" dialog gets `dialog_top_line`.
- `crates/gui/src/issues_screen.rs`: each row of the issue list gets `frame_top_line`.

**Verified.** `cargo test -p gui -- --ignored snapshots` with `SNAPSHOT_DIR` set, and every PNG looked at:
1 Load, 2 Configure, 3 Strategy, 4 Test, 5 Results (hero card and tiles), 6 Save, History, Issues and
Settings all show the line on every panel. `cargo test -p gui` (59 passed), `cargo clippy -p gui` (no
new warnings). The two dialogs are not in the snapshots: built and drawn by `settings_and_hack_wizard_draw`,
not looked at.

**Notes.** Left without the line on purpose: the outlined, unfilled boxes that stand for something
empty (3 Strategy's "no section yet" rows and the default row, the report window's attachments box),
warning and error banners, chips, the strategy text editor, and the app's frame (top bar, steps bar,
side bar).
