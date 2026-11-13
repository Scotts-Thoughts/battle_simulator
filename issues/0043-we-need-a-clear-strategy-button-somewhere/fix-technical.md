## Fix 1 · 2026-11-12

**Cause.** Loading another battle put the old strategy aside for a fresh one only when the *trainer* changed and none of its Pokémon were in the new party (issue 29). Here the trainer was the same (Steven, from the Treecko run, then from the Torchic run) but your Pokémon changed, so the Treecko strategy stayed, full of "your Pokémon does not know ATTRACT / GIGA DRAIN". There was also no button to start over by hand.

**Change.**
- `crates/gui/src/app.rs`:
  - `finish_load`: also when your species changed and the strategy uses moves of yours the new Pokémon doesn't know (`strategy_fits_my_moves`: the strategy fails `sim::load_strategy` with "your Pokémon does not know"), unless the battle brought its own variants;
  - `start_fresh(why)`: shared by both cases and the button. It puts the strategy aside (`PutAside`, now with a `why` for the banner) and starts the starter strategy (each enemy: `best`);
  - a **Clear** button on 3 Strategy's toolbar (before Collapse all / Expand all), which does the same by hand ("Cleared"). The existing "Bring it back" banner undoes it.

**Verified.** New test `cargo test -p gui another_pokemon_starts_a_fresh_strategy` on real Red battles against the same trainer (43:1): a Nidoking strategy (Earthquake) is kept for a Rhydon that knows Earthquake, put aside for a Pidgeot that doesn't (the fresh one validates), and brought back. Clear on Nidoking starts afresh and is brought back too. Without the change, the Pidgeot step fails because the trainer is the same. The button was not clicked in the running app.

**Notes.** Matching "your Pokémon does not know" in the validation message is a little fragile: if that wording changes in `strategy::validate`, this check stops putting strategies aside (it fails safe, keeping the strategy).
