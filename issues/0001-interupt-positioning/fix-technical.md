## Fix 1 · 2026-10-03

**Cause.** The card drew Interrupts above Steps, and the text format required `when` lines before the
steps (the parser rejected them after), so both put the exceptions ahead of the plan.

**Change.**
- `crates/gui/src/form.rs`, `section_ui`: Steps (with "add step") first, then Interrupts, then a new
  Fallback row. Interrupts caption now says they are checked every turn before the steps.
- `crates/strategy/src/parse.rs`, `parse_body`: dropped the "interrupts go before the section's steps"
  error, so `when` lines may follow the steps (old files with them first still parse the same).
- `crates/strategy/src/print.rs`, `Display for Section`: prints steps, then `when` lines, then `fallback:`.
- `README.md` and the parser's doc comment: example and wording updated.

**Verified.** New test `cargo test -p strategy interrupts_after_the_steps` (same tree either order;
printed with steps first); the existing round-trip tests pass. Seen in the running app: the Blastoise
card shows Steps, then Interrupts, then Fallback.

**Notes.** Semantics are unchanged; interrupts are still evaluated before the step each turn. Only
the position in the card and in the saved text moved.
