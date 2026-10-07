## Fix 1 · 2026-10-06

**What was reported.** Gloom uses Curse on the turn it wakes from Rest, instead of Sludge Bomb.

**Finding 1: Curse on waking follows the strategy.** I replayed the report's state, strategy and
Configure edits (Gloom L88, Sludge Bomb / Protect / Curse / Rest, Leftovers) and read each turn's
stages. In Gen 2 the move chosen while asleep is used on the turn the Pokémon wakes. Every Curse
used on waking came from a step that was still in progress:
- vs Pikachu, `Curse to atk +6` with attack at +0 to +4. Rest does not end the step, and Charm
  keeps knocking attack back down.
- vs Venusaur, `Curse until foe.pp(Sunny Day) == 0 and weather == none`, the stall step.

Gloom moves on to Sludge Bomb only once attack is at +6. This is working as written, and the
question is left for the reporter (see the user note).

**Finding 2: a real bug that cost wins (the losses "to residual damage vs Pikachu").** In the
reported run, 10 of 20 losses were "residual damage vs PIKACHU", and the turn logs showed
phantom 240-damage hits (`242 → 2`, `240 → 0`). A per-frame HP trace showed the cause. Gloom's
max HP is 267, so HP needs two bytes. When Leftovers heals across 256 (240 + 16 = 256), the game
writes the low byte (0x00) and then the high byte (0x01), and a frame ended between the two
writes. For exactly one frame HP read as 0 (or as 2 for 242 → 258). The driver then logged a
240-damage hit and, when the reading was 0, ended the run as a loss.

**Change.**
- `crates/sim/src/driver.rs`, `Driver::run`: the per-frame HP tuple (my HP, enemy slot, enemy
  HP, enemies left) is only taken as true once it reads the same on two frames in a row
  (`raw_hp` / `steady_hp`). The damage watch, the faint and win checks, and the `lose when`
  checks (now run only on steady frames) all use the steady values. The game's own
  battle-ended flag is used as before. This covers both sides and every Game Boy game with HP
  over 255. A real faint or win is recognised one frame later than before.

**Verified.** The same 8 battles (seed 1, authentic RNG, 4 threads), before and after:
- Before: 6 wins and 2 losses. Runs 2 and 6 were lost to a 1-frame HP reading of 0 against
  Pikachu.
- After: 8 wins. Runs 2 and 6 now play on and win. The other six runs keep exactly the same turn
  counts, and no phantom ≥200 "residual" hits remain in any log.
- To apply the Configure edits in the CLI I used a temporary environment-variable hook, now
  removed.
- `cargo build`/`clippy` for `sim` are clean. `cargo test -p sim`: see the summary.
- There is no automated test for this. It needs the Crystal ROM and a state that heals across
  256 on a frame boundary.

**Notes.** Earlier win rates for Pokémon with more than 255 HP holding Leftovers (or healing in
other ways) were too low. Issue #35's run had 9 such "residual damage vs Pikachu" losses as well.
