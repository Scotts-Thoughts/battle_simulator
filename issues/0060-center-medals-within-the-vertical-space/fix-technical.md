## Fix 1 · 2026-11-17

The report asked to remove the Pokémon art from behind the results. In chat the person changed that:
keep the art, but move it into the win rate card's top-right corner, small enough not to look low-res
and clear of the interval track (Cloyster's eyes sat behind it). They also asked for thousands
separators on the page's numbers, and K/M short forms in the multi-way toggles.

**Cause.**
- Medals: `charts::ranking` laid each row out with `ui.horizontal`, whose cross-axis centring is
  against the row's initial height (`interact_size.y`). The plate (22 tall) went in first and centred
  on that short line; the 34-point picture then grew the row downwards, so the plate sat above the
  row's centre while the name, bar and count (laid out after the row had grown) were centred.
- Art: drawn from the whole 128×128 texture at `card.height() * 1.05` clamped to 160–300 points
  (1.25×–2.3× its pixels, hence the blur), anchored to the card's bottom right, so the 0–100 track
  crossed it.
- Numbers: most counts on Results were `to_string()`; `library::group` (used elsewhere) put spaces
  between thousands.

**Change.**
- `crates/gui/src/charts.rs`, `ranking`: each row is `allocate_ui_with_layout` at its full height
  (`RANK_ROW`, 34) from the start, so the plate, picture, name, bar and count share one centre line.
  It returns each row's rect and plate rect (for the test). `ranking` and `bars` size the count
  column to the widest count written with commas (`count_width`) instead of a fixed 40, so "177,172"
  no longer runs into the bar. Counts and hover texts (bars, ranking, histogram) use `group`.
- `crates/gui/src/app.rs`, `results_screen`: the art is now `hero_art` / `hero_art_rect`: the
  sprite trimmed to its visible pixels (`sprites::trimmed`), at most its own pixel size
  (`texture size × uv / pixels_per_point`, so 1:1 pixels), in the top-right corner of the card's
  content, no lower than the caption and headline and at least 16 points right of them, scaled down
  (shape kept) when that room is smaller, and left out under 40 points. Still faded
  (`HERO_ART_ALPHA` 52) and painted behind the content. `sprites::texture_id` (its only user) removed.
- `crates/gui/src/library.rs`: `group` writes commas ("20,000"); new `group_decimal` ("38,321.6");
  `short_count` is now a general short form for toggles: under 1,000 as is, then k/m with one
  decimal below ten of the unit ("3.3k", "1.2m") and none above ("12k", "177k"); 999,500+ goes to m.
- Results, with commas: the caption's decided battles, the Wins / Losses / Stalled tiles, Speed,
  the Watch chips' run numbers, the level-ups table, the "Who beats you" note, the fallback /
  out-of-attacks / Struggle lines, the runs table's Run column and the turn log's heading. History's
  wins / losses / stalled too. Everything already using `group` (step bar "10,000 battles", queue,
  compare, graphics exports, route and variant pages) now gets commas as well. Seeds stay as typed.
- Toggles: the Runs filter strip shows `losses 3.3k · wins 6.7k · stalled 0` (`short_count`); the
  top bar's extra item for a typed number of battles reads "12k battles". Presets were already short.
- Doc comments and test data that showed "5 000" now show "5,000". The `snapshots` test takes
  `SNAPSHOT_RUNS` (default 400) and also saves `08-results-tall.png` (1400×1300, with the runs table).

**Verified.**
- `charts::tests::medals_centred_in_their_rows`: every plate's centre is within 0.5 of its row's.
  It fails with the old `ui.horizontal` row (checked by putting it back) and passes now.
- `app::tests::hero_art_in_the_corner`: corner placement, native size with room, scaled to a
  shorter headline band or a narrow card, `None` when too small.
- `library::tests::helpers`: `group`, `group_decimal`, `short_count` cases (3305 → "3.3k",
  6695 → "6.7k", 9950 → "10k", 999,500 → "1m", …).
- Headless snapshots (`SNAPSHOT_RUNS=10000 cargo test -p gui --bins -- --ignored --exact
  app::tests::snapshots`, Nidoking vs Blue): Results shows the art top right at its own size, clear
  of the track; medals centred; "10,000 decided battles", "8,707", "13,156.3 /s", "run 5,598",
  "1,213", step bar "10,000 battles"; the strip "losses 1.3k / wins 8.7k / stalled 0".
- Full `cargo test -p gui`: 60 passed, 1 failed: `theme::tests::split_row_keeps_text_clear_of_the_buttons`,
  which covers only `theme.rs`'s button row, which another session was reworking at the same time
  (uncommitted). None of this fix's code is in that test. `cargo clippy -p gui --bins --tests`: no
  new warnings.

**Notes.** The exported STP graphics now use commas too (they shared `group`). If K and M should be
capitals ("10K", "1M"), it is the two suffixes in `short_count`.
