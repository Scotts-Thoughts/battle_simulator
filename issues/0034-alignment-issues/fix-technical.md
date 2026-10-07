## Fix 1 · 2026-10-06

**Cause.** On 2 Configure, the trainer's party cards were laid out with an `egui::Grid` of two
columns. Grid cells are centred vertically in their row, so the right-hand cards did not sit level
with the left-hand ones (about 10 px lower in the screenshot), and nothing made two cards in a row
the same height.

**Change.**
- `crates/gui/src/app.rs`, `App::configure_screen` (enemy party): the grid is replaced by one
  `horizontal_top` row per pair of cards, 10 px apart, each row drawn through
  `theme::SameHeight` so both cards share the top edge and the taller card's height. Card contents
  are unchanged.

**Verified.** A throwaway headless test (removed afterwards) loaded the issue's save state
(`180 Pkmn Trainer Red (63-1).save_state`), drew Configure at the reported window size
(1827×1081) and read the card rectangles back from egui's output. Every row has equal tops and
heights (194–260, 270–336, 346–412), with a 10 px gap between columns and between rows.
`cargo build -p gui` and `cargo clippy -p gui` are clean. I did not look at it in the running app.

**Notes.** `cargo test -p gui` has three failing tests (`every_step_draws`,
`the_editor_lays_out_for_every_generation`, `a_replays_battles_get_states_and_are_cached`).
All three panic with a subtraction overflow at `crates/gen1/src/rom.rs:231` while loading the Red
ROM data. That is unrelated to this change, and the `.sym` files were already modified in the
working tree.
