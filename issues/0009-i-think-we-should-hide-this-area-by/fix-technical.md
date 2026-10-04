## Fix 1 · 2026-10-03

**Cause.** The text editor always took the left half of the Strategy screen. Checking whether the
cards fully represent the text found one gap: a section's `fallback:` move could only be set in the
text.

**Change.**
- `crates/gui/src/app.rs`, `strategy_screen`:
  - File name, saved state, validity, problems, Open / Save / Save as and Expand / Collapse all moved
    into a full-width header.
  - The text editor is a side panel shown only with **Show text** (remembered as `show_text` in
    prefs; also in Settings).
  - Clicking a problem with a line number opens the text at that line.
  - With a syntax error the cards explain it and offer Show text.
- `crates/gui/src/form.rs`, `section_ui`: a Fallback row ("next usable step" or one of my moves).
- Remaining differences: the cards rewrite the text in a standard layout, so comments other than
  those at the top, and the original formatting, are not kept after a card edit. That was already
  so; nothing new is lost. Conditions too nested for the row editor show as an editable text field.

**Verified.** In the running app the Strategy step opens with the text hidden, and Show text brings
it back beside the cards with the same strategy. Build, tests and clippy pass.
