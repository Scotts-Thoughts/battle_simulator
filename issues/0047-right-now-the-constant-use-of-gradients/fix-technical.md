## Fix 1 · 2026-11-17

**Cause.** Every card (`theme::card_shapes`) was a vertical gradient with a glow of the run colour
from the top-left, plus a bright run-colour wedge along the cut corner and a run-colour strip
along the whole top edge. With a dozen cards on a screen (3 Strategy has one per enemy and
section) those wedges and strips read as bright outlines everywhere. The top bar reused the
card's gradient fill, and primary buttons, progress bars, tiles and the open step had gradients
too.

**Change.** `crates/gui/src/theme.rs`:
- New `CARD` colour; `card_shapes` is a flat `CARD` fill, a fainter edge (white alpha 14 → 8)
  and a thinner wedge of the run colour at 70 % (width `big*0.25` → `big*0.16`); the top strip
  and the glow are gone. A cut of 0 (the top bar) gets no wedge.
- `tile_shapes`, primary buttons (`Btn`), `progress` and the open step: flat fills.
- Ghost buttons: quieter edge (alpha 16 → 12, hover accent 0.8 → 0.5). Finished steps tinted
  0.14 with the run colour instead of 0.22.
- Removed the now unused `vertical` and `mix_alpha` helpers.
- `crates/gui/src/app.rs`, top bar comment updated (it draws the first card shape, now flat).

**Verified.** `cargo build -p gui`, `cargo test -p gui` (51 passed), `cargo clippy -p gui` with
no new warnings. Not looked at in the running app.

**Notes.** The exported STP graphics (`graphics.rs`) keep their broadcast look; only the app's
own screens changed. If the cards now look too plain, the wedge's alpha in `card_shapes` is the
knob to turn back up.
