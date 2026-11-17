## Fix 1 · 2026-11-17

**Cause.** Same as #47: cards were a gradient with a glow of the run colour from the top-left and a
run-colour strip along the top. The report's screenshot shows the build from before #47's fix
(the cards still have the glow, the variants are still chips), so it reports what #47 changed.

**Change.** None beyond #47's: flat card fill (`theme::CARD`), fainter edges, a thinner and
dimmer run-colour wedge, flat top bar, buttons, progress bars and steps (`crates/gui/src/theme.rs`).
#49's change also takes the black strip from behind the toggles, so they stand out more.

**Verified.** `cargo test -p gui` (52 passed). Not looked at in the running app; rebuild the app
before checking, as the build reported from does not have these changes.
