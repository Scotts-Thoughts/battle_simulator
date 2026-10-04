## Fix 1 · 2026-10-03

**Cause.** The presets were 100 / 1 000 / 5 000 / until ±1 pt; a custom count was only possible
through the gear menu.

**Change.** `crates/gui/src/app.rs`, new `run_settings_ui` (shared by the top-bar menu, **3 Run** and
Settings): presets 50 / 100 / 1 000 / 5 000 / until ±1 pt / **N**. N shows a number field (typed or
dragged, 1–10 000 000) and focuses it; `custom_runs` remembers that N was chosen even when the typed
number matches a preset. With the navigation change (#6) the presets moved from the top bar into
**3 Run** and the top bar's run-settings menu ("⚙ 5 000 battles · authentic").

**Verified.** Build, tests and clippy pass. Not clicked through in the running app.
