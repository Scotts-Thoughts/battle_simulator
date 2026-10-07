## Fix 1 · 2026-10-06

**Cause.** Feature request: the strategy cards showed names only.

**Change.**
- New `crates/gui/src/sprites.rs`: the Pokémon HOME pictures Solodex uses (its `sprites/home/<dex>.webp`, 128 px WebP), national dex 1–493, copied to `crates/gui/assets/sprites/` (2.7 MB) and embedded by `crates/gui/build.rs` (generates the `(dex, bytes)` table). Species names from any game map to dex numbers through a normalized name list (NIDORAN♀ → nidoranf, MR.MIME → mrmime, FARFETCH'D → farfetchd). Pictures are decoded on first use and cached as textures; `sprites::show` leaves the square empty when there is no picture.
- `crates/gui/Cargo.toml`: `image` gets the `webp` feature.
- `crates/gui/src/app.rs`: every enemy card on 2 Strategy (and the empty ones) shows a 36 px picture before the name.

**Verified.** New tests `sprites::tests::names_from_every_game_find_their_picture` (GLOOM, NIDORAN♀/♂, MR.MIME, FARFETCH'D, HO-OH, Porygon-Z, Arceus; 493 pictures) and `pictures_decode`. Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Forms (Unown letters, Deoxys forms, Wormadam cloaks) show the base picture. Same pictures are used for #23.
