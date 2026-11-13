## Fix 1 · 2026-11-12

**Cause.** A feature request: the Pokémon editor on 2 Configure changed max HP (the HP stat) but not current HP, so a battle always started at the save state's HP, and Overgrow, Blaze, Torrent and Swarm (a third or less) couldn't be tested from full-HP states.

**Change.**
- `crates/sim/src/edit.rs`:
  - `MonConfig::hp: Option<u16>`: HP now (serde default, so changes saved before still load);
  - `hp_to_write(cfg, old_hp, old_max)`: a changed HP is written within 1 and the new maximum; left alone, full stays full and a hurt Pokémon is kept within the new maximum (the old rule, now in one place);
  - `normalize` clamps it; `changes` lists it ("HP now 73 (was 219)");
  - `patch_battle`: a battle built before the change gets the new HP when it still holds the old one.
- Read and written for every generation: `crates/sim/src/gb_mon.rs` (`read_party`, `write_party`: Generations 1 and 2), `gen3.rs` and `gen4.rs` (`lead_config`, `write_lead_config`). The battle copy goes through the existing `patch_battle_lead` writers, which already write HP. The native engines start from the same prepared state.
- `crates/gui/src/mon_edit.rs`: an **HP now** row under the stats: a number up to the max HP, "/ max", and **Full**, **1/2** and **1/3** buttons, plus the reminder "Overgrow, Blaze, Torrent, Swarm: a third or less" in games with abilities. It shows what will be written (through `hp_to_write`), in the accent colour when changed, and "Reset to the save state" resets it.

**Verified.**
- `cargo test -p sim --lib edit::tests::hp_now`: the rule, normalizing, and patching a battle built before and after.
- End to end, `cargo test -p sim --test emulator configured_pokemon` (Red, Crystal, Emerald, FireRed) and `cargo test -p sim --test gen4 platinum_configured_pokemon_reaches_the_battle`: with HP set to a third of the new maximum, the prepared battle's `info.me.hp` is that third, both when the game builds the battle from the party and when an already-built battle is patched. The Platinum fixture `tests/fixtures/gen4/platinum-roark-start.save_state` was missing and was made again (`battlesim from-replay --trainer 246` on `p-torterra-line-2-12904.replay`); it is gitignored.
- `cargo test -p gui` (48 pass), including the editor drawn for Red, Crystal, Emerald and Platinum. The editor was not used in the running app.

**Notes.** A test across levels keeps the HP number as set (not as a fraction), so at lower levels a set "third" is a larger share of the smaller maximum. The unrelated `sim` test `roms::tests::a_state_matches_its_rom` fails on this PC only because `tests/fixtures/nidorina-red.save_state` isn't there.
