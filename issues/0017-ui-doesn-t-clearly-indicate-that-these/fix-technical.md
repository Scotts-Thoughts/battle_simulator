## Fix 1 · 2026-10-06

**Cause.** The steps along the top were text buttons joined by "›" marks, which read as breadcrumbs rather than tabs.

**Change.**
- `crates/gui/src/theme.rs`: new `tab` widget: a box with rounded top corners standing on the strip's bottom edge; the open one has the page's colour, a border and an accent line along its top and runs into the page, the others are boxed in a darker fill and lighten on hover.
- `crates/gui/src/app.rs`, `steps_bar`: the steps are drawn as tabs (the "›" marks are gone), the strip has a line along its bottom broken under the open tab, and the panel's own separator is off.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
