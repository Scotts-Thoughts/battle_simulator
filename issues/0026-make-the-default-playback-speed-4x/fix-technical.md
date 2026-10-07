## Fix 1 · 2026-10-06

**Cause.** The viewer started at 1x.

**Change.**
- `crates/gui/src/viewer.rs`, `Viewer::start`: the speed starts at 4x.

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
