---
name: issues
description: Work through the bug reports filed from inside the Battle Simulator app (F12 / the Report button). Lists the open issues in issues/, then for each one reads the report, annotated screenshot and attachments, fixes the bug in the code, writes a technical fix note and a plain-language note for the user, and moves it from Open to Fix applied. Use when the user runs /issues, or says "work through the issues", "fix the reported bugs", "what issues are open", or names an issue number ("look at issue 7").
---

# Issues

People report bugs from inside the app: they press **F12** (or **Report** on the left rail), the
window is captured, they mark the problem on it with the mouse, then give it a title, a
description and any files. Each report is a folder under `issues/` at the top of this
repository. It is committed with the code (do **not** gitignore it) so issues travel between
computers.

Your job: take every **Open** issue, fix it, document the fix twice (once technically, once
in plain words), and move it to **Fix applied**. A person then checks the fix in the app's
Issues screen and presses **Resolved**, or **Still broken** to send it back to Open. You never
mark anything Resolved.

```
Open ──(you: fixed + documented)──▶ Fix applied ──(person: Resolved)──▶ Resolved
  ▲                                     │                                  │
  └──────────(person: Still broken)─────┘◀──────────(person: Reopen)───────┘
```

## Where things are

```
issues/0007-results-table-sorts-wrong/
    issue.json          the report: title, description, status, history, context
    screenshot.png      the app window when it was reported, with the reporter's markings
    attachments/        files dropped onto the report (photos, logs, strategies, …)
    fix-technical.md    written by you
    fix-user.md         written by you
```

`issue.json`:

```json
{
  "id": 7,
  "title": "Results table sorts wrong",
  "description": "What the reporter wrote.",
  "status": "open",                       // "open" | "fix-applied" | "resolved"
  "created": "2026-10-03T14:18:48Z",      // UTC, always this format
  "updated": "2026-10-03T14:18:48Z",
  "screenshot": "screenshot.png",         // relative to the folder; may be absent
  "attachments": ["attachments/strategy.strat"],
  "context": { "screen": "Results", "save_state": "…", "battle": "…", "run_settings": "…" },
  "history": [
    { "at": "2026-10-03T14:18:48Z", "by": "user", "status": "open", "note": "Reported" }
  ]
}
```

`context` is what the app was doing when the report was filed (screen, save state, game,
strategy file and whether it had unsaved edits, strategy problems, run settings, a run in
progress, the last run, the replay viewer, the status message). Use it to reproduce the bug.
The app writes the file with these keys only, but keeps any other keys it finds.

## Workflow

### 1. List

Read every `issues/*/issue.json`. Take the ones with `"status": "open"`, oldest first (lowest
id first). If the user named issues ("issue 7", "#3 and #5"), take only those, whatever their
status. Show a short table (number, title, reported, times reopened) before starting, then go
straight on; don't wait for approval unless something in the list looks risky (a big redesign,
deleting user data, an issue that is really a feature request with several possible
directions; ask about those).

If there are none, say so, list any **Fix applied** issues still waiting for the person to
check, and stop.

### 2. Understand each issue

For each issue, in order:

1. Read `issue.json` in full: title, description, context and the **whole history**. A history
   entry by `user` that moves the status back to `open` means a previous fix did not work or the
   bug came back. Its `note` says what is still wrong. In that case read the existing
   `fix-technical.md` first: the earlier fix was incomplete or wrong, so don't repeat it.
2. Look at `screenshot.png` with the Read tool. The red, amber or blue strokes are the
   reporter's markings; they circle or point at the problem. Read the text in the screenshot,
   because it usually names the screen, the files and the values involved.
3. Read every attachment (images with Read; text files: logs, `.strat` strategies, run
   summaries). `attachments/<name>.strat` is the strategy that was in the editor, including
   unsaved edits; `last-run-summary.txt` is the last run's results.
4. Find the code responsible. The app is `crates/gui` (egui); the simulator is in
   `crates/sim`, the strategy language in `crates/strategy`, the games in `crates/crystal`,
   `crates/gen1`, `crates/gen3`, the emulator in `crates/emu`. Read `README.md`/`PLAN.md` if you
   need the bigger picture.

If the report is too vague to act on, or it is not a bug (it works as designed, or it is a
feature request needing a decision), **don't change its status**. Append a history entry with
`"by": "claude"`, the current status and a note with your question or finding. Mention it in
the final summary and move on.

### 3. Fix it

- Fix the cause, not the symptom. Keep the change as small as the fix allows and write it the
  way the surrounding code is written.
- Build with MSYS2's gcc first on `PATH` (the C cores need it):
  Bash: `export PATH="/c/msys64/ucrt64/bin:$PATH"`; PowerShell:
  `$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH`. Then `cargo build -p <crate>`, and
  `cargo test -p <crate>` for the crates you touched, plus `cargo clippy -p <crate>` with no new
  warnings.
- Verify the fix for real where you can: a unit test that fails before and passes after, or
  running the app (`cargo run -p gui --bin battlesim-gui`) or the CLI (`battlesim`) the way the
  report describes. Say in the technical note how you verified it, and say plainly if you could
  not.
- Several issues with the same cause: fix it once, and write both issues' notes (each can say
  "same cause as #N").
- Don't commit unless the user asks.

### 4. Write `fix-technical.md`

For a developer. If the file already exists (the issue was reopened), **append** a new section
below the old ones; never delete earlier fixes.

```markdown
## Fix 1 · 2026-10-03

**Cause.** What was actually wrong and why it produced what the reporter saw.

**Change.**
- `crates/gui/src/app.rs`, `App::results_screen`: sort by … instead of …
- …

**Verified.** The test or steps that show it works (`cargo test -p gui sort_by_turns`), and
anything you could not check.

**Notes.** Risks, follow-ups, related places that may have the same problem (optional).
```

Number the sections (`Fix 1`, `Fix 2`, …) so each reopened round is easy to find.

### 5. Write `fix-user.md`

For the person who reported it. It is shown on the Issues screen under "What was fixed".
**No technical language at all**: no file names, code, function or variable names, crate,
thread, parser, struct, enum, regex, commit, refactor, null, index, cache, and nothing about how
the code is laid out. Talk only about what they see and do in the app.

- One or two short paragraphs, or a few bullets.
- What was wrong, as they experienced it ("The results table put the longest battles first
  when you asked for the shortest").
- What is different now, and how to check it ("Open Results, sort by Turns, and the shortest
  battles come first").
- If it was reopened, say what was still wrong last time and what changed this time.

Append a new section for a reopened issue the same way, e.g. `## Second fix · 2026-10-05`.

### 6. Move it to Fix applied

Edit `issue.json` (keep every other field, including ones you don't recognize, and keep it
pretty-printed with two spaces):

- `"status": "fix-applied"`
- `"updated"`: now, as UTC `YYYY-MM-DDTHH:MM:SSZ` (Bash: `date -u +%Y-%m-%dT%H:%M:%SZ`)
- append to `history`:
  `{ "at": "<now>", "by": "claude", "status": "fix-applied", "note": "<one line: what was fixed>" }`

Don't touch the title, description, screenshot or attachments. Never set `resolved`, and never
delete an issue or anything in its folder.

Then go on to the next issue.

### 7. Summarize

When every issue has been handled, give a short table: issue, outcome (Fix applied, needs
info, not a bug, could not reproduce), and the files changed. Remind the user to check each
fix in the app (**Issues**, Ctrl+4, filter "To check"), then press **Resolved**, or
**Still broken** with a note to send it back.
