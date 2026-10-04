## Fix 1 · 2026-10-03

**Cause.** Feature request: make building a test a visible sequence, and add places for settings,
saved tests, past results and the queue.

**Change.** `crates/gui/src/app.rs`:
- `Screen` is now Battle / Strategy / Run (the steps) plus Tests / Results / Queue / Issues /
  Settings.
- `steps_bar`: tabs "1 Battle · 2 Strategy · 3 Run" with each step's status (battle loaded, strategy
  valid, last win rate), a test-name field, **Save test** and **New test** (asks before dropping
  unsaved strategy edits). Ctrl+1/2/3 go to the steps; Ctrl+4 stays Issues.
- Rail: Build (back to the last step), Tests, Results, Queue (shows how many are waiting), Issues;
  Settings and Report at the bottom.
- **3 Run** (`run_card` + the old results screen): run settings, Run and + Queue above the results.
- **Settings** (`settings_screen`): run defaults, show the strategy's text, game files (moved from the
  Battle step's "Advanced"), and where things are kept with an Open folder button.
- **Tests** (`tests_screen`): saved tests with Open / + Queue / Delete.
- **Results** (`past_results_screen`): every finished run, newest first, with Open (reloads the save
  state, strategy and settings and shows the battles on 3 Run; `open_result` / `show_past`),
  Folder and Delete. Manual runs are saved by `poll_job` on a background thread.
- Storage in `crates/gui/src/library.rs` (see #3); `prefs.rs` gains `dir()` and `show_text`.

**Verified.** Build, tests and clippy pass. In the running app: the tabs, rail and the Strategy step
render as intended. Tests, Results, Queue, Settings and 3 Run were not opened in the app (I stopped
driving it), so treat their behaviour as unverified.

**Notes.** I placed Settings at the bottom of the rail and added a "Build" item to return to the
steps, which the request didn't list. The old "Advanced" box on Setup is now in Settings.
