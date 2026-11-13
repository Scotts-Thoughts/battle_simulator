## Fix 1 · 2026-11-12

**Cause.** A feature request: the category chips above a replay's battle list on 2 Configure (Rival, Gym leader, Team admin, Boss, Elite Four, Champion, Post-game) were only a legend.

**Change.**
- `crates/gui/src/replays.rs`:
  - each chip is clickable (pointer cursor, white outline on hover, tooltip "N Gym leader battles: click to go to the next one in the list");
  - `next_of(majors, kind, after)`: the first battle of that kind after `after`, going round to the first;
  - `ReplayView::jumped: Option<(index, scroll pending)>`: the battle a chip last went to. The list scrolls it to the middle once (`scroll_to_me`) and outlines it in white;
  - the first click starts after the battle loaded now; later clicks go on from the last one gone to (whatever its kind). Clicking a row to load it resets this. Going to a battle doesn't load it.

**Verified.** New test `cargo test -p gui chips_go_to_the_next_battle_of_their_kind` covers the order, going round, a kind with one battle, and a kind with none. The scrolling and outline were not seen in the running app.
