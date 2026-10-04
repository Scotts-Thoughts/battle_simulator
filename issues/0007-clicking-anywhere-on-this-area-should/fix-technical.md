## Fix 1 · 2026-10-03

**Cause.** Only the small triangle on a card's header toggled it.

**Change.** `crates/gui/src/app.rs`, `strategy_screen`: before the header row is drawn, a click area
covering the whole row is registered (so Clear and the triangle, added later, keep their own clicks)
and toggles the card. The cursor shows a hand over it, and labels in the card aren't text-selectable,
so they don't swallow the click.

**Verified.** In the running app, clicking the middle of Pikachu's header (on its move list) opened
the card. Build, tests and clippy pass.
