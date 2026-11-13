## Fix 1 · 2026-11-12

**Cause.** A feature request. ScottsThoughtsData already draws exactly this graphic in its modern/STP look: `Scripts/win_rate_graphic.py` ("STP graphic of a win rate table, e.g. simulated battles at each level"), whose parser reads this table's own columns (level, stats, battles, win rate, 95% CI). Rather than redraw that style in egui, the app hands the table to the script, so the graphic stays identical to the project's other graphics and follows its style changes.

**Change.**
- `crates/gui/src/app/variant_ui.rs`:
  - an **Export graphic…** button beside the verdict on 4 Test's Across levels card (once a test has finished) → `Act::ExportLevelsGraphic` → `App::export_levels_graphic`;
  - `levels_table`: the finished test as the script's text ("Level" header, then `level  stats  battles  rate%  low – high`, with plain-digit battles; levels with no battles are left out);
  - `draw_graphic`: runs `py -3 <script> table.txt out.png --title "Win Rate by Level" --subtitle "<you> vs <trainer>" --pokemon <you>` (`python3` off Windows), from the folder above `Scripts`, with no console window, on a thread through the existing `self.export` message slot. The png opens when done; errors show the script's last stderr lines.
  - The first time, it asks where `win_rate_graphic.py` is; then a save dialog for the png (default name "<you> vs <trainer> levels <lo>-<hi>.png").
- `crates/gui/src/prefs.rs`: `graphic_script` (the script's path) is remembered.

**Verified.** `cargo test -p gui levels_table_for_the_graphic` checks the table text. The script run by hand on the issue screenshot's 19 rows in that exact form (`py -3 Scripts/win_rate_graphic.py levels.txt levels.png --title "Win Rate by Level" --subtitle "Electrode vs Red" --pokemon Electrode`): "19 rows ->" a png in the STP look, with Electrode's art and colour, the 95% intervals, and level 82 (46%) as the best bar. The button, dialogs and thread were not clicked through in the running app.

**Notes.** It needs Python 3 with the ScottsThoughtsData requirements (matplotlib, Pillow), as the script itself does. The STP style doesn't draw the subtitle. Only the Across levels table exports; the variant comparison table could reuse `draw_graphic` if wanted.
