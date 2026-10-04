## Fix 1 · 2026-10-03

**Cause.** The top bar drew a brand mark before the title, and the Battle step's move chips were sized
to their text, so they had different widths.

**Change.**
- `crates/gui/src/app.rs`, `top_bar`: brand mark removed; the title stays.
- `crates/gui/src/app.rs`, `setup_screen`: the four moves are painted as equal chips, each a quarter
  of the card's width, with the name on the left and "N PP" on the right.

**Verified.** Build, tests and clippy pass. In the running app the icon is gone. The new chips were
not seen in the app (I stopped driving it before reaching that screen).
