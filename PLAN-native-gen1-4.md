# Native battle engines for Generations 1–4: plan

The native Crystal engine (PLAN-native-gen2.md) plays a battle in Rust, without the emulator, as
the same battle the emulator plays in parity mode. This plan extends that to every game the
simulator supports in Generations 1–4, vanilla and the stp builds alike. In every game you can
then choose, per run, between the native engine (fast) and the real game on the emulator. A
battle the native engine does not cover is handed to the emulator automatically, as the same
battle.

Generation 5 is out of scope: there is no disassembly or decompilation to port from.

## 1. The design, for every game

The Crystal design carries over unchanged:

- **A byte image of the game's memory.** The engine runs on the game's own RAM layout, at the
  addresses the build's symbols give, starting from the emulator's snapshot at the top of turn 1.
  Parties, badge boosts, the trainer's AI and items come from the snapshot. Data (moves, types,
  base stats, battle scripts, AI scripts) is read from the ROM. Two battles can then be compared
  byte for byte with the emulator.
- **A shared stream of random numbers (parity mode).** The emulator's parity mode makes every
  *battle* call of the game's `Random` return the next value of a host stream; the native engine
  draws from the same stream at the same call sites in the same order. Same stream, same battle.
- **Handover.** Anything not ported stops the battle with `Unsupported(reason)`; the runner plays
  that run index on the emulator in parity mode (the same battle), and records why.
- **native-check.** Every run is played both ways: the `Random` callers are compared call by call,
  memory at the top of each turn byte for byte (display, sound, menu and statistics bytes masked,
  timing noise measured), and the records (moves, hits, damage, crits, outcome).
- **Shared plumbing** (done): `crates/native_core` holds what every engine shares (`Stop`,
  `Event`, `Choice`, `Controller<B>`), and `sim::native` builds the run record once for every
  engine behind a `Host<B>` trait, and dispatches `run`/`check_many` by generation
  (`sim::native::gen2` is Crystal's).

### 1.1 The random numbers in each generation

| Game | `Random` | Called outside battle logic during a battle | Parity mode |
|---|---|---|---|
| Red/Blue/Yellow | `Random` (home) → `Random_`: adds/subtracts `rDIV`, returns `hRandomAdd` | VBlank, every frame | Hook `Random`'s `ret`; skip the VBlank caller by return address |
| Crystal | `Random` (home), returns `hRandomSub` | none in battle (VBlank has its own copy of the arithmetic) | Done (`emu::RandomOverride`) |
| Emerald/FireRed | `Random()`: LCG on `gRngValue`, no separate battle RNG | `VBlankIntr` and `VBlankCB_Battle` every frame; FireRed's rain animation (`AnimTask_CreateRaindrops`, even with animations off) | Hook `Random` (at the load of `gRngValue`, so a VBlank cannot slip in between); a **whitelist**: only callers inside the battle logic (`battle_*.c` logic files, `pokemon.c`) take the stream, every other caller is left alone and logged. `gRngValue` itself is masked in comparisons (the frame calls keep moving it). Matching from a seed does not work: the LCG advances every frame, so the draws depend on text and menu timing |
| Platinum/HGSS | see 1.2 | | |

Gen 1 and Gen 3 therefore work like Crystal: a stream, not a seed. That rests on the battle's
draws not depending on frame timing, so the first acceptance step for each is an emulator-only
gate: the same stream with different menu waits and text speeds must give the same caller list
and the same record.

### 1.2 Generation 4

Generation 4 is the one case where a seed is enough. The battle has its own LCG
(`s = s·0x41C64E6D + 0x6073`, the high 16 bits returned), its state the word at
`BattleSystem+0x2448`. It is seeded once from the clock and the VBlank counter, and it advances
only on battle logic, never with frames. The global LCG is saved at the start of the battle and
restored at the end; inside the battle only animations and the touch screen use it, and the
Mersenne Twister is not used at all.

The emulator backend already writes the seed and the four Quick Claw values (`speedRand`,
`ctx+0x310C`) at the snapshot. So the native engine reproduces **authentic-mode** battles exactly,
roll for roll, from those values: no hook, no parity mode, and an export is simply the emulator
playing the same seed. (Ideal mode reseeds every frame, so it cannot be matched; parity mode on
Generation 4 is authentic mode, as today.)

## 2. Inventory: vanilla and custom builds

The research notes behind this section list every hunk; this is the summary that drives the
switches.

### 2.1 Generation 1

**Builds.**

| Build | Source | Symbols | Simulator |
|---|---|---|---|
| Red/Blue v2 | stp-pokered dfefb21 (forked from pret 0b20304e) | `red-v2.sym`, `blue-v2.sym` | supported |
| Red/Blue v1.0.1 | stp-pokered e2a265f | `red-v1.0.1.sym`, `blue-v1.0.1.sym` | supported |
| Yellow v1.0.1 | stp-pokeyellow 5908b44a (forked from pret cf5a7f02) | `yellow-v1.0.1.sym` | supported |
| Yellow v2 | stp-pokeyellow 7f946233 (not yet proven to rebuild `1-Yellow v2.gbc`) | none | not yet |
| Red, Blue, Yellow (cartridges) | pret pokered/pokeyellow build them byte for byte | `pokered.sym`, `pokeblue.sym`, `pokeyellow.sym` from those builds | added in this work |

**stp Red/Blue: no battle-logic code changes.** GAME STATS counters (writes to `wStats*`, no
`Random`, masked in comparisons), the catch-rate toggle (`hStpCatchRate`, catching only), Mew moved
into `BaseStats` (data), the Champion's starter check (same bytes). Data read from the ROM: the type
chart (STEEL, DARK), trainer class RED, a backport species in v1.0.1 only.

**stp Yellow: one code change**, `ALWAYS_SP_DOWN2_EFFECT` ($4E) in `StatModifierDownEffect`; its
pointer is null in vanilla, so it is ported unconditionally. Data: FAIRY in the type chart, RED's
`SpecialTrainerMoves`, a fourth champion team, and in v2 eight new moves before Struggle
(STRUGGLE = $AD) plus a backport species. Every move id the engine needs (Struggle, Metronome's
exclusions, recoil, disobedience) is read from the ROM. In v2, Crunch, Shadow Ball and Iron Tail
sit in `ResidualEffects2`, so they compute damage and then never apply it: a faithful port does
the same, and the check confirms it.

**Red/Blue vs Yellow engine (switches).** Lorelei's Dewgong extra `BattleRandom` in
`AIGetTypeEffectiveness`; `TrainerAI` returning before `Random` while the enemy charges, thrashes,
bides or rages; AI item odds (Koga, Blaine, Sabrina); trainer special moves from
`SpecialTrainerMoves` vs hard-coded lists; the PP mask in the no-PP check; an `xor a` in the
faint code. Detected from the ROM (symbols and code bytes), not from the game's name.

**Size.** About 15,400 lines of battle assembly in each, roughly 11,000 of logic (half of
Crystal's).

### 2.2 Generation 2 (Crystal)

**Builds.** stp v2.2.1 (26e7e82ad), v2.2.0, v2.0.0, all forked from pret c01409be5; the cartridge
(pret's Crystal 1.0, SHA-1 f4cd194b…). The three stp releases have byte-identical battle banks
0D–0E (v2.0.0 differs in eight pointer bytes in bank 0F), so one engine covers them.

**stp vs vanilla battle-logic code:**

| | What | Where | Switch |
|---|---|---|---|
| C1 | The AI thinks you have one Pokémon: `AICheckLastPlayerMon` does `ld a, 1` instead of `ld a, [wPartyCount]`. This is the Mean Look change: it decides AI_Smart_MeanLook, AI_Smart_Selfdestruct and the Ghost-type Curse branch | `engine/battle/ai/scoring.asm` | Decoded from the ROM (the routine's first instruction) |
| C2 | A turn counter (`wBattleTurnCounter`), incremented each `BattleTurn` | `core.asm` | Symbol present |
| C3 | Erratic and Fluctuating growth rates (Cyndaquil uses Fluctuating) | `CalcExpAtLevel` | Symbols present |
| C4 | The catch-rate toggle | ball code | Not battle logic |

Everything else is data (three trainer classes, Misdreavus's learnset) or has no effect on the
battle (GAME STATS calls, `jr`→`jp`). The native engine followed stp for C1–C3; vanilla needs the
switches. The emulator backend needs `wBattleTurnCounter` today, so vanilla Crystal also needs a
turn count kept by the host.

### 2.3 Generation 3 (Emerald, FireRed)

**Builds.** stp Emerald v1.6.0 (d965f82a1, forked from pret 104e81b35), stp FireRed v1.6.0
(a57e77555, forked from pret 23dd33724), and the cartridges (pret c925b8482 and 037335f4c). Every
battle global is at the same EWRAM/IWRAM address in stp as in vanilla; only ROM code moves.

**stp vs vanilla.** Moves, trainers, type chart, AI scripts, AI code and `random.c` are unchanged.
Code that reaches battles:

- a blackout counter: a new battle script command (`Cmd_stpvarinc`, 0xF9 Emerald / 0xF8 FireRed),
  run only on a white-out (the command table is read from the ROM by name, so it is just one more
  command);
- party Pokémon stored unencrypted with fixed substructure order (`gen3::mon::Codec` already
  detects it);
- Emerald: `SPECIES_EGG` = 413 (compiled into the AI's switching checks: read from the build);
  Download and Mummy code present but no species has them (`ENABLE_BACKPORT 0`);
- FireRed: Pickup gives TM10 without its `Random()` draws when a flag is set (after a won battle,
  outside what the engine plays).

**Emerald vs FireRed (switches).** The critical-hit roll's order (FireRed draws before its
first-battle check), the AI's tie-break and flag setup, a few AI script commands, clearing the
AI's memory on switch-in, Truant on switch-in, escape-prevention clearing, Focus Punch obedience,
King's Rock, Future Sight's side flag, Struggle's target, Roar's loop; and, found in review,
the secondary-effect chance (`Cmd_seteffectwithchance`: Emerald `< chance`, FireRed `<= chance`),
Destiny Bond cleared on switch-in (Emerald only), `SetMoveEffect` leaving the move-effect byte set
in FireRed (Emerald resets it) and its item-steal branch, the field-ability search order, FireRed's
first-battle/Pokédude accuracy skip, Amulet Coin's side, and the Ghost battle's weather damage.
**This list is not exhaustive**: about 116 of 281 shared functions in `battle_script_commands.c`
and 72 of 117 in `battle_util.c`/`battle_main.c` differ textually, mostly renames. The FireRed
switches are driven by a per-function diff of the two decomps (normalised for renames), with every
differing function reviewed, before the FireRed port. About 22,000 lines of
battle C per game plus 7,800 lines of battle and AI scripts, which are interpreted from the ROM.

**Shape of the port.** A sparse byte image (10–20 KB: the battle globals, the heap blocks behind
`gBattleStruct` and `gBattleResources`, both parties, a few flags), with struct offsets generated
from the builds' debug info. Battle and AI scripts are interpreted from the ROM, as Crystal's move
scripts are.

### 2.4 Generation 4 (Platinum, HeartGold/SoulSilver)

**Builds.** stp Platinum v6 (fe8acf6fe, forked from pret f1cabf31b), stp HeartGold v6
(stp-pokeheartgold, a squashed import of pret e1f0deee1), and the cartridges (Platinum revision 0,
SoulSilver).

**stp vs vanilla.** Trainers, battle scripts, move scripts, the trainer AI and the RNG are
unchanged in both. The only battle code change is the catch-rate cheat, which runs after the shake
rolls (no change in the number of draws) and never in a trainer battle. The item table shifts
(Link Cable, and Ice Stone in HeartGold) are data read from the ROM. **One engine per game covers
stp and vanilla alike.**

**Platinum vs HeartGold/SoulSilver.** The same engine design with identical battle-context
offsets, and per-file RNG call counts that match (34/34, 24/23+1, 24/23+1, 14/14), so the same
call sites are *expected*; that is to be confirmed, before the HeartGold port, by a per-function
diff of HeartGold's C against Platinum's and a byte diff of the battle and AI scripts (the review
recalls the "acid rain" weather glitch being fixed in HGSS, a server-logic difference, unconfirmed;
and one `LCRandom` call in HeartGold's battle assembly, probably the touch screen's ball wobble, is
to be confirmed as display only). HeartGold has 225 battle-script commands to Platinum's 223 (a
mid-battle trainer message check and a display call), so the command table is built per ROM by
name, as for Crystal; it has one more server state (the Bug-Catching Contest).

**Decompilation.** Platinum is all C: `battle_script.c` 12,100 lines, `battle_lib.c` 8,200, the
player controller 4,900, `trainer_ai.c` 4,200 (109 AI commands), plus 8,100 lines of AI script and
about 12,000 lines of effect, sub- and move scripts read from the ROM. HeartGold has its battle
commands, library and server in C, but its trainer AI (12,600 lines) and the opponent controller
are still assembly; the AI is ported from Platinum's C and verified on HeartGold.

**Shape of the port.** Rust structs laid out exactly like the C structs (`#[repr(C)]`, cast to and
from the bytes of the snapshot's battle context, about 0x3160 bytes, plus the parties and trainer
data), so importing is one copy and native-check is a byte comparison with a mask. The cartridges
keep party data encrypted with a checksum (the stp builds do not), so every party write re-encrypts
on the cartridges, as the game does. Battle and AI
scripts are interpreted from the ROM (the effect scripts from the NARCs, the AI script from its
overlay by symbol).

**Note for the owner.** `A:\decomps\stp-pokeheartgold\build` was rebuilt on 2026-11-07 from
uncommitted changes (the S.S. Aqua Captain's plate, patch version 7), so the ROM there is no longer
the v6 the simulator's symbols were made from. Nothing in the battle changed; if you ship that
build, its symbols need regenerating.

## 3. Order of work

1. Shared plumbing (`native_core`, the generic recorder): done.
2. Generation 1 (Red/Blue, Yellow; stp and cartridges), and in parallel vanilla Crystal (C1–C3
   switches, the emulator's turn count, the cartridge in the ROM list).
3. Generation 4: Platinum, then HeartGold/SoulSilver after the Platinum/HG diff gate (2.4); stp
   and cartridges. Its RNG is the cheapest to validate (no hook).
4. Generation 3: parity mode on the GBA emulator and its timing gate (1.1), the Emerald/FireRed
   per-function diff (2.3), then Emerald and FireRed, stp and cartridges.
5. Everywhere: `run --native` and the app's *native* choice for every game, `native-check`, a
   sweep over every trainer, results in this file and the README.

Each game is checked the same way: native-check on the strategies in `strategies/` and on a sweep
of every trainer (`fixture`), the Thunder-accuracy test, native win rates inside ideal mode's
intervals, and speed on one and four threads. A game's branch state is pushed when its engine
passes. Added after review:

- **Boundary rolls.** An off-by-one (`<` against `<=`) shows only when a roll lands exactly on a
  threshold, which the Thunder test and win rates cannot see. Where the stream is the host's (Gens
  1–3), native-check also runs streams biased towards 0, 255/65535 and the thresholds ± 1. In
  Generation 4, volume is the lever.
- **The player's side.** The trainer sweep exercises the trainers' moves; the player's moves,
  abilities and held items only through `strategies/`. Native-check also runs battles with random
  player parties (fixtures with random species, moves and items), and the sweep counts how often
  each battle command, ability, item and effect was checked, so the untested ones are listed.
- **Options and party format on the cartridges.** A vanilla save may have animations on and the
  Shift battle style (a "switch?" prompt after each knockout, a player decision). The engine reads
  the options from the snapshot and models the prompt (answering no), or hands over.
- **Vanilla Crystal.** The stp GAME STATS hooks clobber registers in places
  (`FaintYourPokemon`, `DoTurn`, `BattleCommand_CheckTurn`); the engine was checked only on stp,
  so native-check on the cartridge decides whether any register the engine carries differs.

## 4. Results

(Each game's section is added below as it passes.)

## Gen 1 results

Red, Blue and Yellow, the stp builds (Red/Blue v2 and v1.0.1, Yellow v2 and v1.0.1) and the
cartridges, play natively (2026-11-11/12, branch `native-gen1-4`).

**Emulator.** Parity mode is real now (it was ideal mode): a hook on `Random`'s `ret` gives every
battle call the next stream value in `hRandomAdd` (what Gen 1's `Random` returns) and the second
byte in `hRandomSub`; the call VBlank makes every frame (found as the `call Random` inside
`VBlank`) is left alone (`emu::RandomOptions`). Timing gate (`examples/gen1_random_calls.rs`):
the same 24 battles with no waits, waits up to 120 and up to 37 frames at the menus, and with the
game's own text speed, animations and battle style (`prepare` without `fast`) give the same
`Random` values from the same routines and the same records, on stp Red v2, original Red and
original Yellow (Lorelei, 2,177 calls each). Every call in a battle is battle logic (about 12 a
turn; the damage roll's rejection loop is two thirds of them).

**Builds.** The cartridges are known ROMs (`syms/red.sym`, `blue.sym`, `yellow.sym`: the pret builds
of 2026-01-06, byte for byte the carts). `wStatsBattleTurns` is optional; without it the host counts
`MainInBattleLoop.noLinkBattle`, where the stp builds count a turn (`set_pc_counter`, as for the
Crystal cartridge). Yellow v2 is a known ROM too: stp-pokeyellow 7f946233 rebuilt from `git
archive` with rgbds 0.7.0 is byte for byte `1-Yellow v2.gbc` (`syms/yellow-v2.sym`); it is now the
default Yellow. `fixture`, `trainers` and runs in all three modes work on each.

**Engine** (`crates/gen1_native`, about 5,500 lines). Ported routine by routine from pret
pokered/pokeyellow: the turn loop and turn order, `ExecutePlayerMove`/`ExecuteEnemyMove` (as
label loops, so the status checks' continuations and the enemy's level swaps are the game's),
damage, critical hits, accuracy, Counter, substitutes, Rage, Mirror Move, Metronome; every routine
in `MoveEffectPointerTable` (mapped by name from the ROM's own table); the AI's move-choice
layers; `TrainerAI` with the class routines (Brock, Koga, ...) **interpreted from the ROM's code**
(a dozen opcodes), so Red/Blue's and Yellow's odds, HP checks and items need no switch; fainting,
experience (EXP. ALL, stat experience, traded boosts), level-ups with Gen 1's stat recalculation,
move learning through the controller, the next enemy and the Shift prompt (answered no). Switches,
all found from the ROM or symbols: the Yellow engine (`IsThisPartyMonStarterPikachu`: the PP mask
in the no-PP check), Lorelei's Dewgong roll (`AIGetTypeEffectiveness` calls `BattleRandom`),
Yellow's `TrainerAI` early return (it reads `wEnemyBattleStatus1`), `MewBaseStats`, Struggle's id
(`DecrementPP+2`: $A5, $AD in Yellow v2), the Stadium flag (read from RAM where it exists). stp
Yellow's `ALWAYS_SP_DOWN2_EFFECT` is ported unconditionally (vanilla's pointer for it is null).

**Checks.** `native-check` compares the `Random` callers in order, the battle memory at the top of
every turn (display, sound, menus, text buffers, the stp statistics and timing noise masked; a
union byte is skipped when any of its names is such, unless one names battle state), and the
records. Sweep over every trainer (`examples/gen1_native_sweep.rs`, a fixture from a new game, the
player's Pokémon 3 levels above the trainer's best, `default: best`, 3 battles each):

| Build | default | random party | random party, boundary streams |
|---|---|---|---|
| Red v2 (stp) | 1,248/1,248 | 1,245/1,248 | 1,245/1,248 |
| Blue v2 (stp) | 1,248/1,248 | 1,245/1,248 | 1,245/1,248 |
| Red v1.0.1 (stp) | 1,248/1,248 | 1,245/1,248 | 1,245/1,248 |
| Yellow v2 (stp) | 1,272/1,272 | 1,263/1,272 (3\*) | 1,263/1,272 (3\*) |
| Yellow v1.0.1 (stp) | 1,272/1,272 | 1,264/1,272 (5\*) | 1,264/1,272 (5\*) |
| Red (cartridge) | 1,245/1,245 | 1,242/1,245 | 1,242/1,245 |
| Blue (cartridge) | 1,245/1,245 | 1,242/1,245 | 1,242/1,245 |
| Yellow (cartridge) | 1,260/1,260 | 1,252/1,260 (5\*) | 1,252/1,260 (5\*) |

The rest were handed over (Mimic). \* Two Yellow-only display bytes left behind by the sprite
loads of a substitute or an AI switch (`wHandshakeFrameDelay`, `wFarCopyDataSavedROMBank`), masked
after this sweep; the two trainers involved (Chief 27:9, Agatha 46:1) then matched on all three
Yellow builds. In all, 30,114 battles, none different in the battle.

- *default*: a Nidoking (Thrash, Double Kick, Thunderbolt, Earthquake). *random*: a different
  random species with four random moves for every trainer (the player's side). *edges*: the same
  with boundary streams (`boundary_roll`: a quarter of all `Random` values replaced by 0, 1, 2,
  254, 255, the percentage thresholds ± 1, Dewgong's $66, and the damage roll's 217 edges, on both
  sides).
- Handed over: only Mimic on the player's side (it opens a menu).
- Moves used in matching battles cover every effect but Conversion, Fly (`ChargeEffect` via
  FLY_EFFECT), Transform and Mimic; the effects port was checked separately on about 45 fixtures
  with Metronome, Transform, Conversion, Substitute, Fly, Dig, Bide and the rest on the player's
  side (all the same once the harness issues below were fixed).
- With the game's own text speed, animations and Shift style (`--no-fast`), original Red and Yellow
  against Misty with a two-Pokémon party: 20/20 each.
- Thunder (Raichu L100 at 1 HP, poisoned, against a lone Rattata): 13,906 wins of 20,000 natively = 69.53%, exactly the accuracy byte's 178/256 (z 0.00; the battles checked against the emulator first).
- Win rates: Jolteon L40 against Lorelei (Red v2): native 59.4% (58.7–60.1) over 20,000 battles, emulator ideal mode 59.3% (57.6–61.1) over 3,000; the intervals overlap.
- Speed: Jolteon against Lorelei (9.2 turns a battle) 10,500 battles a second on one thread and 43,600 on four; Brock (3 turns) 34,800 and 110,000. The emulator plays the Lorelei battle at about 1.7 a second on four threads in parity mode (with another agent's sweep running; 2.6 a second on eight in ideal mode): the native engine is about 25,000 times faster on the same threads.
- `cargo test --release --workspace --test native_gen1`: Red (Brock, Lorelei with a two-Pokémon
  party), Yellow (Lorelei), and the native Thunder test.

What the sweeps fixed (beyond the port): the emulator's driver got stuck when the move menu's
cursor rested on a disabled move ("disabled!" replaces the TYPE/ box); `SelectEnemyMove` calls the
AI with one move too; the record must take the battle at the moment the simulator decides it (the
routine runs on: recoil, Explosion's own faint) and must log the enemy's move when it is chosen;
the move menu's `PrintMenuItem` leaves the move's data and its max PP; the substitute animation
redraws the mon (`ChangeMonPic` loads its base data).

**Not covered (handed to the emulator):** wild, link and Safari battles; the player's Pokémon
fainting with others left (the run is decided anyway); Mimic on the player's side; a traded
Pokémon that may disobey; Psywave with no possible damage and divisions by zero (the game hangs).
Not done: exports to Super Shuckie replays of native Gen 1 battles (`--export-shuckie` is
Crystal's); the authentic damage-roll bias.

## Vanilla Crystal results

The original cartridge (`originals/2-Crystal.gbc`, SHA-1 f4cd194b…, pret pokecrystal c01409be5,
the commit stp-pokecrystal forked from) runs on the emulator and on the native engine
(2026-11-11).

**Symbols.** `syms/crystal.sym` is pret's CI symbol file for c01409be5 (the `symbols` branch,
7dc520118), with the label names stp uses. Checked against the ROM: `Random`, `BattleTurn`,
`AICheckLastPlayerMon` (`FA D7 DC`, `ld a, [wPartyCount]`), `Moves` (Pound), `TypeMatchups`,
`BaseData` (Bulbasaur) and `CalcExpAtLevel` read as expected; 20,921 of the 25,231 non-local ROM labels
both files share start with the same 8 bytes in both ROMs (the rest differ only by the stp
builds' shifted call targets); all 15,565 shared RAM labels have the same addresses.

**Emulator.** `wBattleTurnCounter` is optional (`crystal::Addrs`); without it, the Crystal
backend counts `BattleTurn` on the host (`emu::Emulator::set_pc_counter`, a check in the
instruction callback: no ROM patch, no cycles, so the RNG timing is the cartridge's). The count
is not in save states; runs count from the snapshot, so that does not matter. Generation 1's
cartridges use the same counter. Nothing else in the backend, the fixtures, the opener or the
reset is stp-only: `trainers` (543 trainers), `fixture --trainer` from a new game, and runs in
authentic, ideal and parity mode all work. Nidorino vs Red: authentic 28.3% (60 battles),
ideal 22.5% (17.7–28.2, 240), native 25.1% (24.5–25.7, 20,000; stp: 25.1%). The host counter
turns on SameBoy's per-instruction callback, so authentic mode costs about 7% more per frame
than on the stp builds (one 60-battle measurement; parity and ideal mode already pay it).

**Native engine.** The three stp changes are read from the build (`crystal_native::Variant`),
not from its name: `AICheckLastPlayerMon`'s first instruction (`3E nn` or `FA lo hi`), the turn
counter symbol, and the `ErraticExperience`/`FluctuatingExperience` tables. The stp builds take
the same paths as before.

**Checks** (`native-check`, parity mode; 4 threads):

| Battle | stp v2.2.1 | Cartridge |
|---|---|---|
| Nidorino vs Red (`nidorino-vs-red.strat`) | 40/40 | 40/40 |
| Jigglypuff vs Red (`jigglypuff-vs-red.strat`) | 40/40 | 40/40 |
| Nidorina vs Red (`nidorina-vs-red.strat` without Rollout) | 40/40 | 40/40 |
| the same with a Gengar second in the party | 40/40 | 40/40 |
| sweep: every trainer, a Nidoking 3 levels above their best, 3 battles each | — | 1,622/1,623 |
| sweep: every trainer, Nidoking + Machoke, boundary-heavy rolls, 2 each | — | 1,078/1,082 |

- The five differences are all the driver logging a turn-1 HP drop as an extra hit with no move
  (the `Random` calls and battle memory agree): the case PLAN-native-gen2.md already lists. Hiker
  Anthony (44:22) does the same on stp v2.2.1. Two "trainers" cannot be set up on either build
  (CAL 12:2 and MYSTICALMAN id 2, which are not real parties).
- `BATTLESIM_SWEEP_EDGES=1` (and `sim::native::gen2::check_with` with `boundary_rolls`) makes
  half of all `Random` values 0, 1, 2, 255, the percentage thresholds ±1 or 217, on both sides.
  It found nothing new.
- C1 is covered by `cargo test --workspace --test native` (`native_battles_are_the_cartridge_s`:
  Morty, whose ghosts know Mean Look and Curse, against a two-Pokémon party). With the stp rule
  forced on the cartridge, that test fails at the AI's first choice.
- **A bug the cartridge check found in the engine (stp too):** `GetGender` had male and female
  swapped. Both sides flipped cancel out in `CheckOppositeGender`, so it only showed when one
  species is single-gender: Attract from a Nidorina at Red, 0 of 20 battles the same before and
  20 of 20 after.

**Not done / open.** The Shift battle style (a cartridge save's default) is handed to the
emulator when the player has another Pokémon (`OfferSwitch` is not ported); `prepare` sets the
Set style unless `--no-fast`, so this only matters with `--no-fast`. A vanilla battery save and
`--accurate-time` resets on the cartridge were not tried (no vanilla `.sav` here).

## Gen 4 results

Platinum (stp v6 and the cartridge), HeartGold v6 and SoulSilver (cartridge) play natively
(2026-11-11/12, branch `native-gen1-4`). 

**How it was built.** `crates/gen4_native` is a line-by-line port of pokeplatinum's
`battle_controller_player.c` (the server, 45 states), `battle_lib.c`, `battle_script.c` (223
battle script commands) and `trainer_ai.c` (the AI interpreter's 109 commands, item use and
switching): about 25,000 lines of Rust, ported in parallel by seven agents, each owning one part,
on a framework written first:

- `ctx.rs`: `BattleContext` (0x3158 bytes), `BattleMon`, `MoveEffectsData`, `AIContext` (with its
  copy of the move table) and the flag structs as `#[repr(C)]` Rust structs, offsets asserted at
  compile time against the simulator's own (`gen4::addrs`). C bitfields are their storage word
  with a getter and setter each. Importing is one copy of the snapshot's bytes; comparing is a
  byte comparison.
- `battle.rs`: the `BattleSystem` fields the battle reads (battle type, trainers, the player's
  `TrainerInfo`, options, and 0x23FC–0x2484 including the LCG at 0x2448), the parties (decrypted
  on import; compared decrypted, so the cartridges' encryption and checksum need not be redone),
  the LCG (`rand_next("<C function>")`, every draw tagged), `unsupported()` (a panic caught by the
  run loop: the battle is handed to the emulator), and the server loop (`BattleContext_Main`).
- `client.rs`: what the clients answer when the server asks (`battle_display.c`'s tasks): the AI
  at once (`TrainerAI_PickCommand`, `TrainerAI_Main`, the post-KO switch-in), the player at the
  next server step, as a frame later in the game. The strategy decides at the battle menu, as the
  emulator's driver does (under Encore its choice is logged and not used).
- Scripts: the move, sub- and effect script NARCs and the AI script (`gTrainerAITable`) are read
  from the ROM and interpreted; the command tables are built per game by name.
- Generated: `consts.rs` (every decomp constant under its C name, `tools/gen_consts.py`), the
  stubs every part started from (`tools/gen_stubs.py`, one per C function, so each part compiled
  alone), the dispatch tables (`tools/gen_tables.py`).

`sim::native::gen4` builds the ROM data, starts each run from the snapshot with the seed and the
four Quick Claw rolls `Gen4::seed` writes (`Rng::for_run`), lets the strategy read the battle
through the backend's own reader (`Gen4::state_at` over the engine's memory) and plays it.

**The random numbers.** Nothing to inject: authentic mode on Generation 4 writes the seed once,
and the battle LCG moves only on battle logic, so the native battle and the emulator's authentic
battle of the same (seed, index) are the same battle. Parity mode on Generation 4 is authentic
mode; the runner plays both natively. Ideal mode cannot be matched (it reseeds every frame).

**native-check** (`sim::native::gen4::check`, the CLI's `native-check`). melonDS has no
execution hook, so instead of a call log the check compares, at the first frame of every turn
(the server about to start, or just starting, command selection): the whole `BattleContext`
(masked: client I/O buffers, the selection states, two heap pointers, wait counters, and the two
stack bytes the AI's bag answer leaves in `battlerActions[b][2]`), the `BattleSystem` fields
including the LCG state (masked: display, link and recording fields), and both parties; then the
turn logs (moves, every hit's damage, crit and move) and the result. A difference is reported
with the field's name and the native draws of the turn before, by C function.

**Results.**

| Check | Battles | Same | Handed over | Different |
|---|---|---|---|---|
| Platinum v6, every single trainer (899), Staraptor 3 levels above the trainer's best, `default: best`, 2 each | 1,798 | 1,795 | 3 | 0 |
| Platinum v6, every single trainer, 8 parties in turn (Gengar, Scizor, Blissey, Gyarados, Alakazam, Machamp, Skarmory, Infernape + Luxray; Leftovers, Choice Band, Focus Sash, Lum Berry, Life Orb, Quick Claw, Shed Shell, Expert Belt), 2 each | 1,798 | 1,755 | 43 | 0 (see below) |
| Platinum cartridge, 4 trainers incl. Roark, 2 each | 8 | 8 | 0 | 0 |
| HeartGold v6, every single trainer (712), Typhlosion / Feraligatr / Meganium in turn, 2 each | 1,424 | 1,417 | 5 | 2, then 0 |
| SoulSilver cartridge, 12 trainers, 2 each | 24 | 24 | 0 | 0 |
| `cargo test --release --workspace --test native_gen4` (Youngster Michael, Roark) | 6 | 6 | 0 | 0 |

- The varied-party sweep ran in two parts (the first was stopped and the rest re-run on more
  threads); its 43 battles not the same are all on the trainers that met the Infernape party,
  whose U-turn opens the player's party menu (handed over: the player's own switching is not
  ported), and three of the division by zero below; the second part reported 0 different, and
  the first part's were spot-checked. The HeartGold sweep's two differences were one trainer's
  X item: HeartGold's `BattleSystem_RecoverStatus` also changes the Pokémon's mood and checks
  the held item for the friendship bonus (the gate had compared the battle files, not
  `battle_system.c`); fixed, that trainer is the same. Its handovers: the division by zero (3)
  and Weather Ball without weather (2).
- Coverage (second part of the varied sweep): 131 of 223 battle commands and 71 of 109 AI
  commands ran; HeartGold's sweep: 139 of 225 and 70 of 109. The rest are wild, link, display or
  rarer moves (Metronome, Transform, Sketch, Mimic, Substitute, Knock Off, Trick Room, Me First,
  Fling, Pluck...): checked by reading only.
- Handed over: a division by zero the C does (`BtlCmd_CalcExpGain` when the last knockout also
  fells the player: no party member gains experience; the ARM runtime's result is not modelled),
  Chatter without a recorded cry, the player's own party menu (U-turn).
- Fixed on the way (all in the glue, none in the ported logic): the participant mask the Show*
  emits set, the move menu's tutorial flag, the print command's message code, the name
  terminators `Pokemon_GetValue` writes, `FlagIndex` for negative indices, the enemy's move logged
  when the AI picks it, and the win taken at the game's verdict (Generation 4's driver
  `waits_for_verdict`: experience, level-ups and Aftermath after the last knockout count; the
  shared recorder now honours it).
- **Thunder:** 69.9% (69.3–70.5) natively over 20,000 battles; the game's odds 70.0%.
- **Win rates, native vs emulator:** Monferno L14 vs Roark, `default: best`, seed 5, 2,000 battles
  each: emulator (authentic mode, 4 threads, 53 minutes) 66.5% (64.4–68.5), native 66.5%
  (64.4–68.5), and every one of the 2,000 records the same (outcome, turns, HP left, foe). On
  Generation 4 that is the expected result, not just overlapping intervals: they are the same
  battles. Over 10,000 battles natively: 67.0% (66.0–67.9).
- **Speed** (this PC): a one-turn battle 23,000/s on one thread; Roark, 8 turns: 1,700/s on one
  thread, 6,700/s on four. The emulator: 0.6/s on four (4,540 frames a battle): about 10,000 times
  faster.
- **Coverage:** the sweep counts the battle and AI commands the native battles ran (printed at
  its end), to list what no battle has exercised yet.

**HeartGold/SoulSilver.** A gate came first: HG's battle commands, library and server compared
function by function with Platinum's, its assembled AI with Platinum's compiled AI (133 of 134
functions byte-identical), and both games' battle and AI scripts disassembled and diffed. Same
RNG calls in the same order everywhere; the differences the engine now switches on:
two commands inserted before End (`BtlCmd_222`, a mid-battle trainer message check; `BtlCmd_223`,
a fade), a server state inserted at 21 (the Bug-Catching Contest; the engine runs on Platinum's
numbers and converts the context's state fields on import), obedience by Johto + Kanto badges
(20 with one, 30 with two, 50 with the Fog Badge, 70 with the Mineral Badge), the overworld
weather numbering, `TrainerAI_ShouldUseItem` (no `+1` in the slot gate; stops at the first item),
and the mood change on a level-up. The "acid rain" weather glitch is in both (the Pursuit
subscript is identical). The `LCRandom` in stp-pokeheartgold's `overlay_12_02266024.s` is the
party-gauge wobble (display, global LCRNG). Not ported (they run after the battle is decided):
HG's prize table search, money to Mom, its Pickup tables.

**Open.** The app's *native* choice is still Crystal's only (`gui/library.rs`); the command line
plays Generation 4 natively. Double battles, the player's own switching (U-turn, Baton Pass,
a Shift-style switch) and catching hand over. HeartGold's prize table, money to Mom and Pickup
tables run after the verdict and are not ported; `replay --native --export-shuckie` on
Generation 4 was not tried (a native battle's replay is the emulator's run of the same seed).

## 5. Review

The plan was reviewed independently on 2026-11-11 against the decomps and the simulator's code.
Confirmed: Gen 1's RNG reasoning (no battle code reads `hRandomAdd`/`hRandomSub` directly; skipping
the VBlank caller by its return address is enough), the stp Gen 1 and Crystal inventories, Gen 3's
two per-frame `Random()` calls and FireRed's rain animation, and Gen 4's battle LCG, its single
seeding and the backend's seed and Quick Claw writes. Corrected above: the Emerald/FireRed switch
list (incomplete; now driven by a per-function diff), Platinum/HGSS equivalence (now a gate), the
Gen 3 caller filter (a whitelist, `gRngValue` masked), and the checks (boundary rolls, the player's
side, timing gates, cartridge options and encryption).
