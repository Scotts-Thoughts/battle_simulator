## Fix 1 · 2026-10-06

**Cause.** The first line of a new strategy ("# Gloom vs Red") is written once, when the strategy is made, and never touched again; the strategy in the report had been made for another battle ("# Weepinbell vs Abe").

**Change.**
- `crates/gui/src/app.rs`: `header_line` makes the line for the loaded battle; `refresh_header` replaces the first line with it when that line is exactly of that form (`is_battle_header`: `# <name> vs <name>`, up to three words each, name characters only), so a comment of your own is never replaced. Called when a battle finishes loading (marks the strategy unsaved if it changed) and after every card edit. The starter strategy uses `header_line` too.

**Verified.** New test `app::tests::battle_headers_are_told_from_comments`. Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Opening a strategy file doesn't rewrite its first line on the spot (that would mark a freshly opened file unsaved); it updates on the next battle load or card edit. Typing in the text panel never rewrites it.
