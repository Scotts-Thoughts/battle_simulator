## Fix 1 · 2026-11-12

**Cause.** The variant bar's menu button was labelled `⋯` (U+22EF), which none of egui's default fonts contain, so it drew as an empty box. Three more characters had the same problem: `✕` on the replay card's close button (the box beside "Open folder" on 2 Configure), the route card's close button and the report window's remove button; `→` before "use" and "count as lost" on every "when … use" / "count as lost when" row (the box before "use" in issue 37's screenshot) and in two hints; and `✓` in the reset-times list.

**Change.**
- `crates/gui/src/app/variant_ui.rs`: the menu button is `…`.
- `crates/gui/src/replays.rs`, `crates/gui/src/app/route_ui.rs`, `crates/gui/src/report.rs`: close/remove buttons are `×`.
- `crates/gui/src/form.rs`: "use" and "then count as lost" without the arrow. The steps summary keeps `→`, which is drawn only in the monospace font, which has it; that line is marked "monospace only".
- `crates/gui/src/app.rs`: `✓` → `✔`; "Replays > Play replay", "Settings > Starting the battle"; `crates/gui/src/replays.rs`: "Settings > ROMs".

**Verified.** New test `cargo test -p gui every_symbol_is_in_the_fonts`: every non-ASCII character outside comments in `crates/gui/src` must be in the proportional font (or the monospace one, on a line marked "monospace only"). It failed before with `→ ⋯ ✓ ✕` and passes now, so any new missing symbol fails the tests. Not checked in the running app.
