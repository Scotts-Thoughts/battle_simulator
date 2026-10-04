## Fix 1 · 2026-10-03

**Cause.** Feature request: there was no way to line up several tests and run them unattended.

**Change.**
- New `crates/gui/src/library.rs`: `TestSpec` (save state path, strategy *text* and file, run
  settings, game files, opener), the queue (`queue.json`), saved tests (`tests/*.json`) and results
  (`results/<time>-<name>/result.json` + `records.json`), all under `%APPDATA%\battlesim`.
- `crates/gui/src/app.rs`:
  - **+ Queue** in the top bar and on **3 Run** snapshots `current_spec()`; editing or "New test"
    afterwards doesn't touch the queued copy.
  - Queue screen (rail): Run the queue / Stop, reorder, remove, Again, Open (load into Build), Results
    (show that item's battles), Clear finished. Survives restarts (a "running" item goes back to
    waiting).
  - `pump_queue` / `poll_queue` / `run_queued`: each item loads its own game and save state on a
    background thread, validates its strategy, runs with its own settings, and saves the result; it
    never uses the editor's state. Run is disabled while the queue runs, and the queue waits for a
    manual run to finish. Progress shows in the status strip.
- Every finished run (manual or queued) is saved under Results; see #6 for the Results screen.

**Verified.** `cargo build -p gui`, `cargo test -p gui` (library helpers, old-queue-file loading),
clippy clean. Not exercised in the running app: I stopped driving the UI at the user's request
before getting to the queue, so a real queue run (load → run → saved result → open) is untested.

**Notes.** Results include every battle's log as JSON, so a 20 000-battle result can be tens of MB.
