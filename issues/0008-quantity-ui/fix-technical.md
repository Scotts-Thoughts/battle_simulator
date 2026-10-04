## Fix 1 · 2026-10-03

**Cause.** Small numbers were drag fields, and stat stages were a number field.

**Change.**
- `crates/gui/src/theme.rs`: `stepper` (− value +, value typeable, buttons disabled at the limits)
  and `stage_toggle` (a segmented row of stages).
- `crates/gui/src/form.rs`:
  - "N times" uses a stepper (x1–x64).
  - "until stat stage" uses one-click +1…+6.
  - Conditions: stat-stage comparisons are a −6…+6 toggle; HP % (with a % suffix), "turns against
    this mon" and "PP left of" use steppers.
  - Step rows now wrap when the card is narrow.
- `crates/gui/src/app.rs`: Threads in run settings uses a stepper. The battle count stays a preset
  row with N (see #5); the seed stays a plain field (large numbers).

**Verified.** In the running app: + on "N times" went x2→x3, and clicking +5 on the stage row changed
"Curse to atk +2" to "+5", both reflected in the text. Build, tests and clippy pass.
