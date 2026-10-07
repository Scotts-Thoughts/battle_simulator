## Fix 1 · 2026-10-06

**Cause.** The feature exists (interrupts: "use a move when a condition holds", with stat stages, weather, HP %, status, …), but the reporter couldn't tell: the row read "when … use [move]" with the condition on a separate line starting "if", and the section was called "Interrupts". Asked, the reporter chose rewording the rows.

**Change.**
- `crates/gui/src/form.rs`: each row now reads in one line, **when *condition* → use *move***, with further parts of the condition under it (`condition_ui` takes the lead word and a per-row tail; the move picker is the tail of the first row). The section is captioned **When … use** ("checked every turn before the steps; the first that holds is used, and the steps wait"); the button is **+ when … use**; card headers say "when … use ×N". The "until condition" rows of a step start with **until · until not**.
- The strategy text is unchanged (`when <condition>: Move`).

**Verified.** Build, tests (`form` tests unchanged and passing), clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
