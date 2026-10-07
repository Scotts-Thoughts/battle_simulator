## Fix 1 · 2026-10-06

**Cause.** A new "status is" condition always started as *my status is par*, whatever move the interrupt used, and there was no way to say "any status" (needed for Rest).

**Change.**
- `crates/strategy/src/ast.rs`: new `StatusKind::Any` (written `any`, also read as `statused`), meaning any of par/slp/psn/brn/frz; `StatusKind::matches`.
- `crates/strategy/src/exec.rs`: `StatusIs` uses `matches`, so `my.status == any` holds for any non-volatile status. `parse.rs`: the error message lists `any`. README updated.
- `crates/gui/src/form.rs`: `MoveKind::Heals` (Rest, Recover, Softboiled, Milk Drink, Moonlight, Morning Sun, Synthesis, Slack Off, Roost, Heal Order, Wish, Refresh, Heal Bell, Aromatherapy); `FormCtx::status_default` gives *enemy's status is none* for moves that inflict par/slp/psn/brn, *my status is any* for healing moves, otherwise the old default. `default_leaf`/`leaf_ui`/`condition_ui` take the interrupt's move. The status dropdown offers **any**. Changing an interrupt's move re-defaults a single "status is" condition that is still at the old move's default (edited ones are left alone).

**Verified.** New tests: `form::tests::status_conditions_start_from_the_move` (Thunder Wave → `foe.status == none`, Rest → `my.status == any`, prints and reparses) and `strategy parse::tests::any_status` (parse, print, `!=`, and `matches` for all five statuses and none). `cargo test -p strategy -p gui`, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Moves that confuse, seed, trap and so on keep the old default; the report asked about status-inducing moves. HP-only healers (Recover etc.) also default to *my status is any*, as the report asked for "a healing move"; easy to narrow to Rest-like moves if that's wrong.
