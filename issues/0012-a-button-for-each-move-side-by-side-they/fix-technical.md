## Fix 1 · 2026-10-06

**Cause.** Moves could only be added from an "add step:" row inside an open card, and an enemy without a section only offered *+ (first attack)* and *+ custom*.

**Change.**
- `crates/gui/src/form.rs`: new `pub fn add_step` (append a step, settle the previous last step's repeat), used by the cards; the "add step:" row inside the card body is gone.
- `crates/gui/src/app.rs`, `strategy_screen`: every card's header row has a **+ Move** button per move of mine, side by side to the left of Clear, shown whether the card is open or closed. Clicking one adds that step and opens the card. A card with no section yet shows the same buttons (replacing *+ attack* / *+ custom*); clicking one creates the section with that step.

**Verified.** New test `form::tests::add_step_settles_the_step_before`. Build, tests and clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** With the text panel open the header is narrower; the step summary is the part that truncates.
