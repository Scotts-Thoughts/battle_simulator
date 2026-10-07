## Fix 1 · 2026-10-06

**Cause.** Loading a save state kept the strategy text as it was, so a strategy for another trainer stayed in place with every section marked "not in this battle".

**Change.**
- `crates/gui/src/app.rs`, `finish_load`: when a save state loads with a different trainer (class and id) than the battle before, and the strategy has species sections but none of them names a Pokémon in the new party (`fits_party`), the strategy is put aside (`PutAside`: text, file, unsaved flag) and a fresh one is made for the new battle (as *New from this battle*). The status line says so, and 2 Strategy shows a banner with **Bring it back** and **Dismiss**. Strategies with only `default:`/`#n:` sections, or with any Pokémon in common, are kept. Opening a strategy or *New test* clears the put-aside copy.

**Verified.** New test `app::tests::strategies_fit_their_trainer` (a Red strategy against Abe's Spearow, default-only and slot-only strategies, text that doesn't read, one Pokémon in common). Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.

**Notes.** Only when a battle was already loaded in this session: on launch, the remembered strategy and state are left as they are.
