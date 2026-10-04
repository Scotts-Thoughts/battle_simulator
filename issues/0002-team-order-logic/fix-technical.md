## Fix 1 · 2026-10-03

**Cause.** Cards and the Battle step listed the enemy party in RAM slot order. That is the send-in
order in Gen 1, but Crystal and Gen 3 choose the next Pokémon by type matchups against the player, so
the slot order could be wrong there.

**Change.**
- New `crates/sim/src/order.rs`: the games' rules for a player Pokémon that stays in.
  - Crystal (`FindMonInOTPartyToSwitchIntoBattle`): slot 0, then mons with a super-effective move
    that the player's types don't hit super-effectively, then neutral ones, each in party order;
    mons only weak to the player come last, picked at random, so they're listed in party order and
    marked uncertain. Effectiveness is folded `v = v*t/10` from 10 per chart entry.
  - Gen 3 (`GetMostSuitableMonToSwitchInto`): slot 0, then mons with a super-effective damaging
    move (TypeCalc flag rules, Levitate vs Ground, Struggle/0-power excluded) and non-zero u8
    `typeDmg`, by `typeDmg` desc then slot; the rest depend on the battle (damage estimate) and are
    listed in party order, marked uncertain.
  - Gen 1 (`EnemySendOut`): party order.
- `crates/sim/src/backend.rs`: `BattleInfo.foe_order` and `foe_order_fixed`, filled in
  `gen1.rs`, `gen2.rs`, `gen3.rs` `battle_info`.
- `crates/gui/src/app.rs`: Strategy cards, the Battle step's enemy grid and the starter strategy use
  `foe_order` (labels keep the party slot `#n`); the grid says "in the order they come out" and names
  any group whose order the battle decides.
- `crates/cli/src/main.rs`, `inspect`: prints "Send-in order: …".

**Verified.** `cargo test -p sim --lib order` (Crystal grouping, Gen 3 sorting, u8 folding, TypeCalc
flags). `battlesim inspect` on the nidorina-red, nidorino-red and jigglypuff-red fixtures gives
#1–#6 in party order, which the Crystal rule predicts for those players (only Espeon has a
super-effective move on Poison, and it's already 2nd). 40 simulated nidorina-red battles all sent in
#1, #2 (and #3 when reached) in that order. The rules come from the pokecrystal / pokeemerald /
pokefirered sources (checked by a research pass). Not checked: a Crystal or Gen 3 battle where the
order differs from party order; the new Battle-step note was not seen in the running app.

**Notes.** AI switching mid-battle (most Crystal and Gen 3 classes) and Roar/Whirlwind can still
bring a Pokémon in out of turn; the hover text on the Battle step says so. A later improvement could
show the most common observed order from the last run's logs.
