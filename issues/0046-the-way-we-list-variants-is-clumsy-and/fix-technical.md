## Fix 1 · 2026-11-17

**Cause.** `App::variant_bar` drew one slanted chip per variant in a wrapping row; with ten
variants the row filled the width of the screen and wrapped onto a second line.

**Change.** `crates/gui/src/app/variant_ui.rs`:
- New `variant_dropdown`: a `ComboBox` showing the variant being edited and its win rate. Open, it
  is a list with column heads (Variant, Win rate, Battles), the edited one marked with a bar of
  the run colour, each row's tooltip as the chips had it (latest result, CI, age, "changed since",
  Pokémon changed). A search box on top filters by name; arrows and Enter work as in the other
  dropdowns (`mon_edit::search_combo`). Picking another variant sends `Act::Switch`.
- New `variant_rate` (the "14.0%*" text). `variant_bar` uses the dropdown in place of the chips;
  renaming (… › Rename) shows the name box in the dropdown's place. Double-click to rename went
  with the chips; Rename in the … menu is the way now.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (51 passed, including the variant tests),
`cargo clippy -p gui` with no new warnings. Not opened in the running app.
