# Updates and releases

How a release is made, how the app updates itself, and how rollback works. The same rules as the
unified frontend's updater (`A:\Programs\stp-unified-frontend\docs\updates.md`), on a simpler
install: everything the app needs is inside `battlesim-gui.exe` (symbols, sprites, fonts, boot
ROMs), and your tests, results and settings live in `%APPDATA%\battlesim`, so an update replaces
one file. The code: `.github/workflows/release.yml`, `tools/release/`, `crates/gui/src/updater.rs`,
`crates/gui/src/updates_screen.rs`.

## Making a release

1. If Super Shuckie or the XP router has moved since the last release, push them, then run
   `tools\release\pin-deps.ps1`. It writes the commits checked out in `A:\Programs\supershuckie`
   and `A:\pkmn_yellow_xp_router` into `tools/release/deps.txt`, and warns about uncommitted
   changes (a release builds without them) and unpushed commits (a release can't fetch them).
2. Push a commit to `main` whose **summary line** contains `vX.Y.Z` (e.g. `v0.3.0 faster native
   runs`). Only the *last* commit of the push counts, the `v` is required, and a version already
   released is skipped with a warning. Pushes to other branches never release.

The workflow then, on GitHub's Windows machine (`tools/release/ci-build.ps1`):

1. clones Super Shuckie and the XP router at the commits in `deps.txt` and makes their folder the
   `A:` drive (`subst`), since the workspace uses them by path from `A:`;
2. installs MSYS2's UCRT64 gcc, cmake, ninja and **Rust** (the app is built for
   `x86_64-pc-windows-gnu` by MSYS2's Rust and gcc, as on this PC with `C:\msys64\ucrt64\bin` first
   on `PATH`);
3. builds mGBA (`LIBMGBA_ONLY`) and melonDS (Super Shuckie's `scripts/build-melonds.ps1`: its
   patches, LTO, no PGO), as Super Shuckie's own release does;
4. writes the version into `Cargo.toml` (not committed back) and runs `cargo build --release -p
   gui` with `BATTLESIM_RELEASE_BUILD=1`, which turns the updater on;
5. checks the exe imports only Windows' own DLLs, then packages it;
6. creates the GitHub release `vX.Y.Z` as a **draft**, uploads everything, then publishes it. The
   commit message (without Co-Authored-By lines) is the release notes. A half-uploaded release is
   never visible to the app.

Each release has `manifest.json` and `battlesim-X.Y.Z-win.zip` (`battlesim-gui.exe` and the GPL's
text; about 40 MB, the full download for new users and what the updater downloads).

The workflow itself can only be tested by pushing a `vX.Y.Z` commit to `main`. The packaging can
be tried here on an exe that's already built:

```powershell
.\tools\release\ci-build.ps1 -Version 0.2.0 -Exe C:\Users\scott\.cargo-targets\battlesim\release\battlesim-gui.exe
```

which writes `dist-release\` (ignored by git). That zip is not a release: a build made here never
updates itself.

## The manifest

```json
{ "format": 1, "version": "0.3.0",
  "zip": "battlesim-0.3.0-win.zip", "zip_size": 40752617, "zip_sha256": "…",
  "exe": "battlesim-gui.exe", "exe_size": 143450212, "exe_sha256": "…" }
```

The updater downloads the zip, checks its size and SHA-256, unpacks the exe and checks it too.
A manifest with a higher `format` tells the user to download that version by hand.

## The updater (crates/gui/src/updater.rs)

On only in a copy the release workflow built, on Windows, and not when `BATTLESIM_UPDATES=off`;
the watch window (`battlesim view`) never updates. Otherwise the Updates screen says why it's
off. A copy built on this PC with `cargo build` doesn't update itself, so the build you run from
the target folder is never replaced behind your back.

- **Start-up.** 5 s after launch it lists the releases (GitHub's API, no login, 60 checks an hour
  per address; `BATTLESIM_UPDATE_FEED` points it at any server answering with the same JSON). If
  the newest is newer and the user hasn't asked to be left alone about it, it asks: Update now /
  Remind me tomorrow / Skip this version / Never ask me.
- **The user's choices** (`%APPDATA%\battlesim\updates.json`; the user decides which version they
  run, and the app never nags). "Never ask me" (or the box on the Updates screen): no start-up
  check at all, not even a request to GitHub. "Skip this version": no question about it or older;
  a newer one is asked about. "Remind me tomorrow", also what closing the question does: no
  question before the next local midnight. The Updates screen shows and undoes all three, and
  always checks and installs whatever the user picks. The rail's Updates item is marked (•) only
  for a version the user wants to hear about, or a download ready to install.
- **Download** into `updates\staging\<version>\` next to the exe: the zip, checked, then the exe
  out of it, checked. A whole download already there is used without downloading again. Stop
  stops it.
- **Install.** "Restart now" (or Restart and install on the Updates screen) swaps in-process:
  Windows lets a running exe be *renamed*, not overwritten, so the running exe moves to
  `updates\previous\battlesim-gui.exe`, the new one takes its name, and the app starts it and
  closes. If the new one can't take its place, the move is undone. A run or the queue in progress
  stops with the restart; the question says so. The new copy shows "Updated to version X".
- **Starting the new copy.** It is started outside any job object the old one runs in
  (`CREATE_BREAKAWAY_FROM_JOB`, then WMI's `Win32_Process.Create`, then a plain start): a terminal
  or launcher may kill everything in its job when the old copy closes. This is the frontend's trap
  (its docs, "Starting the helper"), met the same way.
- **Rollback.** `updates\previous\` holds the one version replaced last, with its version in
  `version.txt`. Rolling back swaps it with the running one, so rolling forward is the same swap;
  nothing is downloaded. `updates\Roll back to previous version.cmd` does the same swap without
  the app, for when a new version won't start; every launch and every swap rewrites it with the
  two versions in it.
- **Any version from GitHub.** The Updates screen lists every release with a `manifest.json`,
  newer or older, and installs any of them the same way.

Never touched: `%APPDATA%\battlesim` (tests, results, prefs, issues), the ROM folders, anything
but the exe and `updates\`.

## Limits

- Windows only. Running with `cargo run` or a build made here never updates.
- Copies from before the updater (0.2.0 and older) have none. Their users download one release by
  hand; it updates itself after that.
- The folder the exe is in must be writable. A copy under Program Files fails at the download step
  with a clear message.
- Only one previous version is kept.

## Testing

- `cargo test -p gui -- updater updates_screen`: versions, the release list, manifests, the
  user's choices, swaps and rollbacks on a fake install, the whole check → download → checksum →
  unpack → swap against a local stand-in for GitHub (and a damaged download refused), and the
  screen and every question drawn for a frame.
- `BATTLESIM_RELEASE_DIR=dist-release cargo test -p gui -- --ignored made_by`: a release folder
  made by `ci-build.ps1` downloads, checks and unpacks.
- Not covered by tests: the restart itself (starting the new exe and closing), and the workflow
  (only a pushed `vX.Y.Z` commit runs it).
