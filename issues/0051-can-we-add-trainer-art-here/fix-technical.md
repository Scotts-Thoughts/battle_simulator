## Fix 1 · 2026-11-17

**Cause.** Not a bug: the top bar showed no picture of the trainer. Decision (2026-11-17): use the
unified frontend's split icons, square crops with the face in the middle, for the major trainers
only; other trainers get no picture.

**Change.**
- `crates/gui/assets/trainers/<game>/*.webp`: 135 face crops copied from
  `A:\Programs\stp-unified-frontend\src\renderer\public\images` (`split_images` for Red/Blue/Yellow,
  `gen2/split_images` for Crystal, `gen3/split_images/{Emerald,FireRed and LeafGreen}`,
  `gen4/split_images/{Platinum,HeartGold and SoulSilver}`; gen2's `new`/`old` folders left out). 1.1 MB.
- `crates/gui/build.rs`: lists them as `FACES` (`OUT_DIR/trainer_faces.rs`), as it does the Pokémon.
- New `crates/gui/src/trainer_art.rs`:
  - `face_of`: rivals and champions by class (the player names the rival). Red/Blue/Yellow
    RIVAL1 → Rival 1, RIVAL2 → Rival 3, RIVAL3 → Champion; Crystal class 9 → Rival 1, 42 → Rival 5;
    FireRed class 81 → Rival 1, 89 → Rival 6; Platinum class 63 (`TRAINER_CLASS_RIVAL`) → Rival;
    HeartGold/SoulSilver Rival → Rival 1. Otherwise only trainers `sim::from_replay::Major::of`
    counts as major, matched by name with punctuation and case ignored ("LT.SURGE" → "Lt. Surge",
    "TATE&LIZA" → "Tate and Liza", "MAXIE" → "Maxie 1", "Cyrus" → "Galactic Boss Cyrus", gen 1
    "LT.SURGE" → "Surge"); a champion with no name match (FireRed's rival) → Champion.
  - `bubble`: the picture as a textured disc (a fan mesh whose UVs follow the circle, so the crop's
    centre, the face, is the bubble's centre), nearest-neighbour scaling, on `RAISED` with a 1.5 px
    `BORDER2` ring. A trainer without a picture takes no room.
- `crates/gui/src/app.rs`, top bar: a 46 px bubble between the VS plate and the trainer's name.
- Class names checked against the ROMs (a throwaway test dumped every game's classes).

**Verified.** Tests `trainer_art::tests::{major_trainers_get_their_face, other_trainers_get_none,
every_face_decodes}`; `cargo test -p gui` (55 passed), no new clippy warnings. Rendered six bubbles
(Roxanne, Red, Cyrus, the gen 1 rival, Silver, the FireRed champion) offscreen with
`export::save_png`: faces centred, crisp, ring even. Not looked at in the running app.

**Notes.** The rival pictures differ by battle (outfit, sprite era); one per rival class is used,
not the exact battle's. Emerald's "Rival 1-3" go unused (May, Brendan and Wally match by name).
Platinum's Lucas/Dawn and other majors without a crop get no picture.
